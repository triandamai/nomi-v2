package ai.nomi.feature.settings

import ai.nomi.data.THEME_SYSTEM
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvCard
import ai.nomi.designsystem.v4.NvSettingRow
import ai.nomi.designsystem.v4.NvSwitch
import ai.nomi.designsystem.v4.NvTopBar
import ai.nomi.designsystem.v4.NvType
import ai.nomi.network.ProfileDto
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle

const val SETTINGS_SCREEN_TAG = "settings-screen"

private val ContentMaxWidth = 820.dp
private val PhonePadH = 16.dp
private val DesktopPadH = 24.dp
private val SectionGap = 16.dp
private val BottomScrollPadding = 28.dp
private val AvatarSize = 40.dp

@Composable
fun SettingsScreen(
    viewModel: SettingsViewModel,
    modifier: Modifier = Modifier,
    onOpenConnections: () -> Unit = {},
    onOpenDesignSystem: () -> Unit = {},
) {
    val profile by viewModel.profile.collectAsStateWithLifecycle()
    val theme by viewModel.theme.collectAsStateWithLifecycle()
    val timezone by viewModel.timezone.collectAsStateWithLifecycle()
    val language by viewModel.language.collectAsStateWithLifecycle()
    val islandEnabled by viewModel.islandEnabled.collectAsStateWithLifecycle()
    val bubbleEnabled by viewModel.bubbleEnabled.collectAsStateWithLifecycle()
    val soundsEnabled by viewModel.soundsEnabled.collectAsStateWithLifecycle()
    SettingsContent(
        profile = profile,
        onSignOut = viewModel::signOut,
        modifier = modifier,
        theme = theme,
        onSelectTheme = viewModel::selectTheme,
        timezone = timezone,
        onSelectTimezone = viewModel::selectTimezone,
        language = language,
        onSelectLanguage = viewModel::selectLanguage,
        islandEnabled = islandEnabled,
        onIslandEnabledChange = viewModel::setIslandEnabled,
        bubbleEnabled = bubbleEnabled,
        onBubbleEnabledChange = viewModel::setBubbleEnabled,
        soundsEnabled = soundsEnabled,
        onSoundsEnabledChange = viewModel::setSoundsEnabled,
        onOpenConnections = onOpenConnections,
        onOpenDesignSystem = onOpenDesignSystem,
    )
}

@Composable
fun SettingsContent(
    profile: ProfileDto?,
    onSignOut: () -> Unit,
    modifier: Modifier = Modifier,
    theme: String = THEME_SYSTEM,
    onSelectTheme: (String) -> Unit = {},
    timezone: String = "UTC",
    onSelectTimezone: (String) -> Unit = {},
    language: String = LANGUAGE_EN,
    onSelectLanguage: (String) -> Unit = {},
    islandEnabled: Boolean = true,
    onIslandEnabledChange: (Boolean) -> Unit = {},
    bubbleEnabled: Boolean = true,
    onBubbleEnabledChange: (Boolean) -> Unit = {},
    soundsEnabled: Boolean = true,
    onSoundsEnabledChange: (Boolean) -> Unit = {},
    onOpenConnections: () -> Unit = {},
    onOpenDesignSystem: () -> Unit = {},
) {
    val phone = isPhoneLayout()
    val padH = if (phone) PhonePadH else DesktopPadH
    val safePad = if (phone) Modifier.statusBarsPadding() else Modifier.safeDrawingPadding()
    val name = profile?.displayName?.takeIf { it.isNotBlank() } ?: profile?.username
    val displayTitle = name ?: profile?.email ?: "Your account"
    val initials = remember(displayTitle) {
        displayTitle.split(Regex("\\s+")).filter { it.isNotEmpty() }.joinToString("") { it.first().toString() }.take(2).uppercase()
    }

    Column(
        modifier
            .fillMaxSize()
            .background(Nv.bg)
            .then(safePad)
            .testTag(SETTINGS_SCREEN_TAG),
    ) {
        NvTopBar(
            title = "Settings",
            subtitle = "Appearance, language, companion, and account",
            frosted = true,
        )

        Box(
            Modifier.weight(1f).fillMaxWidth(),
            contentAlignment = Alignment.TopCenter,
        ) {
            Column(
                Modifier
                    .widthIn(max = ContentMaxWidth)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .padding(start = padH, end = padH, top = SectionGap, bottom = BottomScrollPadding),
                verticalArrangement = Arrangement.spacedBy(SectionGap),
            ) {
                NvCard(contentPadding = PaddingValues(16.dp)) {
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Box(
                            Modifier
                                .size(AvatarSize)
                                .clip(CircleShape)
                                .background(Nv.surface2)
                                .border(1.dp, Nv.border, CircleShape),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = initials,
                                style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                                color = Nv.text,
                            )
                        }
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(
                                text = displayTitle,
                                style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                                color = Nv.text,
                            )
                            if (name != null && !profile?.email.isNullOrBlank()) {
                                Text(
                                    text = profile.email.orEmpty(),
                                    style = NvType.meta,
                                    color = Nv.text3,
                                )
                            }
                        }
                    }
                }

                SettingsSectionLabel("Appearance")
                AppearancePicker(
                    mode = theme,
                    onSelectMode = onSelectTheme,
                )

                SettingsSectionLabel("Language & region")
                LanguagePicker(
                    language = language,
                    onSelectLanguage = onSelectLanguage,
                )
                TimezonePicker(
                    currentTimezone = timezone,
                    onSelectTimezone = onSelectTimezone,
                )

                SettingsSectionLabel("Companion")
                NvCard(contentPadding = PaddingValues(0.dp)) {
                    NvSettingRow(
                        title = "Dynamic Island",
                        hint = "Top-of-screen pill that expands on hover",
                        onClick = { onIslandEnabledChange(!islandEnabled) },
                        trailing = {
                            NvSwitch(
                                checked = islandEnabled,
                                onCheckedChange = onIslandEnabledChange,
                                contentDescription = "Toggle Dynamic Island",
                            )
                        },
                    )
                    Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                    NvSettingRow(
                        title = "Chat head bubble",
                        hint = "Floating bubble for live replies and quick chat",
                        onClick = { onBubbleEnabledChange(!bubbleEnabled) },
                        trailing = {
                            NvSwitch(
                                checked = bubbleEnabled,
                                onCheckedChange = onBubbleEnabledChange,
                                contentDescription = "Toggle Chat head bubble",
                            )
                        },
                    )
                    Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                    NvSettingRow(
                        title = "Sounds",
                        hint = "A short sound as the companion opens, closes and moves",
                        onClick = { onSoundsEnabledChange(!soundsEnabled) },
                        trailing = {
                            NvSwitch(
                                checked = soundsEnabled,
                                onCheckedChange = onSoundsEnabledChange,
                                contentDescription = "Toggle Sounds",
                            )
                        },
                    )
                }

                SettingsSectionLabel("Integrations")
                NvCard(contentPadding = PaddingValues(0.dp)) {
                    NvSettingRow(
                        title = "Connections",
                        hint = "Google Workspace, Hevy and health integrations",
                        leadingIcon = Lucide.Link,
                        onClick = onOpenConnections,
                        trailing = { DsIcon(Lucide.ChevronRight, 16.dp, Nv.text3) },
                    )
                }

                SettingsSectionLabel("About")
                NvCard(contentPadding = PaddingValues(0.dp)) {
                    NvSettingRow(
                        title = "Design system",
                        hint = "Every component, as on the web's design sheets",
                        leadingIcon = Lucide.Sparkles,
                        onClick = onOpenDesignSystem,
                        trailing = { DsIcon(Lucide.ChevronRight, 16.dp, Nv.text3) },
                    )
                }

                NvCard(contentPadding = PaddingValues(0.dp)) {
                    Row(
                        Modifier
                            .fillMaxWidth()
                            .heightIn(min = 48.dp)
                            .clickable(role = Role.Button, onClick = onSignOut)
                            .padding(horizontal = 16.dp, vertical = 12.dp),
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        DsIcon(Lucide.LogOut, 16.dp, Nv.danger)
                        Text(
                            text = "Log out",
                            style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                            color = Nv.danger,
                        )
                    }
                }

                Text(
                    text = "Nomi for ${platformName()}",
                    style = NvType.meta,
                    color = Nv.text3,
                )
            }
        }
    }
}

@Composable
private fun SettingsSectionLabel(text: String) {
    Text(
        text = text,
        style = NvType.meta.copy(fontWeight = FontWeight.SemiBold),
        color = Nv.text3,
        modifier = Modifier.padding(horizontal = 4.dp).semantics { heading() },
    )
}
