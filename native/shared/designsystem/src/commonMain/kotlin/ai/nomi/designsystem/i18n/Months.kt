package ai.nomi.designsystem.i18n

import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.month_short
import androidx.compose.runtime.Composable
import org.jetbrains.compose.resources.stringArrayResource

/** A month's short name in the app's language ("Aug", "Agu"), for [month] 1 to 12; null outside that. */
@Composable
fun shortMonth(month: Int): String? = stringArrayResource(Res.array.month_short).getOrNull(month - 1)
