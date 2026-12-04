package ai.nomi.feature.settings

import ai.nomi.data.THEME_DARK
import ai.nomi.data.THEME_LIGHT
import ai.nomi.data.THEME_SYSTEM
import ai.nomi.designsystem.component.NomiButtonGroup
import ai.nomi.designsystem.component.NomiFilterChip
import ai.nomi.designsystem.component.NomiListPanel
import ai.nomi.designsystem.component.NomiRow
import ai.nomi.designsystem.component.NomiSectionHeader
import ai.nomi.designsystem.component.NomiSwitch
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.icon.NomiIcon
import ai.nomi.designsystem.icon.NomiIcons
import ai.nomi.designsystem.layout.NomiPage
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.network.ProfileDto
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import ai.nomi.feature.settings.resources.Res
import ai.nomi.feature.settings.resources.settings_about
import ai.nomi.feature.settings.resources.settings_appearance
import ai.nomi.feature.settings.resources.settings_bubble
import ai.nomi.feature.settings.resources.settings_bubble_about
import ai.nomi.feature.settings.resources.settings_companion
import ai.nomi.feature.settings.resources.settings_connections
import ai.nomi.feature.settings.resources.settings_connections_about
import ai.nomi.feature.settings.resources.settings_design_system
import ai.nomi.feature.settings.resources.settings_design_system_about
import ai.nomi.feature.settings.resources.settings_drawer
import ai.nomi.feature.settings.resources.settings_home_layout
import ai.nomi.feature.settings.resources.settings_integrations
import ai.nomi.feature.settings.resources.settings_integrations_about
import ai.nomi.feature.settings.resources.settings_island
import ai.nomi.feature.settings.resources.settings_island_about
import ai.nomi.feature.settings.resources.settings_log_out
import ai.nomi.feature.settings.resources.settings_platform
import ai.nomi.feature.settings.resources.settings_your_account
import org.jetbrains.compose.resources.stringResource
import ai.nomi.feature.settings.resources.settings_title

const val SETTINGS_SCREEN_TAG = "settings-screen"

private val IconBadgeSize = 36.dp
private val AppearanceInnerPadding = 12.dp
private val AppearanceGap = 12.dp
private val ChipGap = 8.dp
private val SectionGap = 16.dp
private val BottomScrollPadding = 24.dp
private val ToggleRowHorizontalPadding = 12.dp
private val ToggleRowVerticalPadding = 8.dp
private val ToggleRowGap = 14.dp
private const val FILL = 1f
private const val TITLE_WEIGHT = 650

@Composable
fun SettingsScreen(
    viewModel: SettingsViewModel,
    modifier: Modifier = Modifier,
    onOpenConnections: () -> Unit = {},
    onOpenDesignSystem: () -> Unit = {},
) {
    val profile by viewModel.profile.collectAsStateWithLifecycle()
    val theme by viewModel.theme.collectAsStateWithLifecycle()
    val homeLayout by viewModel.homeLayout.collectAsStateWithLifecycle()
    val drawerPins by viewModel.drawerPins.collectAsStateWithLifecycle()
    val drawerRecents by viewModel.drawerRecents.collectAsStateWithLifecycle()
    val drawerRecentsLimit by viewModel.drawerRecentsLimit.collectAsStateWithLifecycle()
    val timezone by viewModel.timezone.collectAsStateWithLifecycle()
    val islandEnabled by viewModel.islandEnabled.collectAsStateWithLifecycle()
    val bubbleEnabled by viewModel.bubbleEnabled.collectAsStateWithLifecycle()
    SettingsContent(
        profile = profile,
        onSignOut = viewModel::signOut,
        modifier = modifier,
        theme = theme,
        onSelectTheme = viewModel::selectTheme,
        homeLayout = homeLayout,
        onSelectHomeLayout = viewModel::selectHomeLayout,
        drawerPins = drawerPins,
        onMovePin = viewModel::movePin,
        onUnpin = viewModel::togglePin,
        onPin = viewModel::togglePin,
        drawerRecents = drawerRecents,
        onToggleDrawerRecents = viewModel::toggleDrawerRecents,
        drawerRecentsLimit = drawerRecentsLimit,
        onSelectDrawerRecentsLimit = viewModel::selectDrawerRecentsLimit,
        timezone = timezone,
        onSelectTimezone = viewModel::selectTimezone,
        islandEnabled = islandEnabled,
        onIslandEnabledChange = viewModel::setIslandEnabled,
        bubbleEnabled = bubbleEnabled,
        onBubbleEnabledChange = viewModel::setBubbleEnabled,
        onOpenConnections = onOpenConnections,
        onOpenDesignSystem = onOpenDesignSystem,
    )
}

/** The account and preferences page: who is signed in, appearance, home layout, companion surfaces, and signing out. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun SettingsContent(
    profile: ProfileDto?,
    onSignOut: () -> Unit,
    modifier: Modifier = Modifier,
    theme: String = THEME_SYSTEM,
    onSelectTheme: (String) -> Unit = {},
    homeLayout: String = "stage",
    onSelectHomeLayout: (String) -> Unit = {},
    drawerPins: List<String> = emptyList(),
    onMovePin: (from: Int, to: Int) -> Unit = { _, _ -> },
    onUnpin: (String) -> Unit = {},
    onPin: (String) -> Unit = {},
    drawerRecents: Boolean = true,
    onToggleDrawerRecents: (Boolean) -> Unit = {},
    drawerRecentsLimit: Int = 10,
    onSelectDrawerRecentsLimit: (Int) -> Unit = {},
    timezone: String = "UTC",
    onSelectTimezone: (String) -> Unit = {},
    islandEnabled: Boolean = true,
    onIslandEnabledChange: (Boolean) -> Unit = {},
    bubbleEnabled: Boolean = true,
    onBubbleEnabledChange: (Boolean) -> Unit = {},
    onOpenConnections: () -> Unit = {},
    onOpenDesignSystem: () -> Unit = {},
) {
    NomiPage(title = stringResource(Res.string.settings_title), modifier = modifier.testTag(SETTINGS_SCREEN_TAG)) {
        Column(
            Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(bottom = BottomScrollPadding),
            verticalArrangement = Arrangement.spacedBy(SectionGap),
        ) {
            val name = profile?.displayName?.takeIf { it.isNotBlank() } ?: profile?.username
            NomiListPanel {
                NomiRow(
                    title = name ?: profile?.email ?: stringResource(Res.string.settings_your_account),
                    line = if (name != null) profile?.email else null,
                    onClick = null,
                    leading = { IconBadge(NomiIcons.Person, MaterialTheme.colorScheme.primaryContainer, MaterialTheme.colorScheme.onPrimaryContainer) },
                )
                NomiRow(
                    title = stringResource(Res.string.settings_connections),
                    line = stringResource(Res.string.settings_connections_about),
                    onClick = onOpenConnections,
                    leading = { IconBadge(NomiIcons.Link, MaterialTheme.colorScheme.secondaryContainer, MaterialTheme.colorScheme.onSecondaryContainer) },
                )
            }

            NomiSectionHeader(stringResource(Res.string.settings_appearance))
            AppearancePicker(
                mode = theme,
                onSelectMode = onSelectTheme,
            )

            NomiSectionHeader(stringResource(Res.string.settings_home_layout))
            HomeLayoutPicker(
                current = homeLayout,
                onSelectLayout = onSelectHomeLayout,
            )

            NomiSectionHeader(stringResource(Res.string.settings_drawer))
            DrawerCustomizer(
                pins = drawerPins,
                onMovePin = onMovePin,
                onUnpin = onUnpin,
                onPin = onPin,
                recentsEnabled = drawerRecents,
                onToggleRecents = onToggleDrawerRecents,
                recentsLimit = drawerRecentsLimit,
                onSelectRecentsLimit = onSelectDrawerRecentsLimit,
                currentTimezone = timezone,
                onSelectTimezone = onSelectTimezone,
            )

            NomiSectionHeader(stringResource(Res.string.settings_companion))
            NomiListPanel {
                CompanionToggleRow(
                    title = stringResource(Res.string.settings_island),
                    subtitle = stringResource(Res.string.settings_island_about),
                    checked = islandEnabled,
                    onCheckedChange = onIslandEnabledChange,
                )
                CompanionToggleRow(
                    title = stringResource(Res.string.settings_bubble),
                    subtitle = stringResource(Res.string.settings_bubble_about),
                    checked = bubbleEnabled,
                    onCheckedChange = onBubbleEnabledChange,
                )
            }

            NomiSectionHeader(stringResource(Res.string.settings_integrations))
            NomiListPanel {
                NomiRow(
                    title = stringResource(Res.string.settings_connections),
                    line = stringResource(Res.string.settings_integrations_about),
                    onClick = onOpenConnections,
                    leading = { IconBadge(NomiIcons.Link, MaterialTheme.colorScheme.secondaryContainer, MaterialTheme.colorScheme.onSecondaryContainer) },
                )
            }

            NomiSectionHeader(stringResource(Res.string.settings_about))
            NomiListPanel {
                NomiRow(
                    title = stringResource(Res.string.settings_design_system),
                    line = stringResource(Res.string.settings_design_system_about),
                    onClick = onOpenDesignSystem,
                    leading = { IconBadge(NomiIcons.Sparkle, MaterialTheme.colorScheme.tertiaryContainer, MaterialTheme.colorScheme.onTertiaryContainer) },
                )
            }

            NomiListPanel {
                NomiRow(
                    title = stringResource(Res.string.settings_log_out),
                    onClick = onSignOut,
                    leading = { IconBadge(NomiIcons.Logout, MaterialTheme.colorScheme.errorContainer, MaterialTheme.colorScheme.onErrorContainer) },
                )
            }
            Text(stringResource(Res.string.settings_platform, platformName()), style = NomiTheme.metaStyle, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

@Composable
private fun CompanionToggleRow(
    title: String,
    subtitle: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    Row(
        Modifier
            .fillMaxWidth()
            .padding(horizontal = ToggleRowHorizontalPadding, vertical = ToggleRowVerticalPadding),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(ToggleRowGap),
    ) {
        Column(Modifier.weight(FILL)) {
            Text(
                title,
                style = MaterialTheme.typography.bodyLarge.copy(fontWeight = FontWeight(TITLE_WEIGHT)),
                color = colors.onSurface,
            )
            Text(
                subtitle,
                style = MaterialTheme.typography.bodyMedium,
                color = colors.onSurfaceVariant,
            )
        }
        NomiSwitch(checked = checked, onCheckedChange = onCheckedChange)
    }
}

@Composable
private fun IconBadge(glyph: NomiGlyph, container: Color, ink: Color) {
    Box(Modifier.size(IconBadgeSize).clip(CircleShape).background(container), contentAlignment = Alignment.Center) {
        NomiIcon(glyph, contentDescription = null, tint = ink)
    }
}
