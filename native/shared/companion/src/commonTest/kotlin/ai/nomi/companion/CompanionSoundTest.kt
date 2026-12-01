package ai.nomi.companion

import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue

class CompanionSoundTest {
    private val reply = CompanionCard.Reply(sessionId = "s-1", preview = "Invoice Rp 249.000 is ready")
    private val other = CompanionCard.Reply(sessionId = "s-2", preview = "Budi Santoso replied")

    @Test
    fun openingAndClosingThePanelEachHaveASound() {
        assertEquals(CompanionSound.Open, soundFor(CompanionUiState.Idle(), CompanionUiState.Expanded(card = null)))
        assertEquals(CompanionSound.Close, soundFor(CompanionUiState.Expanded(card = null), CompanionUiState.Idle()))
    }

    @Test
    fun aNewPeekChimesButANewUnreadCountDoesNot() {
        assertEquals(CompanionSound.Peek, soundFor(CompanionUiState.Idle(), CompanionUiState.Peeking(reply)))
        assertEquals(CompanionSound.Peek, soundFor(CompanionUiState.Peeking(reply), CompanionUiState.Peeking(other)))
        assertNull(soundFor(CompanionUiState.Peeking(reply), CompanionUiState.Peeking(reply, unreadCount = 2)))
        assertNull(soundFor(CompanionUiState.Idle(unreadCount = 1), CompanionUiState.Idle(unreadCount = 2)))
    }

    @Test
    fun theFirstStateAndSnoozingAreSilent() {
        assertNull(soundFor(null, CompanionUiState.Expanded(card = null)))
        assertNull(soundFor(CompanionUiState.Expanded(card = null), CompanionUiState.Snoozed))
    }

    @Test
    fun everyToneIsShortQuietAndStartsAndEndsSilent() {
        CompanionSound.entries.forEach { sound ->
            val samples = companionTone(sound, SOUND_SAMPLE_RATE)
            val ms = samples.size * 1000 / SOUND_SAMPLE_RATE
            assertTrue(ms in 40..250, "$sound lasts $ms ms")
            val peak = samples.maxOf { abs(it.toInt()) }
            assertTrue(peak in 1..(Short.MAX_VALUE * 0.35).toInt(), "$sound peaks at $peak")
            // No click: the first and last samples are near silence.
            assertTrue(abs(samples.first().toInt()) < 200 && abs(samples.last().toInt()) < 200, "$sound clicks")
        }
    }

    @Test
    fun aWavFileWrapsTheSamples() {
        val samples = companionTone(CompanionSound.Open, SOUND_SAMPLE_RATE)
        val wav = wavBytes(samples, SOUND_SAMPLE_RATE)
        assertEquals("RIFF", wav.copyOfRange(0, 4).decodeToString())
        assertEquals("WAVE", wav.copyOfRange(8, 12).decodeToString())
        assertEquals(44 + samples.size * 2, wav.size)
    }
}
