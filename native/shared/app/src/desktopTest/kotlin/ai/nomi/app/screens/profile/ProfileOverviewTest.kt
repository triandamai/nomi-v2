package ai.nomi.app.screens.profile

import ai.nomi.app.composed
import ai.nomi.designsystem.ds.profile.PhoneStatTile
import ai.nomi.network.ProfileDayDto
import ai.nomi.network.ProfileDto
import ai.nomi.network.ProfileStatsDto
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlin.time.Instant

private const val TODAY = "2026-11-26" // a Thursday
private const val JOINED = "2026-07-26T08:00:00Z"

private val Activity = listOf(
    ProfileDayDto("2026-08-30", 99_000), // the Sunday before the quarter: not shown, not counted
    ProfileDayDto("2026-11-17", 6_400),
    ProfileDayDto("2026-11-24", 12_800),
    ProfileDayDto("2026-11-25", 3_200),
)

private fun stats(current: Int, best: Int = 9, longest: Int = 7, lifetime: Long = 412_300) =
    ProfileStatsDto(lifetimeTokens = lifetime, currentStreakDays = current, bestStreakTarget = best, longestStreakDays = longest)

/** The phone Profile's overview, after frontend-new `settings/profile.ts` (`statTiles`, `heatmap`, `mostActiveDay`) and the page's phone part. */
class ProfileOverviewTest {
    @Test
    fun `the lifetime tile reads the compact tokens and when they joined`() = composed {
        assertEquals(PhoneStatTile("Lifetime tokens", "412.3K", "since 26 Jul"), lifetimeTile(stats(4), JOINED))
        assertEquals("0", lifetimeTile(stats(0, lifetime = 0), JOINED).value)
        assertEquals("1M", lifetimeTile(stats(0, lifetime = 999_960), JOINED).value)
    }

    @Test
    fun `the current streak says how far to the best`() = composed {
        assertEquals(PhoneStatTile("Current streak", "4 days", "best is 9 — 5 to go"), currentStreakTile(stats(4)))
        assertEquals("1 day", currentStreakTile(stats(1)).value)
        // The longest streak counts as the best when it is longer than the target.
        assertEquals("best is 12 — 9 to go", currentStreakTile(stats(3, best = 9, longest = 12)).note)
        assertEquals("your best yet", currentStreakTile(stats(9)).note)
        assertEquals("your best yet", currentStreakTile(stats(14, best = 9, longest = 14)).note)
    }

    @Test
    fun `no streak yet says to start one, not a zero to go`() = composed {
        val tile = currentStreakTile(stats(0, best = 0, longest = 0))
        assertEquals(PhoneStatTile("Current streak", "0 days", "use Nomi today to start one"), tile)
        assertEquals("use Nomi today to start one", currentStreakTile(stats(0)).note)
    }

    @Test
    fun `the heatmap is 13 Monday-first weeks ending today`() {
        val map = heatmap(Activity, TODAY)
        assertEquals(13, map.weeks.size)
        map.weeks.forEach { assertEquals(7, it.size) }
        assertEquals("2026-08-31", map.weeks.first().first()?.date)
        assertEquals("2026-11-23", map.weeks.last()[0]?.date)
        assertEquals("2026-11-26", map.weeks.last()[3]?.date)
        // The days after today are left blank.
        assertEquals(listOf(null, null, null), map.weeks.last().drop(4))
        assertEquals(13 * 7 - 3, map.weeks.flatten().count { it != null })
    }

    @Test
    fun `days are shaded in four steps of the busiest and the total counts only what's shown`() {
        val map = heatmap(Activity, TODAY)
        val byDate = map.weeks.flatten().filterNotNull().associateBy { it.date }
        assertEquals(4, byDate.getValue("2026-11-24").level)
        assertEquals(2, byDate.getValue("2026-11-17").level)
        assertEquals(1, byDate.getValue("2026-11-25").level)
        assertEquals(0, byDate.getValue("2026-11-26").level)
        assertEquals(22_400L, map.total)
        assertEquals(1, heatmap(listOf(ProfileDayDto("2026-11-26", 1), ProfileDayDto("2026-11-25", 1_000)), TODAY).weeks.last()[3]?.level)
    }

    @Test
    fun `the busiest weekday is named, and none without activity`() {
        val map = heatmap(Activity, TODAY)
        assertEquals("Tue", mostActiveDay(map.weeks.flatten().filterNotNull()))
        assertNull(mostActiveDay(heatmap(emptyList(), TODAY).weeks.flatten().filterNotNull()))
    }

    @Test
    fun `the overview puts lifetime then the current streak over the quarter`() = composed {
        val profile = ProfileDto("Budi Santoso", "budi", "budi@nomi.test", joinedAt = JOINED, stats = stats(4), activity = Activity)
        val overview = profileOverview(profile, TODAY)
        assertEquals(listOf("Lifetime tokens", "Current streak"), overview.tiles.map { it.label })
        assertEquals("22.4K tokens in the last 13 weeks", overview.total)
        assertEquals("Most active Tue", overview.note)
        assertEquals(13, overview.weeks.size)
    }

    @Test
    fun `a profile with no activity has an empty quarter and no busiest day`() = composed {
        val overview = profileOverview(ProfileDto("Budi Santoso", "budi", "budi@nomi.test", joinedAt = JOINED), TODAY)
        assertEquals("0 tokens in the last 13 weeks", overview.total)
        assertNull(overview.note)
        assertEquals("0 days", overview.tiles[1].value)
        assertEquals("use Nomi today to start one", overview.tiles[1].note)
        assertEquals(0, overview.weeks.flatten().filterNotNull().maxOf { it.level })
    }

    @Test
    fun `today is the date in the person's zone, UTC when the zone can't be read`() {
        val at = Instant.parse("2026-11-26T18:30:00Z")
        assertEquals("2026-11-27", todayIn("Asia/Jakarta", at))
        assertEquals("2026-11-26", todayIn("UTC", at))
        assertEquals("2026-11-26", todayIn("Not/A_Zone", at))
    }
}
