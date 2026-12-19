package ai.nomi.feature.settings

import ai.nomi.data.THEME_DARK
import ai.nomi.data.THEME_LIGHT
import ai.nomi.data.THEME_SYSTEM
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvCard
import ai.nomi.designsystem.v4.NvSegment
import ai.nomi.designsystem.v4.NvSegmented
import ai.nomi.designsystem.v4.NvType
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

private val ModeGap = 10.dp
private val CardPad = 16.dp
private val LabelTracking = 0.6.sp

@Composable
fun AppearancePicker(
    mode: String,
    onSelectMode: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    NvCard(
        modifier = modifier.fillMaxWidth(),
        contentPadding = PaddingValues(CardPad),
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(ModeGap)) {
            Text(
                text = "MODE",
                style = NvType.monoSm.copy(fontWeight = FontWeight.Medium, letterSpacing = LabelTracking),
                color = Nv.text3,
            )
            NvSegmented(
                items = listOf(
                    NvSegment(id = THEME_LIGHT, label = "Light", icon = Lucide.Sun),
                    NvSegment(id = THEME_DARK, label = "Dark", icon = Lucide.Moon),
                    NvSegment(id = THEME_SYSTEM, label = "System", icon = Lucide.Monitor),
                ),
                selectedId = mode,
                onSelect = onSelectMode,
                modifier = Modifier.fillMaxWidth(),
            )
            Text(
                text = "Follows your system theme when set to System.",
                style = NvType.meta,
                color = Nv.text3,
            )
        }
    }
}
