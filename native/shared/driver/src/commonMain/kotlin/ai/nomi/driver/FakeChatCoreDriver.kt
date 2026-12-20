package ai.nomi.driver

import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlin.time.Clock

/**
 * In-memory [ChatCoreDriver] test double for Compose-free ViewModel and app-shell unit tests.
 */
class FakeChatCoreDriver(
    private val fakeDeviceId: String = "fake-device-1",
    private val fakeVersion: String = "0.1.0-fake",
) : ChatCoreDriver {
    private val mutex = Mutex()
    private val eventsFlow = MutableSharedFlow<EventStreamItem>(
        extraBufferCapacity = 256,
        onBufferOverflow = BufferOverflow.DROP_OLDEST,
    )
    private val liveFlow = MutableSharedFlow<LiveNotification>(
        extraBufferCapacity = 256,
        onBufferOverflow = BufferOverflow.DROP_OLDEST,
    )

    private var seq = 0L
    private var nextFailure: CoreDriverException? = null
    private val recorded = mutableListOf<CoreCommand>()
    private val handlers = mutableListOf<suspend (CoreCommand) -> CommandResultData?>()
    private var snapshotProvider: suspend (SnapshotQuery, Long) -> SnapshotData = { query, latestSeq ->
        defaultSnapshot(query, latestSeq)
    }

    var started: Boolean = false
        private set
    var shutDown: Boolean = false
        private set
    var foreground: Boolean = true
        private set

    val executedCommands: List<CoreCommand>
        get() = recorded.toList()

    fun clearRecordedCommands() {
        recorded.clear()
    }

    fun onCommand(handler: suspend (CoreCommand) -> CommandResultData?) {
        handlers.add(0, handler)
    }

    fun setSnapshotProvider(provider: suspend (SnapshotQuery, Long) -> SnapshotData) {
        snapshotProvider = provider
    }

    fun failNextCommand(error: CoreError, retryable: Boolean = false) {
        nextFailure = CoreDriverException(error, retryable)
    }

    override suspend fun start() {
        mutex.withLock {
            started = true
            shutDown = false
        }
    }

    override suspend fun shutdown() {
        mutex.withLock {
            shutDown = true
        }
    }

    override suspend fun execute(
        command: CoreCommand,
        expectedAccountId: String?,
        commandId: String,
    ): CommandOutcome {
        val failure = mutex.withLock {
            if (shutDown) {
                return@withLock CoreDriverException(
                    CoreError.EngineLifecycleError(EngineLifecycleState.ShutDown, "The app is shutting down."),
                )
            }
            nextFailure.also { nextFailure = null }
        }
        if (failure != null) throw failure

        val handlerCopy = mutex.withLock {
            recorded += command
            handlers.toList()
        }
        var result: CommandResultData = CommandResultData.Accepted
        for (handler in handlerCopy) {
            val handled = handler(command)
            if (handled != null) {
                result = handled
                break
            }
        }
        val currentSeq = mutex.withLock { seq }
        return CommandOutcome(
            commandId = commandId,
            committedSeq = currentSeq,
            result = result,
        )
    }

    override suspend fun getSnapshot(query: SnapshotQuery): SnapshotResponse {
        val currentSeq = mutex.withLock { seq }
        val data = snapshotProvider(query, currentSeq)
        return SnapshotResponse(
            asOfSeq = currentSeq,
            capturedAtMs = Clock.System.now().toEpochMilliseconds(),
            data = data,
        )
    }

    override fun observeEvents(afterSeq: Long?, bufferCapacity: Int): Flow<EventStreamItem> = eventsFlow

    override fun observeLive(filter: LiveFilter, bufferCapacity: Int): Flow<LiveNotification> =
        liveFlow.filter { notif ->
            when (notif) {
                is LiveNotification.Log -> filter.includeLogs
                is LiveNotification.TransportPayload -> filter.includeTransport
                is LiveNotification.ChatDelta -> filter.sessionId == null || filter.sessionId.equals(notif.sessionId, ignoreCase = true)
                is LiveNotification.ChatThinkingDelta -> filter.sessionId == null || filter.sessionId.equals(notif.sessionId, ignoreCase = true)
                is LiveNotification.ChatPhase -> filter.sessionId == null || filter.sessionId.equals(notif.sessionId, ignoreCase = true)
                is LiveNotification.ChatDraftReset -> filter.sessionId == null || filter.sessionId.equals(notif.sessionId, ignoreCase = true)
                is LiveNotification.ConnectionChanged,
                is LiveNotification.CompanionCueChanged,
                -> true
            }
        }

    override fun deviceId(): String = fakeDeviceId

    override fun setAppForeground(foreground: Boolean) {
        this.foreground = foreground
    }

    override fun engineVersion(): String = fakeVersion

    suspend fun emitEvent(
        type: DomainEventType,
        payload: DomainEvent,
        accountId: String? = null,
        orgId: String? = null,
        correlationCommandId: String? = null,
    ): DomainEventEnvelope {
        val next = mutex.withLock {
            seq += 1L
            seq
        }
        val envelope = DomainEventEnvelope(
            eventId = "fake-ev-$next",
            seq = next,
            timestampMs = Clock.System.now().toEpochMilliseconds(),
            eventType = type,
            accountId = accountId,
            orgId = orgId,
            correlationCommandId = correlationCommandId,
            payload = payload,
        )
        eventsFlow.emit(EventStreamItem.Event(envelope))
        return envelope
    }

    suspend fun emitGap(expectedAfterSeq: Long = 0L, earliestAvailableSeq: Long = seq, latestSeq: Long = seq) {
        eventsFlow.emit(
            EventStreamItem.GapDetected(
                expectedAfterSeq = expectedAfterSeq,
                earliestAvailableSeq = earliestAvailableSeq,
                latestSeq = latestSeq,
            ),
        )
    }

    suspend fun emitLive(notification: LiveNotification) {
        liveFlow.emit(notification)
    }

    private fun defaultSnapshot(query: SnapshotQuery, latestSeq: Long): SnapshotData = when (query) {
        SnapshotQuery.Application -> SnapshotData.Application(
            ApplicationSnapshot(
                engineState = if (started && !shutDown) EngineState.Running else EngineState.Created,
                latestSeq = latestSeq,
            ),
        )
        SnapshotQuery.Account -> SnapshotData.Account(AccountSnapshot())
        SnapshotQuery.AuthFlow -> SnapshotData.AuthFlow(AuthFlowSnapshot())
        is SnapshotQuery.Chats -> SnapshotData.Chats(ChatsSnapshot(filter = query.filter))
        is SnapshotQuery.Chat -> SnapshotData.Chat(ChatSnapshot(sessionId = query.sessionId))
        is SnapshotQuery.MessagesPage -> SnapshotData.MessagesPage(MessagePageSnapshot(sessionId = query.sessionId))
        SnapshotQuery.Connection -> SnapshotData.Connection(ConnectionSnapshot())
        is SnapshotQuery.Notifications -> SnapshotData.Notifications(NotificationsSnapshot(filter = query.filter))
        SnapshotQuery.NotificationCounts -> SnapshotData.NotificationCounts(NotificationCountsSnapshot())
        SnapshotQuery.Home -> SnapshotData.Home(HomeSnapshot())
        is SnapshotQuery.Money -> SnapshotData.Money(MoneySnapshot(month = query.month))
        SnapshotQuery.Reminders -> SnapshotData.Reminders(RemindersSnapshot())
        is SnapshotQuery.Memories -> SnapshotData.Memories(MemoriesSnapshot(query = query.query, sort = query.sort))
        is SnapshotQuery.Connections -> SnapshotData.Connections(ConnectionsSnapshot(query = query.query.orEmpty()))
        SnapshotQuery.Models -> SnapshotData.Models(ModelsSnapshot())
        SnapshotQuery.Plan -> SnapshotData.Plan(PlanSnapshot())
        is SnapshotQuery.Projects -> SnapshotData.Projects(ProjectsSnapshot(query = query.query.orEmpty()))
        is SnapshotQuery.ProjectWorkspace -> SnapshotData.ProjectWorkspace(ProjectWorkspaceSnapshot(projectId = query.projectId))
        is SnapshotQuery.ProjectTools -> SnapshotData.ProjectTools(ProjectToolsSnapshot(projectId = query.projectId, trafficRange = query.trafficRange))
        is SnapshotQuery.Attachments -> SnapshotData.Attachments(emptyList())
    }
}
