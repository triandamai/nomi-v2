package ai.nomi.designsystem.ds.projects

import ai.nomi.designsystem.i18n.describedAs
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsButton
import ai.nomi.designsystem.ds.DsButtonVariant
import ai.nomi.designsystem.ds.DsHitArea
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsPhonePill
import ai.nomi.designsystem.ds.DsPhonePillVariant
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsStatus
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.StatusKind
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.mobile.ThemePickerButton
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ds_phoneprojectcards_action_answer
import ai.nomi.designsystem.resources.ds_phoneprojectcards_action_check
import ai.nomi.designsystem.resources.ds_phoneprojectcards_action_deploy
import ai.nomi.designsystem.resources.ds_phoneprojectcards_action_fix
import ai.nomi.designsystem.resources.ds_phoneprojectcards_action_open
import ai.nomi.designsystem.resources.ds_phoneprojectcards_action_resume
import ai.nomi.designsystem.resources.ds_phoneprojectcards_action_stop
import ai.nomi.designsystem.resources.ds_phoneprojectcards_cancel
import ai.nomi.designsystem.resources.ds_phoneprojectcards_card_actions
import ai.nomi.designsystem.resources.ds_phoneprojectcards_composer_label
import ai.nomi.designsystem.resources.ds_phoneprojectcards_composer_placeholder
import ai.nomi.designsystem.resources.ds_phoneprojectcards_connection_loading
import ai.nomi.designsystem.resources.ds_phoneprojectcards_provision_database
import ai.nomi.designsystem.resources.ds_phoneprojectcards_provision_optional
import ai.nomi.designsystem.resources.ds_phoneprojectcards_provision_repo
import ai.nomi.designsystem.resources.ds_phoneprojectcards_provisions
import ai.nomi.designsystem.resources.ds_phoneprojectcards_start_building
import ai.nomi.designsystem.resources.ds_phoneprojectcards_status_building
import ai.nomi.designsystem.resources.ds_phoneprojectcards_status_down
import ai.nomi.designsystem.resources.ds_phoneprojectcards_status_draft
import ai.nomi.designsystem.resources.ds_phoneprojectcards_status_failed
import ai.nomi.designsystem.resources.ds_phoneprojectcards_status_importing
import ai.nomi.designsystem.resources.ds_phoneprojectcards_status_live
import ai.nomi.designsystem.resources.ds_phoneprojectcards_status_question
import ai.nomi.designsystem.resources.ds_phoneprojectcards_status_questions
import ai.nomi.designsystem.resources.ds_phoneprojectcards_status_stopped
import org.jetbrains.compose.resources.stringResource

// The phone project card, its loading card and the new-project composer (frontend-new `ds/projects/ProjectCard`, `ProjectCardLoading` and `ProjectComposer`, `phone` branches).

private const val FILL = 1f
private val CANCEL: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_cancel)
private val RingWidth = 2.dp
private val RingOffset = 2.dp

private const val BAR_ALPHA_FULL = 1f
private val CardPad = 16.dp
private val CardGap = 12.dp
private val CardTile = 40.dp
private val CardTileGap = 3.dp
private val CardMore = 36.dp
private val CardMoreGlyph = 20.dp
private val CardLine = 18.sp
private const val CardLines = 2
private val ZonePadX = 12.dp
private val ZonePadY = 10.dp
private val ZoneGap = 6.dp
private val ZoneRowGap = 12.dp
private val UrlGlyph = 12.dp
private val FooterGap = 8.dp
private val FooterTop = 11.dp
private val SelectedStroke = 2.dp
private val LoadName = 12.dp
private val LoadNameWidth = 150.dp
private val LoadLine = 10.dp
private val LoadLineWidth = 200.dp
private val LoadStatusFirst = 90.dp
private val LoadStatusSecond = 220.dp
private val LoadFooter = 120.dp
private val LoadPillWidth = 84.dp
private val LoadPillHeight = 40.dp
private val ComposerGap = 14.dp
private val ComposerBoxPad = 14.dp
private val ComposerBoxGap = 12.dp
private val ComposerMinField = 42.dp
private val ComposerMaxField = 95.dp
private val ChipHeight = 28.dp
private val ChipPad = 9.dp
private val ChipInnerGap = 5.dp
private val ChipGlyph = 13.dp
private val ComposerChipGap = 6.dp
private val ComposerActionsGap = 10.dp
private val ComposerLine = 21.sp
private const val SHIMMER_MS = 1400
private const val SHIMMER_FROM = 1.5f
private const val SHIMMER_TO = -0.5f
private const val SHIMMER_SPAN = 2f
private val CONNECTION_LOADING: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_connection_loading)
private val STATUS_LIVE: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_status_live)
private val STATUS_BUILDING: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_status_building)
private val STATUS_STOPPED: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_status_stopped)
private val STATUS_FAILED: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_status_failed)
private val STATUS_DRAFT: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_status_draft)
private val STATUS_IMPORTING: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_status_importing)
private val STATUS_QUESTION: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_status_question)
private val STATUS_DOWN: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_status_down)
private val ACTION_OPEN: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_action_open)
private val ACTION_STOP: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_action_stop)
private val ACTION_RESUME: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_action_resume)
private val ACTION_FIX: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_action_fix)
private val ACTION_DEPLOY: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_action_deploy)
private val ACTION_ANSWER: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_action_answer)
private val ACTION_CHECK: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_action_check)
private val COMPOSER_LABEL: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_composer_label)
private val COMPOSER_PLACEHOLDER: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_composer_placeholder)
private val PROVISIONS: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_provisions)
private val PROVISION_REPO: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_provision_repo)
private val PROVISION_OPTIONAL: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_provision_optional)
private val START_BUILDING: String
    @Composable get() = stringResource(Res.string.ds_phoneprojectcards_start_building)

// ───────────────────────────── The card ─────────────────────────────

/** A project card's state (web `ProjectStatus`). */
enum class PhoneProjectStatus { Live, Building, Stopped, Failed, Draft, Importing, Attention, Down }

private class PhoneProjectAction(val label: String, val variant: DsPhonePillVariant, val icon: NomiGlyph)

private fun PhoneProjectStatus.kind() = when (this) {
    PhoneProjectStatus.Live -> StatusKind.Live
    PhoneProjectStatus.Building, PhoneProjectStatus.Importing -> StatusKind.Working
    PhoneProjectStatus.Stopped, PhoneProjectStatus.Draft -> StatusKind.Idle
    PhoneProjectStatus.Failed, PhoneProjectStatus.Down -> StatusKind.Failed
    PhoneProjectStatus.Attention -> StatusKind.Attention
}

@Composable
private fun PhoneProjectStatus.label(questions: Int) = when (this) {
    PhoneProjectStatus.Live -> STATUS_LIVE
    PhoneProjectStatus.Building -> STATUS_BUILDING
    PhoneProjectStatus.Stopped -> STATUS_STOPPED
    PhoneProjectStatus.Failed -> STATUS_FAILED
    PhoneProjectStatus.Draft -> STATUS_DRAFT
    PhoneProjectStatus.Importing -> STATUS_IMPORTING
    PhoneProjectStatus.Attention -> if (questions == 1) STATUS_QUESTION else stringResource(Res.string.ds_phoneprojectcards_status_questions, questions)
    PhoneProjectStatus.Down -> STATUS_DOWN
}

@Composable
private fun PhoneProjectStatus.action() = when (this) {
    PhoneProjectStatus.Live -> PhoneProjectAction(ACTION_OPEN, DsPhonePillVariant.Secondary, Lucide.ArrowRight)
    PhoneProjectStatus.Building -> PhoneProjectAction(ACTION_STOP, DsPhonePillVariant.Ghost, Lucide.Square)
    PhoneProjectStatus.Stopped -> PhoneProjectAction(ACTION_RESUME, DsPhonePillVariant.Secondary, Lucide.Play)
    PhoneProjectStatus.Failed -> PhoneProjectAction(ACTION_FIX, DsPhonePillVariant.Inverse, Lucide.Wrench)
    PhoneProjectStatus.Draft -> PhoneProjectAction(ACTION_DEPLOY, DsPhonePillVariant.Secondary, Lucide.Rocket)
    PhoneProjectStatus.Importing -> PhoneProjectAction(CANCEL, DsPhonePillVariant.Ghost, Lucide.X)
    PhoneProjectStatus.Attention -> PhoneProjectAction(ACTION_ANSWER, DsPhonePillVariant.Inverse, Lucide.MessageCircle)
    PhoneProjectStatus.Down -> PhoneProjectAction(ACTION_CHECK, DsPhonePillVariant.Inverse, Lucide.Activity)
}

/**
 * Mobile / Project Card: the column's width, 14 corners, 16 in and 12 apart. The 40 tile (10 corners, the initial at 17 on its crew tint), the
 * name at 16 and, 3 below, its line at 13 / 1.35 on up to two lines, ⋯ (36, round) opening the page's sheet ([onMore]); the status box sized by
 * its two lines ([10,12], 10 corners; danger or warning tinted when something broke or Koda needs an answer) with the status, [meta] at its end
 * and the live [url] or a [detail] line; and under a line the [footer] in mono and the one action as a 40 pill. Live's Open goes to [onOpen];
 * every other state's action runs [onAction] and isn't drawn without one. [selected] is the 2 text-2 stroke of the card a detail shows;
 * [onSelect] selects the card from anywhere on it that isn't a control.
 */
@Composable
fun PhoneProjectCard(
    name: String,
    description: String?,
    tone: Crew,
    status: PhoneProjectStatus,
    footer: String,
    modifier: Modifier = Modifier,
    questions: Int = 0,
    statusLabel: String? = null,
    meta: String? = null,
    detail: String? = null,
    url: String? = null,
    selected: Boolean = false,
    onOpen: (() -> Unit)? = null,
    onAction: (() -> Unit)? = null,
    onSelect: (() -> Unit)? = null,
    onMore: (() -> Unit)? = null,
    onVisit: ((String) -> Unit)? = null,
) {
    val uri = LocalUriHandler.current
    val shape = DsShapes.xl
    val broke = status == PhoneProjectStatus.Failed || status == PhoneProjectStatus.Down
    val action = status.action()
    Column(
        modifier
            .testTag(PHONE_PROJECT_CARD_TAG)
            .fillMaxWidth()
            .clip(shape)
            .background(Ds.surface)
            .then(if (onSelect != null) Modifier.clickable(role = Role.Button, onClick = onSelect) else Modifier)
            .border(if (selected) SelectedStroke else Hairline, if (selected) Ds.text2 else Ds.borderStrong, shape)
            .padding(CardPad),
        verticalArrangement = Arrangement.spacedBy(CardGap),
    ) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(CardGap), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(CardTile).clip(DsShapes.md).background(tone.tint), contentAlignment = Alignment.Center) {
                DsText(name.take(1).uppercase(), Ds.phoneTitle, tone.ink)
            }
            Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(CardTileGap)) {
                DsText(name, Ds.phone, Ds.text, singleLine = true, weight = FontWeight.Medium)
                if (description != null) BasicText(description, style = Ds.ui.copy(color = Ds.text3, lineHeight = CardLine), maxLines = CardLines, overflow = TextOverflow.Ellipsis)
            }
            if (onMore != null) {
                DsHitArea {
                    Box(
                        Modifier
                            .size(CardMore)
                            .ringed(DsShapes.full)
                            .clip(DsShapes.full)
                            .clickable(role = Role.Button, onClick = onMore)
                            .describedAs(Res.string.ds_phoneprojectcards_card_actions, name),
                        contentAlignment = Alignment.Center,
                    ) { DsIcon(Lucide.Ellipsis, CardMoreGlyph, Ds.text3) }
                }
            }
        }
        Column(
            Modifier.fillMaxWidth().clip(DsShapes.md).background(if (broke) Ds.dangerBg else if (status == PhoneProjectStatus.Attention) Ds.warningBg else Ds.bg)
                .padding(horizontal = ZonePadX, vertical = ZonePadY),
            verticalArrangement = Arrangement.spacedBy(ZoneGap),
        ) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(ZoneRowGap), verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.weight(FILL, fill = false)) { DsStatus(status.kind(), statusLabel ?: status.label(questions), agent = Crew.Koda) }
                Spacer(Modifier.weight(FILL))
                if (meta != null) DsText(meta, Ds.label, Ds.text3, singleLine = true)
            }
            if (url != null) {
                DsHitArea {
                    Row(
                        Modifier.fillMaxWidth().clickable(role = Role.Button) { (onVisit ?: { runCatching { uri.openUri("https://$it") } })(url) },
                        horizontalArrangement = Arrangement.spacedBy(ZoneGap),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        DsText(url, Ds.label, Ds.text3, Modifier.weight(FILL), singleLine = true)
                        DsIcon(Lucide.ArrowUpRight, UrlGlyph, Ds.text3)
                    }
                }
            } else if (detail != null) {
                DsText(detail, Ds.label, if (broke) Ds.text2 else Ds.text3, singleLine = true)
            }
        }
        Column(Modifier.fillMaxWidth()) {
            DsRule()
            Row(Modifier.fillMaxWidth().padding(top = FooterTop), horizontalArrangement = Arrangement.spacedBy(FooterGap), verticalAlignment = Alignment.CenterVertically) {
                DsText(footer, Ds.label, Ds.text3, Modifier.weight(FILL), singleLine = true)
                val run = if (status == PhoneProjectStatus.Live) onOpen else onAction
                if (run != null) DsHitArea { DsPhonePill(action.label, run, variant = action.variant, icon = action.icon) }
            }
        }
    }
}

// ───────────────────────────── Loading ─────────────────────────────

/** `shimmer`: surface-2 with a sweep of surface across it; still under reduced motion. */
@Composable
private fun Modifier.shimmer(shape: Shape): Modifier {
    val base = Ds.surface2
    val sweep = Ds.surface
    val clear = sweep.copy(alpha = 0f)
    val position = if (NomiTheme.reducedMotion) {
        null
    } else {
        rememberInfiniteTransition(label = "shimmer").animateFloat(
            SHIMMER_FROM, SHIMMER_TO, infiniteRepeatable(tween(SHIMMER_MS, easing = LinearEasing), RepeatMode.Restart), label = "shimmer-position",
        ).value
    }
    return this.clip(shape).background(base).drawBehind {
        if (position != null) {
            val offset = -size.width * position
            drawRect(Brush.horizontalGradient(listOf(clear, sweep, clear), startX = offset, endX = offset + size.width * SHIMMER_SPAN), alpha = BAR_ALPHA_FULL)
        }
    }
}

@Composable
private fun Bar(width: Dp?, height: Dp, modifier: Modifier = Modifier) {
    Box((if (width != null) modifier.widthIn(max = width).width(width) else modifier).height(height).shimmer(DsShapes.xs))
}

/**
 * Mobile / Project Card / Loading: the column's width, 194 tall, 14 corners and the card's border-strong stroke; a 40 tile with the name's
 * bars (12 and 10, 4 corners, 3 apart), the status box on the page's ground ([10,12], 10 corners) holding two bars 6 apart, and the footer's
 * bar beside an 84 pill.
 */
@Composable
fun PhoneProjectCardLoading(modifier: Modifier = Modifier, label: String = CONNECTION_LOADING) {
    Column(
        modifier
            .fillMaxWidth()
            .semantics { contentDescription = label; liveRegion = LiveRegionMode.Polite }
            .clip(DsShapes.xl)
            .background(Ds.surface)
            .border(Hairline, Ds.borderStrong, DsShapes.xl)
            .padding(CardPad),
        verticalArrangement = Arrangement.spacedBy(CardGap),
    ) {
        Row(Modifier.fillMaxWidth().height(CardTile), horizontalArrangement = Arrangement.spacedBy(CardGap), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(CardTile).shimmer(DsShapes.md))
            Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(CardTileGap)) {
                Bar(LoadNameWidth, LoadName)
                Bar(LoadLineWidth, LoadLine)
            }
        }
        Column(
            Modifier.fillMaxWidth().clip(DsShapes.md).background(Ds.bg).padding(horizontal = ZonePadX, vertical = ZonePadY),
            verticalArrangement = Arrangement.spacedBy(ZoneGap),
        ) {
            Bar(LoadStatusFirst, LoadLine)
            Bar(LoadStatusSecond, LoadLine)
        }
        Column(Modifier.fillMaxWidth()) {
            DsRule()
            Row(Modifier.fillMaxWidth().padding(top = FooterTop), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Bar(LoadFooter, LoadLine)
                Box(Modifier.width(LoadPillWidth).height(LoadPillHeight).shimmer(DsShapes.full))
            }
        }
    }
}

// ───────────────────────────── New project ─────────────────────────────

/**
 * Mobile / New Project Sheet's composer: the box on the page's ground with 14 corners, 14 in and 12 apart, the text at 16, the chips round and
 * 28 tall with their labels in text-3, wrapping (the database's in accent once Koda says what it's for, [database]), then Start building as an
 * inverse pill outside the box. Enter starts building, Shift+Enter a new line; an empty description only focuses the field. A [domain] adds
 * its `*.domain` chip; [onImport] adds Import from GitHub. The stroke is focus while there is text or focus in it.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun PhoneProjectComposer(
    value: String,
    onValueChange: (String) -> Unit,
    onBuild: (String) -> Unit,
    modifier: Modifier = Modifier,
    domain: String = "",
    database: String? = null,
    starting: Boolean = false,
    error: String? = null,
) {
    var focused by remember { mutableStateOf(false) }
    val requester = remember { FocusRequester() }
    fun build() {
        val description = value.trim()
        if (description.isEmpty()) requester.requestFocus() else if (!starting) onBuild(description)
    }
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(ComposerGap)) {
        Column(
            Modifier
                .fillMaxWidth()
                .clip(DsShapes.xl)
                .background(Ds.bg)
                .border(Hairline, if (focused || value.isNotEmpty()) Ds.focus else Ds.borderStrong, DsShapes.xl)
                .padding(ComposerBoxPad),
            verticalArrangement = Arrangement.spacedBy(ComposerBoxGap),
        ) {
            Box(Modifier.fillMaxWidth().heightIn(min = ComposerMinField, max = ComposerMaxField)) {
                if (value.isEmpty()) DsText(COMPOSER_PLACEHOLDER, Ds.phone.copy(lineHeight = ComposerLine), Ds.text3)
                BasicTextField(
                    value,
                    onValueChange,
                    Modifier
                        .fillMaxWidth()
                        .focusRequester(requester)
                        .onFocusChanged { focused = it.isFocused }
                        .onPreviewKeyEvent { event ->
                            if (event.type == KeyEventType.KeyDown && event.key == Key.Enter && !event.isShiftPressed) {
                                build()
                                true
                            } else {
                                false
                            }
                        }
                        .describedAs(Res.string.ds_phoneprojectcards_composer_label),
                    textStyle = Ds.phone.copy(color = Ds.text, lineHeight = ComposerLine),
                    cursorBrush = SolidColor(Ds.accent),
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Go),
                    keyboardActions = KeyboardActions(onGo = { build() }),
                )
            }
            FlowRow(
                Modifier.describedAs(Res.string.ds_phoneprojectcards_provisions),
                horizontalArrangement = Arrangement.spacedBy(ComposerChipGap),
                verticalArrangement = Arrangement.spacedBy(ComposerChipGap),
            ) {
                ProvisionChip(Lucide.GitBranch, PROVISION_REPO, lit = false)
                if (domain.isNotEmpty()) ProvisionChip(Lucide.Globe, "*.$domain", lit = false)
                ProvisionChip(Lucide.Database, stringResource(Res.string.ds_phoneprojectcards_provision_database, database ?: PROVISION_OPTIONAL), lit = database != null)
            }
        }
        if (error != null) DsText(error, Ds.caption, Ds.danger)
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(ComposerActionsGap), verticalAlignment = Alignment.CenterVertically) {
            Spacer(Modifier.weight(FILL))
            DsHitArea { DsPhonePill(START_BUILDING, { build() }, variant = DsPhonePillVariant.Inverse, icon = Lucide.ArrowUp, loading = starting) }
        }
    }
}

@Composable
private fun ProvisionChip(icon: NomiGlyph, label: String, lit: Boolean) {
    Row(
        Modifier
            .height(ChipHeight)
            .clip(DsShapes.full)
            .then(if (lit) Modifier.background(Ds.accentBg) else Modifier)
            .border(Hairline, if (lit) Ds.accent else Ds.borderStrong, DsShapes.full)
            .padding(horizontal = ChipPad),
        horizontalArrangement = Arrangement.spacedBy(ChipInnerGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(icon, ChipGlyph, if (lit) Ds.accent else Ds.text3)
        DsText(label, Ds.label, if (lit) Ds.accent else Ds.text3, singleLine = true)
    }
}
