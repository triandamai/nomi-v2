package ai.nomi.app.screens.models

import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvCard
import ai.nomi.designsystem.v4.NvInput
import ai.nomi.designsystem.v4.NvModalSurface
import ai.nomi.designsystem.v4.NvSettingRow
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvSwitch
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.nvCardSurface
import ai.nomi.designsystem.v4.tabular
import ai.nomi.network.LlmProviderDto
import ai.nomi.network.ModelGroupDto
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle

const val MODELS_SCREEN_TAG = "models-screen"

private val ScreenSide = 16.dp
private val ScreenGap = 20.dp
private val ScreenBottom = 24.dp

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
            .background(Nv.bg)
            .statusBarsPadding()
            .testTag(MODELS_SCREEN_TAG),
    ) {
        Row(
            Modifier.fillMaxWidth().height(48.dp).padding(horizontal = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                Modifier
                    .heightIn(min = 44.dp)
                    .clip(NvShapes.pill)
                    .clickable(role = Role.Button, onClick = onBack)
                    .padding(start = 4.dp, end = 10.dp),
                horizontalArrangement = Arrangement.spacedBy(2.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                DsIcon(Lucide.ChevronLeft, 20.dp, Nv.text)
                Text(
                    text = "You",
                    style = NvType.body.copy(fontWeight = FontWeight.Medium),
                    color = Nv.text,
                    maxLines = 1,
                )
            }
            Spacer(Modifier.weight(1f))
        }

        Column(
            Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(bottom = ScreenBottom),
        ) {
            Text(
                text = "Models & providers",
                style = NvType.kpi.copy(fontSize = 30.sp, lineHeight = 34.sp, letterSpacing = (-0.6).sp),
                color = Nv.text,
                modifier = Modifier
                    .padding(start = 20.dp, end = 20.dp, top = 4.dp, bottom = 14.dp)
                    .semantics { heading() },
            )
            Column(
                Modifier.padding(horizontal = ScreenSide),
                verticalArrangement = Arrangement.spacedBy(ScreenGap),
            ) {
                if (state.error != null) {
                    NvStateBanner(
                        kind = NvStateKind.Error,
                        title = "Couldn't load models",
                        body = state.error,
                        actionLabel = if (state.groups.isEmpty()) "Try again" else null,
                        onAction = if (state.groups.isEmpty()) onRetry else null,
                    )
                }
                if (state.loading) {
                    NvStateBanner(kind = NvStateKind.Loading, title = "Loading models…")
                } else {
                    ModelsGroup(label = "Defaults") {
                        NvSettingRow(
                            title = "New chats",
                            leadingIcon = Lucide.Sparkles,
                            onClick = { defaultSheetOpen = true },
                            trailing = {
                                Text(
                                    text = state.currentModel?.label ?: "Not set",
                                    style = NvType.meta,
                                    color = Nv.text3,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                DsIcon(Lucide.ChevronRight, 14.dp, Nv.text3)
                            },
                        )
                        Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                        NvSettingRow(
                            title = "Coding · Koda",
                            leadingIcon = Lucide.Cpu,
                            onClick = { codingSheetOpen = true },
                            trailing = {
                                Text(
                                    text = codingLabel,
                                    style = NvType.meta,
                                    color = Nv.text3,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                DsIcon(Lucide.ChevronRight, 14.dp, Nv.text3)
                            },
                        )
                    }

                    if (state.groups.isNotEmpty()) {
                        ModelsGroup(label = "Providers") {
                            state.groups.forEachIndexed { index, group ->
                                val enabledCount = group.models.count { it.enabled && !it.locked }
                                val totalCount = group.models.size
                                val conn = group.connectionId?.let { cid -> state.connections.firstOrNull { it.id == cid } }
                                NvSettingRow(
                                    title = group.label,
                                    hint = conn?.apiKeyMasked ?: conn?.baseUrl,
                                    leadingIcon = if (group.source == "admin") Lucide.Sparkles else Lucide.Cpu,
                                    onClick = { selectedGroup = group },
                                    trailing = {
                                        Text(
                                            text = group.error ?: "$enabledCount of $totalCount in picker",
                                            style = NvType.meta.tabular(),
                                            color = if (group.error != null) Nv.danger else Nv.text3,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                        DsIcon(Lucide.ChevronRight, 14.dp, Nv.text3)
                                    },
                                )
                                if (index < state.groups.lastIndex) {
                                    Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                                }
                            }
                        }
                    }

                    if (state.providers.isNotEmpty()) {
                        ModelsGroup(label = "Bring your own key") {
                            NvSettingRow(
                                title = "Connect a provider",
                                leadingIcon = Lucide.Plus,
                                onClick = { catalogOpen = true },
                                trailing = { DsIcon(Lucide.ChevronRight, 14.dp, Nv.text3) },
                            )
                        }
                    }
                }
            }
        }
    }

    if (defaultSheetOpen) {
        NvModalSurface(
            onDismiss = { defaultSheetOpen = false },
            title = "Default model for new chats",
        ) {
            state.groups.forEach { group ->
                val pickable = group.models.filter { it.enabled && !it.locked }
                if (pickable.isNotEmpty()) {
                    Text(
                        text = group.label.uppercase(),
                        style = NvType.monoSm.copy(fontWeight = FontWeight.Medium, letterSpacing = 0.6.sp),
                        color = Nv.text3,
                    )
                    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        pickable.forEach { opt ->
                            ModelOptionRow(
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
    }

    if (codingSheetOpen) {
        NvModalSurface(
            onDismiss = { codingSheetOpen = false },
            title = "Coding model · Koda",
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                ModelOptionRow(
                    label = "Nomi default",
                    detail = "Recommended coding model",
                    icon = Lucide.Sparkles,
                    chosen = state.codingKind == "default",
                    onClick = {
                        onSelectCoding("default", null)
                        codingSheetOpen = false
                    },
                )
                ModelOptionRow(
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
                    ModelOptionRow(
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
    }

    val liveGroup = selectedGroup?.let { picked -> state.groups.firstOrNull { it.id == picked.id } ?: picked }
    if (liveGroup != null) {
        NvModalSurface(
            onDismiss = { selectedGroup = null },
            title = liveGroup.label,
        ) {
            ModelsGroup(label = "Models in picker") {
                liveGroup.models.forEachIndexed { index, opt ->
                    NvSettingRow(
                        title = opt.label,
                        hint = if (opt.locked) "Not included in your plan" else opt.modelId,
                        onClick = if (opt.locked) null else { { onToggleVisibility(opt.key, !opt.enabled) } },
                        trailing = if (opt.locked) null else {
                            {
                                NvSwitch(
                                    checked = opt.enabled,
                                    onCheckedChange = { onToggleVisibility(opt.key, it) },
                                    contentDescription = "Toggle ${opt.label}",
                                )
                            }
                        },
                    )
                    if (index < liveGroup.models.lastIndex) {
                        Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                    }
                }
            }
            val connId = liveGroup.connectionId
            if (connId != null) {
                NvButton(
                    label = "Disconnect provider",
                    onClick = { onDisconnectProvider(connId) { selectedGroup = null } },
                    variant = NvButtonVariant.Danger,
                    size = NvButtonSize.Lg,
                    fullWidth = true,
                    enabled = !state.busy,
                    loading = state.busy,
                    leadingIcon = Lucide.Trash,
                )
            }
        }
    }

    if (catalogOpen) {
        NvModalSurface(
            onDismiss = { catalogOpen = false },
            title = "Connect a provider",
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                state.providers.forEach { provider ->
                    ModelOptionRow(
                        label = provider.name,
                        detail = provider.description,
                        icon = Lucide.Cpu,
                        chosen = false,
                        onClick = {
                            catalogOpen = false
                            connectingProvider = provider
                        },
                    )
                }
            }
        }
    }

    val targetProvider = connectingProvider
    if (targetProvider != null) {
        var apiKey by remember(targetProvider.id) { mutableStateOf("") }
        var baseUrl by remember(targetProvider.id) { mutableStateOf(targetProvider.defaultBaseUrl.orEmpty()) }
        val needsUrl = targetProvider.authType == "none" || targetProvider.id == "custom" || targetProvider.defaultBaseUrl != null
        NvModalSurface(
            onDismiss = { connectingProvider = null },
            title = targetProvider.name,
            subtitle = targetProvider.description.takeIf { it.isNotBlank() },
        ) {
            if (targetProvider.authType != "none") {
                NvInput(
                    value = apiKey,
                    onValueChange = { apiKey = it },
                    label = "API key",
                    placeholder = "sk-...",
                    isPassword = true,
                )
            }
            if (needsUrl) {
                NvInput(
                    value = baseUrl,
                    onValueChange = { baseUrl = it },
                    label = "Base URL",
                    placeholder = targetProvider.defaultBaseUrl ?: "https://...",
                )
            }
            NvButton(
                label = if (state.busy) "Connecting…" else "Connect",
                onClick = {
                    onConnectProvider(targetProvider.id, apiKey.ifBlank { null }, baseUrl.ifBlank { null }) {
                        connectingProvider = null
                    }
                },
                enabled = !state.busy && (targetProvider.authType == "none" || apiKey.isNotBlank()),
                loading = state.busy,
                variant = NvButtonVariant.Primary,
                size = NvButtonSize.Lg,
                fullWidth = true,
            )
        }
    }
}

@Composable
private fun ModelsGroup(
    label: String,
    content: @Composable androidx.compose.foundation.layout.ColumnScope.() -> Unit,
) {
    Column(
        Modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Text(
            text = label.uppercase(),
            style = NvType.monoSm.copy(fontWeight = FontWeight.Medium, letterSpacing = 0.6.sp),
            color = Nv.text3,
            modifier = Modifier.padding(horizontal = 4.dp).semantics { heading() },
        )
        NvCard(
            modifier = Modifier.fillMaxWidth(),
            contentPadding = PaddingValues(0.dp),
            content = content,
        )
    }
}

@Composable
private fun ModelOptionRow(
    label: String,
    detail: String?,
    icon: NomiGlyph,
    chosen: Boolean,
    onClick: () -> Unit,
) {
    val surfaceMod = if (chosen) {
        Modifier.nvCardSurface(shape = NvShapes.md, fill = Nv.surface2, borderColor = Nv.border, showSpecular = true)
    } else {
        Modifier.clip(NvShapes.md)
    }
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .then(surfaceMod)
            .semantics { selected = chosen }
            .clickable(role = Role.RadioButton, onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 10.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(icon, 16.dp, if (chosen) Nv.text else Nv.text2)
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = label,
                style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                color = Nv.text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (!detail.isNullOrEmpty()) {
                Text(
                    text = detail,
                    style = NvType.meta,
                    color = Nv.text3,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        Box(Modifier.size(18.dp), contentAlignment = Alignment.Center) {
            if (chosen) {
                DsIcon(Lucide.Check, 14.dp, Nv.accentText)
            }
        }
    }
}
