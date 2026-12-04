package ai.nomi.companion

import kotlin.math.PI
import kotlin.math.exp
import kotlin.math.min
import kotlin.math.sin

/** The companion's sounds, one per motion: the panel opening and closing, a peek, and the head's drag, landing and dismissal. */
enum class CompanionSound { Open, Close, Peek, Lift, Snap, Dismiss }

/** Plays a [CompanionSound]; each platform has its own. */
fun interface SoundPlayer {
    fun play(sound: CompanionSound)
}

/** A player that stays silent (tests, and platforms without audio). */
val SilentSoundPlayer = SoundPlayer { }

/** This platform's player. */
expect fun platformSoundPlayer(): SoundPlayer

/**
 * The sound for the companion moving from [previous] to [next], or null when it shouldn't make one: the first state
 * shown, snoozing, and changes that aren't a motion (a new unread count) are silent.
 */
fun soundFor(previous: CompanionUiState?, next: CompanionUiState): CompanionSound? = when {
    previous == null || next is CompanionUiState.Snoozed -> null
    next is CompanionUiState.Expanded && previous !is CompanionUiState.Expanded -> CompanionSound.Open
    previous is CompanionUiState.Expanded && next !is CompanionUiState.Expanded -> CompanionSound.Close
    next is CompanionUiState.Peeking && (previous !is CompanionUiState.Peeking || previous.card != next.card) -> CompanionSound.Peek
    else -> null
}

const val SOUND_SAMPLE_RATE = 44_100

private const val MS_PER_SECOND = 1000.0
private const val VOLUME = 0.22
private const val ATTACK_MS = 6.0
private const val RELEASE_MS = 12.0
private const val OVERTONE = 0.18
private const val TWO = 2

/** One synthesised note: a pitch glide from [fromHz] to [toHz] over [ms], with a decay of [decay] per second. */
private data class Note(val fromHz: Double, val toHz: Double, val ms: Double, val decay: Double)

// Soft sine blips with a faint octave: up for opening, down for closing, a two-note chime for a peek.
private fun notesOf(sound: CompanionSound): List<Note> = when (sound) {
    CompanionSound.Open -> listOf(Note(520.0, 780.0, 110.0, 14.0))
    CompanionSound.Close -> listOf(Note(700.0, 460.0, 100.0, 16.0))
    CompanionSound.Peek -> listOf(Note(880.0, 880.0, 70.0, 18.0), Note(1320.0, 1320.0, 90.0, 16.0))
    CompanionSound.Lift -> listOf(Note(400.0, 520.0, 60.0, 20.0))
    CompanionSound.Snap -> listOf(Note(300.0, 220.0, 80.0, 30.0))
    CompanionSound.Dismiss -> listOf(Note(600.0, 200.0, 180.0, 10.0))
}

/** The 16-bit mono samples of [sound] at [sampleRate]. */
fun companionTone(sound: CompanionSound, sampleRate: Int): ShortArray {
    val out = ArrayList<Short>()
    notesOf(sound).forEach { note ->
        val count = (note.ms / MS_PER_SECOND * sampleRate).toInt()
        var phase = 0.0
        for (i in 0 until count) {
            val tMs = i * MS_PER_SECOND / sampleRate
            val progress = i.toDouble() / count
            val hz = note.fromHz + (note.toHz - note.fromHz) * progress
            phase += 2 * PI * hz / sampleRate
            val attack = min(1.0, tMs / ATTACK_MS)
            val release = min(1.0, (note.ms - tMs) / RELEASE_MS)
            val envelope = attack * release * exp(-note.decay * tMs / MS_PER_SECOND)
            val wave = sin(phase) + OVERTONE * sin(TWO * phase)
            out += (wave / (1 + OVERTONE) * envelope * VOLUME * Short.MAX_VALUE).toInt().toShort()
        }
    }
    return out.toShortArray()
}

private const val WAV_HEADER = 44
private const val BITS = 16
private const val BYTES_PER_SAMPLE = 2
private const val PCM = 1
private const val MONO = 1
private const val FMT_SIZE = 16
private const val BYTE_MASK = 0xFF
private const val BYTE_BITS = 8

/** [samples] as a mono 16-bit PCM WAV file (for players that take a file, like iOS's). */
fun wavBytes(samples: ShortArray, sampleRate: Int): ByteArray {
    val data = samples.size * BYTES_PER_SAMPLE
    val out = ByteArray(WAV_HEADER + data)
    var at = 0
    fun text(s: String) = s.encodeToByteArray().forEach { out[at++] = it }
    fun le(value: Int, bytes: Int) = repeat(bytes) { out[at++] = (value shr (BYTE_BITS * it) and BYTE_MASK).toByte() }
    text("RIFF"); le(WAV_HEADER - 8 + data, 4); text("WAVE")
    text("fmt "); le(FMT_SIZE, 4); le(PCM, 2); le(MONO, 2); le(sampleRate, 4)
    le(sampleRate * BYTES_PER_SAMPLE, 4); le(BYTES_PER_SAMPLE, 2); le(BITS, 2)
    text("data"); le(data, 4)
    samples.forEach { le(it.toInt(), 2) }
    return out
}

/** The companion's sounds, played through [player] while [enabled] (the person's Sounds setting) is on. */
class CompanionSounds(private val player: SoundPlayer, private val enabled: kotlinx.coroutines.flow.StateFlow<Boolean>) {
    fun play(sound: CompanionSound) {
        if (enabled.value) player.play(sound)
    }

    /** Plays the sound for the companion moving from [previous] to [next], if that change has one. */
    fun changed(previous: CompanionUiState?, next: CompanionUiState) {
        soundFor(previous, next)?.let(::play)
    }
}
