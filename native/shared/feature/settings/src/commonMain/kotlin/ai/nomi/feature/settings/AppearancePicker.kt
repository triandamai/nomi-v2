package ai.nomi.feature.settings

import ai.nomi.data.THEME_DARK
import ai.nomi.data.THEME_LIGHT
import ai.nomi.data.THEME_SYSTEM
import ai.nomi.designsystem.component.ButtonGroupOption
import ai.nomi.designsystem.component.NomiButtonGroup
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import ai.nomi.feature.settings.resources.Res
import ai.nomi.feature.settings.resources.settings_mode
import ai.nomi.feature.settings.resources.theme_dark
import ai.nomi.feature.settings.resources.theme_hint
import ai.nomi.feature.settings.resources.theme_light
import ai.nomi.feature.settings.resources.theme_system
import org.jetbrains.compose.resources.stringResource

/** The appearance setting: light, dark, or following the system. The pen has one accent, so there is no colour theme. */
@Composable
fun AppearancePicker(
    mode: String,
    onSelectMode: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(ModeGap)) {
        Text(
            text = stringResource(Res.string.settings_mode),
            style = MaterialTheme.typography.labelSmall.copy(fontFamily = FontFamily.Monospace, letterSpacing = LabelTracking),
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        NomiButtonGroup(
            options = listOf(
                ButtonGroupOption(THEME_LIGHT, stringResource(Res.string.theme_light)),
                ButtonGroupOption(THEME_DARK, stringResource(Res.string.theme_dark)),
                ButtonGroupOption(THEME_SYSTEM, stringResource(Res.string.theme_system)),
            ),
            selected = mode,
            onSelect = onSelectMode,
        )
        Text(
            text = stringResource(Res.string.theme_hint),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

private val ModeGap = 6.dp
private val LabelTracking = 0.08.sp
