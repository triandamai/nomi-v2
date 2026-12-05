package ai.nomi.companion

import ai.nomi.designsystem.component.NomiButton
import ai.nomi.designsystem.component.NomiButtonSize
import ai.nomi.designsystem.component.NomiButtonVariant
import ai.nomi.designsystem.shape.AgentShape
import ai.nomi.designsystem.shape.NomiIdentity
import ai.nomi.designsystem.shape.agentIdentity
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

const val COMPANION_PANEL_TAG = "companion-panel"
const val COMPANION_INPUT_TAG = "companion-input"

/** The colours a companion surface draws with: the notch's black, or the bubble's theme surface. */
data class CompanionPalette(
    val surface: Color,
    val content: Color,
    val muted: Color,
    val field: Color,
    val chip: Color,
    val accent: Color,
    val onAccent: Color,
    val error: Color,
)

private const val NOTCH_BLACK_ARGB = 0xFF000000L
private const val NOTCH_FG_ARGB = 0xFFF4F7F5L
private const val NOTCH_ERROR_ARGB = 0xFFFFB4ABL
private const val NOTCH_MUTED_ALPHA = 0.66f
private const val NOTCH_FIELD_ALPHA = 0.12f
private const val NOTCH_CHIP_ALPHA = 0.08f

/** The notch's palette: pure black so it reads as part of the hardware notch. */
@Composable
fun notchPalette(): CompanionPalette {
    val foreground = Color(NOTCH_FG_ARGB)
    val colors = MaterialTheme.colorScheme
    return CompanionPalette(
        surface = Color(NOTCH_BLACK_ARGB),
        content = foreground,
        muted = foreground.copy(alpha = NOTCH_MUTED_ALPHA),
        field = foreground.copy(alpha = NOTCH_FIELD_ALPHA),
        chip = foreground.copy(alpha = NOTCH_CHIP_ALPHA),
        accent = colors.inversePrimary,
        onAccent = colors.onPrimaryContainer,
        error = Color(NOTCH_ERROR_ARGB),
    )
}

/** The bubble's palette: the theme's card surface. */
@Composable
fun surfacePalette(): CompanionPalette {
    val colors = MaterialTheme.colorScheme
    return CompanionPalette(
        surface = colors.surfaceContainerLowest,
        content = colors.onSurface,
        muted = colors.onSurfaceVariant,
        field = colors.surfaceContainerHigh,
        chip = colors.surfaceContainerLow,
        accent = colors.primary,
        onAccent = colors.onPrimary,
        error = colors.error,
    )
}

private val HeaderAvatar = 30.dp
private val CrewAvatar = 22.dp
private val SectionGap = 10.dp
private val RowGap = 8.dp
private val SmallGap = 4.dp
private val RowContentGap = 10.dp
private val RowPaddingH = 10.dp
private val RowPaddingV = 8.dp
private val PillPaddingH = 8.dp
private val PillPaddingV = 3.dp
private val CardCorner = 14.dp
private const val FILL = 1f
private const val TITLE_WEIGHT = 700
private const val BODY_MAX_LINES = 3
private const val STATUS_PILL_BG_ALPHA = 0.16f
private const val ERROR_BG_ALPHA = 0.14f

/**
 * The open companion, shared by the desktop notch and the Android bubble: shows the latest event,
 * which agents are currently running, and their live status — compact and activity-focused.
 */
@Composable
fun CompanionPanel(
    overview: CompanionOverview,
    card: CompanionCard?,
    working: ai.nomi.data.CompanionSignal.Working?,
    palette: CompanionPalette,
    onAsk: (text: String, sessionId: String?) -> Unit = { _, _ -> },
    onOpenLink: (String) -> Unit,
    onOpenApp: () -> Unit,
    onNewConversation: () -> Unit = {},
    onOpenConversation: () -> Unit = onOpenApp,
    modifier: Modifier = Modifier,
    lookAt: Offset? = null,
    /** In a fixed-height surface (the notch) the activity list fills available height; elsewhere it hugs content. */
    fillHeight: Boolean = false,
    trailing: @Composable () -> Unit = {},
) {
    val activeCrew = remember(overview.crew, working) {
        if (overview.crew.isNotEmpty()) {
            overview.crew
        } else if (working != null) {
            listOf(
                CompanionCrewMember(
                    agentType = working.agentType,
                    name = working.agentType.replaceFirstChar { it.uppercase() },
                    phase = working.phase,
                    sessionId = "",
                    chatTitle = "Active now",
                ),
            )
        } else {
            emptyList()
        }
    }
    Column(modifier.testTag(COMPANION_PANEL_TAG), verticalArrangement = Arrangement.spacedBy(SectionGap)) {
        PanelHeader(card, activeCrew, working, palette, lookAt, onOpenLink, onOpenApp, trailing)
        Column(
            Modifier.weight(FILL, fill = fillHeight).verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(SectionGap),
        ) {
            if (activeCrew.isNotEmpty()) {
                ActiveAgentsSection(activeCrew, palette, onOpenLink, onOpenApp)
            }
            card?.let { LatestEventCard(it, palette, onOpenLink) }
            if (activeCrew.isEmpty() && card == null) {
                QuietActivityRow(palette)
            }
        }
    }
}

@Composable
private fun PanelHeader(
    card: CompanionCard?,
    activeCrew: List<CompanionCrewMember>,
    working: ai.nomi.data.CompanionSignal.Working?,
    palette: CompanionPalette,
    lookAt: Offset?,
    onOpenLink: (String) -> Unit,
    onOpenApp: () -> Unit,
    trailing: @Composable () -> Unit,
) {
    val primaryMember = activeCrew.firstOrNull()
    val agentKey = primaryMember?.agentType ?: working?.agentType ?: card?.agentType
    val isWorking = activeCrew.isNotEmpty() || working != null
    val title = when {
        card != null -> card.title
        activeCrew.size == 1 -> primaryMember!!.name
        activeCrew.size > 1 -> "${activeCrew.size} agents running"
        else -> "Nomi"
    }
    val status = when {
        activeCrew.size == 1 -> formatAgentPhase(primaryMember!!.phase)
        activeCrew.size > 1 -> activeCrew.joinToString(" · ") { it.name }
        working != null -> formatAgentPhase(working.phase)
        card != null -> "Latest event"
        else -> "All quiet"
    }
    val primaryLink = card?.link ?: primaryMember?.sessionId?.takeIf { it.isNotBlank() }?.let { "/chat/$it" }
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(RowGap)) {
        AgentShape(
            identity = agentKey?.let(::agentIdentity) ?: NomiIdentity,
            size = HeaderAvatar,
            working = isWorking,
            face = true,
            lookAt = lookAt,
        )
        Column(Modifier.weight(FILL)) {
            Text(
                title,
                style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight(TITLE_WEIGHT)),
                color = palette.content,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(status, style = NomiTheme.metaStyle, color = palette.muted, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        NomiButton(
            onClick = { if (primaryLink != null) onOpenLink(primaryLink) else onOpenApp() },
            variant = NomiButtonVariant.Tonal,
            size = NomiButtonSize.Small,
        ) {
            Text(if (primaryLink != null) "Open" else "Open Nomi")
        }
        trailing()
    }
}

@Composable
private fun LatestEventCard(card: CompanionCard, palette: CompanionPalette, onOpenLink: (String) -> Unit) {
    val isError = card is CompanionCard.Activity && card.isError
    val containerColor = if (isError) palette.error.copy(alpha = ERROR_BG_ALPHA) else palette.chip
    Column(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(CardCorner))
            .background(containerColor)
            .clickable(role = Role.Button, onClick = { onOpenLink(card.link) })
            .padding(horizontal = RowPaddingH, vertical = RowPaddingV),
        verticalArrangement = Arrangement.spacedBy(SmallGap),
    ) {
        Text(
            if (isError) "Needs attention" else "Latest event",
            style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.SemiBold),
            color = if (isError) palette.error else palette.muted,
        )
        Text(
            card.body,
            style = MaterialTheme.typography.bodySmall,
            color = if (isError) palette.error else palette.content,
            maxLines = BODY_MAX_LINES,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
private fun ActiveAgentsSection(
    crew: List<CompanionCrewMember>,
    palette: CompanionPalette,
    onOpenLink: (String) -> Unit,
    onOpenApp: () -> Unit,
) {
    Column(verticalArrangement = Arrangement.spacedBy(SmallGap)) {
        Text(
            "Running now",
            style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.SemiBold),
            color = palette.muted,
        )
        crew.forEach { member ->
            val onClick = if (member.sessionId.isNotBlank()) {
                { onOpenLink("/chat/${member.sessionId}") }
            } else {
                onOpenApp
            }
            Row(
                Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(CardCorner))
                    .background(palette.chip)
                    .clickable(role = Role.Button, onClick = onClick)
                    .padding(horizontal = RowPaddingH, vertical = RowPaddingV),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(RowContentGap),
            ) {
                AgentShape(agentIdentity(member.agentType), CrewAvatar, working = true, face = true)
                Column(Modifier.weight(FILL)) {
                    Text(
                        member.name,
                        style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.SemiBold),
                        color = palette.content,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        member.chatTitle,
                        style = NomiTheme.metaStyle,
                        color = palette.muted,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Text(
                    formatAgentPhase(member.phase),
                    style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Medium),
                    color = palette.accent,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier
                        .clip(CircleShape)
                        .background(palette.accent.copy(alpha = STATUS_PILL_BG_ALPHA))
                        .padding(horizontal = PillPaddingH, vertical = PillPaddingV),
                )
            }
        }
    }
}

@Composable
private fun QuietActivityRow(palette: CompanionPalette) {
    Box(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(CardCorner))
            .background(palette.chip)
            .padding(horizontal = RowPaddingH, vertical = RowPaddingV),
    ) {
        Text(
            "No active agents · You’re all caught up",
            style = MaterialTheme.typography.bodySmall,
            color = palette.muted,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}
