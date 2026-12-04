package ai.nomi.designsystem.ds.projects

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.generated.NomiPenRadius
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ds_phoneworkspacelist_personal_body
import ai.nomi.designsystem.resources.ds_phoneworkspacelist_personal_title
import ai.nomi.designsystem.resources.ds_phoneworkspacelist_shared_body
import ai.nomi.designsystem.resources.ds_phoneworkspacelist_shared_title
import org.jetbrains.compose.resources.stringResource

// Mobile / Workspace Sheet's body (frontend-new `ds/projects/PhoneWorkspaceList.svelte`, Flow / Mobile Projects — Workspaces & people, a9NrP).

private val ListSide = 16.dp
private val ListTop = 4.dp
private val ListGap = 8.dp
private val RowHeight = 64.dp
private val RowSide = 14.dp
private val RowGap = 12.dp
private val TileSize = 36.dp
private val WorkspaceTile = RoundedCornerShape(NomiPenRadius.workspace.dp)
private val Lines = 2.dp
private val CheckSize = 20.dp
private val BoundaryPad = 14.dp
private val BoundaryGap = 10.dp
private val RuleGap = 10.dp
private val RuleGlyph = 16.dp
private const val FILL = 1f

private val SHARED_TITLE: String

    @Composable get() = stringResource(Res.string.ds_phoneworkspacelist_shared_title)
private val SHARED_BODY: String
    @Composable get() = stringResource(Res.string.ds_phoneworkspacelist_shared_body)
private val PERSONAL_TITLE: String
    @Composable get() = stringResource(Res.string.ds_phoneworkspacelist_personal_title)
private val PERSONAL_BODY: String
    @Composable get() = stringResource(Res.string.ds_phoneworkspacelist_personal_body)

/** A workspace in the switcher: its name and the line under it (the role, who's in it, how many projects). */
data class PhoneWorkspace(val id: String, val name: String, val meta: String)

/**
 * The workspaces as cards, [4,16,0,16], 8 apart. Each card 64 tall, [12,14], 14 corners and no stroke: a 36 tile on the page's ground (9
 * corners, the initial at 15 / 600), the name at 16 / 500 over its line at 13 in text-3; the one projects come from ([chosen]) filled
 * surface-2 with the 20 accent check at its end. Under them the boundary (the page's ground, 12 corners, 14 in, 10 apart): what's shared in
 * a workspace and what's always personal, each a 14 / 500 title over a 13 line, the 16 icon 10 before them.
 */
@Composable
fun PhoneWorkspaceList(workspaces: List<PhoneWorkspace>, onChoose: (String) -> Unit, modifier: Modifier = Modifier, chosen: String? = null) {
    Column(modifier.fillMaxWidth().padding(start = ListSide, end = ListSide, top = ListTop), verticalArrangement = Arrangement.spacedBy(ListGap)) {
        workspaces.forEach { workspace ->
            val here = workspace.id == chosen
            Row(
                Modifier
                    .fillMaxWidth()
                    .height(RowHeight)
                    .ringed(DsShapes.xl)
                    .clip(DsShapes.xl)
                    .then(if (here) Modifier.background(Ds.surface2) else Modifier)
                    .selectable(here, role = Role.Button, onClick = { onChoose(workspace.id) })
                    .padding(horizontal = RowSide),
                horizontalArrangement = Arrangement.spacedBy(RowGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(Modifier.size(TileSize).clip(WorkspaceTile).background(Ds.bg), contentAlignment = Alignment.Center) {
                    DsText(workspace.name.take(1).uppercase(), Ds.body, Ds.text, weight = FontWeight.SemiBold)
                }
                Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(Lines)) {
                    DsText(workspace.name, Ds.phone, Ds.text, singleLine = true, weight = FontWeight.Medium)
                    DsText(workspace.meta, Ds.ui, Ds.text3, singleLine = true)
                }
                if (here) DsIcon(Lucide.Check, CheckSize, Ds.accent)
            }
        }
        Column(
            Modifier.fillMaxWidth().clip(DsShapes.lg).background(Ds.bg).padding(BoundaryPad),
            verticalArrangement = Arrangement.spacedBy(BoundaryGap),
        ) {
            BoundaryRule(Lucide.Users, SHARED_TITLE, SHARED_BODY)
            BoundaryRule(Lucide.Lock, PERSONAL_TITLE, PERSONAL_BODY)
        }
    }
}

@Composable
private fun BoundaryRule(icon: NomiGlyph, title: String, body: String) {
    Row(horizontalArrangement = Arrangement.spacedBy(RuleGap)) {
        DsIcon(icon, RuleGlyph, Ds.text3)
        Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(Lines)) {
            DsText(title, Ds.phoneSm, Ds.text, weight = FontWeight.Medium)
            DsText(body, Ds.ui, Ds.text3)
        }
    }
}
