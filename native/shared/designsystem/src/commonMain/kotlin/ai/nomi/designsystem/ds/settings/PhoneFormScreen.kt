package ai.nomi.designsystem.ds.settings

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.mobile.PhoneBackBar
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

// Typing gets its own screen (frontend-new `ds/settings/PhoneFormScreen.svelte`), in dp (1 Tailwind unit = 4). The web's form submits on the
// keyboard's return; here the fields take it as their own `onDone`.

private const val FILL = 1f

// Title block [4,20,16,20], 4 between its lines; the fields 16 apart, inset 16; the action [12,16,16,16], 8 apart.
private val TitleSide = 20.dp
private val TitleTop = 4.dp
private val TitleBottom = 16.dp
private val TitleGap = 4.dp
private val FieldsSide = 16.dp
private val FieldsGap = 16.dp
private val ActionTop = 12.dp
private val ActionSide = 16.dp
private val ActionBottom = 16.dp
private val ActionGap = 8.dp

/**
 * A screen for typing: the back bar ([backLabel], [onBack]), the [title] at 32 / 600 with what happens next ([sub]) under it, the fields
 * ([content], 16 apart) and the one [action] pinned at the foot, in reach and above the keyboard.
 */
@Composable
fun PhoneFormScreen(
    backLabel: String,
    onBack: () -> Unit,
    title: String,
    modifier: Modifier = Modifier,
    sub: String? = null,
    action: @Composable ColumnScope.() -> Unit,
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(modifier.fillMaxSize().background(Ds.bg).statusBarsPadding().imePadding()) {
        Column(Modifier.weight(FILL).verticalScroll(rememberScrollState())) {
            PhoneBackBar(backLabel, onBack)
            Column(
                Modifier.fillMaxWidth().padding(start = TitleSide, end = TitleSide, top = TitleTop, bottom = TitleBottom),
                verticalArrangement = Arrangement.spacedBy(TitleGap),
            ) {
                DsText(title, Ds.phoneLarge, Ds.text, Modifier.semantics { heading() })
                if (sub != null) DsText(sub, Ds.phoneSm, Ds.text3)
            }
            Column(Modifier.fillMaxWidth().padding(horizontal = FieldsSide), verticalArrangement = Arrangement.spacedBy(FieldsGap), content = content)
        }
        Column(
            Modifier.fillMaxWidth().background(Ds.bg).navigationBarsPadding().padding(start = ActionSide, end = ActionSide, top = ActionTop, bottom = ActionBottom),
            verticalArrangement = Arrangement.spacedBy(ActionGap),
            content = action,
        )
    }
}
