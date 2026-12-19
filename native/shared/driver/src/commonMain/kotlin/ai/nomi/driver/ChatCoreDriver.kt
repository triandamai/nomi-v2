package ai.nomi.driver

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flow
import kotlin.concurrent.atomics.AtomicLong
import kotlin.concurrent.atomics.ExperimentalAtomicApi
import kotlin.time.Clock

@OptIn(ExperimentalAtomicApi::class)
private val commandSequence = AtomicLong(1L)

@OptIn(ExperimentalAtomicApi::class)
fun newCommandId(): String {
    val now = Clock.System.now().toEpochMilliseconds()
    val seq = commandSequence.fetchAndAdd(1L)
    return "cmd-$now-$seq"
}

interface ChatCoreDriver {
    suspend fun start()
    suspend fun shutdown()
    suspend fun execute(
        command: CoreCommand,
        expectedAccountId: String? = null,
        commandId: String = newCommandId(),
    ): CommandOutcome

    suspend fun getSnapshot(query: SnapshotQuery): SnapshotResponse
    fun observeEvents(afterSeq: Long? = null, bufferCapacity: Int = 128): Flow<EventStreamItem>
    fun observeLive(filter: LiveFilter = LiveFilter(), bufferCapacity: Int = 128): Flow<LiveNotification>
    fun deviceId(): String
    fun setAppForeground(foreground: Boolean)
    fun engineVersion(): String
}

/**
 * Race-free snapshot observation: reads the authoritative snapshot, emits it, then subscribes to
 * committed domain events starting at `afterSeq = initial.asOfSeq` so any concurrent transition is
 * deterministically replayed from the broker/SQLite journal or triggers [EventStreamItem.GapDetected]
 * followed by a fresh snapshot refetch.
 */
fun <T> ChatCoreDriver.observeSnapshot(
    query: SnapshotQuery,
    extract: (SnapshotData) -> T?,
    shouldRefresh: (DomainEventEnvelope) -> Boolean,
): Flow<T> = flow {
    val initial = getSnapshot(query)
    var lastSeq = initial.asOfSeq
    extract(initial.data)?.let { emit(it) }

    observeEvents(afterSeq = lastSeq).collect { item ->
        when (item) {
            is EventStreamItem.Event -> {
                val env = item.envelope
                if (env.seq > lastSeq && shouldRefresh(env)) {
                    val refreshed = getSnapshot(query)
                    lastSeq = maxOf(refreshed.asOfSeq, env.seq)
                    extract(refreshed.data)?.let { emit(it) }
                } else if (env.seq > lastSeq) {
                    lastSeq = env.seq
                }
            }
            is EventStreamItem.GapDetected -> {
                val refreshed = getSnapshot(query)
                lastSeq = refreshed.asOfSeq
                extract(refreshed.data)?.let { emit(it) }
            }
        }
    }
}

suspend fun ChatCoreDriver.snapshotApplication(): ApplicationSnapshot =
    (getSnapshot(SnapshotQuery.Application).data as SnapshotData.Application).value

suspend fun ChatCoreDriver.snapshotAccount(): AccountSnapshot =
    (getSnapshot(SnapshotQuery.Account).data as SnapshotData.Account).value

suspend fun ChatCoreDriver.snapshotAuthFlow(): AuthFlowSnapshot =
    (getSnapshot(SnapshotQuery.AuthFlow).data as SnapshotData.AuthFlow).value

suspend fun ChatCoreDriver.snapshotChats(
    filter: SessionQueryFilter = SessionQueryFilter.All,
    query: String? = null,
): ChatsSnapshot =
    (getSnapshot(SnapshotQuery.Chats(filter, query)).data as SnapshotData.Chats).value

suspend fun ChatCoreDriver.snapshotChat(sessionId: String, limit: Int? = null): ChatSnapshot =
    (getSnapshot(SnapshotQuery.Chat(sessionId, limit)).data as SnapshotData.Chat).value

suspend fun ChatCoreDriver.snapshotNotifications(
    filter: NotificationFilter = NotificationFilter.All,
    limit: Int? = null,
): NotificationsSnapshot =
    (getSnapshot(SnapshotQuery.Notifications(filter, limit)).data as SnapshotData.Notifications).value

suspend fun ChatCoreDriver.snapshotHome(): HomeSnapshot =
    (getSnapshot(SnapshotQuery.Home).data as SnapshotData.Home).value

suspend fun ChatCoreDriver.snapshotMoney(month: String): MoneySnapshot =
    (getSnapshot(SnapshotQuery.Money(month)).data as SnapshotData.Money).value

suspend fun ChatCoreDriver.snapshotReminders(): RemindersSnapshot =
    (getSnapshot(SnapshotQuery.Reminders).data as SnapshotData.Reminders).value

suspend fun ChatCoreDriver.snapshotMemories(
    query: String? = null,
    sort: MemorySort = MemorySort.Newest,
): MemoriesSnapshot =
    (getSnapshot(SnapshotQuery.Memories(query, sort)).data as SnapshotData.Memories).value

suspend fun ChatCoreDriver.snapshotConnections(query: String? = null): ConnectionsSnapshot =
    (getSnapshot(SnapshotQuery.Connections(query)).data as SnapshotData.Connections).value

suspend fun ChatCoreDriver.snapshotModels(): ModelsSnapshot =
    (getSnapshot(SnapshotQuery.Models).data as SnapshotData.Models).value

suspend fun ChatCoreDriver.snapshotPlan(): PlanSnapshot =
    (getSnapshot(SnapshotQuery.Plan).data as SnapshotData.Plan).value

suspend fun ChatCoreDriver.snapshotProjects(query: String? = null): ProjectsSnapshot =
    (getSnapshot(SnapshotQuery.Projects(query)).data as SnapshotData.Projects).value

suspend fun ChatCoreDriver.snapshotProjectWorkspace(projectId: String): ProjectWorkspaceSnapshot =
    (getSnapshot(SnapshotQuery.ProjectWorkspace(projectId)).data as SnapshotData.ProjectWorkspace).value

suspend fun ChatCoreDriver.snapshotProjectTools(
    projectId: String,
    trafficRange: TrafficRange = TrafficRange.Day,
): ProjectToolsSnapshot =
    (getSnapshot(SnapshotQuery.ProjectTools(projectId, trafficRange)).data as SnapshotData.ProjectTools).value

suspend fun ChatCoreDriver.snapshotAttachments(scope: String): List<StagedAttachment> =
    (getSnapshot(SnapshotQuery.Attachments(scope)).data as SnapshotData.Attachments).value
