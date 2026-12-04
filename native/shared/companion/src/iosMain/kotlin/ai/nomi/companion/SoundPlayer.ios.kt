package ai.nomi.companion

import kotlinx.cinterop.ExperimentalForeignApi
import kotlinx.cinterop.addressOf
import kotlinx.cinterop.usePinned
import platform.AVFAudio.AVAudioPlayer
import platform.AVFAudio.AVAudioSession
import platform.AVFAudio.AVAudioSessionCategoryAmbient
import platform.AVFAudio.setActive
import platform.Foundation.NSData
import platform.Foundation.create

/**
 * Plays each sound from an in-memory WAV. The ambient category mixes with other audio and stays quiet when the
 * ring/silent switch is on silent.
 */
@OptIn(ExperimentalForeignApi::class)
actual fun platformSoundPlayer(): SoundPlayer {
    runCatching {
        AVAudioSession.sharedInstance().setCategory(AVAudioSessionCategoryAmbient, null)
        AVAudioSession.sharedInstance().setActive(true, null)
    }
    val files = CompanionSound.entries.associateWith { sound ->
        val wav = wavBytes(companionTone(sound, SOUND_SAMPLE_RATE), SOUND_SAMPLE_RATE)
        wav.usePinned { NSData.create(bytes = it.addressOf(0), length = wav.size.toULong()) }
    }
    // Kept until the next sound of the same kind, so a playing sound isn't freed mid-way.
    val playing = mutableMapOf<CompanionSound, AVAudioPlayer>()
    return SoundPlayer { sound ->
        val player = AVAudioPlayer(data = files.getValue(sound), error = null)
        playing[sound] = player
        player.play()
    }
}
