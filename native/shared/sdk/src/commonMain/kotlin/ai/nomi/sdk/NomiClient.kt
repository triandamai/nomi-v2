package ai.nomi.sdk

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.StateFlow

/**
 * The app's handle on the Rust engine: one per process, owned by the app, never by a screen.
 *
 * The models ([SdkConfig], [SdkEvent], [SdkState], [Diagnostics], [NomiException], [AccountStore]
 * and the stored models) are the SDK's public types, generated from `native/rust/crates/nomi-sdk`.
 */
interface NomiClient {
    /**
     * Every [SdkEvent] sent while collecting. Each collector gets its own stream, which completes
     * once the client is closed.
     */
    val events: Flow<SdkEvent>

    /** Where the engine is in its lifecycle; updated as [start] and [close] return. */
    val state: StateFlow<SdkState>

    /** Who is signed in; set from the stored session at construction, then by sign-in and sign-out. */
    val user: StateFlow<SignedInUser?>

    /** The realtime socket's state; it runs while the client is started and someone is signed in. */
    val connection: StateFlow<ConnectionState>

    /** The open account's store; null until [openAccount], and after it is closed or removed. */
    val account: StateFlow<AccountStore?>

    fun diagnostics(): Diagnostics

    /** Starts background work. A no-op while running; throws [NomiException.ShutDown] once closed. */
    suspend fun start()

    /**
     * Signs in with email and password. The backend may ask for an emailed code instead
     * ([SignInResult.EmailCodeRequired]); finish with [verifyEmailCode]. Throws
     * [NomiException.Unauthorized] for wrong credentials, [NomiException.Network] when offline.
     */
    suspend fun signIn(email: String, password: String): SignInResult

    /** Throws [NomiException.EmailCode] when the code is wrong, expired or used up. */
    suspend fun verifyEmailCode(challengeId: String, code: String): SignedInUser

    suspend fun resendEmailCode(challengeId: String): VerificationInfo

    /** Emails a link for choosing a new password (in [language]); the same whether or not the address has an account. */
    suspend fun forgotPassword(email: String, language: String)

    /** Finishes "Continue with Google" with the code and state Google sent back. */
    suspend fun finishGoogleSignIn(code: String, state: String): SignedInUser

    /** Signs in with a native Google-issued OIDC ID token and optional raw nonce. */
    suspend fun signInWithGoogleIdToken(idToken: String, nonce: String? = null): SignedInUser

    /** Starts a localhost loopback OAuth PKCE flow for Desktop Google Sign-In. */
    suspend fun startDesktopGoogleSignIn(clientId: String, clientSecret: String? = null): DesktopGoogleAuthFlow

    /** False when there is no session or the backend refused it (the session has then ended). */
    suspend fun refreshSession(): Boolean

    /**
     * Forgets the session, closes the socket and the open account (its data stays until
     * [removeAccount]), and revokes the session on the backend, best effort.
     */
    suspend fun signOut()

    suspend fun fetchProfile(): Profile

    /** Skips any backoff wait and reconnects the socket now (e.g. back online). */
    fun reconnect()

    /** The id this device keeps for good: made on the first run, the same on every run after. */
    val deviceId: String

    /** What this device says about itself in the person's device list; registered now when signed in, and after each sign-in. */
    suspend fun setDevice(info: DeviceInfo)

    /** Whether the app is in front: the person's other apps see this device online or away. */
    fun setForeground(foreground: Boolean)

    /**
     * Events for one realtime topic (`chat:<id>`, `project:<id>`, `user`): [SdkEvent.Realtime],
     * [SdkEvent.TopicResynced] and [SdkEvent.TopicAccessLost]. The topic is watched while collected.
     * Throws [NomiException.InvalidArgument] for a malformed topic.
     */
    fun topicEvents(topic: String): Flow<SdkEvent>

    /**
     * The local store for [accountId] (the signed-in user's id), opening and migrating its database
     * if needed. Opening another account closes the current one: its store throws
     * [NomiException.AccountClosed] and its flows complete.
     */
    suspend fun openAccount(accountId: String): AccountStore

    /** Closes the open account, keeping its data. */
    suspend fun closeAccount()

    /** Deletes everything stored for [accountId] (sign-out), closing it first if it is open. */
    suspend fun removeAccount(accountId: String)

    /** Deletes every account's local data. */
    suspend fun resetStorage()

    // Sync: the open account's data, kept in step with the backend. Every call throws
    // [NomiException.AccountClosed] while no account is open.

    /** Replaces the chat list with the server's. */
    suspend fun refreshSessions()

    /** Creates an empty chat and returns its id; the server lists it once a message is sent. */
    suspend fun createSession(): String

    /**
     * Keeps a chat in sync while collected (its screen is open): watches its topic, applies its
     * events, and loads its newest page. Completes when the account closes or switches.
     */
    fun syncChat(sessionId: String): Flow<Nothing>

    /** Loads a chat's newest page. */
    suspend fun refreshMessages(sessionId: String)

    /** Loads the page before the oldest stored message; returns whether older ones still exist. */
    suspend fun loadOlderMessages(sessionId: String): Boolean

    /** Whether older messages may exist on the server; true until a load says otherwise. */
    suspend fun hasOlderMessages(sessionId: String): Boolean

    /**
     * Queues the person's message and returns its local id. It shows at once with status
     * `sending`, goes out in order with the chat's other queued messages, is retried until the
     * backend has it (across restarts), and is then replaced by the server's copy. Throws
     * [NomiException.InvalidArgument] for empty or over-long text.
     */
    suspend fun sendMessage(sessionId: String, text: String): String

    /** Approves or denies a pending approval card; [NomiException.Http] 409 when no longer pending. */
    suspend fun resolveApproval(sessionId: String, messageId: String, approve: Boolean, remember: Boolean)

    /**
     * Rates a reply (`up` or `down`); null takes the rating back. A thumbs-down may say what went wrong ([reasons],
     * [note]) and whether the whole chat goes with it.
     */
    suspend fun rateMessage(sessionId: String, messageId: String, rating: String?, reasons: List<String>, note: String?, includeChat: Boolean)

    /** Deletes a message with its replies and what its turn made. */
    suspend fun deleteMessage(sessionId: String, messageId: String)

    /** Asks for a reply again: `again`, `shorter`, `longer` or `list`. */
    suspend fun regenerateMessage(sessionId: String, messageId: String, style: String)

    /** A share link to one reply. */
    suspend fun shareReply(sessionId: String, messageId: String): ShareLink

    /** Refetches the inbox's first page. */
    suspend fun refreshNotifications()

    /** Loads the next inbox page; returns whether more pages exist. */
    suspend fun loadMoreNotifications(): Boolean

    /** Marks a notification read now, and on the backend through the outbox. */
    suspend fun markNotificationRead(notificationId: String)

    /** Marks every notification read now, and on the backend through the outbox. */
    suspend fun markAllNotificationsRead()

    /** Puts a failed outbox entry back in line; false when [key] names no failed entry. */
    suspend fun retryOutbox(key: String): Boolean

    /** Drops a pending or failed outbox entry and the message it showed; false when [key] names neither. */
    suspend fun discardOutbox(key: String): Boolean

    /** Retries the failed outbox entry for [localMessageId]. */
    suspend fun retryOutboxForMessage(localMessageId: String): Boolean

    /** Discards the pending or failed outbox entry for [localMessageId]. */
    suspend fun discardOutboxForMessage(localMessageId: String): Boolean

    /** Refetches the chat list and the inbox and sends what the outbox holds (e.g. back in the foreground). */
    suspend fun syncNow()

    /** The chat on screen, or null: a reply there doesn't mark it unread. */
    fun setForegroundChat(sessionId: String?)

    // Account pages: online calls, nothing stored. Throws [NomiException.NotSignedIn] without a session.

    /** The person's crew and what each member is doing. */
    suspend fun crew(): List<CrewMember>

    /** Appearance and layout preferences. */
    suspend fun preferences(): Preferences

    /** Changes the preferences set in [update]; returns them all. */
    suspend fun updatePreferences(update: PreferencesUpdate): Preferences

    /** Saves the profile fields set in [update]; returns the profile as saved. A taken username is an Http error, status 409. */
    suspend fun updateProfile(update: ProfileUpdate): Profile

    /** The home page's status: what happened while away, today, plans. */
    suspend fun homeSummary(): HomeSummary

    /** The money month starting in [month] (`YYYY-MM`), or the current one. */
    suspend fun moneySummary(month: String?): MoneySummary

    /** Adds a transaction; amounts are in cents. */
    suspend fun addTransaction(transaction: NewTransaction)

    /** Sets a category's monthly budget. */
    suspend fun setBudget(category: String, limitCents: Long)

    /** Upcoming and past reminders, and agent work scheduled for later. */
    suspend fun reminders(): RemindersOverview

    /** Creates a reminder. */
    suspend fun createReminder(reminder: NewReminder): Reminder

    /** Marks a reminder done, cancels it, or snoozes it. */
    suspend fun actOnReminder(id: String, action: ReminderAction)

    /** Cancels agent work scheduled for later. */
    suspend fun cancelScheduledTask(id: String)

    /** What Nomi remembers about the person. */
    suspend fun memories(): List<Memory>

    /** Rewrites a memory; [kind] changes its kind too. */
    suspend fun editMemory(id: String, content: String, kind: String?)

    /** Confirms a memory is still true. */
    suspend fun confirmMemory(id: String)

    /** Forgets a memory. */
    suspend fun deleteMemory(id: String)

    /** The person's connected services. */
    suspend fun connections(): ConnectionsOverview

    /** This month's allowance and how much is used. */
    suspend fun usageBrief(): UsageBrief

    suspend fun plans(): PlansOverview
    suspend fun checkoutPlan(planId: String): String
    suspend fun joinPlanWaitlist(planId: String): Boolean

    suspend fun modelOptions(): ModelOptions
    suspend fun setModelVisibility(changes: List<ModelVisibilityChange>)
    suspend fun chatModel(sessionId: String): ModelChoice?
    suspend fun setChatModel(sessionId: String, key: String): ModelChoice?
    suspend fun setDefaultModel(key: String): ModelChoice?
    suspend fun userModels(): UserModelsOverview
    suspend fun setCodingSelection(kind: String, adminModelId: String?)
    suspend fun llmProviders(): List<LlmProvider>
    suspend fun llmConnections(): List<LlmConnection>
    suspend fun connectLlmProvider(providerId: String, apiKey: String?, baseUrl: String?): LlmConnection
    suspend fun disconnectLlmProvider(id: String)

    /** Projects in [orgId], or in the organization picked for projects. */
    suspend fun projects(orgId: String?): List<Project>

    /** Starts an empty project; send its chat the first message to have Koda start building. */
    suspend fun createProject(orgId: String?): CreatedProject

    /** The person's workspaces and the one projects come from; the first is picked for projects while none is. */
    suspend fun workspaces(): WorkspaceList

    /** Lists and starts projects from [orgId], switching the active workspace to it. */
    suspend fun chooseProjectWorkspace(orgId: String)

    /** The project whose chat is [sessionId]; [NomiException.Http] 404 for an ordinary chat. */
    suspend fun projectForChat(sessionId: String): ProjectDetail

    /** A project file's content, as stored. */
    suspend fun projectFile(projectId: String, path: String): ByteArray

    /** Where the project is published, and its publishes. */
    suspend fun projectDeploy(projectId: String): DeployOverview

    /** Publishes the project to production. */
    suspend fun publishProject(projectId: String)

    /** The project's issues with [status] `open`, `closed` or `all`. */
    suspend fun projectIssues(projectId: String, status: String): ProjectIssues

    /** Files an issue on the project. */
    suspend fun fileProjectIssue(projectId: String, issue: NewProjectIssue): ProjectIssue

    /** Closes (`closed`) or reopens (`open`) a project issue. */
    suspend fun setProjectIssueStatus(projectId: String, number: Int, status: String): ProjectIssue

    /** Who works on the project. */
    suspend fun projectMembers(projectId: String): ProjectMembers

    /** The project's production address. */
    suspend fun projectDomain(projectId: String): ProjectDomain

    /** Whether [subdomain] is free for the project. */
    suspend fun checkProjectDomain(projectId: String, subdomain: String): DomainCheck

    /** Moves production to [subdomain]; a refusal comes back with why. */
    suspend fun changeProjectDomain(projectId: String, subdomain: String): DomainChange

    /** What production's containers use right now. */
    suspend fun projectUsage(projectId: String): List<ContainerUsage>

    /** Production's traffic over [range] (`1h`, `24h` or `7d`). */
    suspend fun projectTraffic(projectId: String, range: String): ProjectTraffic

    /** Production's latest log lines. */
    suspend fun projectLogs(projectId: String): ProjectLogs

    /** Takes production offline. */
    suspend fun takeProjectOffline(projectId: String)

    /** The tables in the project's database. */
    suspend fun projectTables(projectId: String, source: DataSource): List<DatabaseTable>

    /** Runs [sql] against the project's data (its Relay backend when [relay]). */
    suspend fun queryProjectData(projectId: String, sql: String, source: DataSource, relay: Boolean): QueryResult

    /** The project's Relay backend. */
    suspend fun projectRelay(projectId: String, source: DataSource): RelayOverview

    /** Starts a Relay backend that failed to set up again. */
    suspend fun retryProjectRelay(projectId: String, source: DataSource)

    /** Whether the project is on the showcase. */
    suspend fun projectShowcase(projectId: String): ProjectShowcase

    /** Puts the project on the showcase (or takes it off), with a blurb. */
    suspend fun setProjectShowcase(projectId: String, showcase: Boolean, blurb: String?): ProjectShowcase

    /** Organizations the project can move to, matching [query]. */
    suspend fun transferOrgs(projectId: String, query: String): List<TransferOrg>

    /** Moves the project to [orgId]; [confirmName] must be its name. */
    suspend fun transferProject(projectId: String, orgId: String, confirmName: String)

    /** Deletes the project for good. */
    suspend fun deleteProject(projectId: String)

    /** Uploads a file picked in the composer (`POST /api/attachments`); [kind] only for a voice note (`voice`). */
    suspend fun uploadAttachment(name: String, mime: String, bytes: ByteArray, kind: String?): AttachmentRef

    /** Deletes a file taken out of the composer before its message was sent. */
    suspend fun discardAttachment(id: String)

    /** A small preview of an attached image, as the encoded image. */
    suspend fun attachmentPreview(id: String): ByteArray

    /** An attached file's content as uploaded. */
    suspend fun attachmentContent(id: String): ByteArray

    /** Stops background work for good and completes every [events] stream. A no-op once closed. */
    suspend fun close()
}
