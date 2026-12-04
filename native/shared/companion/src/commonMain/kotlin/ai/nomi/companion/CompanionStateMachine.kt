package ai.nomi.companion

import androidx.compose.runtime.Composable
import ai.nomi.data.CompanionSignal
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import ai.nomi.companion.resources.Res
import ai.nomi.companion.resources.card_chat_done
import ai.nomi.companion.resources.card_chat_stopped
import ai.nomi.companion.resources.card_done_body
import ai.nomi.companion.resources.card_failed_body
import ai.nomi.companion.resources.card_needs_input
import ai.nomi.companion.resources.card_new_reply
import ai.nomi.companion.resources.card_tap_to_read
import ai.nomi.companion.resources.card_wait_answer
import ai.nomi.companion.resources.card_wait_approval
import ai.nomi.companion.resources.card_wait_connect
import ai.nomi.companion.resources.phase_thinking
import ai.nomi.companion.resources.phase_tool
import ai.nomi.companion.resources.phase_writing
import ai.nomi.designsystem.i18n.UiText
import ai.nomi.designsystem.i18n.uiText
import org.jetbrains.compose.resources.stringResource

const val PEEK_MS = 4_000L
const val COLLAPSE_DELAY_MS = 400L
private const val INITIAL_UNREAD = 0
private const val UNREAD_INCREMENT = 1

/** What an expanded or peeking companion card shows and where tapping "Open" navigates. */
sealed interface CompanionCard {
    val title: UiText
    val body: UiText
    val link: String
    val sessionId: String?
    val agentType: String?

    data class Reply(
        override val sessionId: String,
        val preview: String,
        override val agentType: String? = null,
    ) : CompanionCard {
        override val title: UiText = uiText(Res.string.card_new_reply)
        override val body: UiText = preview.ifBlank { null }?.let { UiText.Raw(it) } ?: uiText(Res.string.card_tap_to_read)
        override val link: String = "/chat/$sessionId"
    }

    data class Notice(
        val heading: String,
        val text: String,
        val rawLink: String?,
    ) : CompanionCard {
        override val title: UiText = UiText.Raw(heading)
        override val body: UiText = UiText.Raw(text)
        override val link: String = rawLink?.takeIf { it.isNotBlank() } ?: "/notifications"
        override val sessionId: String? = null
        override val agentType: String? = null
    }

    data class Activity(
        override val sessionId: String,
        override val title: UiText,
        override val body: UiText,
        val isError: Boolean = false,
    ) : CompanionCard {
        override val link: String = "/chat/$sessionId"
        override val agentType: String? = null
    }
}

/** Visual state shared by the desktop Dynamic Island and the Android/in-app Messenger chat-head bubble. */
sealed interface CompanionUiState {
    data object Snoozed : CompanionUiState
    data class Idle(val unreadCount: Int = INITIAL_UNREAD) : CompanionUiState
    data class Working(val agentType: String, val phase: String, val unreadCount: Int = INITIAL_UNREAD) : CompanionUiState
    data class Peeking(val card: CompanionCard, val unreadCount: Int = INITIAL_UNREAD) : CompanionUiState
    data class Expanded(
        val card: CompanionCard?,
        val working: CompanionSignal.Working? = null,
        val unreadCount: Int = INITIAL_UNREAD,
    ) : CompanionUiState
}

/** Human-readable label for a backend agent phase slug. */
@Composable
fun formatAgentPhase(phase: String): String = when (phase) {
    "thinking" -> stringResource(Res.string.phase_thinking)
    "calling_tool", "using_tool" -> stringResource(Res.string.phase_tool)
    "writing", "writing_reply" -> stringResource(Res.string.phase_writing)
    else -> phase.replace('_', ' ').replaceFirstChar { it.uppercase() }
}

/**
 * Pure state machine driving both the desktop Dynamic Island and the Android Messenger-style chat head.
 *
 * - Collects [companionState] (`Working` / `Idle`) and [companionSignals] (`NewReply`, `Notification`, `NeedsYou`,
 *   `ChatDone`, `ChatFailed`).
 * - Peeks for [peekDurationMs] when a signal arrives while collapsed, then settles into [CompanionUiState.Idle] (or
 *   [CompanionUiState.Working]) with an incremented unread badge.
 * - Hovering (desktop) or tapping open (mobile) expands immediately, cancels any pending peek/collapse timer, and
 *   keeps the surface expanded even if a new reply arrives mid-hover (the card swaps in place).
 */
class CompanionStateMachine(
    private val scope: CoroutineScope,
    companionState: Flow<CompanionSignal>,
    companionSignals: Flow<CompanionSignal>,
    private val peekDurationMs: Long = PEEK_MS,
    private val collapseDelayMs: Long = COLLAPSE_DELAY_MS,
) {
    private val mutableState = MutableStateFlow<CompanionUiState>(CompanionUiState.Idle())
    val state: StateFlow<CompanionUiState> = mutableState.asStateFlow()

    private var currentWorking: CompanionSignal.Working? = null
    private var lastCard: CompanionCard? = null
    private var unreadCount: Int = INITIAL_UNREAD
    private var hovered: Boolean = false
    private var pinnedOpen: Boolean = false
    private var snoozed: Boolean = false
    private var timerJob: Job? = null

    init {
        scope.launch {
            companionState.collect { signal ->
                currentWorking = signal as? CompanionSignal.Working
                if (snoozed) return@collect
                when (val cur = mutableState.value) {
                    is CompanionUiState.Expanded -> {
                        mutableState.value = cur.copy(working = currentWorking)
                    }
                    is CompanionUiState.Peeking -> Unit
                    else -> settleCollapsed()
                }
            }
        }
        scope.launch {
            companionSignals.collect { signal ->
                val card = signal.toCard() ?: return@collect
                lastCard = card
                if (snoozed) return@collect
                if (hovered || pinnedOpen || mutableState.value is CompanionUiState.Expanded) {
                    timerJob?.cancel()
                    unreadCount = INITIAL_UNREAD
                    mutableState.value = CompanionUiState.Expanded(
                        card = card,
                        working = currentWorking,
                        unreadCount = INITIAL_UNREAD,
                    )
                } else {
                    unreadCount += UNREAD_INCREMENT
                    mutableState.value = CompanionUiState.Peeking(card = card, unreadCount = unreadCount)
                    timerJob?.cancel()
                    timerJob = scope.launch {
                        delay(peekDurationMs)
                        if (!hovered && !pinnedOpen && !snoozed) {
                            settleCollapsed()
                        }
                    }
                }
            }
        }
    }

    /** Called by the desktop island when the cursor enters or leaves the pill's hit rect. */
    fun setHovered(isHovered: Boolean) {
        if (hovered == isHovered) return
        hovered = isHovered
        if (snoozed) return
        timerJob?.cancel()
        if (isHovered) {
            unreadCount = INITIAL_UNREAD
            mutableState.value = CompanionUiState.Expanded(
                card = lastCard,
                working = currentWorking,
                unreadCount = INITIAL_UNREAD,
            )
        } else if (!pinnedOpen) {
            timerJob = scope.launch {
                delay(collapseDelayMs)
                if (!hovered && !pinnedOpen && !snoozed) {
                    settleCollapsed()
                }
            }
        }
    }

    /** Called by the touch bubble (or island click) to toggle the expanded quick-chat card. */
    fun toggleExpanded() {
        if (snoozed) return
        timerJob?.cancel()
        if (mutableState.value is CompanionUiState.Expanded) {
            pinnedOpen = false
            hovered = false
            settleCollapsed()
        } else {
            pinnedOpen = true
            unreadCount = INITIAL_UNREAD
            mutableState.value = CompanionUiState.Expanded(
                card = lastCard,
                working = currentWorking,
                unreadCount = INITIAL_UNREAD,
            )
        }
    }

    /** Collapses an expanded or peeking companion immediately. */
    fun collapse() {
        timerJob?.cancel()
        pinnedOpen = false
        hovered = false
        if (!snoozed) settleCollapsed()
    }

    /** Pauses or resumes the companion surface ("Pause island" in tray / Settings toggle). */
    fun setSnoozed(isSnoozed: Boolean) {
        if (snoozed == isSnoozed) return
        snoozed = isSnoozed
        timerJob?.cancel()
        if (isSnoozed) {
            hovered = false
            pinnedOpen = false
            mutableState.value = CompanionUiState.Snoozed
        } else {
            settleCollapsed()
        }
    }

    fun clearUnread() {
        unreadCount = INITIAL_UNREAD
        when (val cur = mutableState.value) {
            is CompanionUiState.Idle -> mutableState.value = cur.copy(unreadCount = INITIAL_UNREAD)
            is CompanionUiState.Working -> mutableState.value = cur.copy(unreadCount = INITIAL_UNREAD)
            is CompanionUiState.Peeking -> mutableState.value = cur.copy(unreadCount = INITIAL_UNREAD)
            is CompanionUiState.Expanded -> mutableState.value = cur.copy(unreadCount = INITIAL_UNREAD)
            CompanionUiState.Snoozed -> Unit
        }
    }

    private fun settleCollapsed() {
        val working = currentWorking
        mutableState.value = if (working != null) {
            CompanionUiState.Working(working.agentType, working.phase, unreadCount = unreadCount)
        } else {
            CompanionUiState.Idle(unreadCount = unreadCount)
        }
    }
}

private fun CompanionSignal.toCard(): CompanionCard? = when (this) {
    is CompanionSignal.NewReply -> CompanionCard.Reply(sessionId = sessionId, preview = preview, agentType = agentType)
    is CompanionSignal.Notification -> CompanionCard.Notice(heading = title, text = body, rawLink = link)
    is CompanionSignal.NeedsYou -> CompanionCard.Activity(
        sessionId = sessionId,
        title = title?.takeIf { it.isNotBlank() }?.let { UiText.Raw(it) } ?: uiText(Res.string.card_needs_input),
        body = when (waiting) {
            "approval" -> uiText(Res.string.card_wait_approval)
            "connect" -> uiText(Res.string.card_wait_connect)
            else -> uiText(Res.string.card_wait_answer)
        },
    )
    is CompanionSignal.ChatDone -> CompanionCard.Activity(
        sessionId = sessionId,
        title = title?.takeIf { it.isNotBlank() }?.let { UiText.Raw(it) } ?: uiText(Res.string.card_chat_done),
        body = uiText(Res.string.card_done_body),
    )
    is CompanionSignal.ChatFailed -> CompanionCard.Activity(
        sessionId = sessionId,
        title = title?.takeIf { it.isNotBlank() }?.let { UiText.Raw(it) } ?: uiText(Res.string.card_chat_stopped),
        body = uiText(Res.string.card_failed_body),
        isError = true,
    )
    is CompanionSignal.Working, CompanionSignal.Idle -> null
}
