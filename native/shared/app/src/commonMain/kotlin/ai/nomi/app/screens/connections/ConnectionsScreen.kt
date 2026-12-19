package ai.nomi.app.screens.connections

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvBadge
import ai.nomi.designsystem.v4.NvBadgeTone
import ai.nomi.designsystem.v4.NvCard
import ai.nomi.designsystem.v4.NvInput
import ai.nomi.designsystem.v4.NvStateBanner
import ai.nomi.designsystem.v4.NvStateKind
import ai.nomi.designsystem.v4.NvTopBar
import ai.nomi.designsystem.v4.NvType
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle

private val ContentMaxWidth = 820.dp
private val PhonePadH = 16.dp
private val DesktopPadH = 24.dp
private val SectionSpacing = 18.dp
private val InnerPadH = 16.dp
private val InnerPadV = 12.dp
private val BottomListPadding = 32.dp

@Composable
fun ConnectionsScreen(
    viewModel: ConnectionsViewModel,
    modifier: Modifier = Modifier,
) {
    val state by viewModel.uiState.collectAsStateWithLifecycle()
    val phone = isPhoneLayout()
    val padH = if (phone) PhonePadH else DesktopPadH
    val safePad = if (phone) Modifier.statusBarsPadding() else Modifier.safeDrawingPadding()

    Column(
        modifier
            .fillMaxSize()
            .background(Nv.bg)
            .then(safePad),
    ) {
        NvTopBar(
            title = "Connections",
            subtitle = "Every app the crew can work in, grouped by kind and searchable.",
            frosted = true,
        )

        Box(
            Modifier.weight(1f).fillMaxWidth(),
            contentAlignment = Alignment.TopCenter,
        ) {
            if (state.loading && state.overview == null) {
                Box(
                    Modifier
                        .widthIn(max = ContentMaxWidth)
                        .fillMaxWidth()
                        .padding(horizontal = padH, vertical = SectionSpacing),
                ) {
                    NvStateBanner(kind = NvStateKind.Loading, title = "Loading connections…")
                }
            } else {
                ConnectionsContent(
                    state = state,
                    padH = padH,
                    onQueryChange = viewModel::setQuery,
                )
            }
        }
    }
}

@Composable
private fun ConnectionsContent(
    state: ConnectionsUiState,
    padH: androidx.compose.ui.unit.Dp,
    onQueryChange: (String) -> Unit,
) {
    val categories = listOf("Productivity", "Health")

    Column(
        Modifier
            .widthIn(max = ContentMaxWidth)
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(start = padH, end = padH, top = SectionSpacing, bottom = BottomListPadding),
        verticalArrangement = Arrangement.spacedBy(SectionSpacing),
    ) {
        NvInput(
            value = state.query,
            onValueChange = onQueryChange,
            placeholder = "Search connections...",
            leadingIcon = Lucide.Search,
            modifier = Modifier.fillMaxWidth(),
        )

        categories.forEach { category ->
            val itemsInCategory = state.filteredConnectors.filter { it.category == category }
            if (itemsInCategory.isNotEmpty()) {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(
                        text = category.uppercase(),
                        style = NvType.monoSm.copy(fontWeight = FontWeight.Medium, letterSpacing = 0.6.sp),
                        color = Nv.text3,
                        modifier = Modifier.padding(horizontal = 4.dp).semantics { heading() },
                    )
                    NvCard(contentPadding = PaddingValues(0.dp)) {
                        itemsInCategory.forEachIndexed { index, connector ->
                            ConnectorRow(connector)
                            if (index < itemsInCategory.lastIndex) {
                                Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                            }
                        }
                    }
                }
            }
        }

        if (state.filteredConnectors.isEmpty()) {
            NvStateBanner(
                kind = NvStateKind.Empty,
                title = "No matching connections",
                body = "No connections match \"${state.query}\".",
                mascot = Crew.Tara,
            )
        }
    }
}

@Composable
private fun ConnectorRow(connector: ConnectorItem) {
    val tone = when {
        connector.connected -> NvBadgeTone.Accent
        connector.soon -> NvBadgeTone.Neutral
        else -> NvBadgeTone.Info
    }

    Row(
        Modifier
            .fillMaxWidth()
            .padding(horizontal = InnerPadH, vertical = InnerPadV),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Mascot(
            agent = Crew.forAgentType(connector.agent),
            size = 24.dp,
            working = false,
        )
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = connector.name,
                style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                color = Nv.text,
            )
            Text(
                text = "${connector.description} · Used by ${connector.agent}",
                style = NvType.meta,
                color = Nv.text3,
            )
        }
        NvBadge(
            label = connector.statusText,
            tone = tone,
            dot = connector.connected,
        )
    }
}
