package ai.nomi.designsystem.ds.projects

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsHitArea
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsPhonePill
import ai.nomi.designsystem.ds.DsPhonePillVariant
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.mobile.PhoneBackBar
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ds_phoneprojectdetail_actions
import ai.nomi.designsystem.resources.ds_phoneprojectdetail_chats
import ai.nomi.designsystem.resources.ds_phoneprojectdetail_export
import ai.nomi.designsystem.resources.ds_phoneprojectdetail_open_workspace
import ai.nomi.designsystem.resources.ds_phoneprojectdetail_part_code
import ai.nomi.designsystem.resources.ds_phoneprojectdetail_part_data
import ai.nomi.designsystem.resources.ds_phoneprojectdetail_part_deploys
import ai.nomi.designsystem.resources.ds_phoneprojectdetail_part_members
import ai.nomi.designsystem.resources.ds_phoneprojectdetail_part_url
import ai.nomi.designsystem.resources.ds_phoneprojectdetail_parts
import ai.nomi.designsystem.resources.ds_phoneprojectdetail_visit
import org.jetbrains.compose.resources.stringResource

// A project on a phone (frontend-new `ds/projects/PhoneProjectDetail.svelte`), in dp (1 Tailwind unit = 4). Native has no serif face, so the tile's initial is sans.

private const val FILL = 1f
private val ScreenSide = 16.dp
private val ScreenTop = 8.dp
private val ScreenBottom = 24.dp
private val SectionGap = 24.dp
private val HeroGap = 14.dp
private val HeroTile = 56.dp
private val HeroTextGap = 4.dp
private val StatusGap = 6.dp
private val StatusDot = 7.dp
private val AlertPad = 14.dp
private val AlertGap = 10.dp
private val ButtonGap = 10.dp
private val ButtonHeight = 46.dp
private val OpenPad = 16.dp
private val VisitPad = 15.dp
private val ButtonInnerGap = 6.dp
private val ButtonGlyph = 16.dp
private val RowHeight = 52.dp
private val RowGap = 12.dp
private val RowGlyph = 18.dp
private val KeyWidth = 76.dp
private val ExportHeight = 32.dp
private val ExportPad = 11.dp
private val ExportGlyph = 14.dp
private val ChatGlyph = 16.dp
private val ChatMascot = 20.dp
private val MoreSize = 44.dp
private val MoreGlyph = 22.dp
private const val HEADING_TRACKING_SP = -0.2f

// Native has no i18n layer; the comment names the frontend-new/messages/en.json key each string copies.
private val OPEN_WORKSPACE: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectdetail_open_workspace)
private val VISIT: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectdetail_visit)
private val PARTS: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectdetail_parts)
private val PART_CODE: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectdetail_part_code)
private val PART_URL: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectdetail_part_url)
private val PART_DATA: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectdetail_part_data)
private val PART_DEPLOYS: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectdetail_part_deploys)
private val PART_MEMBERS: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectdetail_part_members)
private val EXPORT: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectdetail_export)
private val CHATS: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectdetail_chats)
@Composable
private fun actionsLabel(name: String): String = stringResource(Res.string.ds_phoneprojectdetail_actions, name)

const val PHONE_PROJECT_DETAIL_TAG = "phone-project-detail"
const val PHONE_PROJECT_DOT_TAG = "phone-project-dot"
const val PHONE_PROJECT_TILE_TAG = "phone-project-tile"
const val PHONE_PROJECT_PART_TAG = "phone-project-part"

/** The dot before the state: accent when live, danger when something broke, warning while Koda is at work. */
enum class PhoneProjectDot { Live, Failed, Working, Idle }

/** What broke, with the one thing to do about it ([action] is drawn only when there is something to run). */
data class PhoneProjectAlert(val title: String, val detail: String? = null, val action: PhoneProjectAlertAction? = null)

data class PhoneProjectAlertAction(val label: String, val onClick: () -> Unit, val icon: NomiGlyph? = null)

/** What is in a project, each already worded ("41 files · Svelte", "after the first deploy"); [members] is null where nothing says who can open it, and the row isn't drawn. */
data class ProjectParts(val code: String, val url: String, val data: String, val deploys: String, val members: String? = null)

/** One chat in the project: its title, its age and the way into it. */
data class PhoneProjectChat(val title: String, val age: String, val onOpen: () -> Unit)

private class PartRow(val icon: NomiGlyph, val key: String, val value: String, val code: Boolean = false)

@Composable
private fun ProjectParts.rows(): List<PartRow> = listOfNotNull(
    PartRow(Lucide.GitBranch, PART_CODE, code, code = true),
    PartRow(Lucide.Globe, PART_URL, url),
    PartRow(Lucide.Database, PART_DATA, data),
    PartRow(Lucide.Rocket, PART_DEPLOYS, deploys),
    members?.let { PartRow(Lucide.Users, PART_MEMBERS, it) },
)

/** The web's `border-b border-border` on a row that includes it in its height. */
@Composable
private fun Modifier.ruled(): Modifier {
    val rule = Ds.border
    return drawBehind {
        val y = size.height - Hairline.toPx() / 2
        drawLine(rule, Offset(0f, y), Offset(size.width, y), Hairline.toPx())
    }
}

/**
 * Mobile / Project Detail: a project as its own screen. The back bar ([backLabel], ⋯ at its end when [onMore]), then [8,16,24,16], 24 apart:
 * the hero (a 56 tile with 14 corners and the initial on [tone], the name at 20 / 600 and the [status] after its [dot]); what broke, where
 * something did ([alert]: danger-bg, 12 corners, 14 in, the title at 15 / 600, the reason in mono at 12, the one action as an inverse pill);
 * Open workspace ([onOpenWorkspace]; inverse, the rest of the row) and Visit ([url], [onVisit]), 46 tall with 12 corners; WHAT'S IN THIS PROJECT in 52 rows
 * ([parts]; Export on the code row when [onExport]), and CHATS IN THIS PROJECT ([chats]: Koda's mascot, the title, its age, a chevron).
 * [ask] is the ask bar at the screen's foot ([PhoneAskBar]).
 */
@Composable
fun PhoneProjectDetail(
    name: String,
    tone: Crew,
    status: String,
    dot: PhoneProjectDot,
    parts: ProjectParts,
    chats: List<PhoneProjectChat>,
    backLabel: String,
    onBack: () -> Unit,
    onOpenWorkspace: (() -> Unit)?,
    modifier: Modifier = Modifier,
    alert: PhoneProjectAlert? = null,
    url: String? = null,
    onVisit: ((String) -> Unit)? = null,
    onExport: (() -> Unit)? = null,
    onMore: (() -> Unit)? = null,
    ask: (@Composable () -> Unit)? = null,
) {
    Column(modifier.fillMaxSize().background(Ds.bg).testTag(PHONE_PROJECT_DETAIL_TAG).semantics { contentDescription = name }) {
        PhoneBackBar(backLabel, onBack, trailing = if (onMore != null) ({ MoreButton(actionsLabel(name), onMore) }) else null)
        Column(Modifier.weight(FILL).fillMaxWidth().verticalScroll(rememberScrollState())) {
            Column(
                Modifier.fillMaxWidth().padding(start = ScreenSide, end = ScreenSide, top = ScreenTop, bottom = ScreenBottom),
                verticalArrangement = Arrangement.spacedBy(SectionGap),
            ) {
                Hero(name, tone, status, dot)
                if (alert != null) Alert(alert)
                if (onOpenWorkspace != null || (url != null && onVisit != null)) Buttons(onOpenWorkspace, url, onVisit)
                Parts(parts, onExport)
                if (chats.isNotEmpty()) Chats(chats)
            }
        }
        if (ask != null) Box(Modifier.fillMaxWidth()) { ask() }
    }
}

@Composable
private fun MoreButton(label: String, onClick: () -> Unit) {
    DsHitArea {
        Box(
            Modifier.size(MoreSize).ringed(CircleShape).clip(CircleShape).clickable(role = Role.Button, onClick = onClick).semantics { contentDescription = label },
            contentAlignment = Alignment.Center,
        ) { DsIcon(Lucide.Ellipsis, MoreGlyph, Ds.text) }
    }
}

@Composable
private fun Hero(name: String, tone: Crew, status: String, dot: PhoneProjectDot) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(HeroGap), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.testTag(PHONE_PROJECT_TILE_TAG).size(HeroTile).clip(DsShapes.xl).background(tone.tint), contentAlignment = Alignment.Center) {
            DsText(name.take(1).uppercase(), Ds.display, tone.ink, weight = FontWeight.SemiBold)
        }
        Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(HeroTextGap)) {
            DsText(name, Ds.heading.copy(letterSpacing = HEADING_TRACKING_SP.sp), Ds.text, Modifier.semantics { heading() }, singleLine = true)
            Row(horizontalArrangement = Arrangement.spacedBy(StatusGap), verticalAlignment = Alignment.CenterVertically) {
                val color = when (dot) {
                    PhoneProjectDot.Live -> Ds.accent
                    PhoneProjectDot.Failed -> Ds.danger
                    PhoneProjectDot.Working -> Ds.warning
                    PhoneProjectDot.Idle -> Ds.text3
                }
                Box(Modifier.size(StatusDot).clip(CircleShape).background(color).testTag(PHONE_PROJECT_DOT_TAG))
                DsText(status, Ds.ui, Ds.text2, Modifier.weight(FILL), singleLine = true)
            }
        }
    }
}

@Composable
private fun Alert(alert: PhoneProjectAlert) {
    Column(
        Modifier.fillMaxWidth().clip(DsShapes.lg).background(Ds.dangerBg).padding(AlertPad).semantics { liveRegion = LiveRegionMode.Polite },
        verticalArrangement = Arrangement.spacedBy(AlertGap),
    ) {
        DsText(alert.title, Ds.body, Ds.danger, weight = FontWeight.SemiBold)
        if (alert.detail != null) DsText(alert.detail, Ds.mono, Ds.text2)
        alert.action?.let { DsHitArea { DsPhonePill(it.label, it.onClick, variant = DsPhonePillVariant.Inverse, icon = it.icon) } }
    }
}

@Composable
private fun Buttons(onOpenWorkspace: (() -> Unit)?, url: String?, onVisit: ((String) -> Unit)?) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(ButtonGap)) {
        if (onOpenWorkspace != null) Row(
            Modifier
                .weight(FILL)
                .height(ButtonHeight)
                .ringed(DsShapes.lg)
                .clip(DsShapes.lg)
                .background(Ds.text)
                .clickable(role = Role.Button, onClick = onOpenWorkspace)
                .padding(horizontal = OpenPad),
            horizontalArrangement = Arrangement.spacedBy(ButtonInnerGap, Alignment.CenterHorizontally),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            DsText(OPEN_WORKSPACE, Ds.body, Ds.bg, singleLine = true, weight = FontWeight.Medium)
            DsIcon(Lucide.ArrowRight, ButtonGlyph, Ds.bg)
        }
        if (url != null && onVisit != null) {
            Row(
                Modifier
                    .height(ButtonHeight)
                    .ringed(DsShapes.lg)
                    .clip(DsShapes.lg)
                    .border(Hairline, Ds.borderStrong, DsShapes.lg)
                    .clickable(role = Role.Button) { onVisit(url) }
                    .padding(horizontal = VisitPad),
                horizontalArrangement = Arrangement.spacedBy(ButtonInnerGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsText(VISIT, Ds.body, Ds.text, singleLine = true, weight = FontWeight.Medium)
                DsIcon(Lucide.ArrowUpRight, ButtonGlyph, Ds.text)
            }
        }
    }
}

@Composable
private fun Parts(parts: ProjectParts, onExport: (() -> Unit)?) {
    Column(Modifier.fillMaxWidth()) {
        DsText(PARTS.uppercase(), Ds.labelCaps, Ds.text3, Modifier.semantics { heading() })
        parts.rows().forEach { row ->
            Row(
                Modifier.testTag(PHONE_PROJECT_PART_TAG).fillMaxWidth().height(RowHeight).ruled(),
                horizontalArrangement = Arrangement.spacedBy(RowGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsIcon(row.icon, RowGlyph, Ds.text3)
                DsText(row.key, Ds.body, Ds.text, Modifier.width(KeyWidth))
                DsText(row.value, Ds.mono, Ds.text2, Modifier.weight(FILL), singleLine = true)
                if (row.code && onExport != null) {
                    DsHitArea {
                        Row(
                            Modifier
                                .height(ExportHeight)
                                .ringed(DsShapes.full)
                                .clip(DsShapes.full)
                                .border(Hairline, Ds.borderStrong, DsShapes.full)
                                .clickable(role = Role.Button, onClick = onExport)
                                .padding(horizontal = ExportPad),
                            horizontalArrangement = Arrangement.spacedBy(ButtonInnerGap),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            DsIcon(Lucide.Download, ExportGlyph, Ds.text)
                            DsText(EXPORT, Ds.ui, Ds.text, weight = FontWeight.Medium)
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun Chats(chats: List<PhoneProjectChat>) {
    Column(Modifier.fillMaxWidth()) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            DsText(CHATS.uppercase(), Ds.labelCaps, Ds.text3, Modifier.semantics { heading() })
            DsText(chats.size.toString(), Ds.label, Ds.text3)
        }
        chats.forEach { chat ->
            Row(
                Modifier.fillMaxWidth().height(RowHeight).ruled().clickable(role = Role.Button, onClick = chat.onOpen),
                horizontalArrangement = Arrangement.spacedBy(RowGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Mascot(Crew.Koda, ChatMascot)
                DsText(chat.title, Ds.body, Ds.text, Modifier.weight(FILL), singleLine = true)
                DsText(chat.age, Ds.label, Ds.text3)
                DsIcon(Lucide.ChevronRight, ChatGlyph, Ds.text3)
            }
        }
    }
}
