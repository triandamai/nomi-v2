package ai.nomi.data

import ai.nomi.driver.AccountSnapshot
import ai.nomi.driver.ApplicationSnapshot
import ai.nomi.driver.AuthStep
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CompanionCue
import ai.nomi.driver.ConnectionSnapshot
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.DeviceDescriptor
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.LiveFilter
import ai.nomi.driver.LiveNotification
import ai.nomi.driver.NotificationFilter
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.SyncScope
import ai.nomi.driver.observeSnapshot
import ai.nomi.driver.snapshotNotifications
import ai.nomi.driver.toWire
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

private const val COMPANION_SIGNAL_BUFFER = 32
private val DEFAULT_PINS = listOf("money", "reminders", "memory", "notifications")

class AppStateStore(
    private val scope: CoroutineScope,
    private val driver: ChatCoreDriver,
    private val device: DeviceDescriptor,
    private val log: (String) -> Unit = {},
) {
    private val bootMutex = Mutex()
    private var bootstrapped = false
    private var appJob: Job? = null
    private var liveJob: Job? = null
    private var notifyJob: Job? = null

    private val mutableRestored = MutableStateFlow(false)
    val restored: StateFlow<Boolean> = mutableRestored.asStateFlow()

    private val mutableApplication = MutableStateFlow(ApplicationSnapshot())
    val application: StateFlow<ApplicationSnapshot> = mutableApplication.asStateFlow()

    private val mutableConnection = MutableStateFlow(ConnectionSnapshot())
    val connection: StateFlow<ConnectionSnapshot> = mutableConnection.asStateFlow()

    private val mutableCompanionState = MutableStateFlow<CompanionSignal>(CompanionSignal.Idle)
    val companionState: StateFlow<CompanionSignal> = mutableCompanionState.asStateFlow()

    private val mutableCompanionSignals = MutableSharedFlow<CompanionSignal>(
        extraBufferCapacity = COMPANION_SIGNAL_BUFFER,
        onBufferOverflow = BufferOverflow.DROP_OLDEST,
    )
    val companionSignals: SharedFlow<CompanionSignal> = mutableCompanionSignals.asSharedFlow()

    val signedIn: StateFlow<Boolean> = application
        .map { it.authFlow.step == AuthStep.SignedIn || it.account.userId != null }
        .stateIn(scope, SharingStarted.Eagerly, false)

    val account: StateFlow<AccountSnapshot> = application
        .map { it.account }
        .stateIn(scope, SharingStarted.Eagerly, AccountSnapshot())

    val preferences: StateFlow<PreferencesDto> = application
        .map { it.account.toPreferencesDto() }
        .stateIn(scope, SharingStarted.Eagerly, PreferencesDto())

    val theme: StateFlow<String> = preferences
        .map { it.theme }
        .stateIn(scope, SharingStarted.Eagerly, THEME_SYSTEM)

    val accentColor: StateFlow<String> = preferences
        .map { it.accentColor }
        .stateIn(scope, SharingStarted.Eagerly, DEFAULT_ACCENT_COLOR)

    val homeLayout: StateFlow<String> = preferences
        .map { it.homeLayout ?: "stage" }
        .stateIn(scope, SharingStarted.Eagerly, "stage")

    val drawerPins: StateFlow<List<String>> = preferences
        .map { it.drawerPins ?: DEFAULT_PINS }
        .stateIn(scope, SharingStarted.Eagerly, DEFAULT_PINS)

    val drawerRecents: StateFlow<Boolean> = preferences
        .map { it.drawerRecents }
        .stateIn(scope, SharingStarted.Eagerly, true)

    val drawerRecentsLimit: StateFlow<Int> = preferences
        .map { it.drawerRecentsLimit }
        .stateIn(scope, SharingStarted.Eagerly, 10)

    val timezone: StateFlow<String> = preferences
        .map { it.timezone }
        .stateIn(scope, SharingStarted.Eagerly, "UTC")

    val language: StateFlow<String> = preferences
        .map { it.language }
        .stateIn(scope, SharingStarted.Eagerly, "en")

    val profile: StateFlow<ProfileDto?> = application
        .map { it.account.toProfileDto() }
        .stateIn(scope, SharingStarted.Eagerly, null)

    val usageBrief: StateFlow<UsageBriefDto?> = application
        .map { it.account.toUsageBriefDto() }
        .stateIn(scope, SharingStarted.Eagerly, null)

    val unreadNotifications: StateFlow<Int> = application
        .map { it.notificationCounts.unread.toInt() }
        .stateIn(scope, SharingStarted.Eagerly, 0)

    fun paletteKey(accent: String = accentColor.value): String = paletteKeyForAccent(accent)

    suspend fun bootstrap() = bootMutex.withLock {
        if (bootstrapped) return@withLock
        bootstrapped = true
        try {
            driver.start()
            runLogged("register device") {
                driver.execute(CoreCommand.RegisterDevice(device.toWire()))
            }
            runLogged("restore session") {
                driver.execute(CoreCommand.RestoreSession)
            }
            startObservers()
        } catch (e: CancellationException) {
            bootstrapped = false
            throw e
        } catch (e: Exception) {
            log("appState: bootstrap failed: ${e.message}")
        } finally {
            mutableRestored.value = true
        }
    }

    private fun startObservers() {
        appJob?.cancel()
        appJob = scope.launch {
            try {
                driver.observeSnapshot(
                    query = SnapshotQuery.Application,
                    extract = { (it as? SnapshotData.Application)?.value },
                    shouldRefresh = { env ->
                        when (val payload = env.payload) {
                            is DomainEvent.EngineStateChanged,
                            is DomainEvent.UserAuthenticated,
                            is DomainEvent.UserLoggedOut,
                            is DomainEvent.AccountChanged,
                            is DomainEvent.WorkspaceChanged,
                            is DomainEvent.AuthFlowUpdated,
                            is DomainEvent.NotificationsUpdated,
                            is DomainEvent.PreferencesUpdated,
                            is DomainEvent.ProfileUpdated,
                            -> true
                            is DomainEvent.SynchronizationCompleted ->
                                payload.scope in setOf("all", "profile", "usage", "workspaces", "notifications")
                            else -> false
                        }
                    },
                ).collect { snap ->
                    mutableApplication.value = snap
                    mutableConnection.value = snap.connection
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                log("appState: application observer ended: ${e.message}")
            }
        }

        liveJob?.cancel()
        liveJob = scope.launch {
            try {
                driver.observeLive(LiveFilter()).collect { notif ->
                    when (notif) {
                        is LiveNotification.ConnectionChanged -> {
                            mutableConnection.update { current ->
                                current.copy(
                                    status = notif.status,
                                    reconnectAttempt = notif.attempt,
                                    lastError = notif.lastError,
                                )
                            }
                        }
                        is LiveNotification.CompanionCueChanged -> handleCue(notif.cue)
                        else -> Unit
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                log("appState: live observer ended: ${e.message}")
            }
        }

        notifyJob?.cancel()
        notifyJob = scope.launch {
            try {
                driver.observeEvents().collect { item ->
                    val event = (item as? ai.nomi.driver.EventStreamItem.Event)?.envelope?.payload ?: return@collect
                    if (event is DomainEvent.NotificationCreated) {
                        val snap = runCatching {
                            driver.snapshotNotifications(NotificationFilter.All, limit = 1)
                        }.getOrNull()
                        val latest = snap?.toItems()?.firstOrNull() ?: return@collect
                        mutableCompanionSignals.tryEmit(
                            CompanionSignal.Notification(
                                title = latest.title,
                                body = latest.body,
                                link = latest.link,
                            ),
                        )
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                log("appState: notification observer ended: ${e.message}")
            }
        }
    }

    private fun handleCue(cue: CompanionCue) {
        when (cue) {
            CompanionCue.Idle -> mutableCompanionState.value = CompanionSignal.Idle
            is CompanionCue.Working -> {
                mutableCompanionState.value = CompanionSignal.Working(
                    agentType = cue.agent ?: "nomi",
                    phase = cue.activity,
                )
            }
            is CompanionCue.ApprovalNeeded -> {
                mutableCompanionSignals.tryEmit(
                    CompanionSignal.NeedsYou(
                        sessionId = cue.sessionId,
                        title = cue.title,
                        waiting = "approval",
                    ),
                )
            }
            is CompanionCue.Done -> {
                mutableCompanionSignals.tryEmit(
                    CompanionSignal.ChatDone(
                        sessionId = cue.sessionId,
                        title = cue.title,
                    ),
                )
            }
            is CompanionCue.Error -> {
                mutableCompanionSignals.tryEmit(
                    CompanionSignal.ChatFailed(
                        sessionId = cue.sessionId,
                        title = cue.message,
                    ),
                )
            }
        }
    }

    fun signOut() {
        scope.launch {
            runLogged("logout") { driver.execute(CoreCommand.Logout) }
        }
    }

    fun retryConnection() {
        scope.launch {
            runLogged("retry connection") {
                driver.execute(CoreCommand.SetNetworkAvailable(true))
                driver.execute(CoreCommand.Refresh(SyncScope.All))
            }
        }
    }

    fun setAppForeground(foreground: Boolean) {
        driver.setAppForeground(foreground)
    }

    suspend fun refreshAccount() {
        runLogged("refresh profile") { driver.execute(CoreCommand.Refresh(SyncScope.Profile)) }
        runLogged("refresh usage") { driver.execute(CoreCommand.Refresh(SyncScope.Usage)) }
    }

    private suspend fun runLogged(what: String, block: suspend () -> Unit) {
        try {
            block()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            log("appState: $what failed: ${e.message}")
        }
    }
}
