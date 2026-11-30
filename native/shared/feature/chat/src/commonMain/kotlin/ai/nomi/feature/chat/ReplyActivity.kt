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
fun stepLabel(step: ReplyStep): String {
    if (step.tool == TOOL_DELEGATE && step.detail != null) return "Handed it to ${agentLabel(step.detail)}"
    return StepLabels[step.tool] ?: "Used ${step.tool.replace('_', ' ')}"
}

private val StepLabels = mapOf(
    "cancel_reminder" to "Cancelled a reminder",
    "create_project" to "Set up the project",
    "create_reminder" to "Set a reminder",
    TOOL_DELEGATE to "Handed it over",
    "delete_file" to "Deleted a file",
    "edit_file" to "Edited a file",
    "list_reminders" to "Checked reminders",
    "list_transactions" to "Checked transactions",
    "read_attachment" to "Read the attachment",
    "read_file" to "Read a file",
    "read_web_page" to "Read a page",
    "run_command" to "Ran",
    "search_files" to "Searched the code",
    "summarize_budget" to "Summed up the budget",
    "web_search" to "Searched the web",
    "write_file" to "Wrote a file",
    "write_files" to "Wrote files",
)

/** What a tool call is doing, fit to follow "is" (`toolActivityLabel`): "checking your transactions". */
fun toolActivity(tool: String): String = ToolActivities[tool] ?: "using ${tool.replace('_', ' ')}"

private val ToolActivities = mapOf(
    "complete_task" to "wrapping up",
    TOOL_DELEGATE to "delegating to another agent",
    "update_todos" to "updating the to-do list",
    "write_plan" to "writing the plan",
    "list_transactions" to "checking your transactions",
    "summarize_budget" to "summarizing your budget",
    "create_project" to "setting up the project",
    "read_file" to "reading a file",
    "write_file" to "writing a file",
    "delete_file" to "deleting a file",
    "list_files" to "listing files",
    "set_personality" to "updating its personality",
    "rollback_personality" to "rolling back its personality",
    "list_personality_versions" to "checking personality history",
    "list_recent_agent_activity" to "checking recent agent activity",
)

/** What the crew's phase reads as after "Nomi is" (`phaseActivity`). */
fun phaseActivity(phase: String, detail: String?): String = when (phase) {
    "thinking" -> "thinking"
    "writing_reply", "writing" -> "finalizing a reply"
    "calling_tool" -> detail?.let(::toolActivity) ?: "using a tool"
    "running_command" -> detail?.let { "running $it" } ?: "running a command"
    "retrying" -> "trying again"
    else -> "working"
}

/** An agent type as a name, for hand-offs (`agentTypeFallbackLabel`). */
private fun agentLabel(agentType: String): String = agentType.replaceFirstChar { it.uppercase() }

/** `reasoning_thinking`: the reasoning's label while it runs, and when how long it took isn't known. */
private const val THINKING = "Thinking"
private const val PARAGRAPH_BREAK = "\n\n"
private const val ONE_STEP = 1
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
            Reasoning(THINKING, thinking.joinToString(PARAGRAPH_BREAK), thoughtOpen, { thoughtOpen = !thoughtOpen }, live = live)
        }
        if (steps.isNotEmpty()) {
            ThoughtSteps(
                label = if (steps.size == ONE_STEP) "1 step" else "${steps.size} steps",
                steps = steps.map { ThoughtStep(stepLabel(it), if (it.ok) StepState.Done else StepState.Failed, it.detail) },
                open = stepsOpen,
                onToggle = { stepsOpen = !stepsOpen },
            )
        }
    }
}
