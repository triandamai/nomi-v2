package ai.nomi.data

import ai.nomi.driver.AccountSnapshot
import ai.nomi.driver.ChatSnapshot
import ai.nomi.driver.ChatsSnapshot
import ai.nomi.driver.ConnectionsSnapshot
import ai.nomi.driver.HomeSnapshot
import ai.nomi.driver.MemoriesSnapshot
import ai.nomi.driver.MessageDeliveryStatus
import ai.nomi.driver.ModelsSnapshot
import ai.nomi.driver.MoneySnapshot
import ai.nomi.driver.NotificationsSnapshot
import ai.nomi.driver.PlanSnapshot
import ai.nomi.driver.ProjectToolsSnapshot
import ai.nomi.driver.ProjectWorkspaceSnapshot
import ai.nomi.driver.ProjectedMessage
import ai.nomi.driver.ProjectsSnapshot
import ai.nomi.driver.RemindersSnapshot
import ai.nomi.driver.StagedAttachment
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.longOrNull

val SnapshotJson: Json = Json {
    ignoreUnknownKeys = true
    coerceInputValues = true
}

const val THEME_LIGHT = "light"
const val THEME_DARK = "dark"
const val THEME_SYSTEM = "system"
const val DEFAULT_ACCENT_COLOR = "canopy"
private const val CANOPY_PALETTE_KEY = "green"

fun paletteKeyForAccent(accent: String): String =
    if (accent == DEFAULT_ACCENT_COLOR) CANOPY_PALETTE_KEY else accent

private inline fun <reified T> JsonElement?.decodeOrNull(): T? = this?.let {
    runCatching { SnapshotJson.decodeFromJsonElement(kotlinx.serialization.serializer<T>(), it) }.getOrNull()
}

private fun JsonObject.str(key: String): String? = (this[key] as? JsonPrimitive)?.contentOrNull
private fun JsonObject.long(key: String): Long? = (this[key] as? JsonPrimitive)?.longOrNull
private fun JsonObject.int(key: String): Int? = (this[key] as? JsonPrimitive)?.intOrNull
private fun JsonObject.dbl(key: String): Double? = (this[key] as? JsonPrimitive)?.doubleOrNull
private fun JsonObject.bool(key: String): Boolean? = (this[key] as? JsonPrimitive)?.booleanOrNull
private fun JsonObject.arr(key: String): JsonArray? = this[key] as? JsonArray
private fun JsonObject.obj(key: String): JsonObject? = this[key] as? JsonObject

fun AccountSnapshot.toProfileDto(): ProfileDto? = profile.decodeOrNull<ProfileDto>() ?: if (
    displayName != null || username != null || email != null || avatarUrl != null
) {
    ProfileDto(
        displayName = displayName,
        username = username,
        email = email.orEmpty(),
        avatarUrl = avatarUrl,
    )
} else {
    null
}

fun AccountSnapshot.toPreferencesDto(): PreferencesDto =
    preferences.decodeOrNull<PreferencesDto>() ?: PreferencesDto()

fun AccountSnapshot.toUsageBriefDto(): UsageBriefDto? = usage.decodeOrNull<UsageBriefDto>()

fun AccountSnapshot.toWorkspaces(): List<WorkspaceDto> =
    workspaces.mapNotNull { it.decodeOrNull<WorkspaceDto>() }

fun ChatsSnapshot.toSessions(): List<Session> = sessions.mapNotNull { elem ->
    val obj = elem as? JsonObject ?: return@mapNotNull null
    val id = obj.str("id") ?: return@mapNotNull null
    Session(
        id = id,
        title = obj.str("title").orEmpty(),
        lastMessagePreview = obj.str("last_message_preview").orEmpty(),
        updatedAt = obj.long("updated_at") ?: 0L,
        unread = obj.bool("unread") ?: false,
        projectId = obj.str("project_id"),
    )
}

fun ChatsSnapshot.toActiveActivities(): List<AgentActivity> = activeAgentActivities.mapNotNull { elem ->
    val obj = elem as? JsonObject ?: return@mapNotNull null
    val agentSessionId = obj.str("agent_session_id") ?: return@mapNotNull null
    AgentActivity(
        agentSessionId = agentSessionId,
        sessionId = obj.str("session_id").orEmpty(),
        agentType = obj.str("agent_type").orEmpty(),
        phase = obj.str("phase").orEmpty(),
        detail = obj.str("detail"),
        updatedAt = obj.long("updated_at") ?: 0L,
    )
}

fun ProjectedMessage.toDomainMessage(): Message {
    val contentJson = if (blocks.isEmpty()) null else JsonArray(blocks.map(::toServerBlock)).toString()
    val stepsJson = if (steps.isEmpty()) null else JsonArray(steps).toString()
    val status = when (deliveryStatus) {
        MessageDeliveryStatus.Sent -> MESSAGE_STATUS_SENT
        MessageDeliveryStatus.Queued, MessageDeliveryStatus.Sending -> MESSAGE_STATUS_SENDING
        MessageDeliveryStatus.Failed, MessageDeliveryStatus.Discarded -> MESSAGE_STATUS_FAILED
    }
    return Message(
        id = id,
        sessionId = sessionId,
        role = role,
        agentType = agentType,
        agentDisplayName = agentDisplayName,
        content = text,
        contentJson = contentJson,
        createdAt = createdAtMs,
        status = status,
        myFeedback = null,
        stepsJson = stepsJson,
        thinking = thinking,
        thinkingOnly = thinkingOnly,
    )
}

private const val BLOCK_KIND = "kind"
private const val BLOCK_TYPE = "type"

/**
 * The engine projects blocks typed by `type` (`nomi-core` `ContentBlock`); the chat reads the server's own `kind`
 * shape. A block already in the server's shape passes through untouched.
 */
private fun toServerBlock(element: JsonElement): JsonElement {
    val block = element as? JsonObject ?: return element
    if (block.containsKey(BLOCK_KIND)) return block
    val type = block.str(BLOCK_TYPE) ?: return block
    val fields = block - BLOCK_TYPE
    fun kind(kind: String, from: Map<String, JsonElement> = fields) = JsonObject(from + (BLOCK_KIND to JsonPrimitive(kind)))
    return when (type) {
        "approval" -> kind("approval_request")
        "file_change" -> {
            val rest = fields - "action"
            if (block.str("action") == "deleted") kind("file_delete", rest - "content") else kind("file_write", rest)
        }
        "view" -> {
            val payload = block["payload"] as? JsonObject
            val name = block.str("view_name")
            when {
                payload == null -> kind("view", fields - "payload")
                payload.containsKey(BLOCK_KIND) -> payload
                else -> JsonObject(payload + (BLOCK_KIND to JsonPrimitive("view")) + ("view" to JsonPrimitive(name.orEmpty())))
            }
        }
        "questions" -> kind("questions", (block["payload"] as? JsonObject).orEmpty())
        "notice" -> if (block.str("text") != null) kind("project_event") else kind("summary", emptyMap())
        "unknown" -> kind(block.str("raw_kind") ?: "unknown", emptyMap())
        else -> kind(type)
    }
}

fun ChatSnapshot.toChatState(lastError: String? = null, accessLost: Boolean = false): ChatState {
    val draft = streamingDraftText?.let {
        Draft(
            turnJobId = streamingDraftAgent.orEmpty(),
            text = it,
            phase = streamingDraftPhase,
            updatedAt = 0L,
        )
    }
    val active = activeActivities.firstOrNull()?.let { elem ->
        val obj = elem as? JsonObject ?: return@let null
        val agentSessionId = obj.str("agent_session_id") ?: return@let null
        AgentActivity(
            agentSessionId = agentSessionId,
            sessionId = obj.str("session_id") ?: sessionId,
            agentType = obj.str("agent_type").orEmpty(),
            phase = obj.str("phase").orEmpty(),
            detail = obj.str("detail"),
            updatedAt = obj.long("updated_at") ?: 0L,
        )
    }
    return ChatState(
        messages = messages.map { it.toDomainMessage() },
        draft = draft,
        activeAgent = active,
        lastError = lastError,
        accessLost = accessLost,
    )
}

fun NotificationsSnapshot.toItems(): List<NotificationItem> = items.mapNotNull { elem ->
    val obj = elem as? JsonObject ?: return@mapNotNull null
    val id = obj.str("id") ?: return@mapNotNull null
    NotificationItem(
        id = id,
        kind = obj.str("kind").orEmpty(),
        title = obj.str("title").orEmpty(),
        body = obj.str("body").orEmpty(),
        link = obj.str("link"),
        createdAt = obj.long("created_at") ?: 0L,
        readAt = obj.long("read_at"),
    )
}

fun HomeSnapshot.toSummaryDto(): HomeSummaryDto =
    summary.decodeOrNull<HomeSummaryDto>() ?: HomeSummaryDto()

fun HomeSnapshot.toCrewList(): List<CrewMemberDto> {
    if (orderedCrew.isNotEmpty()) {
        val decoded = orderedCrew.mapNotNull { it.decodeOrNull<CrewMemberDto>() }
        if (decoded.isNotEmpty()) return decoded
    }
    val crewArray = (summary as? JsonObject)?.arr("crew") ?: return emptyList()
    return crewArray.mapNotNull { it.decodeOrNull<CrewMemberDto>() }
}

fun MoneySnapshot.toSummaryDto(): MoneySummaryDto? = summary.decodeOrNull<MoneySummaryDto>()

fun RemindersSnapshot.toOverviewDto(): RemindersResponseDto? = overview.decodeOrNull<RemindersResponseDto>()

fun MemoriesSnapshot.toItems(): List<MemoryItemDto> =
    items.mapNotNull { it.decodeOrNull<MemoryItemDto>() }

fun ConnectionsSnapshot.toOverviewDto(): ConnectionsOverviewDto =
    overview.decodeOrNull<ConnectionsOverviewDto>() ?: ConnectionsOverviewDto()

fun PlanSnapshot.toBriefDto(): UsageBriefDto? = brief.decodeOrNull<UsageBriefDto>()

fun PlanSnapshot.toOverviewDto(): PlansOverviewDto? = overview.decodeOrNull<PlansOverviewDto>()

fun ModelsSnapshot.toOptionsDto(): ModelOptionsDto? {
    val root = overview as? JsonObject ?: return null
    val optionsElem = root["options"] ?: root
    return optionsElem.decodeOrNull<ModelOptionsDto>()
}

fun ModelsSnapshot.toUserModelsDto(): UserModelsOverviewDto? {
    val root = overview as? JsonObject ?: return null
    return root["user_models"].decodeOrNull<UserModelsOverviewDto>()
}

fun ModelsSnapshot.toProviders(): List<LlmProviderDto> {
    val root = overview as? JsonObject ?: return emptyList()
    val arr = root.arr("providers") ?: return emptyList()
    return arr.mapNotNull { it.decodeOrNull<LlmProviderDto>() }
}

fun ModelsSnapshot.toConnections(): List<LlmConnectionDto> {
    val root = overview as? JsonObject ?: return emptyList()
    val arr = root.arr("connections") ?: return emptyList()
    return arr.mapNotNull { it.decodeOrNull<LlmConnectionDto>() }
}

fun ProjectsSnapshot.toProjects(): List<ProjectDto> =
    items.mapNotNull { it.raw.decodeOrNull<ProjectDto>() }

fun ProjectWorkspaceSnapshot.toInfo(): ProjectInfo? {
    val obj = detail as? JsonObject ?: return null
    val id = obj.str("id") ?: return null
    val fileList = files.mapNotNull { it.decodeOrNull<ProjectFileEntry>() }
    return ProjectInfo(
        id = id,
        name = obj.str("name").orEmpty(),
        description = obj.str("description"),
        status = obj.str("status") ?: "planning",
        stack = obj.str("stack").orEmpty(),
        files = fileList,
        sessionId = obj.str("session_id").orEmpty(),
        orgName = obj.str("org_name").orEmpty(),
        openIssues = obj.long("open_issues") ?: 0L,
        backend = obj.str("backend") ?: "drizzle",
    )
}

@Serializable
private data class DeploySetupWire(
    val step: String? = null,
    val state: String? = null,
    val error: String? = null,
)

@Serializable
private data class DeployWire(
    val available: Boolean = false,
    val role: String = "",
    val url: String? = null,
    val publishes: List<ProjectPublishInfo> = emptyList(),
    @SerialName("backend_setup") val backendSetup: DeploySetupWire? = null,
)

fun ProjectWorkspaceSnapshot.toDeployInfo(): ProjectDeployInfo? {
    val wire = deploy.decodeOrNull<DeployWire>() ?: return null
    return ProjectDeployInfo(
        canPublish = wire.available && wire.role == "admin",
        url = wire.url,
        publishes = wire.publishes,
        backendSetupStep = wire.backendSetup?.step ?: wire.backendSetup?.state,
        backendSetupError = wire.backendSetup?.error,
    )
}

fun ProjectWorkspaceSnapshot.toIssueList(): ProjectIssueList? {
    val obj = issues as? JsonObject ?: return null
    val arr = obj.arr("issues") ?: JsonArray(emptyList())
    val mapped = arr.mapNotNull { elem ->
        val row = elem as? JsonObject ?: return@mapNotNull null
        val number = row.int("number") ?: return@mapNotNull null
        val status = row.str("status") ?: "open"
        ProjectIssueInfo(
            number = number,
            title = row.str("title").orEmpty(),
            body = row.str("body").orEmpty(),
            kind = row.str("kind") ?: "bug",
            severity = row.str("severity") ?: "normal",
            open = status == "open",
            createdBy = row.str("created_by"),
            createdAt = row.str("created_at").orEmpty(),
        )
    }
    val counts = obj.obj("counts")
    return ProjectIssueList(
        issues = mapped,
        open = counts?.long("open") ?: mapped.count { it.open }.toLong(),
        closed = counts?.long("closed") ?: mapped.count { !it.open }.toLong(),
    )
}

fun ProjectWorkspaceSnapshot.toTeam(): ProjectTeam? {
    val obj = members as? JsonObject ?: return null
    val access = obj.str("access") ?: "project"
    val peopleArr = obj.arr("people") ?: JsonArray(emptyList())
    val people = peopleArr.mapNotNull { elem ->
        val row = elem as? JsonObject ?: return@mapNotNull null
        val projectRole = row.str("project_role")
        val isOwner = row.bool("is_owner") ?: false
        if (access != "org" && projectRole == null && !isOwner) return@mapNotNull null
        ProjectMemberInfo(
            name = row.str("name").orEmpty(),
            email = row.str("email"),
            avatarUrl = row.str("avatar_url"),
            role = projectRole ?: row.str("org_role").orEmpty(),
            isOwner = isOwner,
        )
    }
    return ProjectTeam(orgWide = access == "org", people = people)
}

fun ProjectWorkspaceSnapshot.toShowcaseInfo(): ShowcaseInfo? =
    showcase.decodeOrNull<ShowcaseInfo>()

fun ProjectToolsSnapshot.toAddress(): ProjectAddress? =
    domains.firstOrNull().decodeOrNull<ProjectAddress>()

fun ProjectToolsSnapshot.toHealth(): ProjectHealth {
    val containers = (container as? JsonArray)?.mapNotNull { elem ->
        val obj = elem as? JsonObject ?: return@mapNotNull null
        val service = obj.str("service") ?: return@mapNotNull null
        ContainerStat(
            service = service,
            cpuPercent = obj.dbl("cpu_percent"),
            memoryBytes = obj.long("memory_usage_bytes"),
            memoryLimitBytes = obj.long("memory_limit_bytes"),
        )
    }.orEmpty()
    val trafficObj = traffic as? JsonObject
    val trafficInfo = trafficObj?.let { t ->
        val buckets = t.arr("buckets")?.map { (it as? JsonObject)?.dbl("requests") ?: 0.0 }.orEmpty()
        ProjectTrafficInfo(
            range = t.str("range") ?: "24h",
            requestsPerBucket = buckets,
            totals = t["totals"].decodeOrNull<TrafficTotals>() ?: TrafficTotals(),
            previous = t["previous_totals"].decodeOrNull<TrafficTotals>() ?: TrafficTotals(),
        )
    }
    val logsObj = logs as? JsonObject
    val logLines = logsObj?.arr("lines")?.mapNotNull { (it as? JsonPrimitive)?.contentOrNull }.orEmpty()
    val logNote = logsObj?.str("note")
    return ProjectHealth(
        containers = containers,
        traffic = trafficInfo,
        logLines = logLines,
        logNote = logNote,
    )
}

fun ProjectToolsSnapshot.toProjectData(relayMode: Boolean): ProjectData {
    if (relayMode) {
        val relayObj = relay as? JsonObject
        val backend = relayObj?.str("backend")
        val tableArr = relayObj?.arr("tables") ?: JsonArray(emptyList())
        val mapped = tableArr.mapNotNull { elem ->
            val t = elem as? JsonObject ?: return@mapNotNull null
            val name = t.str("name") ?: return@mapNotNull null
            val colCount = t.arr("columns")?.size ?: 0
            val rls = t.bool("rls_enabled") ?: false
            DataTable(
                name = name,
                rows = null,
                detail = "$colCount columns" + if (rls) " · RLS on" else " · RLS off",
            )
        }
        val setup = relayObj?.obj("setup")
        return ProjectData(
            relay = backend == "relay",
            tables = mapped,
            setupState = setup?.str("state"),
            setupError = setup?.str("error"),
        )
    }
    val mapped = tables.mapNotNull { elem ->
        val t = elem as? JsonObject ?: return@mapNotNull null
        val name = t.str("name") ?: return@mapNotNull null
        DataTable(
            name = name,
            rows = t.long("rows_estimate"),
            detail = t.str("schema"),
        )
    }
    return ProjectData(relay = false, tables = mapped, setupState = null, setupError = null)
}

fun JsonElement.toDataQueryResult(): DataQueryResult? {
    val obj = this as? JsonObject ?: return null
    val cols = obj.arr("columns")?.mapNotNull { (it as? JsonPrimitive)?.contentOrNull }.orEmpty()
    val rows = obj.arr("rows")?.map { rowElem ->
        runCatching {
            rowElem.jsonArray.map { cell -> (cell as? JsonPrimitive)?.contentOrNull }
        }.getOrDefault(emptyList())
    }.orEmpty()
    return DataQueryResult(
        columns = cols,
        rows = rows,
        truncated = obj.bool("truncated") ?: false,
        rowsAffected = obj.long("rows_affected"),
        tookMs = obj.dbl("took_ms") ?: 0.0,
    )
}

fun JsonElement.toAddressCheck(): AddressCheck? {
    val obj = this as? JsonObject ?: return null
    val suggestions = obj.arr("suggestions")?.mapNotNull { elem ->
        when (elem) {
            is JsonObject -> elem.str("subdomain")
            is JsonPrimitive -> elem.contentOrNull
            else -> null
        }
    }.orEmpty()
    return AddressCheck(
        available = obj.bool("available") ?: false,
        hostname = obj.str("hostname"),
        message = obj.str("message"),
        suggestions = suggestions,
    )
}

fun StagedAttachment.toUploadedAttachment(): UploadedAttachmentDto? {
    val id = serverId ?: return null
    val kind = when {
        mimeType.startsWith("image/") -> "image"
        mimeType == "application/pdf" -> "pdf"
        mimeType.startsWith("video/") -> "video"
        mimeType.startsWith("audio/") -> "audio"
        else -> "file"
    }
    val ref = "<attachment id=\"$id\" name=\"${filename.replace("\"", "")}\" kind=\"$kind\" mime=\"$mimeType\" size=\"$byteLen\" />"
    return UploadedAttachmentDto(
        id = id,
        name = filename,
        kind = kind,
        mime = mimeType,
        size = byteLen,
        reference = ref,
    )
}
