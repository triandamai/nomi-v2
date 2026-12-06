package ai.nomi.feature.settings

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

const val LANGUAGE_EN = "en"
const val LANGUAGE_ID = "id"

@Composable
fun LanguagePicker(
    language: String,
    onSelectLanguage: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(LanguageGap)) {
        Text(
            text = "LANGUAGE",
            style = MaterialTheme.typography.labelSmall.copy(fontFamily = FontFamily.Monospace, letterSpacing = LanguageLabelTracking),
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        NomiButtonGroup(
            options = listOf(
                ButtonGroupOption(LANGUAGE_EN, "English"),
                ButtonGroupOption(LANGUAGE_ID, "Bahasa Indonesia"),
            ),
            selected = language,
            onSelect = onSelectLanguage,
        )
        Text(
            text = "Sets your preferred language for Nomi replies and notifications.",
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

private val LanguageGap = 6.dp
private val LanguageLabelTracking = 0.08.sp
