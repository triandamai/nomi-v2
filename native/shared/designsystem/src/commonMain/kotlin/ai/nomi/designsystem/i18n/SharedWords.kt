package ai.nomi.designsystem.i18n

import ai.nomi.core.Ago
import ai.nomi.core.ago
import androidx.compose.runtime.Composable
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ago_days
import ai.nomi.designsystem.resources.ago_hours
import ai.nomi.designsystem.resources.ago_just_now
import ai.nomi.designsystem.resources.ago_last_month
import ai.nomi.designsystem.resources.ago_last_year
import ai.nomi.designsystem.resources.ago_minutes
import ai.nomi.designsystem.resources.ago_months
import ai.nomi.designsystem.resources.ago_years
import ai.nomi.designsystem.resources.ago_yesterday
import ai.nomi.designsystem.resources.unread_meta
import ai.nomi.designsystem.resources.untitled_chat

/**
 * How long ago [epochMs] was, in the app's language: "5m ago" / "5 mnt lalu". The steps are core's [ago];
 * the words live in the design system's strings so every screen says it the same way.
 */
@Composable
fun timeAgo(epochMs: Long, nowMs: Long): String = when (val a = ago(epochMs, nowMs)) {
    Ago.JustNow -> stringResource(Res.string.ago_just_now)
    is Ago.Minutes -> pluralStringResource(Res.plurals.ago_minutes, a.count.toInt(), a.count)
    is Ago.Hours -> pluralStringResource(Res.plurals.ago_hours, a.count.toInt(), a.count)
    Ago.Yesterday -> stringResource(Res.string.ago_yesterday)
    is Ago.Days -> pluralStringResource(Res.plurals.ago_days, a.count.toInt(), a.count)
    Ago.LastMonth -> stringResource(Res.string.ago_last_month)
    is Ago.Months -> pluralStringResource(Res.plurals.ago_months, a.count.toInt(), a.count)
    Ago.LastYear -> stringResource(Res.string.ago_last_year)
    is Ago.Years -> pluralStringResource(Res.plurals.ago_years, a.count.toInt(), a.count)
}

/** Shown for a chat the server has not named yet. */
@Composable
fun untitledChat(): String = stringResource(Res.string.untitled_chat)

/** The quiet meta line on an unread chat or notification row. */
@Composable
fun unreadMeta(): String = stringResource(Res.string.unread_meta)
