package ai.nomi.core

import kotlin.test.Test
import kotlin.test.assertEquals

class TimeAgoTest {
    private val now = 1_800_000_000_000L
    private fun before(minutes: Long) = ago(now - minutes * 60_000L, now)

    @Test fun underAMinuteIsJustNow() = assertEquals(Ago.JustNow, before(0))
    @Test fun minutesHoursAndDays() {
        assertEquals(Ago.Minutes(5), before(5))
        assertEquals(Ago.Hours(2), before(2 * 60))
        assertEquals(Ago.Yesterday, before(24 * 60))
        assertEquals(Ago.Days(3), before(3 * 24 * 60))
    }
    @Test fun monthsAndYears() {
        assertEquals(Ago.LastMonth, before(30L * 24 * 60))
        assertEquals(Ago.Months(4), before(4 * 30L * 24 * 60))
        assertEquals(Ago.LastYear, before(12 * 30L * 24 * 60))
        assertEquals(Ago.Years(2), before(24 * 30L * 24 * 60))
    }
    @Test fun aFutureTimeIsJustNow() = assertEquals(Ago.JustNow, ago(now + 60_000L, now))
}
