package ai.nomi.feature.settings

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

const val LANGUAGE_EN = "en"
const val LANGUAGE_ID = "id"

private val LanguageGap = 10.dp
private val CardPad = 16.dp
private val LanguageLabelTracking = 0.6.sp

@Composable
fun LanguagePicker(
    language: String,
    onSelectLanguage: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    NvCard(
        modifier = modifier.fillMaxWidth(),
        contentPadding = PaddingValues(CardPad),
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(LanguageGap)) {
            Text(
                text = "LANGUAGE",
                style = NvType.monoSm.copy(fontWeight = FontWeight.Medium, letterSpacing = LanguageLabelTracking),
                color = Nv.text3,
            )
            NvSegmented(
                items = listOf(
                    NvSegment(id = LANGUAGE_EN, label = "English"),
                    NvSegment(id = LANGUAGE_ID, label = "Bahasa Indonesia"),
                ),
                selectedId = language,
                onSelect = onSelectLanguage,
                modifier = Modifier.fillMaxWidth(),
            )
            Text(
                text = "Sets your preferred language for Nomi replies and notifications.",
                style = NvType.meta,
                color = Nv.text3,
            )
        }
    }
}
