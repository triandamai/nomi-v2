package ai.nomi.app.screens.profile

import androidx.compose.runtime.Composable
import ai.nomi.app.screens.you.formatTokens
import ai.nomi.designsystem.ds.profile.HEAT_LEVELS
import ai.nomi.designsystem.ds.profile.HeatDay
import ai.nomi.designsystem.ds.profile.PhoneStatTile
import ai.nomi.network.ProfileDayDto
import ai.nomi.network.ProfileDto
import ai.nomi.network.ProfileStatsDto
import kotlinx.datetime.DateTimeUnit
import kotlinx.datetime.LocalDate
import kotlinx.datetime.TimeZone
import kotlinx.datetime.isoDayNumber
import kotlinx.datetime.minus
import kotlinx.datetime.plus
import kotlinx.datetime.toLocalDateTime
import kotlin.math.ceil
import kotlin.time.Instant
import ai.nomi.app.resources.Res
import ai.nomi.app.resources.proj_profileo_busiest
import ai.nomi.app.resources.proj_profileo_current_streak
import ai.nomi.app.resources.proj_profileo_day
import ai.nomi.app.resources.proj_profileo_days
import ai.nomi.app.resources.proj_profileo_lifetime
import ai.nomi.app.resources.proj_profileo_since
import ai.nomi.app.resources.proj_profileo_streak_best
import ai.nomi.app.resources.proj_profileo_streak_left
import ai.nomi.app.resources.proj_profileo_streak_start
import ai.nomi.app.resources.proj_profileo_weeks_total
import org.jetbrains.compose.resources.stringResource

// The phone Profile's overview, after frontend-new `settings/profile.ts` (`statTiles`, `heatmap`, `mostActiveDay`) and the phone part of
// `(app)/settings/profile/+page.svelte`: lifetime tokens and the current streak side by side, then the last 13 weeks of tokens.

private val LIFETIME: String

    @Composable get() = stringResource(Res.string.proj_profileo_lifetime)
private val CURRENT_STREAK: String
    @Composable get() = stringResource(Res.string.proj_profileo_current_streak)
private val STREAK_START: String
    @Composable get() = stringResource(Res.string.proj_profileo_streak_start)
private val STREAK_BEST: String
    @Composable get() = stringResource(Res.string.proj_profileo_streak_best)

/** A phone shows a quarter of activity, not a year: a year at this width is too small to read. */
const val PHONE_ACTIVITY_WEEKS = 13
private const val DAYS_IN_WEEK = 7

/** Weekday short names by the web's `getUTCDay` order (Sunday first), as `Intl` writes them in en-GB. */
private val WeekdayNames = listOf("Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat")

/** What Profile draws under Activity on a phone: the two tiles, the quarter's total, its weeks and its busiest day. */
internal data class ProfileOverview(val tiles: List<PhoneStatTile>, val total: String, val weeks: List<List<HeatDay?>>, val note: String?)

/** The last [weeks] weeks of tokens as Monday-first columns, the last holding [today]; the days after it are null. */
internal data class Heatmap(val weeks: List<List<HeatDay?>>, val total: Long)

@Composable
private fun days(count: Int): String = stringResource(if (count == 1) Res.string.proj_profileo_day else Res.string.proj_profileo_days, count)

/** "Lifetime tokens", the compact figure, and since when (the day they joined, without the year). */
@Composable
internal fun lifetimeTile(stats: ProfileStatsDto, joinedAt: String?): PhoneStatTile =
    PhoneStatTile(LIFETIME, formatTokens(stats.lifetimeTokens), joinedDate(joinedAt)?.substringBeforeLast(' ')?.let { stringResource(Res.string.proj_profileo_since, it) }.orEmpty())

/** "Current streak" in days, and how far it is to the best (the longer of the target and the longest streak). */
@Composable
internal fun currentStreakTile(stats: ProfileStatsDto): PhoneStatTile {
    val best = maxOf(stats.bestStreakTarget, stats.longestStreakDays)
    val left = best - stats.currentStreakDays
    val note = when {
        stats.currentStreakDays == 0 -> STREAK_START
        left > 0 -> stringResource(Res.string.proj_profileo_streak_left, best, left)
        else -> STREAK_BEST
    }
    return PhoneStatTile(CURRENT_STREAK, days(stats.currentStreakDays), note)
}

/** The web's `heatmap(activity, today, language, weeks)`: each day shaded in four steps of the busiest one shown. */
internal fun heatmap(activity: List<ProfileDayDto>, today: String, weeks: Int = PHONE_ACTIVITY_WEEKS): Heatmap {
    val end = LocalDate.parse(today)
    val monday = end.minus(end.dayOfWeek.isoDayNumber - 1, DateTimeUnit.DAY)
    val start = monday.minus((weeks - 1) * DAYS_IN_WEEK, DateTimeUnit.DAY)
    val tokens = activity.associate { it.date to it.tokens }
    val grid = List(weeks) { week ->
        List(DAYS_IN_WEEK) { day ->
            val date = start.plus(week * DAYS_IN_WEEK + day, DateTimeUnit.DAY)
            if (date > end) null else date.toString().let { HeatDay(it, tokens[it] ?: 0L, 0) }
        }
    }
    val shown = grid.flatten().filterNotNull()
    val most = shown.maxOfOrNull { it.tokens }?.coerceAtLeast(0L) ?: 0L
    val shaded = grid.map { column ->
        column.map { day ->
            if (day == null || day.tokens <= 0) day else day.copy(level = ceil(HEAT_LEVELS.toDouble() * day.tokens / most).toInt().coerceIn(1, HEAT_LEVELS))
        }
    }
    return Heatmap(shaded, shown.sumOf { it.tokens })
}

/** The weekday with the most tokens ("Tue"), or null with none; a tie goes to the earlier day, Sunday first, like the web. */
internal fun mostActiveDay(days: List<HeatDay>): String? {
    val totals = LongArray(DAYS_IN_WEEK)
    days.forEach { totals[LocalDate.parse(it.date).dayOfWeek.isoDayNumber % DAYS_IN_WEEK] += it.tokens }
    val most = totals.max()
    if (most <= 0) return null
    return WeekdayNames[totals.indexOfFirst { it == most }]
}

/** The phone Profile's overview for [profile] on [today] (`YYYY-MM-DD` in the person's zone). */
@Composable
internal fun profileOverview(profile: ProfileDto, today: String): ProfileOverview {
    val quarter = heatmap(profile.activity, today)
    return ProfileOverview(
        tiles = listOf(lifetimeTile(profile.stats, profile.joinedAt), currentStreakTile(profile.stats)),
        total = stringResource(Res.string.proj_profileo_weeks_total, formatTokens(quarter.total)),
        weeks = quarter.weeks,
        note = mostActiveDay(quarter.weeks.flatten().filterNotNull())?.let { stringResource(Res.string.proj_profileo_busiest, it) },
    )
}

/** Today's date in [timezone] (an IANA id) at [now]; in UTC when the zone can't be read (the backend's rule). */
internal fun todayIn(timezone: String, now: Instant): String {
    val zone = runCatching { TimeZone.of(timezone) }.getOrDefault(TimeZone.UTC)
    return now.toLocalDateTime(zone).date.toString()
}
