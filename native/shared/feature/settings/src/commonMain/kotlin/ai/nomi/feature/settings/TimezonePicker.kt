package ai.nomi.feature.settings

import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvCard
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvType
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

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

private val RowPadH = 16.dp
private val RowPadV = 12.dp
private val RowGap = 12.dp
private val MinRowHeight = 44.dp
private val ChevronSize = 16.dp

@Composable
fun TimezonePicker(
    currentTimezone: String,
    onSelectTimezone: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val unset = currentTimezone.isBlank()
    NvCard(
        modifier = modifier.fillMaxWidth(),
        contentPadding = PaddingValues(0.dp),
    ) {
        var expanded by remember { mutableStateOf(false) }
        Box(Modifier.fillMaxWidth()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(min = MinRowHeight)
                    .clickable(role = Role.Button) { expanded = true }
                    .padding(horizontal = RowPadH, vertical = RowPadV),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(RowGap),
            ) {
                DsIcon(Lucide.Globe, 16.dp, Nv.text2)
                Column(
                    Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    Text(
                        text = "Time zone",
                        style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                        color = Nv.text,
                    )
                    Text(
                        text = "Used for reminders and your activity.",
                        style = NvType.meta,
                        color = Nv.text3,
                    )
                    Text(
                        text = if (unset) "Not chosen yet: reminders use UTC until you choose one." else currentTimezone,
                        style = if (unset) NvType.meta else NvType.monoSm.copy(fontWeight = FontWeight.Medium),
                        color = if (unset) Nv.text3 else Nv.accentText,
                    )
                }
                DsIcon(
                    glyph = Lucide.ChevronDown,
                    size = ChevronSize,
                    tint = Nv.text2,
                    contentDescription = "Choose your time zone",
                )
            }
            DropdownMenu(
                expanded = expanded,
                onDismissRequest = { expanded = false },
                shape = NvShapes.md,
                containerColor = Nv.elevated,
                border = BorderStroke(1.dp, Nv.borderStrong),
            ) {
                CommonTimezones.forEach { tz ->
                    val selected = tz == currentTimezone
                    DropdownMenuItem(
                        text = {
                            Text(
                                text = tz,
                                style = NvType.control.copy(
                                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                                ),
                                color = if (selected) Nv.accentText else Nv.text,
                            )
                        },
                        trailingIcon = if (selected) {
                            { DsIcon(Lucide.Check, 14.dp, Nv.accentText) }
                        } else {
                            null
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
