package ai.nomi.feature.settings

import ai.nomi.designsystem.component.NomiListPanel
import ai.nomi.designsystem.icon.NomiIcon
import ai.nomi.designsystem.icon.NomiIcons
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import ai.nomi.feature.settings.resources.Res
import ai.nomi.feature.settings.resources.general_zone
import ai.nomi.feature.settings.resources.general_zone_body
import ai.nomi.feature.settings.resources.general_zone_choose
import ai.nomi.feature.settings.resources.general_zone_unset
import org.jetbrains.compose.resources.stringResource

val CommonTimezones = listOf(
    "UTC",
    "America/New_York",
    "America/Chicago",
    "America/Denver",
    "America/Los_Angeles",
    "Europe/London",
    "Europe/Paris",
    "Europe/Berlin",
    "Asia/Tokyo",
    "Asia/Singapore",
    "Asia/Jakarta",
    "Asia/Shanghai",
    "Australia/Sydney",
)

private val RowHorizontalPadding = 14.dp
private val RowVerticalPadding = 12.dp
private val ChevronSize = 18.dp
private const val FILL = 1f

/** The "Time zone" row of General: the current zone (or the unset line) and a menu of zones to choose from. */
@Composable
fun TimezonePicker(
    currentTimezone: String,
    onSelectTimezone: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = MaterialTheme.colorScheme
    val unset = currentTimezone.isBlank()
    NomiListPanel(modifier) {
        var expanded by remember { mutableStateOf(false) }
        Box(Modifier.fillMaxWidth()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable { expanded = true }
                    .padding(horizontal = RowHorizontalPadding, vertical = RowVerticalPadding),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(Modifier.weight(FILL)) {
                    Text(
                        stringResource(Res.string.general_zone),
                        style = MaterialTheme.typography.bodyLarge.copy(fontWeight = FontWeight.SemiBold),
                        color = colors.onSurface,
                    )
                    Text(
                        stringResource(Res.string.general_zone_body),
                        style = MaterialTheme.typography.bodyMedium,
                        color = colors.onSurfaceVariant,
                    )
                    Text(
                        if (unset) stringResource(Res.string.general_zone_unset)
                        else currentTimezone,
                        style = MaterialTheme.typography.bodyMedium,
                        color = if (unset) colors.onSurfaceVariant else colors.primary,
                    )
                }
                NomiIcon(
                    NomiIcons.ChevronDown,
                    contentDescription = stringResource(Res.string.general_zone_choose),
                    tint = colors.onSurfaceVariant,
                    size = ChevronSize,
                )
            }
            DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
                CommonTimezones.forEach { tz ->
                    val selected = tz == currentTimezone
                    DropdownMenuItem(
                        text = {
                            Text(
                                tz,
                                style = MaterialTheme.typography.bodyMedium.copy(
                                    fontWeight = if (selected) FontWeight.Bold else FontWeight.Normal,
                                ),
                                color = if (selected) colors.primary else colors.onSurface,
                            )
                        },
                        onClick = {
                            expanded = false
                            onSelectTimezone(tz)
                        },
                    )
                }
            }
        }
    }
}
