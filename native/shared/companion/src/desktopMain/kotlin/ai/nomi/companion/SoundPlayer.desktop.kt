package ai.nomi.companion

import javax.sound.sampled.AudioFormat
import javax.sound.sampled.AudioSystem
import javax.sound.sampled.LineEvent

private const val BITS = 16
private const val MONO = 1
private const val BYTE_MASK = 0xFF
private const val BYTE_BITS = 8

/** Plays each sound on its own short-lived clip; a machine without an audio device stays silent. */
actual fun platformSoundPlayer(): SoundPlayer {
    val clips = CompanionSound.entries.associateWith { sound ->
        val samples = companionTone(sound, SOUND_SAMPLE_RATE)
        ByteArray(samples.size * 2).also { bytes ->
            samples.forEachIndexed { i, s ->
                bytes[i * 2] = (s.toInt() and BYTE_MASK).toByte()
                bytes[i * 2 + 1] = (s.toInt() shr BYTE_BITS and BYTE_MASK).toByte()
            }
        }
    }
    val format = AudioFormat(SOUND_SAMPLE_RATE.toFloat(), BITS, MONO, true, false)
    return SoundPlayer { sound ->
        runCatching {
            val clip = AudioSystem.getClip()
            val bytes = clips.getValue(sound)
            clip.open(format, bytes, 0, bytes.size)
            clip.addLineListener { if (it.type == LineEvent.Type.STOP) clip.close() }
            clip.start()
        }
    }
}
