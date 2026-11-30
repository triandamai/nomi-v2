package ai.nomi.designsystem.ds.projects

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp

// A tile and a note of the phone build sheets (frontend-new `ds/projects/PhoneTile.svelte` and `PhoneNote.svelte`), in dp (1 Tailwind unit = 4).

private val TilePad = 12.dp
private val TileGap = 4.dp
private val NoteGap = 8.dp
private val NoteGlyph = 14.dp
private val BoxedSide = 12.dp
private val BoxedVertical = 10.dp
private const val TABULAR_NUMBERS = "tnum"

/**
 * What's counted in mono capitals, the number at 22, and what it counts under it, on surface-2, 12 round, 12 in, 4 apart. A [value] that wasn't
 * measured (null) says [notMeasured], never 0. Give it a `weight` to share a row.
 */
@Composable
fun PhoneTile(label: String, value: String?, notMeasured: String, modifier: Modifier = Modifier, note: String? = null) {
    Column(modifier.clip(DsShapes.lg).background(Ds.surface2).padding(TilePad), verticalArrangement = Arrangement.spacedBy(TileGap)) {
        DsText(label.uppercase(), Ds.labelCaps, Ds.text3, singleLine = true)
        if (value == null) {
            DsText(notMeasured, Ds.phoneSm, Ds.text3)
        } else {
            DsText(value, Ds.phoneDisplay.copy(fontFeatureSettings = TABULAR_NUMBERS), Ds.text)
        }
        if (note != null) DsText(note, Ds.label, Ds.text3, singleLine = true)
    }
}

/** A sheet's note: a 14 icon and the line at 13, on surface-2 in a 12-round box [10,12] ([boxed]), or plain under a list. */
@Composable
fun PhoneNote(text: String, modifier: Modifier = Modifier, icon: NomiGlyph = Lucide.Lock, boxed: Boolean = false) {
    val look = if (boxed) Modifier.clip(DsShapes.lg).background(Ds.surface2).padding(horizontal = BoxedSide, vertical = BoxedVertical) else Modifier
    Row(modifier.fillMaxWidth().then(look), horizontalArrangement = Arrangement.spacedBy(NoteGap), verticalAlignment = Alignment.CenterVertically) {
        DsIcon(icon, NoteGlyph, if (boxed) Ds.text2 else Ds.text3)
        DsText(text, Ds.ui, if (boxed) Ds.text2 else Ds.text3)
    }
}
