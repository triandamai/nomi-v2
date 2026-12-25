package ai.nomi.feature.chat.blocks

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsCard
import ai.nomi.designsystem.ds.DsCardTitle
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.ErrorCallout
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.thread.Prose
import ai.nomi.feature.chat.ApprovalState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

private const val FALLBACK_AGENT = "Nomi"

/** The widest a card reads in the conversation column. */
private val CardMaxWidth = 540.dp
private val BlockGap = 12.dp
private val CardBodyPadding = 14.dp
private val CardBodyGap = 6.dp
private val CardMascot = 20.dp

/**
 * A message's content blocks, in order (`ReplyBlocks.svelte`). Any kind this build doesn't draw shows once, as a quiet
 * card carrying the message's own text ([fallbackText]). Views and questions that answer for the person send through
 * [onSend]; [answered] (the person replied since) settles them. [phone] sets the fallback's prose at the phone's size.
 */
@Composable
fun MessageBlocks(
    blocks: List<ContentBlock>,
    agent: String?,
    fallbackText: String,
    approval: ApprovalState?,
    onResolveApproval: (approve: Boolean, remember: Boolean) -> Unit,
    modifier: Modifier = Modifier,
    answered: Boolean = false,
    onSend: ((String) -> Unit)? = null,
    timeZone: kotlinx.datetime.TimeZone = kotlinx.datetime.TimeZone.currentSystemDefault(),
    phone: Boolean = false,
) {
    val firstUnknown = blocks.indexOfFirst { it is ContentBlock.Unknown }
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(BlockGap)) {
        blocks.forEachIndexed { index, block ->
            when (block) {
                is ContentBlock.Approval -> ApprovalBlock(block, agent, approval ?: ApprovalState(), onResolveApproval, phone)
                is ContentBlock.TodoList -> TodoBlock(block, agent)
                is ContentBlock.Plan -> PlanBlock(block, agent)
                is ContentBlock.FileChange -> FileChangeBlock(block)
                is ContentBlock.Reasoning -> ReasoningBlock(block.text)
                is ContentBlock.View -> ai.nomi.feature.chat.views.ChatViewBlock(block.view, agent, answered, onSend, timeZone, phone)
                is ContentBlock.Questions -> ai.nomi.feature.chat.views.QuestionsBlock(block.block, agent, answered, onSend)
                is ContentBlock.BuildReady -> ReadyBlock(block, agent)
                is ContentBlock.Notice -> {
                    val text = block.text?.takeIf { it.isNotBlank() } ?: fallbackText
                    if (text.isNotBlank()) Prose(text, phone = phone)
                }
                ContentBlock.RunFailed -> if (fallbackText.isNotBlank()) ErrorCallout(fallbackText)
                is ContentBlock.Unknown -> if (index == firstUnknown) FallbackCard(fallbackText, phone)
            }
        }
    }
}

private fun possessive(agent: String?) = "${agent ?: FALLBACK_AGENT}’s"

/** `PlanBlock.svelte`'s card: whose draft, its version, and the plan's title (its steps open on the web). */
@Composable
private fun PlanBlock(block: ContentBlock.Plan, agent: String?) {
    DsCard(
        Modifier.widthIn(max = CardMaxWidth),
        strong = false,
        header = {
            Mascot(Crew.forAgentType(agent), CardMascot)
            DsCardTitle("${possessive(agent)} draft", singleLine = true)
            DsText("VERSION ${block.version}", Ds.labelCaps, Ds.text3)
        },
    ) {
        DsText(block.title, Ds.ui, Ds.text, Modifier.padding(CardBodyPadding), weight = FontWeight.Medium)
    }
}

@Composable
private fun ReadyBlock(block: ContentBlock.BuildReady, agent: String?) {
    DsCard(
        Modifier.widthIn(max = CardMaxWidth),
        strong = false,
        header = {
            Mascot(Crew.forAgentType(agent), CardMascot)
            DsCardTitle(readyTitle(block), singleLine = true)
        },
    ) {
        Column(Modifier.padding(CardBodyPadding), verticalArrangement = Arrangement.spacedBy(CardBodyGap)) {
            readyLines(block).forEach { DsText(it, Ds.ui, Ds.text2) }
        }
    }
}

internal fun readyTitle(block: ContentBlock.BuildReady): String =
    if (block.problems.isEmpty()) "Ready to try" else "Not everything works yet"

internal fun readyLines(block: ContentBlock.BuildReady): List<String> = buildList {
    addAll(block.problems)
    if (block.pages.isNotEmpty()) add("Pages: ${block.pages.joinToString(", ")}")
    if (block.leftOut.isNotEmpty()) add("Not included: ${block.leftOut.joinToString(", ")}")
}

/** A block this build can't draw: the message's own text in a quiet card, and where to see the rest. */
@Composable
private fun FallbackCard(text: String, phone: Boolean) {
    DsCard(Modifier.widthIn(max = CardMaxWidth), strong = false) {
        Column(Modifier.padding(CardBodyPadding), verticalArrangement = Arrangement.spacedBy(CardBodyGap)) {
            if (text.isNotBlank()) Prose(text, phone = phone)
            DsText("SHOWN IN FULL ON THE WEB", Ds.labelCaps, Ds.text3)
        }
    }
}
