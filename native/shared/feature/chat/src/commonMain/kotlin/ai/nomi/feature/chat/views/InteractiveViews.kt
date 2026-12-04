package ai.nomi.feature.chat.views

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.ds.CheckMark
import ai.nomi.designsystem.ds.DsButton
import ai.nomi.designsystem.ds.DsButtonVariant
import ai.nomi.designsystem.ds.DsTextField
import ai.nomi.designsystem.ds.Mascot

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import kotlinx.datetime.TimeZone
import ai.nomi.feature.chat.resources.Res
import ai.nomi.feature.chat.resources.questions_else
import ai.nomi.feature.chat.resources.questions_else_hint
import ai.nomi.feature.chat.resources.questions_intro
import ai.nomi.feature.chat.resources.questions_multiple
import ai.nomi.feature.chat.resources.questions_send
import ai.nomi.feature.chat.resources.view_answered
import ai.nomi.feature.chat.resources.view_send
import ai.nomi.feature.chat.resources.view_yes
import org.jetbrains.compose.resources.stringResource

// The views that answer for the person (frontend/src/lib/components/views/*.svelte, blocks/QuestionsCard.svelte): each
// sends its answer as the person's message through [onSend]; once sent — or once the person has replied since
// ([answered]) — it stays as a record of what was chosen and can't be used again.

private const val DISABLED_ALPHA = 0.55f
private const val ENABLED_ALPHA = 1f
private val ChoiceMinHeight = 36.dp
private val HeadAvatar = 28.dp
private const val HIGHLIGHT_SP = 32f
private const val CARD_TITLE_SP = 17f

private val CardFieldPaddingH = 12.dp
private val CardFieldPaddingV = 4.dp
private val CardFieldRow = 8.dp

/** One thing with its key facts, and buttons that answer for the person (each sends its message). */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun CardViewBlock(view: ChatView.Card, timeZone: TimeZone, answered: Boolean, onSend: ((String) -> Unit)?) {
    val uri = LocalUriHandler.current
    var sent by rememberSaveable { mutableStateOf<String?>(null) }
    val done = answered || sent != null
    ViewFrame(null) {
        Column(verticalArrangement = Arrangement.spacedBy(InsetM)) {
            Column(verticalArrangement = Arrangement.spacedBy(GapS)) {
                view.eyebrow?.let { ViewText(it, style = smallStyle(), color = Ds.text2) }
                ViewText(view.title, style = Ds.body.copy(fontSize = CARD_TITLE_SP.sp(), fontWeight = TitleWeight), color = Ds.text)
                view.subtitle?.let { ViewText(it, style = detailStyle(), color = Ds.text2) }
            }
            view.highlight?.let { h ->
                Column(verticalArrangement = Arrangement.spacedBy(GapS)) {
                    ViewText(h.label, style = smallStyle(), color = Ds.text2)
                    ViewText(formatValue(h.value, h.format, timeZone), style = brandFigure(HIGHLIGHT_SP), color = toneInk(view.tone))
                }
            }
            if (view.fields.isNotEmpty()) {
                Column(Modifier.fillMaxWidth().clip(DsShapes.md).background(Ds.surface2).padding(horizontal = CardFieldPaddingH, vertical = CardFieldPaddingV)) {
                    view.fields.forEachIndexed { i, field ->
                        if (i > 0) Rule()
                        Row(Modifier.fillMaxWidth().padding(vertical = CardFieldRow), horizontalArrangement = Arrangement.spacedBy(GapXl)) {
                            ViewText(field.label, style = rowStyle(), color = Ds.text2, modifier = Modifier.weight(FILL))
                            ViewText(formatValue(field.value, field.format, timeZone), style = rowStyle().copy(fontWeight = StrongWeight), color = Ds.text)
                        }
                    }
                }
            }
            view.body?.let { ViewText(it, style = Ds.body, color = Ds.text) }
            if (view.link != null || view.actions.isNotEmpty()) {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(GapM), verticalArrangement = Arrangement.spacedBy(GapM)) {
                    view.link?.let { link ->
                        DsButton(link.label, { uri.openUri(link.url) }, variant = DsButtonVariant.Primary, iconEnd = Lucide.ArrowUpRight)
                    }
                    view.actions.forEach { action ->
                        val picked = sent == action.message
                        DsButton(
                            action.label,
                            { if (!done && onSend != null) { onSend(action.message); sent = action.message } },
                            variant = DsButtonVariant.Secondary,
                            enabled = !done && onSend != null || picked,
                        )
                    }
                }
            }
        }
    }
}

private fun Float.sp() = androidx.compose.ui.unit.TextUnit(this, androidx.compose.ui.unit.TextUnitType.Sp)

/** A choice chip: outlined, filled with the secondary container (and a check) when picked. */
@Composable
private fun ChoiceChip(label: String, picked: Boolean, enabled: Boolean, onClick: () -> Unit, leadingArrow: Boolean = false) {
    val shape = DsShapes.xs
    Row(
        Modifier
            .heightIn(min = touchHeight(ChoiceMinHeight))
            .alpha(if (enabled || picked) ENABLED_ALPHA else DISABLED_ALPHA)
            .viewFocusRing(shape)
            .clip(shape)
            .background(if (picked) Ds.accentBg else Ds.surface)
            .border(Hairline, if (picked) Ds.accent else Ds.border, shape)
            .semantics { selected = picked }
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick)
            .padding(start = GapMd, end = InsetM, top = GapSm, bottom = GapSm),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(GapSm),
    ) {
        when {
            picked -> DsIcon(Lucide.Check, GapXl, Ds.accent)
            leadingArrow -> DsIcon(Lucide.ArrowRight, GapXl, Ds.accent)
        }
        ViewText(label, style = rowStyle(), color = if (picked) Ds.text else Ds.text2)
    }
}

private val OptionMinWidth = 200.dp
private val OptionPaddingH = 14.dp

/** A choice between a few options with what speaks for and against each; picking one sends it. */
@Composable
internal fun DecisionViewBlock(view: ChatView.Decision, agent: String?, answered: Boolean, onSend: ((String) -> Unit)?) {
    var picked by rememberSaveable { mutableStateOf<String?>(null) }
    val done = answered || picked != null
    ViewFrame(null) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(GapMd)) {
            Mascot(crewFor(agent), HeadAvatar)
            ViewText(view.question, style = rowStyle().copy(fontWeight = TitleWeight), color = Ds.text)
        }
        BoxWithConstraints(Modifier.fillMaxWidth()) {
            val columns = (maxWidth / OptionMinWidth).toInt().coerceIn(1, maxOf(1, view.options.size))
            val width = (maxWidth - GapM * (columns - 1)) / columns
            @OptIn(ExperimentalLayoutApi::class)
            FlowRow(horizontalArrangement = Arrangement.spacedBy(GapM), verticalArrangement = Arrangement.spacedBy(GapM)) {
                view.options.forEach { option ->
                    val chosen = picked == option.label
                    val shape = DsShapes.md
                    Column(
                        Modifier
                            .width(width)
                            .alpha(if (!done || chosen) ENABLED_ALPHA else DISABLED_ALPHA)
                            .viewFocusRing(shape)
                            .clip(shape)
                            .background(if (chosen) Ds.accentBg else Ds.surface2)
                            .border(Hairline, when { chosen || option.recommended -> Ds.accent; else -> Ds.border }, shape)
                            .clickable(enabled = !done && onSend != null, role = Role.Button) {
                                onSend?.invoke(option.label)
                                picked = option.label
                            }
                            .padding(horizontal = OptionPaddingH, vertical = GapL),
                        verticalArrangement = Arrangement.spacedBy(GapSm),
                    ) {
                        val ink = Ds.text
                        Row(horizontalArrangement = Arrangement.spacedBy(GapM), verticalAlignment = Alignment.CenterVertically) {
                            ViewText(option.label, style = rowStyle().copy(fontWeight = TitleWeight), color = ink)
                            if (option.recommended) RecommendedBadge()
                        }
                        option.detail?.let { ViewText(it, style = detailStyle(), color = if (chosen) Ds.text else Ds.text2) }
                        option.pros.forEach { Point("+", Ds.accent, it, ink) }
                        option.cons.forEach { Point("−", Ds.danger, it, ink) }
                    }
                }
            }
        }
        if (done) ViewText(stringResource(Res.string.view_answered), style = detailStyle(), color = Ds.text2)
    }
}

@Composable
private fun Point(mark: String, markColor: androidx.compose.ui.graphics.Color, text: String, ink: androidx.compose.ui.graphics.Color) {
    Row(horizontalArrangement = Arrangement.spacedBy(GapSm)) {
        ViewText(mark, style = detailStyle().copy(fontWeight = TitleWeight), color = markColor, modifier = Modifier.width(InsetM))
        ViewText(text, style = detailStyle(), color = ink)
    }
}

/** A few fields to fill in, sent as one message ("Label: value" lines under the form's title). */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun FormViewBlock(view: ChatView.Form, answered: Boolean, onSend: ((String) -> Unit)?) {
    fun initial(f: ChatView.FormField) = when (val d = f.default) {
        is Scalar.Text -> d.value
        is Scalar.Num -> formatValue(d, null, TimeZone.UTC).replace(",", "")
        else -> ""
    }
    val values = remember(view) { mutableStateMapOf<String, String>().apply { view.fields.forEach { put(it.key, initial(it)) } } }
    val picks = remember(view) {
        mutableStateMapOf<String, List<String>>().apply {
            view.fields.forEach { f -> put(f.key, if (f.type == ChatView.FieldType.Select && f.default is Scalar.Text) listOf((f.default as Scalar.Text).value) else emptyList()) }
        }
    }
    val checks = remember(view) { mutableStateMapOf<String, Boolean>().apply { view.fields.forEach { put(it.key, it.default == Scalar.Bool(true)) } } }
    var sent by rememberSaveable { mutableStateOf(false) }
    val done = answered || sent
    val yes = stringResource(Res.string.view_yes)
    fun answer(f: ChatView.FormField) = when (f.type) {
        ChatView.FieldType.Select, ChatView.FieldType.Multiselect -> picks[f.key].orEmpty().joinToString(", ")
        ChatView.FieldType.Checkbox -> if (checks[f.key] == true) yes else ""
        else -> values[f.key].orEmpty()
    }
    val missing = view.fields.any { it.required && answer(it).isBlank() }
    val message = composeForm(view.title, view.fields.map { it.key to it.label }, view.fields.associate { it.key to answer(it) })

    ViewFrame(view.title) {
        view.intro?.let { ViewText(it, style = rowStyle(), color = Ds.text2) }
        view.fields.forEach { field ->
            val label = if (field.required) "${field.label} *" else field.label
            when (field.type) {
                ChatView.FieldType.Select, ChatView.FieldType.Multiselect -> Column(verticalArrangement = Arrangement.spacedBy(GapSm)) {
                    ViewText(label, style = Ds.caption, color = Ds.text2)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(GapM), verticalArrangement = Arrangement.spacedBy(GapM)) {
                        field.options.forEach { option ->
                            val on = picks[field.key].orEmpty().contains(option)
                            ChoiceChip(option, picked = on, enabled = !done, onClick = {
                                val current = picks[field.key].orEmpty()
                                picks[field.key] = when {
                                    on -> current - option
                                    field.type == ChatView.FieldType.Multiselect -> current + option
                                    else -> listOf(option)
                                }
                            })
                        }
                    }
                }
                ChatView.FieldType.Checkbox -> Row(verticalAlignment = Alignment.CenterVertically) {
                    CheckMark(checks[field.key] == true, { checks[field.key] = it }, enabled = !done)
                    ViewText(label, Modifier.padding(start = GapM), style = rowStyle(), color = Ds.text)
                }
                else -> DsTextField(
                    label = label,
                    value = values[field.key].orEmpty(),
                    onValueChange = { values[field.key] = it },
                    modifier = Modifier.fillMaxWidth(),
                    placeholder = field.placeholder ?: when (field.type) { ChatView.FieldType.Date -> "YYYY-MM-DD"; ChatView.FieldType.Time -> "HH:MM"; else -> "" },
                    enabled = !done,
                    keyboard = if (field.type == ChatView.FieldType.Number) KeyboardType.Decimal else KeyboardType.Text,
                )
            }
        }
        if (done) {
            ViewText(stringResource(Res.string.view_answered), style = detailStyle(), color = Ds.text2)
        } else {
            Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.CenterEnd) {
                DsButton(
                    view.submitLabel ?: stringResource(Res.string.view_send),
                    { if (onSend != null && message.isNotEmpty()) { onSend(message); sent = true } },
                    enabled = !missing && message.isNotEmpty() && onSend != null,
                )
            }
        }
    }
}

/** `questions` block: a few questions with options to tap (some allow several), an optional note, one send. */
data class Questions(val intro: String?, val questions: List<Question>)
data class Question(val question: String, val options: List<Pair<String, String?>>, val multiple: Boolean)

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun QuestionsBlock(block: Questions, agent: String?, answered: Boolean, onSend: ((String) -> Unit)?) {
    val picked = remember(block) { mutableStateListOf<List<String>>().apply { repeat(block.questions.size) { add(emptyList()) } } }
    var note by rememberSaveable { mutableStateOf("") }
    var sent by rememberSaveable { mutableStateOf(false) }
    val done = answered || sent
    val message = composeAnswers(block.questions.map { it.question }, picked, note)
    ViewFrame(null) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(GapMd)) {
            Mascot(crewFor(agent), HeadAvatar)
            ViewText(block.intro ?: stringResource(Res.string.questions_intro), style = rowStyle().copy(fontWeight = TitleWeight), color = Ds.text)
        }
        block.questions.forEachIndexed { q, question ->
            Column(verticalArrangement = Arrangement.spacedBy(GapSm)) {
                ViewText(question.question, style = rowStyle().copy(fontWeight = StrongWeight), color = Ds.text)
                if (question.multiple) ViewText(stringResource(Res.string.questions_multiple), style = smallStyle(), color = Ds.text2)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(GapM), verticalArrangement = Arrangement.spacedBy(GapM)) {
                    question.options.forEach { (label, _) ->
                        val on = picked[q].contains(label)
                        ChoiceChip(label, picked = on, enabled = !done, onClick = {
                            val current = picked[q]
                            picked[q] = when {
                                on -> current - label
                                question.multiple -> current + label
                                else -> listOf(label)
                            }
                        })
                    }
                }
            }
        }
        if (done) {
            ViewText(stringResource(Res.string.view_answered), style = detailStyle(), color = Ds.text2)
        } else {
            DsTextField(stringResource(Res.string.questions_else), note, { note = it }, Modifier.fillMaxWidth(), placeholder = stringResource(Res.string.questions_else_hint))
            Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.CenterEnd) {
                DsButton(
                    stringResource(Res.string.questions_send),
                    { if (onSend != null && message.isNotEmpty()) { onSend(message); sent = true } },
                    enabled = message.isNotEmpty() && onSend != null,
                )
            }
        }
    }
}

/** Draws a parsed view (`ViewBlock.svelte` + the registry). */
@Composable
fun ChatViewBlock(view: ChatView, agent: String?, answered: Boolean, onSend: ((String) -> Unit)?, timeZone: TimeZone, phone: Boolean = false) {
    when (view) {
        is ChatView.List -> ListViewBlock(view, timeZone)
        is ChatView.Table -> TableViewBlock(view.title, view.columns, view.rows, timeZone)
        is ChatView.Comparison -> ComparisonViewBlock(view, timeZone)
        is ChatView.Stepper -> StepperViewBlock(view)
        is ChatView.Timeline -> TimelineViewBlock(view, timeZone)
        is ChatView.Card -> CardViewBlock(view, timeZone, answered, onSend)
        is ChatView.Chart -> ChartViewBlock(view)
        is ChatView.Answer -> AnswerViewBlock(view, timeZone)
        is ChatView.Suggestions -> ai.nomi.feature.chat.blocks.FollowUpsBlock(view, answered, onSend)
        is ChatView.Decision -> if (phone) PhoneDecisionView(view, agent, answered, onSend) else DecisionViewBlock(view, agent, answered, onSend)
        is ChatView.Form -> if (phone) PhoneFormView(view, agent, answered, onSend) else FormViewBlock(view, answered, onSend)
        is ChatView.LinkPreview -> ai.nomi.feature.chat.blocks.LinkBlock(view)
        is ChatView.Task -> TaskViewBlock(view, agent)
        is ChatView.Shell -> ai.nomi.feature.chat.blocks.ShellBlock(view)
        is ChatView.Code -> CodeViewBlock(view)
        is ChatView.Diff -> DiffViewBlock(view)
        is ChatView.Sources -> SourcesViewBlock(view)
        is ChatView.Selection -> SelectionViewBlock(view, agent, answered, onSend, timeZone)
        is ChatView.Cart -> CartViewBlock(view, answered, onSend, timeZone)
        is ChatView.Boundary -> BoundaryViewBlock(view, answered, onSend)
        is ChatView.QuickReplies -> if (phone) PhoneQuickRepliesView(view, answered, onSend) else QuickRepliesViewBlock(view, answered, onSend)
    }
}
