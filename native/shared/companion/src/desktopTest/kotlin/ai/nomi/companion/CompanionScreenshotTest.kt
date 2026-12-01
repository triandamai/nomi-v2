package ai.nomi.companion

import ai.nomi.data.CompanionSignal
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.dp
import io.github.takahirom.roborazzi.captureRoboImage
import org.junit.Rule
import kotlin.test.Test

private const val SETTLE_MS = 600L
private val SheetWidth = 520.dp
private val SheetPadding = 24.dp
private val ItemSpacing = 16.dp
private val SectionSpacing = 20.dp

/** A companion with the crew at work, a few chats and projects. */
private val busy = CompanionOverview(
    crew = listOf(
        CompanionCrewMember("money", "Finley", "calling_tool", "s-3", "October budget"),
        CompanionCrewMember("research", "Rena", "thinking", "s-4", "Flights to Lisbon"),
    ),
    chats = listOf(
        CompanionChat("s-4", "Flights to Lisbon", "Comparing three options…", unread = true, working = true),
        CompanionChat("s-3", "October budget", "Groceries are 12% over", unread = false, working = true),
        CompanionChat("s-5", "Gym plan", "Push day moved to Thursday", unread = false, working = false),
    ),
    projects = listOf(
        CompanionProject("p-1", "s-6", "Bakery site", "ready"),
        CompanionProject("p-2", "s-7", "Habit tracker", "building"),
    ),
)

private val asked = CompanionConversation(
    sessionId = "s-8",
    question = "What's on my calendar this afternoon?",
    answer = "Two things: the design sync at 3:15 and a call with Sam at 5. Nothing after 6.",
    answering = false,
    phase = null,
    error = null,
)

@OptIn(ExperimentalTestApi::class)
class CompanionScreenshotTest {
    @get:Rule val rule = createComposeRule()

    private fun capture(dark: Boolean, file: String, sheet: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            NomiTheme(accent = "green", dark = dark, reducedMotion = false) {
                Box(
                    Modifier
                        .width(SheetWidth)
                        .background(MaterialTheme.colorScheme.background)
                        .padding(SheetPadding),
                    contentAlignment = Alignment.TopCenter,
                ) {
                    sheet()
                }
            }
        }
        rule.mainClock.advanceTimeBy(SETTLE_MS)
        rule.onRoot().captureRoboImage("src/desktopTest/snapshots/$file")
    }

    @Test
    fun dynamicIslandStatesSheet() = capture(false, "companion_dynamic_island_states.png") {
        Column(
            modifier = Modifier.fillMaxWidth(),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(ItemSpacing),
        ) {
            DynamicIslandPill(
                state = CompanionUiState.Idle(unreadCount = 2),
                onOpenLink = {},
                onOpenApp = {},
            )
            DynamicIslandPill(
                state = CompanionUiState.Working(
                    agentType = "research",
                    phase = "calling_tool",
                    unreadCount = 0,
                ),
                onOpenLink = {},
                onOpenApp = {},
            )
            DynamicIslandPill(
                state = CompanionUiState.Peeking(
                    card = CompanionCard.Reply(
                        sessionId = "s-1",
                        preview = "Your 3 PM design sync starts in 10 minutes. Want me to pull up the agenda?",
                        agentType = "general",
                    ),
                    unreadCount = 1,
                ),
                onOpenLink = {},
                onOpenApp = {},
            )
            DynamicIslandPill(
                state = CompanionUiState.Expanded(
                    card = CompanionCard.Reply(
                        sessionId = "s-1",
                        preview = "Done — moved to 3:15 PM and notified the team.",
                        agentType = "general",
                    ),
                    working = CompanionSignal.Working(agentType = "general", phase = "writing_reply"),
                    unreadCount = 0,
                ),
                onOpenLink = {},
                onOpenApp = {},
                overview = busy,
                onAsk = { _, _ -> },
            )
        }
    }

    @Test
    fun dynamicIslandAnswersInPlace() = capture(false, "companion_dynamic_island_conversation.png") {
        DynamicIslandPill(
            state = CompanionUiState.Expanded(card = null),
            onOpenLink = {},
            onOpenApp = {},
            notchMode = true,
            overview = busy.copy(conversation = asked),
            onAsk = { _, _ -> },
        )
    }

    @Test
    fun messengerBubbleStatesSheet() = capture(false, "companion_messenger_bubble_states.png") {
        Column(
            modifier = Modifier.fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(SectionSpacing),
        ) {
            MessengerBubble(
                state = CompanionUiState.Peeking(
                    card = CompanionCard.Reply(
                        sessionId = "s-2",
                        preview = "CI finished green on PR #58.",
                        agentType = "code",
                    ),
                    unreadCount = 3,
                ),
                onTapHead = {},
                onOpenLink = {},
                onOpenApp = {},
                dockedRight = true,
            )
            MessengerBubble(
                state = CompanionUiState.Expanded(
                    card = CompanionCard.Reply(
                        sessionId = "s-2",
                        preview = "CI finished green on PR #58. Ready to merge whenever you are.",
                        agentType = "code",
                    ),
                    unreadCount = 1,
                ),
                onTapHead = {},
                onOpenLink = {},
                onOpenApp = {},
                onDismiss = {},
                overview = busy,
            )
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(ItemSpacing, Alignment.CenterHorizontally),
            ) {
                BubbleDismissTarget(captured = false)
                BubbleDismissTarget(captured = true)
            }
        }
    }

    // Docked bottom-left with no room below: the panel opens above, shorter, and the head stays at the bottom.
    @Test
    fun messengerBubbleOpensAboveSheet() = capture(false, "companion_messenger_bubble_opens_above.png") {
        MessengerBubble(
            state = CompanionUiState.Expanded(
                card = CompanionCard.Reply(
                    sessionId = "s-3",
                    preview = "Invoice for Budi Santoso, Rp 249.000, is ready to send.",
                    agentType = "money",
                ),
            ),
            onTapHead = {},
            onOpenLink = {},
            onOpenApp = {},
            onDismiss = {},
            overview = busy,
            dockedRight = false,
            opensUp = true,
            panelMaxHeight = OpensAboveHeight,
        )
    }
}

private val OpensAboveHeight = 320.dp
