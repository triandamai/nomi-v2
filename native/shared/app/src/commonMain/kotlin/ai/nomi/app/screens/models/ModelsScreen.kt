package ai.nomi.app.screens.models

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsBottomSheet
import ai.nomi.designsystem.ds.DsButton
import ai.nomi.designsystem.ds.DsButtonVariant
import ai.nomi.designsystem.ds.DsSheetOption
import ai.nomi.designsystem.ds.DsSpinner
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.DsTextField
import ai.nomi.designsystem.ds.ErrorCallout
import ai.nomi.designsystem.ds.mobile.LargeTitle
import ai.nomi.designsystem.ds.mobile.PhoneBackBar
import ai.nomi.designsystem.ds.settings.PhoneSettingsGroup
import ai.nomi.designsystem.ds.settings.SettingsRow
import ai.nomi.designsystem.ds.settings.SettingsToggle
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.network.LlmProviderDto
import ai.nomi.network.ModelGroupDto
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle

const val MODELS_SCREEN_TAG = "models-screen"

private val ScreenSide = 16.dp
private val ScreenGap = 20.dp
private val ScreenBottom = 24.dp
private val SheetPad = 20.dp
private val SheetGap = 12.dp

@Composable
fun ModelsScreen(
    viewModel: ModelsViewModel,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    ModelsContent(
        state = state,
        onBack = onBack,
        onRetry = viewModel::refresh,
        onSelectDefault = viewModel::selectDefaultModel,
        onSelectCoding = viewModel::selectCodingModel,
        onToggleVisibility = viewModel::toggleModelVisibility,
        onConnectProvider = viewModel::connectProvider,
        onDisconnectProvider = viewModel::disconnectProvider,
        modifier = modifier,
    )
}

@Composable
internal fun ModelsContent(
    state: ModelsUiState,
    onBack: () -> Unit,
    onRetry: () -> Unit,
    onSelectDefault: (String) -> Unit,
    onSelectCoding: (kind: String, adminModelId: String?) -> Unit,
    onToggleVisibility: (key: String, enabled: Boolean) -> Unit,
    onConnectProvider: (providerId: String, apiKey: String?, baseUrl: String?, onConnected: () -> Unit) -> Unit,
    onDisconnectProvider: (connectionId: String, onDisconnected: () -> Unit) -> Unit,
    modifier: Modifier = Modifier,
) {
    var defaultSheetOpen by remember { mutableStateOf(false) }
    var codingSheetOpen by remember { mutableStateOf(false) }
    var selectedGroup by remember { mutableStateOf<ModelGroupDto?>(null) }
    var catalogOpen by remember { mutableStateOf(false) }
    var connectingProvider by remember { mutableStateOf<LlmProviderDto?>(null) }

    val codingLabel = when (state.codingKind) {
        "same_as_chat" -> "Same as chat"
        "admin" -> state.adminModels.firstOrNull { it.id == state.codingAdminModelId }?.label ?: "Nomi default"
        else -> {
            val defaultName = state.adminModels.firstOrNull { it.id == state.defaultCodingModelId }?.label
            if (defaultName != null) "Default ($defaultName)" else "Nomi default"
        }
    }

    Column(
        modifier
            .fillMaxSize()
            .background(Ds.bg)
            .statusBarsPadding()
            .testTag(MODELS_SCREEN_TAG),
    ) {
        PhoneBackBar("You", onBack)
        Column(
            Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(bottom = ScreenBottom),
        ) {
            LargeTitle("Models & providers")
            Column(
                Modifier.padding(horizontal = ScreenSide),
                verticalArrangement = Arrangement.spacedBy(ScreenGap),
            ) {
                if (state.error != null) {
                    ErrorCallout(state.error)
                }
                if (state.loading) {
                    Box(Modifier.fillMaxWidth().padding(vertical = 32.dp), contentAlignment = Alignment.Center) {
                        DsSpinner(24.dp, Ds.text3)
                    }
                } else {
                    PhoneSettingsGroup(
                        label = "Defaults",
                        rows = listOf(
                            SettingsRow(
                                label = "New chats",
                                icon = Lucide.Sparkles,
                                meta = state.currentModel?.label ?: "Not set",
                                onClick = { defaultSheetOpen = true },
                            ),
                            SettingsRow(
                                label = "Coding · Koda",
                                icon = Lucide.Cpu,
                                meta = codingLabel,
                                onClick = { codingSheetOpen = true },
                            ),
                        ),
                    )
                    if (state.groups.isNotEmpty()) {
                        PhoneSettingsGroup(
                            label = "Providers",
                            rows = state.groups.map { group ->
                                val enabledCount = group.models.count { it.enabled && !it.locked }
                                val totalCount = group.models.size
                                val conn = group.connectionId?.let { cid -> state.connections.firstOrNull { it.id == cid } }
                                SettingsRow(
                                    label = group.label,
                                    icon = if (group.source == "admin") Lucide.Sparkles else Lucide.Cpu,
                                    sub = conn?.apiKeyMasked ?: conn?.baseUrl,
                                    meta = group.error ?: "$enabledCount of $totalCount in picker",
                                    onClick = { selectedGroup = group },
                                )
                            },
                        )
                    }
                    if (state.providers.isNotEmpty()) {
                        PhoneSettingsGroup(
                            label = "Bring your own key",
                            rows = listOf(
                                SettingsRow(
                                    label = "Connect a provider",
                                    icon = Lucide.Plus,
                                    onClick = { catalogOpen = true },
                                ),
                            ),
                        )
                    }
                    if (state.groups.isEmpty() && state.error != null) {
                        DsButton("Try again", onRetry, variant = DsButtonVariant.Ghost)
                    }
                }
            }
        }
    }

    DsBottomSheet(defaultSheetOpen, { defaultSheetOpen = false }, "Default model for new chats") {
        Column(Modifier.fillMaxWidth().padding(bottom = 12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            state.groups.forEach { group ->
                val pickable = group.models.filter { it.enabled && !it.locked }
                if (pickable.isNotEmpty()) {
                    DsText(
                        group.label.uppercase(),
                        Ds.label,
                        Ds.text3,
                        Modifier.padding(horizontal = SheetPad, vertical = 4.dp),
                    )
                    pickable.forEach { opt ->
                        DsSheetOption(
                            label = opt.label,
                            detail = if (group.source == "admin") "Nomi credits" else group.label,
                            icon = if (group.source == "admin") Lucide.Sparkles else Lucide.Cpu,
                            chosen = opt.key == state.currentModel?.key,
                            onClick = {
                                onSelectDefault(opt.key)
                                defaultSheetOpen = false
                            },
                        )
                    }
                }
            }
        }
    }

    DsBottomSheet(codingSheetOpen, { codingSheetOpen = false }, "Coding model · Koda") {
        Column(Modifier.fillMaxWidth().padding(bottom = 12.dp)) {
            DsSheetOption(
                label = "Nomi default",
                detail = "Recommended coding model",
                icon = Lucide.Sparkles,
                chosen = state.codingKind == "default",
                onClick = {
                    onSelectCoding("default", null)
                    codingSheetOpen = false
                },
            )
            DsSheetOption(
                label = "Same as chat",
                detail = "Follows your chat model",
                icon = Lucide.Cpu,
                chosen = state.codingKind == "same_as_chat",
                onClick = {
                    onSelectCoding("same_as_chat", null)
                    codingSheetOpen = false
                },
            )
            state.adminModels.forEach { model ->
                DsSheetOption(
                    label = model.label,
                    detail = model.providerLabel,
                    icon = Lucide.Cpu,
                    chosen = state.codingKind == "admin" && state.codingAdminModelId == model.id,
                    onClick = {
                        onSelectCoding("admin", model.id)
                        codingSheetOpen = false
                    },
                )
            }
        }
    }

    val liveGroup = selectedGroup?.let { picked -> state.groups.firstOrNull { it.id == picked.id } ?: picked }
    DsBottomSheet(liveGroup != null, { selectedGroup = null }, liveGroup?.label ?: "") {
        if (liveGroup != null) {
            Column(
                Modifier.fillMaxWidth().padding(horizontal = SheetPad, vertical = 8.dp),
                verticalArrangement = Arrangement.spacedBy(SheetGap),
            ) {
                PhoneSettingsGroup(
                    label = "Models in picker",
                    rows = liveGroup.models.map { opt ->
                        SettingsRow(
                            label = opt.label,
                            sub = if (opt.locked) "Not included in your plan" else opt.modelId,
                            toggle = if (opt.locked) null else SettingsToggle(
                                checked = opt.enabled,
                                onChange = { onToggleVisibility(opt.key, it) },
                            ),
                        )
                    },
                )
                val connId = liveGroup.connectionId
                if (connId != null) {
                    PhoneSettingsGroup(
                        rows = listOf(
                            SettingsRow(
                                label = "Disconnect provider",
                                icon = Lucide.Trash,
                                danger = true,
                                busy = state.busy,
                                onClick = {
                                    onDisconnectProvider(connId) { selectedGroup = null }
                                },
                            ),
                        ),
                    )
                }
            }
        }
    }

    DsBottomSheet(catalogOpen, { catalogOpen = false }, "Connect a provider") {
        Column(Modifier.fillMaxWidth().padding(bottom = 12.dp)) {
            state.providers.forEach { provider ->
                DsSheetOption(
                    label = provider.name,
                    detail = provider.description,
                    icon = Lucide.Cpu,
                    onClick = {
                        catalogOpen = false
                        connectingProvider = provider
                    },
                )
            }
        }
    }

    val targetProvider = connectingProvider
    DsBottomSheet(targetProvider != null, { connectingProvider = null }, targetProvider?.name ?: "") {
        if (targetProvider != null) {
            var apiKey by remember(targetProvider.id) { mutableStateOf("") }
            var baseUrl by remember(targetProvider.id) { mutableStateOf(targetProvider.defaultBaseUrl.orEmpty()) }
            val needsUrl = targetProvider.authType == "none" || targetProvider.id == "custom" || targetProvider.defaultBaseUrl != null
            Column(
                Modifier.fillMaxWidth().padding(horizontal = SheetPad, vertical = 8.dp),
                verticalArrangement = Arrangement.spacedBy(SheetGap),
            ) {
                if (targetProvider.authType != "none") {
                    DsTextField(
                        label = "API key",
                        value = apiKey,
                        onValueChange = { apiKey = it },
                        placeholder = "sk-...",
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
                if (needsUrl) {
                    DsTextField(
                        label = "Base URL",
                        value = baseUrl,
                        onValueChange = { baseUrl = it },
                        placeholder = targetProvider.defaultBaseUrl ?: "https://...",
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
                DsButton(
                    label = if (state.busy) "Connecting…" else "Connect",
                    onClick = {
                        onConnectProvider(targetProvider.id, apiKey.ifBlank { null }, baseUrl.ifBlank { null }) {
                            connectingProvider = null
                        }
                    },
                    enabled = !state.busy && (targetProvider.authType == "none" || apiKey.isNotBlank()),
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        }
    }
}
