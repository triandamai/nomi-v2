package ai.nomi.feature.chat

import ai.nomi.data.Message
import ai.nomi.designsystem.v4.NvStepKind
import ai.nomi.designsystem.v4.NvThinkingTimeline
import ai.nomi.designsystem.v4.NvTimelineStep
import ai.nomi.feature.chat.blocks.ContentBlock
import ai.nomi.feature.chat.blocks.FileAction
import ai.nomi.feature.chat.blocks.parseContentBlocks
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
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
 * A message as the thread shows it (`groupReasoning`): an agent's thinking and standalone file-change steps fold into
 * the reply they led to. [thinkingOnly]: activity whose reply hasn't landed (still working, or stopped), shown where it began.
 */
data class ThreadEntry(
    val message: Message,
    val thinking: List<String> = emptyList(),
    val thinkingOnly: Boolean = false,
    val foldedSteps: List<ReplyStep> = emptyList(),
)

private fun lineCount(text: String?): Int = if (text.isNullOrEmpty()) 0 else text.count { it == '\n' } + 1

private fun diffSummary(next: String?, prev: String?): String {
    if (prev == null) return "+${lineCount(next)} -0"
    val oldLines = prev.split('\n')
    val newLines = (next ?: "").split('\n')
    val counts = HashMap<String, Int>()
    for (line in oldLines) counts[line] = (counts[line] ?: 0) + 1
    var common = 0
    for (line in newLines) {
        val c = counts[line] ?: 0
        if (c > 0) {
            common++
            counts[line] = c - 1
        }
    }
    return "+${newLines.size - common} -${oldLines.size - common}"
}

/** Converts a standalone file-change assistant message into timeline steps, or null if it has other content. */
fun fileStepsOf(message: Message): List<ReplyStep>? {
    if (message.role != ROLE_ASSISTANT) return null
    val blocks = parseContentBlocks(message.contentJson)
    if (blocks.isEmpty() || blocks.any { it !is ContentBlock.FileChange }) return null
    return blocks.filterIsInstance<ContentBlock.FileChange>().map { change ->
        when (change.action) {
            FileAction.Created -> ReplyStep("write_file", change.path, ok = true, output = diffSummary(change.content, null))
            FileAction.Updated -> ReplyStep("edit_file", change.path, ok = true, output = diffSummary(change.content, change.previousContent))
            FileAction.Deleted -> ReplyStep("delete_file", change.path, ok = true, output = "+0 -${lineCount(change.previousContent)}")
        }
    }
}

private data class PendingActivity(
    val thinking: MutableList<String>,
    val steps: MutableList<ReplyStep>,
    val first: Message,
)

fun groupThinking(messages: List<Message>): List<ThreadEntry> {
    val entries = mutableListOf<ThreadEntry>()
    // Thinking and file-change activity waiting for its reply, per agent (display name; null is Nomi).
    val pending = LinkedHashMap<String?, PendingActivity>()
    for (message in messages) {
        val agent = message.agentDisplayName
        if (message.thinkingOnly) {
            val steps = message.thinking.ifEmpty { listOfNotNull(thoughtOf(message)) }
            entries += ThreadEntry(message, steps, thinkingOnly = true)
            continue
        }
        val thought = thoughtOf(message)
        if (thought != null) {
            pending.getOrPut(agent) { PendingActivity(mutableListOf(), mutableListOf(), message) }.thinking += thought
            continue
        }
        val fileSteps = fileStepsOf(message)
        if (fileSteps != null) {
            pending.getOrPut(agent) { PendingActivity(mutableListOf(), mutableListOf(), message) }.steps += fileSteps
            continue
        }
        val waiting = if (message.role == ROLE_ASSISTANT) pending.remove(agent) else null
        val combined = buildList {
            if (waiting != null) addAll(waiting.thinking)
            for (step in message.thinking) {
                if (step !in this) add(step)
            }
        }
        entries += ThreadEntry(message, combined, foldedSteps = waiting?.steps.orEmpty())
    }
    for (item in pending.values) {
        val at = entries.indexOfFirst { it.message.createdAt > item.first.createdAt }.takeIf { it >= 0 } ?: entries.size
        entries.add(at, ThreadEntry(item.first, item.thinking, thinkingOnly = true, foldedSteps = item.steps))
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
    "slow" -> "still working on it"
    else -> "working"
}

/** An agent type as a name, for hand-offs (`agentTypeFallbackLabel`). */
private fun agentLabel(agentType: String): String = agentType.replaceFirstChar { it.uppercase() }

/** `reasoning_thinking`: the reasoning's label while it runs, and when how long it took isn't known. */
private const val THINKING = "Thinking"
private const val THINKING_LIVE = "Thinking…"
private const val PARAGRAPH_BREAK = "\n\n"
private const val ONE_STEP = 1
private val DiffSummaryPattern = Regex("""(?:^|\s)\+(\d+)\s+-(\d+)(?:\s|$)""")
private val EditTools = setOf("edit_file", "write_file", "write_files")
private val SearchTools = setOf("web_search", "read_web_page", "search_files")
private val ReadTools = setOf(
    "read_file",
    "read_attachment",
    "list_files",
    "list_transactions",
    "list_reminders",
    "summarize_budget",
    "list_personality_versions",
    "list_recent_agent_activity",
)
private val ActionEditTools = EditTools + setOf(
    "delete_file",
    "create_project",
    "create_reminder",
    "cancel_reminder",
    "set_personality",
    "rollback_personality",
)

private fun stepKindOf(tool: String): NvStepKind = when (tool) {
    in SearchTools -> NvStepKind.Search
    in ReadTools -> NvStepKind.Read
    in ActionEditTools -> NvStepKind.Edit
    "run_command" -> NvStepKind.Command
    else -> NvStepKind.Think
}

private fun parseDiffCounts(step: ReplyStep): Pair<Int?, Int?> {
    if (step.tool !in EditTools) return null to null
    val match = step.detail?.let(DiffSummaryPattern::find)
        ?: step.output?.let(DiffSummaryPattern::find)
        ?: return null to null
    return match.groupValues[1].toIntOrNull() to match.groupValues[2].toIntOrNull()
}

/**
 * How a reply came about, rendered via v4 [NvThinkingTimeline] with borderless shimmer trigger, aligned 18dp rail,
 * semantic tool icons, optional diff counts, and emerald Finished marker.
 */
@Composable
fun ActivityDisclosure(thinking: List<String>, steps: List<ReplyStep>, live: Boolean, modifier: Modifier = Modifier) {
    if (thinking.isEmpty() && steps.isEmpty() && !live) return
    var open by rememberSaveable(live, thinking.size, steps.size) { mutableStateOf(live) }
    val timelineSteps = buildList {
        if (thinking.isNotEmpty()) {
            add(
                NvTimelineStep(
                    id = "think-0",
                    kind = NvStepKind.Think,
                    label = THINKING,
                    detail = thinking.joinToString(PARAGRAPH_BREAK),
                    active = live && steps.isEmpty(),
                ),
            )
        }
        steps.forEachIndexed { index, step ->
            val (added, removed) = parseDiffCounts(step)
            add(
                NvTimelineStep(
                    id = "step-$index-${step.tool}",
                    kind = stepKindOf(step.tool),
                    label = stepLabel(step),
                    detail = step.detail ?: step.output?.takeIf { !step.ok }?.take(160),
                    addedLines = added,
                    removedLines = removed,
                    chips = if (!step.ok) listOf("Failed") else emptyList(),
                    active = live && index == steps.lastIndex,
                ),
            )
        }
    }
    val summary = when {
        live -> THINKING_LIVE
        steps.isNotEmpty() -> if (steps.size == ONE_STEP) "1 step" else "${steps.size} steps"
        else -> THINKING
    }
    NvThinkingTimeline(
        summary = summary,
        steps = timelineSteps,
        expanded = open,
        onToggle = { open = !open },
        modifier = modifier.fillMaxWidth(),
        running = live,
    )
}
