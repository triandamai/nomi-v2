package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsBareField
import ai.nomi.designsystem.ds.DsBottomSheet
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsRule
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsTag
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.Hairline
import ai.nomi.designsystem.ds.TagKind
import ai.nomi.designsystem.ds.chat.ClarifyAnswer
import ai.nomi.designsystem.ds.chat.ClarifyQuestion
import ai.nomi.designsystem.ds.chat.initialAnswer
import ai.nomi.designsystem.ds.chat.isAnswered
import ai.nomi.designsystem.ds.dsFocusRing
import ai.nomi.designsystem.ds.targetHeight
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import ai.nomi.designsystem.i18n.describedAs
import ai.nomi.designsystem.i18n.textTemplate
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.ds_back
import ai.nomi.designsystem.resources.ds_before_plan
import ai.nomi.designsystem.resources.ds_change_answer
import ai.nomi.designsystem.resources.ds_chat_step
import ai.nomi.designsystem.resources.ds_default
import ai.nomi.designsystem.resources.ds_make_plan
import ai.nomi.designsystem.resources.ds_next
import ai.nomi.designsystem.resources.ds_nothing_runs_yet
import ai.nomi.designsystem.resources.ds_own_answer
import ai.nomi.designsystem.resources.ds_question_of
import ai.nomi.designsystem.resources.ds_question_titled
import ai.nomi.designsystem.resources.ds_recommended
import ai.nomi.designsystem.resources.ds_review_n
import ai.nomi.designsystem.resources.ds_show_suggestions
import ai.nomi.designsystem.resources.ds_skip
import ai.nomi.designsystem.resources.ds_skipped
import ai.nomi.designsystem.resources.ds_something_else
import ai.nomi.designsystem.resources.ds_you_skipped
import ai.nomi.designsystem.resources.ds_your_answers
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource

// Flow / Mobile Chat — Clarify → plan, steps 1–5 (frontend-new `thread/PhoneClarifySheet.svelte`, with `chat/clarify.ts`'s logic, which
// ds/chat already ports as ClarifyQuestion, ClarifyAnswer, initialAnswer and isAnswered): the crew's questions before a plan, one at a time
// in a sheet. Closing keeps where the person was ([ClarifyProgress]), so the page can bring them back to the same question.

/** Finds a progress segment in tests. */
const val PHONE_CLARIFY_SEGMENT_TAG = "phone-clarify-segment"

/** Finds a many-of-many row's drawn box in tests. */
const val PHONE_CLARIFY_BOX_TAG = "phone-clarify-box"

/** Where the questions stand: the question on screen ([ClarifyProgress.step] equal to the count is the review), each answer, and which were skipped. */
data class ClarifyProgress(val step: Int, val answers: List<ClarifyAnswer?>, val skipped: List<Boolean>)

/** A fresh start: each question's own starting answer (its recommendation, or nothing). */
internal fun startProgress(questions: List<ClarifyQuestion>): ClarifyProgress =
    ClarifyProgress(0, questions.map { initialAnswer(it) }, questions.map { false })

/** What a question's answer reads as, in words ("Whoosh train"; ticked ones joined). */
internal fun answerText(question: ClarifyQuestion, answer: ClarifyAnswer?): String = when (answer) {
    null -> ""
    is ClarifyAnswer.Other -> answer.text.trim()
    is ClarifyAnswer.Choices -> answer.indices.joinToString(", ") { question.options.getOrNull(it)?.title.orEmpty() }
    is ClarifyAnswer.Choice -> question.options.getOrNull(answer.index)?.title.orEmpty()
}

/** The same progress with the question on screen answered (or skipped). */
internal fun ClarifyProgress.withAnswer(value: ClarifyAnswer?, skip: Boolean = false): ClarifyProgress =
    copy(answers = answers.toMutableList().also { it[step] = value }, skipped = skipped.toMutableList().also { it[step] = skip })

/** What Skip takes: the recommendation on a one-of-many question, else nothing. */
internal fun ClarifyQuestion.skipAnswer(): ClarifyAnswer? {
    val recommended = options.indexOfFirst { it.recommended }
    return if (recommended >= 0 && !multiple) ClarifyAnswer.Choice(recommended) else null
}

/** The ticked boxes after one is toggled, in order. */
internal fun toggledChoices(answer: ClarifyAnswer?, choice: Int): ClarifyAnswer.Choices {
    val current = (answer as? ClarifyAnswer.Choices)?.indices.orEmpty()
    return ClarifyAnswer.Choices(if (choice in current) current - choice else (current + choice).sorted())
}

private val BodySide = 16.dp
private val SegmentGap = 6.dp
private val SegmentHeight = 4.dp
private val QuestionTop = 10.dp
private val QuestionBottom = 6.dp
private val QuestionGap = 4.dp
private val QuestionHelperLine = 20.sp
private val OptionsGap = 8.dp
private val TickRowsGap = 6.dp
private val RowPad = 13.dp
private val RowGap = 12.dp
private val BubbleSize = 26.dp
private val TickTextGap = 3.dp
private val TickBox = 22.dp
private val TickGlyph = 12.dp
private val RowRing = 2.dp
private val SuggestGap = 6.dp
private val SuggestGlyph = 12.dp
private val FooterTop = 8.dp
private val FooterGap = 8.dp
private val ReviewTop = 14.dp
private val ReviewBottom = 13.dp
private val ReviewGap = 12.dp
private val ReviewTextGap = 2.dp
private val ReviewGlyph = 16.dp
private val NoteTop = 6.dp
private val NoteBottom = 8.dp
private val NoteGap = 8.dp
private val NoteGlyph = 13.dp
private val NoteGlyphTop = 2.dp
/** A progress bar's steps are the stops between its two ends. */
private const val PROGRESS_ENDS = 2

/**
 * The crew's questions before a plan, one at a time in a sheet: "Before I plan" with the chat and how far along, the segmented progress,
 * the question, its options (a recommended one picked to start), and on a one-of-many question "Something else…", which turns into the
 * person's own answer and folds the options to "Show the {n} suggestions". Many of many ticks boxes and counts them on Review. Skip takes
 * the recommendation (a Default in the review) or leaves it skipped. The review lists each answer; tapping one goes back to it, and Make
 * the plan hands the progress to [onFinish]. [progress] is where to start; [onProgressChange] hears each step, so closing keeps the place.
 */
@Composable
fun PhoneClarifySheet(
    open: Boolean,
    chat: String,
    questions: List<ClarifyQuestion>,
    onFinish: (ClarifyProgress) -> Unit,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    progress: ClarifyProgress? = null,
    onProgressChange: ((ClarifyProgress) -> Unit)? = null,
) {
    var state by remember(questions) { mutableStateOf(progress ?: startProgress(questions)) }
    var typing by remember { mutableStateOf(false) }
    var announcement by remember { mutableStateOf("") }
    val ownField = remember { FocusRequester() }
    val pick = remember { FocusRequester() }

    val total = questions.size
    val question = questions.getOrNull(state.step)
    val answer = state.answers.getOrNull(state.step)
    val other = (answer as? ClarifyAnswer.Other)?.text.orEmpty()
    val ticked = (answer as? ClarifyAnswer.Choices)?.indices?.size ?: 0
    val reviewing = question == null

    fun set(next: ClarifyProgress) {
        state = next
        onProgressChange?.invoke(next)
    }
    val announce = textTemplate(Res.string.ds_question_titled, 3)
    fun go(step: Int) {
        typing = state.answers.getOrNull(step) is ClarifyAnswer.Other
        set(state.copy(step = step))
        if (step < total) announcement = announce(step + 1, total, questions[step].title)
    }
    fun next() {
        if (isAnswered(answer)) go(state.step + 1)
    }
    fun skip() {
        set(state.withAnswer(question?.skipAnswer(), skip = true))
        go(state.step + 1)
    }
    fun openOther() {
        typing = true
        if (answer !is ClarifyAnswer.Other) set(state.withAnswer(ClarifyAnswer.Other("")))
    }
    fun showSuggestions() {
        typing = false
        if (question != null && answer is ClarifyAnswer.Other && answer.text.isBlank()) set(state.withAnswer(initialAnswer(question)))
    }

    DsBottomSheet(
        open, onClose,
        title = if (reviewing) REVIEW_TITLE else EYEBROW,
        modifier = modifier,
        subtitle = if (reviewing) REVIEW_SUB else stringResource(Res.string.ds_chat_step, chat, state.step + 1, total),
    ) {
        if (announcement.isNotEmpty()) Box(Modifier.size(0.dp).semantics { liveRegion = LiveRegionMode.Polite; contentDescription = announcement })
        Column(
            Modifier.fillMaxWidth().padding(horizontal = BodySide),
            verticalArrangement = Arrangement.spacedBy(if (question == null) 0.dp else if (question.multiple) TickRowsGap else OptionsGap),
        ) {
            if (question == null) Review(questions, state, onGo = ::go, onBack = { go(total - 1) }, onFinish = { onFinish(state) })
            else {
                // The web's focusFirst: the own-answer field while typing, else the checked choice, else the first.
                LaunchedEffect(state.step, typing) { runCatching { (if (typing) ownField else pick).requestFocus() } }
                Segments(state.step, total)
                Column(Modifier.padding(top = QuestionTop, bottom = QuestionBottom), verticalArrangement = Arrangement.spacedBy(QuestionGap)) {
                    DsText(question.title, Ds.heading, Ds.text, Modifier.semantics { heading() })
                    if (question.helper != null) DsText(question.helper, Ds.phoneSm.copy(lineHeight = QuestionHelperLine), Ds.text3)
                }
                val focusAt = when (answer) {
                    is ClarifyAnswer.Choice -> answer.index
                    is ClarifyAnswer.Choices -> answer.indices.firstOrNull() ?: 0
                    else -> 0
                }
                if (question.multiple) {
                    question.options.forEachIndexed { index, option ->
                        val checked = (answer as? ClarifyAnswer.Choices)?.indices?.contains(index) == true
                        TickRow(index + 1, option.title, option.detail, option.recommended, checked, if (index == focusAt) Modifier.focusRequester(pick) else Modifier) { set(state.withAnswer(toggledChoices(answer, index))) }
                    }
                } else {
                    if (!typing) {
                        Column(Modifier.selectableGroup().semantics { contentDescription = question.title }, verticalArrangement = Arrangement.spacedBy(OptionsGap)) {
                            question.options.forEachIndexed { index, option ->
                                PhoneChoice(
                                    option.title, (answer as? ClarifyAnswer.Choice)?.index == index, { set(state.withAnswer(ClarifyAnswer.Choice(index))) },
                                    key = index + 1, detail = option.detail, recommended = option.recommended,
                                    modifier = if (index == focusAt) Modifier.focusRequester(pick) else Modifier,
                                )
                            }
                        }
                        OtherRow(question.options.size + 1, ::openOther)
                    } else {
                        OwnAnswer(question.options.size + 1, other, ownField, { set(state.withAnswer(ClarifyAnswer.Other(it))) }, ::next)
                        SuggestionsLink(question.options.size, ::showSuggestions)
                    }
                }
                Row(Modifier.fillMaxWidth().padding(top = FooterTop), horizontalArrangement = Arrangement.spacedBy(FooterGap)) {
                    when {
                        typing -> PhonePenButton(BACK, ::showSuggestions, Modifier.weight(1f), secondary = true)
                        question.multiple && state.step > 0 -> PhonePenButton(BACK, { go(state.step - 1) }, Modifier.weight(1f), secondary = true)
                        else -> PhonePenButton(SKIP, ::skip, Modifier.weight(1f), secondary = true)
                    }
                    if (question.multiple) PhonePenButton(stringResource(Res.string.ds_review_n, ticked), ::next, Modifier.weight(1f), icon = Lucide.ListChecks, enabled = ticked > 0)
                    else PhonePenButton(NEXT, ::next, Modifier.weight(1f), icon = Lucide.ArrowRight, enabled = isAnswered(answer))
                }
            }
        }
    }
}

/** Mobile / Progress as the flow draws it: answered segments accent, the current one text, the rest border-strong. */
@Composable
private fun Segments(step: Int, total: Int) {
    val questionLabel = stringResource(Res.string.ds_question_of, step + 1, total)
    Row(
        Modifier.fillMaxWidth().semantics {
            contentDescription = questionLabel
            progressBarRangeInfo = ProgressBarRangeInfo((step + 1).toFloat(), 1f..total.toFloat(), maxOf(0, total - PROGRESS_ENDS))
        },
        horizontalArrangement = Arrangement.spacedBy(SegmentGap),
    ) {
        repeat(total) { index ->
            Box(
                Modifier
                    .testTag(PHONE_CLARIFY_SEGMENT_TAG)
                    .weight(1f)
                    .height(SegmentHeight)
                    .clip(DsShapes.xs)
                    .background(if (index < step) Ds.accent else if (index == step) Ds.text else Ds.borderStrong),
            )
        }
    }
}

@Composable
private fun NumberBubble(number: Int) {
    Box(Modifier.size(BubbleSize).clip(CircleShape).background(Ds.surface2), contentAlignment = Alignment.Center) { DsText(number.toString(), Ds.mono, Ds.text2) }
}

/** Many of many: a plain row with its number, title, detail and a 22 box, ticked in text with a check in bg, unticked on surface with a border-strong stroke. */
@Composable
private fun TickRow(number: Int, title: String, detail: String?, recommended: Boolean, checked: Boolean, modifier: Modifier, onToggle: () -> Unit) {
    var focused by remember { mutableStateOf(false) }
    Row(
        modifier
            .fillMaxWidth()
            .dsFocusRing(focused, DsShapes.xl, Ds.focus, RowRing, RowRing)
            .clip(DsShapes.xl)
            .border(Hairline, Ds.borderStrong, DsShapes.xl)
            .onFocusChanged { focused = it.isFocused }
            .toggleable(checked, null, indication = null, role = Role.Checkbox) { onToggle() }
            .padding(RowPad),
        horizontalArrangement = Arrangement.spacedBy(RowGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        NumberBubble(number)
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(TickTextGap)) {
            DsText(title, Ds.phone, Ds.text, weight = FontWeight.Medium)
            if (detail != null) DsText(detail, Ds.ui, Ds.text3)
            if (recommended) DsTag(TagKind.Go, RECOMMENDED)
        }
        Box(
            Modifier
                .testTag(PHONE_CLARIFY_BOX_TAG)
                .size(TickBox)
                .clip(DsShapes.sm)
                .background(if (checked) Ds.text else Ds.surface)
                .then(if (checked) Modifier else Modifier.border(Hairline, Ds.borderStrong, DsShapes.sm)),
            contentAlignment = Alignment.Center,
        ) { if (checked) DsIcon(Lucide.Check, TickGlyph, Ds.bg) }
    }
}

/** "Something else…" on a one-of-many question: a numbered row that turns into the person's own answer. */
@Composable
private fun OtherRow(number: Int, onClick: () -> Unit) {
    var focused by remember { mutableStateOf(false) }
    Row(
        Modifier
            .fillMaxWidth()
            .dsFocusRing(focused, DsShapes.xl, Ds.focus, RowRing, RowRing)
            .clip(DsShapes.xl)
            .border(Hairline, Ds.borderStrong, DsShapes.xl)
            .onFocusChanged { focused = it.isFocused }
            .clickable(role = Role.Button, onClick = onClick)
            .padding(RowPad),
        horizontalArrangement = Arrangement.spacedBy(RowGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        NumberBubble(number)
        DsText(OTHER, Ds.phone, Ds.text3)
    }
}

/** The person's own answer: the row in accent, the field at 16 so nothing zooms; Enter goes on. */
@Composable
private fun OwnAnswer(number: Int, value: String, focus: FocusRequester, onChange: (String) -> Unit, onNext: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().clip(DsShapes.xl).background(Ds.accentBg).border(Hairline, Ds.accent, DsShapes.xl).padding(RowPad),
        horizontalArrangement = Arrangement.spacedBy(RowGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        NumberBubble(number)
        DsBareField(
            value, onChange, OTHER, Ds.phone,
            Modifier
                .weight(1f)
                .focusRequester(focus)
                .describedAs(Res.string.ds_own_answer)
                .onPreviewKeyEvent { event ->
                    val enter = event.key == Key.Enter || event.key == Key.NumPadEnter
                    if (event.type == KeyEventType.KeyDown && enter) { onNext(); true } else false
                },
        )
    }
}

/** "Show the {n} suggestions": folds the person's own answer back to the options. */
@Composable
private fun SuggestionsLink(count: Int, onClick: () -> Unit) {
    var focused by remember { mutableStateOf(false) }
    Row(
        Modifier
            .heightIn(min = targetHeight(0.dp))
            .dsFocusRing(focused, DsShapes.xs, Ds.focus, RowRing, RowRing)
            .clip(DsShapes.xs)
            .onFocusChanged { focused = it.isFocused }
            .clickable(role = Role.Button, onClick = onClick),
        horizontalArrangement = Arrangement.spacedBy(SuggestGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(Lucide.List, SuggestGlyph, Ds.text3)
        DsText(pluralStringResource(Res.plurals.ds_show_suggestions, count, count), Ds.ui, Ds.text2)
    }
}

/** The review: each answer (tap one to go back to it), a note on each default, then Back and Make the plan. */
@Composable
private fun Review(questions: List<ClarifyQuestion>, state: ClarifyProgress, onGo: (Int) -> Unit, onBack: () -> Unit, onFinish: () -> Unit) {
    questions.forEachIndexed { index, one ->
        val text = answerText(one, state.answers.getOrNull(index))
        ReviewRow(one.title, text, isDefault = state.skipped[index] && text.isNotEmpty()) { onGo(index) }
    }
    questions.forEachIndexed { index, one ->
        val text = answerText(one, state.answers.getOrNull(index))
        if (state.skipped[index] && text.isNotEmpty()) {
            Row(Modifier.padding(top = NoteTop, bottom = NoteBottom), horizontalArrangement = Arrangement.spacedBy(NoteGap)) {
                DsIcon(Lucide.Info, NoteGlyph, Ds.text3, Modifier.padding(top = NoteGlyphTop))
                DsText(stringResource(Res.string.ds_you_skipped, one.topic.lowercase(), text), Ds.ui, Ds.text3)
            }
        }
    }
    Row(Modifier.fillMaxWidth().padding(top = FooterTop), horizontalArrangement = Arrangement.spacedBy(FooterGap)) {
        PhonePenButton(BACK, onBack, Modifier.weight(1f), secondary = true)
        PhonePenButton(MAKE_THE_PLAN, onFinish, Modifier.weight(1f))
    }
}

@Composable
private fun ReviewRow(title: String, answer: String, isDefault: Boolean, onClick: () -> Unit) {
    var focused by remember { mutableStateOf(false) }
    val read = answer.ifEmpty { SKIPPED }
    Column(Modifier.fillMaxWidth()) {
        Row(
            Modifier
                .fillMaxWidth()
                .dsFocusRing(focused, DsShapes.xs, Ds.focus, RowRing, -RowRing)
                .onFocusChanged { focused = it.isFocused }
                .clickable(role = Role.Button, onClick = onClick)
                .describedAs(Res.string.ds_change_answer, title, read, mergeDescendants = true)
                .padding(top = ReviewTop, bottom = ReviewBottom),
            horizontalArrangement = Arrangement.spacedBy(ReviewGap),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(ReviewTextGap)) {
                DsText(title, Ds.ui, Ds.text3, singleLine = true)
                DsText(read, Ds.phone, Ds.text)
            }
            if (isDefault) DsTag(TagKind.Neutral, DEFAULT)
            DsIcon(Lucide.Pencil, ReviewGlyph, Ds.text3)
        }
        DsRule()
    }
}

// Web messages/en.json.
private val EYEBROW: String
    @Composable get() = stringResource(Res.string.ds_before_plan)
private val REVIEW_TITLE: String
    @Composable get() = stringResource(Res.string.ds_your_answers)
private val REVIEW_SUB: String
    @Composable get() = stringResource(Res.string.ds_nothing_runs_yet)
private val OTHER: String
    @Composable get() = stringResource(Res.string.ds_something_else)
private val OWN_ANSWER: String
    @Composable get() = stringResource(Res.string.ds_own_answer)
private val RECOMMENDED: String
    @Composable get() = stringResource(Res.string.ds_recommended)
private val SKIPPED: String
    @Composable get() = stringResource(Res.string.ds_skipped)
private val DEFAULT: String
    @Composable get() = stringResource(Res.string.ds_default)
private val BACK: String
    @Composable get() = stringResource(Res.string.ds_back)
private val SKIP: String
    @Composable get() = stringResource(Res.string.ds_skip)
private val NEXT: String
    @Composable get() = stringResource(Res.string.ds_next)
private val MAKE_THE_PLAN: String
    @Composable get() = stringResource(Res.string.ds_make_plan)
