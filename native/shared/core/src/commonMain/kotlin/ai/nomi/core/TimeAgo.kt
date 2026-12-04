package ai.nomi.core

private const val MS_PER_MINUTE = 60_000L
private const val MINUTES_PER_HOUR = 60L
private const val HOURS_PER_DAY = 24L
private const val DAYS_PER_MONTH = 30L
private const val MONTHS_PER_YEAR = 12L
private const val ONE = 1L

/**
 * How long ago something was, in the web's `timeAgo` steps (`Intl.RelativeTimeFormat`, narrow, numeric "auto").
 * The words are the UI's: the design system turns this into "5m ago" or "5 mnt lalu" in the app's language.
 */
sealed interface Ago {
    data object JustNow : Ago
    data class Minutes(val count: Long) : Ago
    data class Hours(val count: Long) : Ago
    data object Yesterday : Ago
    data class Days(val count: Long) : Ago
    data object LastMonth : Ago
    data class Months(val count: Long) : Ago
    data object LastYear : Ago
    data class Years(val count: Long) : Ago
}

/** How long before [nowMs] [epochMs] was; a time in the future is [Ago.JustNow]. */
fun ago(epochMs: Long, nowMs: Long): Ago {
    val minutes = (nowMs - epochMs) / MS_PER_MINUTE
    if (minutes < ONE) return Ago.JustNow
    if (minutes < MINUTES_PER_HOUR) return Ago.Minutes(minutes)
    val hours = minutes / MINUTES_PER_HOUR
    if (hours < HOURS_PER_DAY) return Ago.Hours(hours)
    val days = hours / HOURS_PER_DAY
    if (days < DAYS_PER_MONTH) return if (days == ONE) Ago.Yesterday else Ago.Days(days)
    val months = days / DAYS_PER_MONTH
    if (months < MONTHS_PER_YEAR) return if (months == ONE) Ago.LastMonth else Ago.Months(months)
    val years = months / MONTHS_PER_YEAR
    return if (years == ONE) Ago.LastYear else Ago.Years(years)
}
