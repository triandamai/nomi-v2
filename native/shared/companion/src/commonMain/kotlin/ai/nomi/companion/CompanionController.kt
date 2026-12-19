package ai.nomi.companion

import ai.nomi.data.AgentActivity
import ai.nomi.data.AppStateStore
import ai.nomi.data.CompanionPreferences
import ai.nomi.data.Session
import ai.nomi.data.toActiveActivities
import ai.nomi.data.toChatState
import ai.nomi.data.toCrewList
import ai.nomi.data.toProjects
import ai.nomi.data.toSessions
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.SessionQueryFilter
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SyncScope
import ai.nomi.driver.observeSnapshot
import ai.nomi.driver.snapshotHome
import ai.nomi.driver.snapshotProjects
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

private const val NAV_BUFFER = 8
private const val CHAT_LINK_PREFIX = "/chat/"
private const val HOME_LINK = "/"

class CompanionController(
    private val scope: CoroutineScope,
    private val driver: ChatCoreDriver,
    appState: AppStateStore,
    private val preferences: CompanionPreferences,
    private val log: (String) -> Unit = {},
    soundPlayer: SoundPlayer = SilentSoundPlayer,
) {
    val sounds = CompanionSounds(soundPlayer, preferences.soundsEnabled)

    val stateMachine = CompanionStateMachine(
        scope = scope,
        companionState = appState.companionState,
        companionSignals = appState.companionSignals,
    )

    val uiState: StateFlow<CompanionUiState> = stateMachine.state

    val islandEnabled: StateFlow<Boolean> = preferences.islandEnabled
    val bubbleEnabled: StateFlow<Boolean> = preferences.bubbleEnabled

    private val mutableSnoozed = MutableStateFlow(false)
    val snoozed: StateFlow<Boolean> = mutableSnoozed.asStateFlow()

    private val mutableNavRequests = MutableSharedFlow<String>(
        extraBufferCapacity = NAV_BUFFER,
        onBufferOverflow = BufferOverflow.DROP_OLDEST,
    )

    val navigationRequests: SharedFlow<String> = mutableNavRequests.asSharedFlow()

    private val crewNames = MutableStateFlow<Map<String, String>>(emptyMap())
    private val projects = MutableStateFlow<List<CompanionProject>>(emptyList())
    private val conversationId = MutableStateFlow<String?>(null)

    private val chatsSnapshotFlow = appState.signedIn.let { signedIn ->
        @OptIn(ExperimentalCoroutinesApi::class)
        signedIn.flatMapLatest { isSignedIn ->
            if (!isSignedIn) {
                flowOf(emptyList<Session>() to emptyList<AgentActivity>())
            } else {
                driver.observeSnapshot(
                    query = SnapshotQuery.Chats(SessionQueryFilter.All),
                    extract = { (it as? SnapshotData.Chats)?.value },
                    shouldRefresh = { env ->
                        when (env.payload) {
                            is DomainEvent.ChatCreated,
                            is DomainEvent.ChatUpdated,
                            is DomainEvent.ChatDeleted,
                            is DomainEvent.MessageCreated,
                            is DomainEvent.MessageDeliveryChanged,
                            is DomainEvent.SynchronizationCompleted,
                            -> true
                            else -> false
                        }
                    },
                ).map { it.toSessions() to it.toActiveActivities() }
                    .catch { emit(emptyList<Session>() to emptyList<AgentActivity>()) }
            }
        }
    }

    @OptIn(ExperimentalCoroutinesApi::class)
    private val conversation: Flow<CompanionConversation?> = conversationId.flatMapLatest { id ->
        if (id == null) {
            flowOf(null)
        } else {
            driver.observeSnapshot(
                query = SnapshotQuery.Chat(id),
                extract = { (it as? SnapshotData.Chat)?.value },
                shouldRefresh = { env ->
                    when (val p = env.payload) {
                        is DomainEvent.MessageCreated -> p.sessionId == id
                        is DomainEvent.MessageUpdated -> p.sessionId == id
                        is DomainEvent.MessageDeleted -> p.sessionId == id
                        is DomainEvent.MessageDeliveryChanged -> p.sessionId == id
                        is DomainEvent.ChatTurnFailed -> p.sessionId == id
                        is DomainEvent.SynchronizationCompleted -> p.sessionId == null || p.sessionId == id
                        else -> false
                    }
                },
            ).map<ai.nomi.driver.ChatSnapshot, CompanionConversation?> { conversationOf(id, it.toChatState()) }
                .catch { emit(null) }
        }
    }

    val overview: StateFlow<CompanionOverview> = combine(
        chatsSnapshotFlow,
        crewNames,
        projects,
        conversation,
    ) { (all, working), roster, shortcuts, talk ->
        CompanionOverview(
            crew = crewAtWork(working, all, roster),
            chats = recentChats(all, working),
            projects = shortcuts.take(COMPANION_PROJECTS_SHOWN),
            conversation = talk,
        )
    }.stateIn(scope, SharingStarted.Eagerly, CompanionOverview())

    fun refreshOverview() {
        scope.launch {
            runLogged("crew roster") {
                driver.execute(CoreCommand.Refresh(SyncScope.Home))
                crewNames.value = driver.snapshotHome().toCrewList().associate { it.agentType to it.name }
            }
        }
        scope.launch {
            runLogged("projects") {
                driver.execute(CoreCommand.Refresh(SyncScope.Projects))
                projects.value = driver.snapshotProjects().toProjects()
                    .filter { it.sessionId.isNotBlank() }
                    .sortedByDescending { it.updatedAt }
                    .map { CompanionProject(it.id, it.sessionId, it.name, it.status) }
            }
        }
    }

    fun ask(text: String, sessionId: String? = null) {
        val question = text.trim()
        if (question.isEmpty()) return
        scope.launch {
            runLogged("ask") {
                val target = sessionId?.ifBlank { null }
                    ?: conversationId.value
                    ?: ((driver.execute(CoreCommand.CreateChat()).result as? CommandResultData.Created)?.id.orEmpty())
                if (target.isBlank()) return@runLogged
                follow(target)
                driver.execute(CoreCommand.SendMessage(sessionId = target, text = question))
            }
        }
    }

    fun newConversation() = follow(null)

    fun conversationLink(): String = conversationId.value?.let { "$CHAT_LINK_PREFIX$it" } ?: HOME_LINK

    fun openConversation() = openLink(conversationLink())

    private fun follow(sessionId: String?) {
        val previous = conversationId.value
        if (previous == sessionId) return
        conversationId.value = sessionId
        scope.launch {
            if (previous != null) {
                runLogged("unbind $previous") { driver.execute(CoreCommand.UnbindChat(previous)) }
            }
            if (sessionId != null) {
                runLogged("bind $sessionId") { driver.execute(CoreCommand.BindChat(sessionId)) }
            }
        }
    }

    private suspend fun runLogged(what: String, block: suspend () -> Unit) {
        try {
            block()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            log("companion: $what failed: $e")
        }
    }

    fun setIslandEnabled(enabled: Boolean) {
        preferences.setIslandEnabled(enabled)
    }

    fun setBubbleEnabled(enabled: Boolean) {
        preferences.setBubbleEnabled(enabled)
    }

    fun setSnoozed(snoozed: Boolean) {
        mutableSnoozed.value = snoozed
        stateMachine.setSnoozed(snoozed)
    }

    fun toggleSnoozed() {
        setSnoozed(!mutableSnoozed.value)
    }

    fun openLink(link: String) {
        stateMachine.collapse()
        mutableNavRequests.tryEmit(link)
    }

    fun openApp() {
        stateMachine.collapse()
        mutableNavRequests.tryEmit(HOME_LINK)
    }

    fun sendQuickReply(sessionId: String, text: String) = ask(text, sessionId)
}
