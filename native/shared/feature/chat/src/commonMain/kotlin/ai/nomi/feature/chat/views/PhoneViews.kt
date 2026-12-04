package ai.nomi.feature.chat.views

import ai.nomi.designsystem.ds.chat.DecisionOption
import ai.nomi.designsystem.ds.thread.PhoneDecision
import ai.nomi.designsystem.ds.thread.PhoneFormCard
import ai.nomi.designsystem.ds.thread.PhoneFormField
import ai.nomi.designsystem.ds.thread.PhoneFormFieldType
import ai.nomi.designsystem.ds.thread.PhoneFormSheet
import ai.nomi.designsystem.ds.thread.PhoneFormValues
import ai.nomi.designsystem.ds.thread.PhonePlanOwner
import ai.nomi.designsystem.ds.thread.PhoneQuickReplies
import ai.nomi.designsystem.ds.thread.TurnNote
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import kotlinx.datetime.TimeZone
import ai.nomi.feature.chat.resources.Res
import ai.nomi.feature.chat.resources.form_prefilled
import ai.nomi.feature.chat.resources.view_sent
import ai.nomi.feature.chat.resources.view_yes
import ai.nomi.feature.chat.resources.view_you_answered
import org.jetbrains.compose.resources.stringResource

// The views that answer for the person, as a phone draws them (`ReplyBlocks.svelte`'s `phone` branches): the decision as
// its cards and Use button, quick replies as full-width pills, a form as its card that opens the form's sheet. Once
// answered they say so in a TurnNote; read-only or answered earlier, they fall back to the views' own settled state.

private const val VALUE_SEPARATOR = " · "
private const val NO_VALUE = ""

@Composable
internal fun PhoneDecisionView(view: ChatView.Decision, agent: String?, answered: Boolean, onSend: ((String) -> Unit)?) {
    var picked by rememberSaveable(view) { mutableStateOf<String?>(null) }
    val send = onSend
    when {
        picked != null -> TurnNote(Lucide.Info, stringResource(Res.string.view_you_answered, picked.orEmpty()))
        answered || send == null -> DecisionViewBlock(view, agent, answered, onSend)
        else -> PhoneDecision(
            view.question,
            view.options.map { DecisionOption(it.label, it.detail, it.recommended) },
            onConfirm = { index -> view.options[index].label.let { picked = it; send(it) } },
        )
    }
}

@Composable
internal fun PhoneQuickRepliesView(view: ChatView.QuickReplies, answered: Boolean, onSend: ((String) -> Unit)?) {
    var sent by rememberSaveable(view) { mutableStateOf<String?>(null) }
    val send = onSend
    when {
        sent != null -> TurnNote(Lucide.Info, stringResource(Res.string.view_you_answered, sent.orEmpty()))
        answered || send == null -> QuickRepliesViewBlock(view, answered, onSend)
        else -> PhoneQuickReplies(view.replies, onPick = { reply -> sent = reply; send(reply) })
    }
}

@Composable
internal fun PhoneFormView(view: ChatView.Form, agent: String?, answered: Boolean, onSend: ((String) -> Unit)?) {
    var sent by rememberSaveable(view) { mutableStateOf(false) }
    var open by rememberSaveable(view) { mutableStateOf(false) }
    val yes = stringResource(Res.string.view_yes)
    val send = onSend
    if (sent) {
        TurnNote(Lucide.Info, stringResource(Res.string.view_sent))
        return
    }
    if (answered || send == null) {
        FormViewBlock(view, answered, onSend)
        return
    }
    val crew = crewFor(agent)
    val name = agent ?: crew.displayName
    val title = view.title ?: view.intro.orEmpty()
    val defaults: PhoneFormValues = view.fields.mapNotNull { field -> initialValue(field)?.let { field.key to it } }.toMap()
    PhoneFormCard(
        title = title,
        values = defaults.values.filterIsInstance<String>().filter { it.isNotBlank() }.joinToString(VALUE_SEPARATOR),
        onEdit = { open = true },
        owner = PhonePlanOwner(crew, name),
    )
    PhoneFormSheet(
        open = open,
        title = title,
        fields = view.fields.map { PhoneFormField(it.key, it.label, PhoneFormFieldType.valueOf(it.type.name), it.required, it.options, it.placeholder.orEmpty()) },
        onSubmit = { values ->
            open = false
            val text = composeForm(view.title, view.fields.map { it.key to it.label }, values.mapValues { (_, value) -> answerText(value, yes) })
            if (text.isNotEmpty()) {
                sent = true
                send(text)
            }
        },
        onClose = { open = false },
        subtitle = stringResource(Res.string.form_prefilled, name),
        values = defaults,
        submitLabel = view.submitLabel,
    )
}

/** A field's starting value as the sheet keeps it: its text, or true for a ticked checkbox. */
private fun initialValue(field: ChatView.FormField): Any? = when (val value = field.default) {
    is Scalar.Text -> value.value
    is Scalar.Num -> formatValue(value, null, TimeZone.UTC).replace(",", NO_VALUE)
    is Scalar.Bool -> value.value
    else -> null
}

private fun answerText(value: Any, yes: String): String = when (value) {
    is Boolean -> if (value) yes else NO_VALUE
    else -> value.toString()
}
