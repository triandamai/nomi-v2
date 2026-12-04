package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.CardFooterPadding
import ai.nomi.designsystem.ds.CardHeaderPadding
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsHitArea
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsIconButton
import ai.nomi.designsystem.ds.DsIconButtonVariant
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsTag
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.RadioMark
import ai.nomi.designsystem.ds.TagKind
import ai.nomi.designsystem.ds.chat.DecisionOption
import ai.nomi.designsystem.ds.chat.StoppedTask
import ai.nomi.designsystem.ds.chat.TaskState
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.stepNumber
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ds_added
import ai.nomi.designsystem.resources.ds_draft
import ai.nomi.designsystem.resources.ds_draft_plan_of
import ai.nomi.designsystem.resources.ds_edit_named
import ai.nomi.designsystem.resources.ds_nothing_sent_undone
import ai.nomi.designsystem.resources.ds_recommended
import ai.nomi.designsystem.resources.ds_resume
import ai.nomi.designsystem.resources.ds_step_owner
import ai.nomi.designsystem.resources.ds_supervisor_stopped
import ai.nomi.designsystem.resources.ds_task_done
import ai.nomi.designsystem.resources.ds_task_not_started
import ai.nomi.designsystem.resources.ds_task_stopped
import ai.nomi.designsystem.resources.ds_task_stopped_why
import ai.nomi.designsystem.resources.ds_use_option
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource

// Flow / Mobile Chat (frontend-new `ds/thread/Phone{DraftPlan,Decision,ErrorCard,FormCard,Supervisor}.svelte`): the cards the phone chat folds into
// the thread. Split from PhoneFlows.kt, which holds the bubbles, the editor and the bars.

const val PHONE_SUPERVISOR_FOOTER_TAG = "phone-supervisor-footer"

private val PlanHeaderGap = 10.dp
private val PlanHeaderGlyph = 14.dp
private val PlanIntroStart = 14.dp
private val PlanIntroTop = 12.dp
private val PlanIntroBottom = 4.dp
private val PlanIntroLine = 20.sp
private val PlanListInset = 14.dp
private val PlanListVert = 4.dp
private val PlanListGap = 2.dp
private val PlanAddedOutdent = 6.dp
private val PlanAddedInset = 8.dp
private val PlanStepVert = 8.dp
private val PlanStepGap = 10.dp
private val PlanNumberWidth = 16.dp
private val PlanNumberTop = 2.dp
private val PlanTextGap = 6.dp
private val OwnerHeight = 26.dp
private val OwnerStart = 4.dp
private val OwnerEnd = 8.dp
private val OwnerGap = 6.dp
private val OwnerFace = 20.dp

private val DecisionGap = 12.dp
private val OptionPad = 14.dp
private val OptionGap = 12.dp
private val OptionKey = 26.dp
private val OptionTextGap = 3.dp
private val OptionDetailLine = 18.sp
private val RadioSize = 22.dp
private val OptionRing = 3.dp
private const val FIRST_KEY = 1
private const val NONE = -1

private val ErrorGap = 12.dp
private val ErrorSentenceLine = 25.sp
private val ErrorHeaderGap = 8.dp
private val ErrorGlyph = 16.dp
private val ErrorBodyPad = 14.dp
private val ErrorActionsGap = 8.dp

private val FormPadX = 14.dp
private val FormPadY = 12.dp
private val FormGap = 12.dp
private val FormTile = 36.dp
private val FormTileGlyph = 16.dp
private val FormTitleBasis = 160.dp
private val FormLinesGap = 3.dp
private val FormEndGap = 8.dp
private val FormOwnerGap = 6.dp

private val StopRowGap = 10.dp
private val StopFace = 20.dp
private val StopGlyph = 14.dp
private val StopListInset = 14.dp
private val StopListVert = 4.dp
private val StopFirstTop = 8.dp
private val StopLaterTop = 7.dp
private val StopBottom = 8.dp
private val StopFooterGap = 8.dp
private val ResumeHeight = 30.dp
private val ResumeInset = 12.dp
private val ResumeGap = 8.dp
private val ResumeGlyph = 14.dp
private val ResumeRing = 2.dp
private val ResumeRingOffset = 2.dp

/** A plan step's owner, as the pen's chip draws it: their mascot and name. */
data class PhonePlanOwner(val agent: Crew, val name: String)

/** One step of a draft plan; a step a revision [added] is marked "+" on the accent ground. */
data class PhonePlanStep(val label: String, val owner: PhonePlanOwner, val added: Boolean = false)

@Composable
private fun PhoneFlowCard(modifier: Modifier = Modifier, content: @Composable androidx.compose.foundation.layout.ColumnScope.() -> Unit) {
    Column(modifier.fillMaxWidth().clip(DsShapes.md).background(Ds.bg).border(Hairline, Ds.borderStrong, DsShapes.md), content = content)
}

/**
 * A plan the crew proposed, on a phone: "Draft plan · {title}" with DRAFT, or V{n} once revised; the intro; the numbered steps, each with
 * its owner under its text (no reorder, reassign or remove: the person tells Nomi what to change); an added step marked "+" on accent-bg
 * with room around it; and the [estimate] in the foot only when there is one.
 */
@Composable
fun PhoneDraftPlan(title: String, intro: String, steps: List<PhonePlanStep>, modifier: Modifier = Modifier, version: Int? = null, estimate: String? = null) {
    PhoneFlowCard(modifier) {
        Row(
            Modifier.fillMaxWidth().background(Ds.surface).padding(CardHeaderPadding),
            horizontalArrangement = Arrangement.spacedBy(PlanHeaderGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            DsIcon(Lucide.FilePenLine, PlanHeaderGlyph, Ds.text2)
            DsText(stringResource(Res.string.ds_draft_plan_of, title), Ds.title, Ds.text, Modifier.weight(1f).semantics { heading() }, singleLine = true)
            DsTag(TagKind.Neutral, if (version != null && version > 1) "V$version" else stringResource(Res.string.ds_draft))
        }
        DsRule()
        DsText(intro, Ds.ui.copy(lineHeight = PlanIntroLine), Ds.text2, Modifier.padding(start = PlanIntroStart, end = PlanIntroStart, top = PlanIntroTop, bottom = PlanIntroBottom))
        Column(Modifier.fillMaxWidth().padding(vertical = PlanListVert), verticalArrangement = Arrangement.spacedBy(PlanListGap)) {
            steps.forEachIndexed { index, step -> PlanStep(index, step) }
        }
        if (estimate != null) {
            DsRule()
            DsText(estimate, Ds.label, Ds.text3, Modifier.padding(CardFooterPadding))
        }
    }
}

@Composable
private fun PlanStep(index: Int, step: PhonePlanStep) {
    val outer = if (step.added) PlanAddedOutdent else PlanListInset
    val stepLabel = stringResource(Res.string.ds_step_owner, index + 1, step.owner.name)
    val addedLabel = stringResource(Res.string.ds_added)
    val inner = if (step.added) PlanAddedInset else 0.dp
    Row(
        Modifier
            .fillMaxWidth()
            .padding(horizontal = outer)
            .semantics {
                contentDescription = stepLabel
                if (step.added) stateDescription = addedLabel
            }
            .then(if (step.added) Modifier.clip(DsShapes.sm).background(Ds.accentBg) else Modifier)
            .padding(horizontal = inner, vertical = PlanStepVert),
        horizontalArrangement = Arrangement.spacedBy(PlanStepGap),
    ) {
        Box(Modifier.width(PlanNumberWidth).padding(top = PlanNumberTop)) {
            if (step.added) DsText("+", Ds.label, Ds.accent) else DsText(stepNumber(index), Ds.label, Ds.text3)
        }
        Column(Modifier.weight(1f), horizontalAlignment = Alignment.Start, verticalArrangement = Arrangement.spacedBy(PlanTextGap)) {
            DsText(step.label, Ds.ui, Ds.text)
            Row(
                Modifier
                    .height(OwnerHeight)
                    .clip(DsShapes.sm)
                    .border(Hairline, Ds.borderStrong, DsShapes.sm)
                    .padding(start = OwnerStart, end = OwnerEnd),
                horizontalArrangement = Arrangement.spacedBy(OwnerGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Mascot(step.owner.agent, OwnerFace)
                DsText(step.owner.name, Ds.caption, Ds.text2, singleLine = true)
            }
        }
    }
}

/**
 * A choice the crew asks for in the thread, on a phone: the options as rows 12 apart, the suggested one first, picked and tagged
 * RECOMMENDED, then "Use {option}" across the width, which answers with the option's own index. With nothing suggested the button waits.
 */
@Composable
fun PhoneDecision(question: String, options: List<DecisionOption>, onConfirm: (Int) -> Unit, modifier: Modifier = Modifier) {
    val order = remember(options) { options.indices.sortedByDescending { options[it].suggested } }
    var chosen by remember(options) { mutableIntStateOf(options.indexOfFirst { it.suggested }.let { if (it < 0) NONE else it }) }
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(DecisionGap)) {
        Column(Modifier.selectableGroup().semantics { contentDescription = question }, verticalArrangement = Arrangement.spacedBy(DecisionGap)) {
            order.forEachIndexed { at, index ->
                val option = options[index]
                PhoneChoice(option.title, chosen == index, { chosen = index }, key = at + FIRST_KEY, detail = option.detail, recommended = option.suggested)
            }
        }
        PhonePenButton(stringResource(Res.string.ds_use_option, if (chosen >= 0) options[chosen].title else "").trim(), { if (chosen >= 0) onConfirm(chosen) }, icon = Lucide.Check, enabled = chosen >= 0)
    }
}

/** One answer on a phone: a 14-round card with its number, title at 16, the tradeoff and a 22 radio on the right; the chosen one takes the accent. */
@Composable
internal fun PhoneChoice(title: String, checked: Boolean, onSelect: () -> Unit, key: Int, detail: String?, recommended: Boolean, modifier: Modifier = Modifier) {
    var focused by remember { mutableStateOf(false) }
    Row(
        modifier
            .fillMaxWidth()
            .dsFocusRing(focused, DsShapes.xl, Ds.focus, OptionRing, OptionRing)
            .clip(DsShapes.xl)
            .background(if (checked) Ds.accentBg else Color.Transparent)
            .border(Hairline, if (checked) Ds.accent else Ds.borderStrong, DsShapes.xl)
            .onFocusChanged { focused = it.isFocused }
            .selectable(checked, role = Role.RadioButton, onClick = onSelect)
            .padding(OptionPad),
        horizontalArrangement = Arrangement.spacedBy(OptionGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(OptionKey).clip(CircleShape).background(Ds.surface2), contentAlignment = Alignment.Center) { DsText(key.toString(), Ds.mono, Ds.text2) }
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(OptionTextGap)) {
            DsText(title, Ds.phone, Ds.text, weight = FontWeight.Medium)
            if (detail != null) DsText(detail, Ds.ui.copy(lineHeight = OptionDetailLine), Ds.text3)
            if (recommended) DsTag(TagKind.Go, stringResource(Res.string.ds_recommended))
        }
        RadioMark(checked, Modifier.size(RadioSize))
    }
}

/** A button under a failure card: [onClick] is the page's; the pen's [icon] follows the label. */
data class PhoneErrorAction(val label: String, val icon: NomiGlyph? = null, val onClick: (() -> Unit)? = null, val enabled: Boolean = true)

/**
 * Why a turn failed, on a phone: the backend's own [sentence] above a card with the [title] on danger-bg, the model (and the person's key)
 * in mono as [meta], and the fixes as full-width buttons, the main one first. [tag] is the plan's, where the pen draws it. A provider's
 * quote and its status code are left out until the backend reports them.
 */
@Composable
fun PhoneErrorCard(
    title: String,
    modifier: Modifier = Modifier,
    sentence: String? = null,
    meta: String? = null,
    tag: String? = null,
    primary: PhoneErrorAction? = null,
    secondary: PhoneErrorAction? = null,
) {
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(ErrorGap)) {
        if (sentence != null) DsText(sentence, Ds.phone.copy(lineHeight = ErrorSentenceLine), Ds.text)
        PhoneFlowCard(Modifier.semantics { contentDescription = if (sentence != null) "$title. $sentence" else title; liveRegion = LiveRegionMode.Assertive }) {
            Row(
                Modifier.fillMaxWidth().background(Ds.dangerBg).padding(CardHeaderPadding),
                horizontalArrangement = Arrangement.spacedBy(ErrorHeaderGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsIcon(Lucide.Alert, ErrorGlyph, Ds.danger)
                DsText(title, Ds.body, Ds.danger, Modifier.weight(1f), weight = FontWeight.SemiBold)
                if (tag != null) DsTag(TagKind.Neutral, tag)
            }
            if (meta != null || primary?.onClick != null || secondary?.onClick != null) {
                DsRule()
                Column(Modifier.fillMaxWidth().padding(ErrorBodyPad), verticalArrangement = Arrangement.spacedBy(ErrorGap)) {
                    if (meta != null) DsText(meta, Ds.label, Ds.text3)
                    if (primary?.onClick != null || secondary?.onClick != null) {
                        Column(verticalArrangement = Arrangement.spacedBy(ErrorActionsGap)) {
                            if (primary?.onClick != null) PhonePenButton(primary.label, primary.onClick, icon = primary.icon, enabled = primary.enabled)
                            if (secondary?.onClick != null) PhonePenButton(secondary.label, secondary.onClick, secondary = true, icon = secondary.icon, enabled = secondary.enabled)
                        }
                    }
                }
            }
        }
    }
}

/**
 * A form the crew prefilled from the chat, folded in the thread: a neutral clipboard tile, the form's [title], what's filled in as mono
 * [values], who prefilled it, and the edit button named "Edit {title}" that opens its sheet.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun PhoneFormCard(title: String, values: String, onEdit: () -> Unit, modifier: Modifier = Modifier, owner: PhonePlanOwner? = null) {
    FlowRow(
        modifier.fillMaxWidth().clip(DsShapes.md).background(Ds.bg).border(Hairline, Ds.borderStrong, DsShapes.md).padding(horizontal = FormPadX, vertical = FormPadY),
        horizontalArrangement = Arrangement.spacedBy(FormGap),
        verticalArrangement = Arrangement.spacedBy(FormGap),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(FormTile).clip(DsShapes.sm).background(Ds.surface2), contentAlignment = Alignment.Center) { DsIcon(Lucide.ClipboardList, FormTileGlyph, Ds.text2) }
        Column(Modifier.weight(1f).widthIn(min = FormTitleBasis), verticalArrangement = Arrangement.spacedBy(FormLinesGap)) {
            DsText(title, Ds.title, Ds.text)
            if (values.isNotEmpty()) DsText(values, Ds.label, Ds.text3)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(FormEndGap), verticalAlignment = Alignment.CenterVertically) {
            if (owner != null) {
                Row(horizontalArrangement = Arrangement.spacedBy(FormOwnerGap), verticalAlignment = Alignment.CenterVertically) {
                    Mascot(owner.agent, OwnerFace)
                    DsText(owner.name, Ds.caption, Ds.text3)
                }
            }
            DsIconButton(Lucide.Pencil, stringResource(Res.string.ds_edit_named, title), onEdit, variant = DsIconButtonVariant.Ghost, small = true)
        }
    }
}

/**
 * What Stop all stopped, task by task: each task's state in mono at its end ("done", "stopped · 2 of 3", "not started") and "Nothing sent
 * was undone.". Resume (when [onResume] is given) picks up again; there is no Discard, nothing in the backend discards.
 */
@Composable
fun PhoneSupervisor(tasks: List<StoppedTask>, modifier: Modifier = Modifier, onResume: (() -> Unit)? = null) {
    PhoneFlowCard(modifier) {
        Row(
            Modifier.fillMaxWidth().background(Ds.surface).padding(CardHeaderPadding),
            horizontalArrangement = Arrangement.spacedBy(StopRowGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Mascot(Crew.Supervisor, StopFace)
            DsText(pluralStringResource(Res.plurals.ds_supervisor_stopped, tasks.size, tasks.size), Ds.title, Ds.text, Modifier.weight(1f))
        }
        DsRule()
        Column(Modifier.fillMaxWidth().padding(horizontal = StopListInset, vertical = StopListVert)) {
            tasks.forEachIndexed { index, task ->
                if (index > 0) DsRule()
                Row(
                    Modifier.fillMaxWidth().padding(top = if (index > 0) StopLaterTop else StopFirstTop, bottom = StopBottom),
                    horizontalArrangement = Arrangement.spacedBy(StopRowGap),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    val (glyph, tint) = when (task.state) {
                        TaskState.Done -> Lucide.Check to Ds.accent
                        TaskState.Stopped -> Lucide.Square to Ds.text3
                        TaskState.Waiting -> Lucide.CircleDashed to Ds.text3
                    }
                    DsIcon(glyph, StopGlyph, tint)
                    Mascot(task.agent, StopFace)
                    DsText(task.title, Ds.ui, Ds.text, Modifier.weight(1f))
                    DsText(stateLabel(task), Ds.label, Ds.text3)
                }
            }
        }
        Column(Modifier.testTag(PHONE_SUPERVISOR_FOOTER_TAG).fillMaxWidth()) {
            DsRule()
            Row(
                Modifier.fillMaxWidth().padding(CardFooterPadding),
                horizontalArrangement = Arrangement.spacedBy(StopFooterGap),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsText(stringResource(Res.string.ds_nothing_sent_undone), Ds.caption, Ds.text3, Modifier.weight(1f))
                if (onResume != null) DsHitArea { ResumeButton(onResume) }
            }
        }
    }
}

@Composable
private fun stateLabel(task: StoppedTask): String = when {
    task.state == TaskState.Done -> stringResource(Res.string.ds_task_done)
    task.state == TaskState.Waiting -> stringResource(Res.string.ds_task_not_started)
    task.detail != null -> stringResource(Res.string.ds_task_stopped_why, task.detail)
    else -> stringResource(Res.string.ds_task_stopped)
}

/** Resume keeps the pen's 30; a finger's 44 is the hit area around it. */
@Composable
private fun ResumeButton(onClick: () -> Unit) {
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    val pressed by interaction.collectIsPressedAsState()
    var focused by remember { mutableStateOf(false) }
    Row(
        Modifier
            .height(ResumeHeight)
            .dsFocusRing(focused, DsShapes.sm, Ds.focus, ResumeRing, ResumeRingOffset)
            .clip(DsShapes.sm)
            .background(if (hovered || pressed) Ds.surface2 else Color.Transparent)
            .border(Hairline, Ds.borderStrong, DsShapes.sm)
            .onFocusChanged { focused = it.isFocused }
            .clickable(interaction, indication = null, role = Role.Button, onClick = onClick)
            .padding(horizontal = ResumeInset),
        horizontalArrangement = Arrangement.spacedBy(ResumeGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsText(stringResource(Res.string.ds_resume), Ds.ui, Ds.text)
        DsIcon(Lucide.Play, ResumeGlyph, Ds.text2)
    }
}
