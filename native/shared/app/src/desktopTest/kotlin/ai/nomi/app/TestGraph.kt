package ai.nomi.app

import ai.nomi.app.di.appModules
import ai.nomi.data.ProfileDayDto
import ai.nomi.data.ProfileDto
import ai.nomi.data.ProfileStatsDto
import ai.nomi.data.ProjectDto
import ai.nomi.data.SnapshotJson
import ai.nomi.data.WorkspaceDto
import ai.nomi.driver.AccountSnapshot
import ai.nomi.driver.ApplicationSnapshot
import ai.nomi.driver.AuthErrorKind
import ai.nomi.driver.AuthFlowSnapshot
import ai.nomi.driver.AuthStep
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CommandResultData
import ai.nomi.driver.CoreCommand
import ai.nomi.driver.CoreDriverException
import ai.nomi.driver.CoreError
import ai.nomi.driver.DeviceDescriptor
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.DomainEventType
import ai.nomi.driver.FakeChatCoreDriver
import ai.nomi.driver.ProjectItemView
import ai.nomi.driver.ProjectsSnapshot
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.StagedAttachment
import ai.nomi.driver.StagedAttachmentState
import ai.nomi.network.ApiConfig
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.encodeToJsonElement
import org.koin.core.module.Module
import org.koin.dsl.module
import kotlin.time.Clock
import kotlin.time.Instant

const val RECORDED_CHAT = "s-recorded"
const val UNREACHABLE_BASE_URL = "http://127.0.0.1:9"
val PROFILE_NOW: Instant = Instant.parse("2026-11-26T02:00:00Z")

class BackendRecorder {
    val approvals = mutableListOf<Triple<String, Boolean, String?>>()
    var approvalFailure: CoreDriverException? = null
    val syncing = MutableStateFlow<Map<String, Int>>(emptyMap())
    val sent = mutableListOf<Pair<String, String>>()
    val sentAttachments = mutableListOf<List<String>>()
    var recordSends = false
}

class FakeHomeState {
    var displayName: String? = "Ana Lima"
    var username: String? = null
    var email: String = "ana@nomi.test"
    var joinedAt: String? = null
    var stats: ProfileStatsDto = ProfileStatsDto()
    var activity: List<ProfileDayDto> = emptyList()
    var failProfile = false
    val profileSaves = mutableListOf<Pair<String?, String?>>()
    var nextProfileSaveError: CoreDriverException? = null

    fun toProfileDto(): ProfileDto = ProfileDto(
        displayName = displayName,
        username = username,
        email = email,
        joinedAt = joinedAt,
        stats = stats,
        activity = activity,
    )
}

class TestGraph {
    val driver = FakeChatCoreDriver()
    val backend = BackendRecorder()
    val home = FakeHomeState()
    var now: Instant = PROFILE_NOW

    var userId: String? = null
    var activeOrgId: String? = null
    var authStep: AuthStep = AuthStep.SignedOut
    var maskedEmail: String? = null
    var resendAfterSecs: Int? = null
    var projects: List<ProjectDto> = emptyList()
    var workspaces: List<WorkspaceDto> = emptyList()
    var stagedAttachments: MutableList<StagedAttachment> = mutableListOf()
    var attachmentGate: CompletableDeferred<Unit>? = null
    var uploadedServerId: String = "a1b2c3d4-file"
    var uploadedFilename: String = "file"
    var uploadedMime: String = "application/pdf"
    var uploadedSize: Long = 0L

    var loginHandler: (suspend (String, String) -> Unit)? = null
    var verifyCodeError: CoreDriverException? = null
    var resendCodeError: CoreDriverException? = null
    var forgotError: CoreDriverException? = null

    init {
        driver.setSnapshotProvider { query, seq -> snapshotFor(query, seq) }
        driver.onCommand { cmd -> handleCommand(cmd) }
    }

    fun markSignedIn(id: String = "test-user", orgId: String? = null) {
        userId = id
        activeOrgId = orgId
        authStep = AuthStep.SignedIn
    }

    suspend fun emitSignedIn(id: String = "test-user", orgId: String? = null) {
        markSignedIn(id, orgId)
        driver.emitEvent(DomainEventType.UserAuthenticated, DomainEvent.UserAuthenticated(id, orgId))
    }

    private fun accountSnapshot(): AccountSnapshot {
        val hasProfile = userId != null && !home.failProfile
        return AccountSnapshot(
            userId = userId,
            email = if (hasProfile) home.email else null,
            username = if (hasProfile) home.username else null,
            displayName = if (hasProfile) home.displayName else null,
            activeOrgId = activeOrgId,
            workspaces = workspaces.map { SnapshotJson.encodeToJsonElement(WorkspaceDto.serializer(), it) },
            profile = if (hasProfile) {
                SnapshotJson.encodeToJsonElement(ProfileDto.serializer(), home.toProfileDto())
            } else {
                null
            },
        )
    }

    private fun snapshotFor(query: SnapshotQuery, seq: Long): SnapshotData = when (query) {
        SnapshotQuery.Application -> SnapshotData.Application(
            ApplicationSnapshot(
                account = accountSnapshot(),
                authFlow = AuthFlowSnapshot(
                    step = authStep,
                    emailHint = maskedEmail,
                    maskedEmail = maskedEmail,
                    resendAfterSecs = resendAfterSecs,
                ),
                latestSeq = seq,
            ),
        )
        SnapshotQuery.Account -> SnapshotData.Account(accountSnapshot())
        SnapshotQuery.AuthFlow -> SnapshotData.AuthFlow(
            AuthFlowSnapshot(
                step = authStep,
                emailHint = maskedEmail,
                maskedEmail = maskedEmail,
                resendAfterSecs = resendAfterSecs,
            ),
        )
        is SnapshotQuery.Projects -> SnapshotData.Projects(
            ProjectsSnapshot(
                items = projects.map { p ->
                    ProjectItemView(
                        id = p.id,
                        name = p.name,
                        description = p.description,
                        state = p.status,
                        raw = SnapshotJson.encodeToJsonElement(ProjectDto.serializer(), p),
                    )
                },
                query = query.query.orEmpty(),
            ),
        )
        is SnapshotQuery.Attachments -> SnapshotData.Attachments(
            stagedAttachments.filter { it.scope.equals(query.scope, ignoreCase = true) },
        )
        else -> when (query) {
            SnapshotQuery.Home -> SnapshotData.Home(ai.nomi.driver.HomeSnapshot())
            is SnapshotQuery.Chats -> SnapshotData.Chats(ai.nomi.driver.ChatsSnapshot(filter = query.filter))
            is SnapshotQuery.Chat -> SnapshotData.Chat(ai.nomi.driver.ChatSnapshot(sessionId = query.sessionId))
            is SnapshotQuery.Notifications -> SnapshotData.Notifications(ai.nomi.driver.NotificationsSnapshot(filter = query.filter))
            SnapshotQuery.Models -> SnapshotData.Models(ai.nomi.driver.ModelsSnapshot())
            SnapshotQuery.Plan -> SnapshotData.Plan(ai.nomi.driver.PlanSnapshot())
            is SnapshotQuery.Connections -> SnapshotData.Connections(ai.nomi.driver.ConnectionsSnapshot(query = query.query.orEmpty()))
            SnapshotQuery.Reminders -> SnapshotData.Reminders(ai.nomi.driver.RemindersSnapshot())
            is SnapshotQuery.Memories -> SnapshotData.Memories(ai.nomi.driver.MemoriesSnapshot(query = query.query, sort = query.sort))
            is SnapshotQuery.Money -> SnapshotData.Money(ai.nomi.driver.MoneySnapshot(month = query.month))
            is SnapshotQuery.ProjectWorkspace -> SnapshotData.ProjectWorkspace(ai.nomi.driver.ProjectWorkspaceSnapshot(projectId = query.projectId))
            is SnapshotQuery.ProjectTools -> SnapshotData.ProjectTools(ai.nomi.driver.ProjectToolsSnapshot(projectId = query.projectId, trafficRange = query.trafficRange))
            else -> SnapshotData.Application(ApplicationSnapshot(latestSeq = seq))
        }
    }

    private suspend fun handleCommand(cmd: CoreCommand): CommandResultData? = when (cmd) {
        is CoreCommand.LoginWithPassword -> {
            val custom = loginHandler
            if (custom != null) {
                custom(cmd.identifier, cmd.password)
            } else {
                markSignedIn()
                driver.emitEvent(DomainEventType.UserAuthenticated, DomainEvent.UserAuthenticated("test-user"))
            }
            CommandResultData.Accepted
        }
        is CoreCommand.VerifyEmailCode -> {
            verifyCodeError?.let { throw it }
            markSignedIn()
            driver.emitEvent(DomainEventType.UserAuthenticated, DomainEvent.UserAuthenticated("test-user"))
            CommandResultData.Accepted
        }
        CoreCommand.ResendEmailCode -> {
            resendCodeError?.let { throw it }
            driver.emitEvent(DomainEventType.AuthFlowUpdated, DomainEvent.AuthFlowUpdated("awaiting_email_code"))
            CommandResultData.Accepted
        }
        CoreCommand.CancelEmailVerification -> {
            authStep = AuthStep.SignedOut
            maskedEmail = null
            CommandResultData.Accepted
        }
        is CoreCommand.RequestPasswordReset -> {
            forgotError?.let { throw it }
            CommandResultData.Accepted
        }
        is CoreCommand.SignInWithGoogleIdToken -> {
            markSignedIn()
            driver.emitEvent(DomainEventType.UserAuthenticated, DomainEvent.UserAuthenticated("test-user"))
            CommandResultData.Accepted
        }
        CoreCommand.RestoreSession -> {
            if (userId != null) {
                authStep = AuthStep.SignedIn
            }
            CommandResultData.Accepted
        }
        CoreCommand.Logout -> {
            userId = null
            authStep = AuthStep.SignedOut
            driver.emitEvent(DomainEventType.UserLoggedOut, DomainEvent.UserLoggedOut(ai.nomi.driver.SignOutReason.UserRequested))
            CommandResultData.Accepted
        }
        is CoreCommand.ApproveToolCall -> {
            backend.approvalFailure?.let { throw it }
            backend.approvals += Triple(cmd.approvalId, cmd.approved, cmd.reason)
            CommandResultData.Accepted
        }
        is CoreCommand.CreateChat -> {
            if (backend.recordSends) CommandResultData.Created(RECORDED_CHAT) else CommandResultData.Created("s-new")
        }
        is CoreCommand.SendMessage -> {
            if (backend.recordSends) {
                backend.sent += cmd.sessionId to cmd.text
                backend.sentAttachments += cmd.attachmentIds
            }
            CommandResultData.Queued("local-${backend.sent.size}", "outbox-${backend.sent.size}")
        }
        is CoreCommand.StageAttachment -> {
            attachmentGate?.await()
            val scopeKey = when (val s = cmd.scope) {
                ai.nomi.driver.AttachmentScope.Home -> "home"
                is ai.nomi.driver.AttachmentScope.Chat -> "chat:${s.sessionId.lowercase()}"
            }
            val staged = StagedAttachment(
                localId = "local-${stagedAttachments.size + 1}",
                scope = scopeKey,
                filename = cmd.filename,
                mimeType = cmd.mimeType,
                byteLen = uploadedSize.takeIf { it > 0 } ?: 1L,
                sizeLabel = "1 B",
                state = StagedAttachmentState.Ready,
                serverId = uploadedServerId,
            )
            stagedAttachments += staged
            driver.emitEvent(
                DomainEventType.AttachmentStateChanged,
                DomainEvent.AttachmentStateChanged(scopeKey, staged.localId, "ready", staged.serverId),
            )
            CommandResultData.Payload(SnapshotJson.encodeToJsonElement(StagedAttachment.serializer(), staged))
        }
        is CoreCommand.RemoveAttachment -> {
            stagedAttachments.removeAll { it.localId == cmd.localId || it.serverId == cmd.localId }
            CommandResultData.Accepted
        }
        is CoreCommand.ClearAttachments -> {
            val scopeKey = when (val s = cmd.scope) {
                ai.nomi.driver.AttachmentScope.Home -> "home"
                is ai.nomi.driver.AttachmentScope.Chat -> "chat:${s.sessionId.lowercase()}"
            }
            stagedAttachments.removeAll { it.scope.equals(scopeKey, ignoreCase = true) }
            CommandResultData.Accepted
        }
        is CoreCommand.Refresh -> {
            if (cmd.scope == ai.nomi.driver.SyncScope.Profile && home.failProfile) {
                throw CoreDriverException(CoreError.NetworkError(ai.nomi.driver.NetworkErrorKind.Offline, userMessage = "offline"))
            }
            val scopeName = when (cmd.scope) {
                ai.nomi.driver.SyncScope.Profile -> "profile"
                ai.nomi.driver.SyncScope.Usage -> "usage"
                ai.nomi.driver.SyncScope.Workspaces -> "workspaces"
                ai.nomi.driver.SyncScope.Notifications -> "notifications"
                ai.nomi.driver.SyncScope.All -> "all"
                else -> "other"
            }
            driver.emitEvent(
                DomainEventType.SynchronizationCompleted,
                DomainEvent.SynchronizationCompleted(scope = scopeName),
            )
            CommandResultData.Accepted
        }
        is CoreCommand.UpdateProfile -> {
            val obj = cmd.patch
            val dn = (obj["display_name"] as? JsonPrimitive)?.contentOrNull
            val un = (obj["username"] as? JsonPrimitive)?.contentOrNull
            home.profileSaves += dn to un
            home.nextProfileSaveError?.let { throw it }
            dn?.let { home.displayName = it }
            un?.let { home.username = it }
            driver.emitEvent(DomainEventType.ProfileUpdated, DomainEvent.ProfileUpdated)
            CommandResultData.Accepted
        }
        is CoreCommand.SetForegroundChat -> CommandResultData.Accepted
        is CoreCommand.BindChat -> CommandResultData.Accepted
        is CoreCommand.UnbindChat -> CommandResultData.Accepted
        else -> null
    }

    val modules: List<Module> = appModules(testPlatformModule(driver)) + module {
        single<Clock> { object : Clock { override fun now() = this@TestGraph.now } }
    }
}

fun testPlatformModule(driver: ChatCoreDriver = FakeChatCoreDriver()): Module = module {
    single { ApiConfig("http://nomi.test") }
    single { DeviceDescriptor(platform = "linux", name = "Test", appVersion = "test") }
    single<ChatCoreDriver> { driver }
}

fun wrongCodeException(attemptsLeft: Int) = CoreDriverException(
    CoreError.AuthenticationError(
        kind = AuthErrorKind.WrongCode,
        userMessage = "Wrong code",
        attemptsLeft = attemptsLeft,
    ),
)

fun tooManyAttemptsException() = CoreDriverException(
    CoreError.AuthenticationError(
        kind = AuthErrorKind.TooManyAttempts,
        userMessage = "Too many wrong codes",
    ),
)

fun resendWaitException(seconds: Int) = CoreDriverException(
    CoreError.AuthenticationError(
        kind = AuthErrorKind.RateLimited,
        userMessage = "Wait before resending",
        retryAfterSecs = seconds,
    ),
)
