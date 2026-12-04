package ai.nomi.feature.chat

import ai.nomi.data.Message
import ai.nomi.designsystem.ds.StepState
import ai.nomi.designsystem.ds.chat.Reasoning
import ai.nomi.designsystem.ds.chat.ThoughtStep
import ai.nomi.designsystem.ds.chat.ThoughtSteps
import ai.nomi.feature.chat.blocks.ContentBlock
import ai.nomi.feature.chat.blocks.parseContentBlocks
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull
import ai.nomi.designsystem.i18n.UiText
import ai.nomi.designsystem.i18n.resolve
import ai.nomi.designsystem.i18n.uiText
import ai.nomi.feature.chat.resources.Res
import ai.nomi.feature.chat.resources.activity_complete_task
import ai.nomi.feature.chat.resources.activity_create_project
import ai.nomi.feature.chat.resources.activity_delegate
import ai.nomi.feature.chat.resources.activity_delete_file
import ai.nomi.feature.chat.resources.activity_finalizing
import ai.nomi.feature.chat.resources.activity_list_files
import ai.nomi.feature.chat.resources.activity_list_personality_versions
import ai.nomi.feature.chat.resources.activity_list_recent_agent_activity
import ai.nomi.feature.chat.resources.activity_list_transactions
import ai.nomi.feature.chat.resources.activity_read_file
import ai.nomi.feature.chat.resources.activity_retrying
import ai.nomi.feature.chat.resources.activity_rollback_personality
import ai.nomi.feature.chat.resources.activity_running
import ai.nomi.feature.chat.resources.activity_running_command
import ai.nomi.feature.chat.resources.activity_set_personality
import ai.nomi.feature.chat.resources.activity_summarize_budget
import ai.nomi.feature.chat.resources.activity_thinking
import ai.nomi.feature.chat.resources.activity_update_todos
import ai.nomi.feature.chat.resources.activity_using
import ai.nomi.feature.chat.resources.activity_using_tool
import ai.nomi.feature.chat.resources.activity_working
import ai.nomi.feature.chat.resources.activity_write_file
import ai.nomi.feature.chat.resources.activity_write_plan
import ai.nomi.feature.chat.resources.reasoning_thinking
import ai.nomi.feature.chat.resources.step_cancel_reminder
import ai.nomi.feature.chat.resources.step_create_project
import ai.nomi.feature.chat.resources.step_create_reminder
import ai.nomi.feature.chat.resources.step_delegate
import ai.nomi.feature.chat.resources.step_delete_file
import ai.nomi.feature.chat.resources.step_edit_file
import ai.nomi.feature.chat.resources.step_handed_to
import ai.nomi.feature.chat.resources.step_list_reminders
import ai.nomi.feature.chat.resources.step_list_transactions
import ai.nomi.feature.chat.resources.step_read_attachment
import ai.nomi.feature.chat.resources.step_read_file
import ai.nomi.feature.chat.resources.step_read_web_page
import ai.nomi.feature.chat.resources.step_run_command
import ai.nomi.feature.chat.resources.step_search_files
import ai.nomi.feature.chat.resources.step_summarize_budget
import ai.nomi.feature.chat.resources.step_used
import ai.nomi.feature.chat.resources.step_web_search
import ai.nomi.feature.chat.resources.step_write_file
import ai.nomi.feature.chat.resources.step_write_files
import ai.nomi.feature.chat.resources.steps_count
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource

private const val ROLE_ASSISTANT = "assistant"
/** Older thinking steps were plain text starting with this, with no block (`$lib/reasoning`). */
private const val LEGACY_THOUGHT_PREFIX = "🧠 "
private const val TOOL_DELEGATE = "delegate_to_agent"

/** One thing the crew did on the way to a reply (`ReplyStep`): a tool, what it was used on, whether it worked. */
data class ReplyStep(val tool: String, val detail: String?, val ok: Boolean, val output: String?)

private val lenient = Json { ignoreUnknownKeys = true }

/** A message's steps (its `stepsJson`); unreadable JSON gives none. */
fun parseReplySteps(json: String?): List<ReplyStep> {
    if (json.isNullOrBlank()) return emptyList()
    val array = runCatching { lenient.parseToJsonElement(json) }.getOrNull() as? JsonArray ?: return emptyList()
    return array.mapNotNull { element ->
        val step = element as? JsonObject ?: return@mapNotNull null
        val tool = (step["tool"] as? JsonPrimitive)?.contentOrNull ?: return@mapNotNull null
        ReplyStep(
            tool = tool,
            detail = (step["detail"] as? JsonPrimitive)?.contentOrNull,
            ok = (step["ok"] as? JsonPrimitive)?.booleanOrNull ?: true,
            output = (step["output"] as? JsonPrimitive)?.contentOrNull,
        )
    }
}

/** The thinking text when [message] is a thinking step rather than a reply, else null. */
fun thoughtOf(message: Message): String? {
    if (message.role != ROLE_ASSISTANT) return null
    val first = parseContentBlocks(message.contentJson).firstOrNull()
    if (first is ContentBlock.Reasoning) return first.text
    if (message.contentJson.isNullOrBlank() && message.content.startsWith(LEGACY_THOUGHT_PREFIX)) {
        return message.content.removePrefix(LEGACY_THOUGHT_PREFIX)
    }
    return null
}

/**
 * A message as the thread shows it (`groupReasoning`): an agent's thinking steps fold into the reply they led to.
 * [thinkingOnly]: thinking whose reply hasn't landed (still working, or stopped), shown where it began.
 */
data class ThreadEntry(val message: Message, val thinking: List<String> = emptyList(), val thinkingOnly: Boolean = false)

fun groupThinking(messages: List<Message>): List<ThreadEntry> {
    val entries = mutableListOf<ThreadEntry>()
    // Thinking waiting for its reply, per agent (display name; null is Nomi): the steps and the first one.
    val pending = LinkedHashMap<String?, Pair<MutableList<String>, Message>>()
    for (message in messages) {
        val agent = message.agentDisplayName
        val thought = thoughtOf(message)
        if (thought != null) {
            pending.getOrPut(agent) { mutableListOf<String>() to message }.first += thought
            continue
        }
        val waiting = if (message.role == ROLE_ASSISTANT) pending.remove(agent) else null
        entries += ThreadEntry(message, waiting?.first.orEmpty())
    }
    for ((steps, first) in pending.values) {
        val at = entries.indexOfFirst { it.message.createdAt > first.createdAt }.takeIf { it >= 0 } ?: entries.size
        entries.add(at, ThreadEntry(first, steps, thinkingOnly = true))
    }
    return entries
}

/** What a step did, in the past tense (`stepLabel`): "Searched the web", "Handed it to Money". */
fun stepLabel(step: ReplyStep): UiText {
    if (step.tool == TOOL_DELEGATE && step.detail != null) return uiText(Res.string.step_handed_to, agentLabel(step.detail))
    return StepLabels[step.tool]?.let { uiText(it) } ?: uiText(Res.string.step_used, step.tool.replace('_', ' '))
}

private val StepLabels = mapOf(
    "cancel_reminder" to Res.string.step_cancel_reminder,
    "create_project" to Res.string.step_create_project,
    "create_reminder" to Res.string.step_create_reminder,
    TOOL_DELEGATE to Res.string.step_delegate,
    "delete_file" to Res.string.step_delete_file,
    "edit_file" to Res.string.step_edit_file,
    "list_reminders" to Res.string.step_list_reminders,
    "list_transactions" to Res.string.step_list_transactions,
    "read_attachment" to Res.string.step_read_attachment,
    "read_file" to Res.string.step_read_file,
    "read_web_page" to Res.string.step_read_web_page,
    "run_command" to Res.string.step_run_command,
    "search_files" to Res.string.step_search_files,
    "summarize_budget" to Res.string.step_summarize_budget,
    "web_search" to Res.string.step_web_search,
    "write_file" to Res.string.step_write_file,
    "write_files" to Res.string.step_write_files,
)

/** What a tool call is doing, fit to follow "is" (`toolActivityLabel`): "checking your transactions". */
fun toolActivity(tool: String): UiText = ToolActivities[tool]?.let { uiText(it) } ?: uiText(Res.string.activity_using, tool.replace('_', ' '))

private val ToolActivities = mapOf(
    "complete_task" to Res.string.activity_complete_task,
    TOOL_DELEGATE to Res.string.activity_delegate,
    "update_todos" to Res.string.activity_update_todos,
    "write_plan" to Res.string.activity_write_plan,
    "list_transactions" to Res.string.activity_list_transactions,
    "summarize_budget" to Res.string.activity_summarize_budget,
    "create_project" to Res.string.activity_create_project,
    "read_file" to Res.string.activity_read_file,
    "write_file" to Res.string.activity_write_file,
    "delete_file" to Res.string.activity_delete_file,
    "list_files" to Res.string.activity_list_files,
    "set_personality" to Res.string.activity_set_personality,
    "rollback_personality" to Res.string.activity_rollback_personality,
    "list_personality_versions" to Res.string.activity_list_personality_versions,
    "list_recent_agent_activity" to Res.string.activity_list_recent_agent_activity,
)

/** What the crew's phase reads as after "Nomi is" (`phaseActivity`). */
fun phaseActivity(phase: String, detail: String?): UiText = when (phase) {
    "thinking" -> uiText(Res.string.activity_thinking)
    "writing_reply", "writing" -> uiText(Res.string.activity_finalizing)
    "calling_tool" -> detail?.let(::toolActivity) ?: uiText(Res.string.activity_using_tool)
    "running_command" -> detail?.let { uiText(Res.string.activity_running, it) } ?: uiText(Res.string.activity_running_command)
    "retrying" -> uiText(Res.string.activity_retrying)
    else -> uiText(Res.string.activity_working)
}

/** An agent type as a name, for hand-offs (`agentTypeFallbackLabel`). */
private fun agentLabel(agentType: String): String = agentType.replaceFirstChar { it.uppercase() }

/** `reasoning_thinking`: the reasoning's label while it runs, and when how long it took isn't known. */
private const val PARAGRAPH_BREAK = "\n\n"
private val ActivityGap = 12.dp

/**
 * How a reply came about, drawn by the design system: the thinking as [Reasoning] (live while no reply has landed), then
 * the tools used as [ThoughtSteps], each done or failed. Nothing is drawn when there was neither.
 */
@Composable
fun ActivityDisclosure(thinking: List<String>, steps: List<ReplyStep>, live: Boolean, modifier: Modifier = Modifier) {
    if (thinking.isEmpty() && steps.isEmpty() && !live) return
    var thoughtOpen by rememberSaveable(thinking.size) { mutableStateOf(false) }
    var stepsOpen by rememberSaveable(steps.size) { mutableStateOf(false) }
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(ActivityGap)) {
        if (thinking.isNotEmpty() || live) {
            Reasoning(stringResource(Res.string.reasoning_thinking), thinking.joinToString(PARAGRAPH_BREAK), thoughtOpen, { thoughtOpen = !thoughtOpen }, live = live)
        }
        if (steps.isNotEmpty()) {
            ThoughtSteps(
                label = pluralStringResource(Res.plurals.steps_count, steps.size, steps.size),
                steps = steps.map { ThoughtStep(stepLabel(it).resolve(), if (it.ok) StepState.Done else StepState.Failed, it.detail) },
                open = stepsOpen,
                onToggle = { stepsOpen = !stepsOpen },
            )
        }
    }
}
