package ai.nomi.app.screens.connections

import ai.nomi.designsystem.component.NomiCard
import ai.nomi.designsystem.component.NomiFilterChip
import ai.nomi.designsystem.component.NomiListPanel
import ai.nomi.designsystem.component.NomiLoadingIndicator
import ai.nomi.designsystem.component.NomiRow
import ai.nomi.designsystem.component.NomiSectionHeader
import ai.nomi.designsystem.component.NomiTextField
import ai.nomi.designsystem.icon.NomiIcon
import ai.nomi.designsystem.icon.NomiIcons
import ai.nomi.designsystem.layout.NomiPage
import ai.nomi.designsystem.shape.AgentShape
import ai.nomi.designsystem.shape.agentIdentity
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import ai.nomi.app.resources.Res
import ai.nomi.app.resources.connections_health
import ai.nomi.app.resources.connections_intro
import ai.nomi.app.resources.connections_loading
import ai.nomi.app.resources.connections_no_match
import ai.nomi.app.resources.connections_productivity
import ai.nomi.app.resources.connections_search
import ai.nomi.app.resources.connections_title
import ai.nomi.app.resources.connections_used_by
import ai.nomi.app.resources.memory_search
import ai.nomi.designsystem.i18n.resolve
import org.jetbrains.compose.resources.stringResource

private const val FONT_WEIGHT_BOLD = 700
private const val FONT_WEIGHT_SEMI = 600

private val SectionSpacing = 20.dp
private val InnerCardPadding = 16.dp
private val SmallSpacing = 8.dp
private val AgentAvatarSize = 36.dp
private val BadgePaddingH = 8.dp
private val BadgePaddingV = 4.dp
private val BadgeCorner = 8.dp
private val BottomListPadding = 32.dp

@Composable
fun ConnectionsScreen(
    viewModel: ConnectionsViewModel,
    modifier: Modifier = Modifier,
) {
    val state by viewModel.uiState.collectAsStateWithLifecycle()

    NomiPage(
        title = stringResource(Res.string.connections_title),
        modifier = modifier,
    ) {
        if (state.loading && state.overview == null) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                NomiLoadingIndicator(contentDescription = stringResource(Res.string.connections_loading))
            }
        } else {
            ConnectionsContent(
                state = state,
                onQueryChange = viewModel::setQuery,
            )
        }
    }
}

@Composable
private fun ConnectionsContent(
    state: ConnectionsUiState,
    onQueryChange: (String) -> Unit,
) {
    val categories = listOf(
        CATEGORY_PRODUCTIVITY to stringResource(Res.string.connections_productivity),
        CATEGORY_HEALTH to stringResource(Res.string.connections_health),
    )
    val descriptions = state.connectors.associate { it.id to stringResource(it.description) }
    val query = state.query.trim()
    val shown = state.connectors.filter {
        query.isEmpty() ||
            it.name.contains(query, ignoreCase = true) ||
            descriptions[it.id].orEmpty().contains(query, ignoreCase = true) ||
            it.agent.contains(query, ignoreCase = true)
    }

    Column(
        Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(bottom = BottomListPadding),
        verticalArrangement = Arrangement.spacedBy(SectionSpacing),
    ) {
        Text(
            stringResource(Res.string.connections_intro),
            style = MaterialTheme.typography.bodyLarge,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )

        NomiTextField(
            value = state.query,
            onValueChange = onQueryChange,
            label = stringResource(Res.string.memory_search),
            placeholder = stringResource(Res.string.connections_search),
            modifier = Modifier.fillMaxWidth(),
        )

        categories.forEach { (category, title) ->
            val itemsInCategory = shown.filter { it.category == category }
            if (itemsInCategory.isNotEmpty()) {
                NomiSectionHeader(title)
                NomiListPanel {
                    itemsInCategory.forEach { connector ->
                        ConnectorRow(connector, descriptions[connector.id].orEmpty())
                    }
                }
            }
        }

        if (shown.isEmpty()) {
            NomiListPanel {
                Box(Modifier.fillMaxWidth().padding(InnerCardPadding), contentAlignment = Alignment.Center) {
                    Text(
                        stringResource(Res.string.connections_no_match, state.query),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
        }
    }
}

@Composable
private fun ConnectorRow(connector: ConnectorItem, description: String) {
    val colors = MaterialTheme.colorScheme
    val badgeBg = when {
        connector.connected -> colors.primaryContainer
        connector.soon -> colors.surfaceContainerHighest
        else -> colors.surfaceContainerHigh
    }
    val badgeInk = when {
        connector.connected -> colors.onPrimaryContainer
        connector.soon -> colors.onSurfaceVariant
        else -> colors.onSurfaceVariant
    }

    Row(
        Modifier
            .fillMaxWidth()
            .padding(horizontal = InnerCardPadding, vertical = SmallSpacing),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(SmallSpacing),
    ) {
        AgentShape(
            identity = agentIdentity(connector.agent),
            size = AgentAvatarSize,
        )
        Column(Modifier.weight(1f)) {
            Text(
                connector.name,
                style = MaterialTheme.typography.bodyLarge.copy(fontWeight = FontWeight(FONT_WEIGHT_SEMI)),
                color = colors.onSurface,
            )
            Text(
                stringResource(Res.string.connections_used_by, description, connector.agent),
                style = MaterialTheme.typography.bodyMedium,
                color = colors.onSurfaceVariant,
            )
        }
        Box(
            Modifier
                .clip(RoundedCornerShape(BadgeCorner))
                .background(badgeBg)
                .padding(horizontal = BadgePaddingH, vertical = BadgePaddingV),
        ) {
            Text(
                text = connector.statusText.resolve(),
                style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight(FONT_WEIGHT_SEMI)),
                color = badgeInk,
            )
        }
    }
}
