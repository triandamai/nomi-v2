package ai.nomi.app.screens.you

import ai.nomi.core.fill
import ai.nomi.data.AppStateStore
import ai.nomi.data.Executor
import ai.nomi.data.ProfileDto
import ai.nomi.data.UsageBriefDto
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.mobile.LargeTitle
import ai.nomi.designsystem.ds.mobile.ThemePickerButton
import ai.nomi.designsystem.ds.settings.PhoneLogOut
import ai.nomi.designsystem.ds.settings.PhonePerson
import ai.nomi.designsystem.ds.settings.PhonePlanCard
import ai.nomi.designsystem.ds.settings.PhoneSettingsGroup
import ai.nomi.designsystem.ds.settings.SettingsRow
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CoreCommand
import ai.nomi.network.ApiConfig
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlinx.coroutines.launch
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.koin.compose.koinInject

// The You tab on a phone: the page of frontend-new `(app)/settings/+page.svelte` (the `phone.current` branch). Native has no Crew, Models, Plan or
// Workspaces screens, so those rows (and the plan link) are left out; Memory, Connections, Money and Reminders are native's own. Legal's
// "Terms & privacy" opens the legal pages on the web (native has no legal screen); its icon is Shield (native's Lucide set has no Scale).

const val YOU_SCREEN_TAG = "you-screen"

private const val TITLE = "You" // nav_you
private const val GROUP_ACCOUNT = "Account" // settings_account
private const val GROUP_AI = "AI" // settings_ai
private const val GROUP_WORKSPACE = "Workspace" // settings_workspace
private const val GROUP_LIFE = "Life" // native's sidebar label for Money and Reminders
private const val GROUP_LEGAL = "Legal" // settings_group_legal
private const val ROW_PROFILE = "Profile" // settings_profile
private const val ROW_GENERAL = "General" // settings_general
private const val ROW_MEMORY = "Memory & context" // settings_memory
private const val ROW_CONNECTIONS = "Connections" // settings_connections
private const val ROW_MONEY = "Money" // native's sidebar label
private const val ROW_REMINDERS = "Reminders" // native's sidebar label
private const val ROW_LEGAL = "Terms & privacy" // settings_legal
private const val DETAIL_USERNAME = "@%s · Profile" // phone_you_detail
private const val PLAN = "%s plan" // usage_plan
private const val CAPTION = "%s / %s tokens this month" // usage_caption

private val ScreenBottom = 24.dp
private val ScreenSide = 16.dp
private val ScreenTop = 4.dp
private val ScreenGap = 20.dp

private const val THOUSAND = 1_000L
private const val MILLION = 1_000_000L
private const val ROUNDS_UP_TO_MILLION = 999_950L
private const val TENTHS = 10L

/** The web's `formatTokens`: whole tenths first, so 21 800 reads 21.8K and 1 000 000 reads 1M. */
internal fun formatTokens(tokens: Long): String {
    fun tenths(unit: Long): String {
        val t = tokens / (unit / TENTHS)
        return if (t % TENTHS == 0L) "${t / TENTHS}" else "${t / TENTHS}.${t % TENTHS}"
    }
    return when {
        tokens >= ROUNDS_UP_TO_MILLION -> "${if (tokens / MILLION >= 1) tenths(MILLION) else "1"}M"
        tokens >= THOUSAND -> "${tenths(THOUSAND)}K"
        else -> tokens.toString()
    }
}

/** Who's signed in, as You names them: the display name, else the username, else the email. */
internal class YouPerson(val name: String, val detail: String)

internal fun ProfileDto.toYouPerson(): YouPerson = YouPerson(
    name = displayName?.ifBlank { null } ?: username ?: email,
    detail = username?.takeIf { it.isNotBlank() }?.let { DETAIL_USERNAME.fill(it) } ?: ROW_PROFILE,
)

internal class YouPlan(val plan: String, val used: Float, val caption: String)

internal fun UsageBriefDto.toYouPlan(): YouPlan = YouPlan(
    plan = PLAN.fill(plan.name),
    used = if (plan.monthlyTokens > 0) minOf(tokensUsed.toFloat() / plan.monthlyTokens, 1f) else 0f,
    caption = CAPTION.fill(formatTokens(tokensUsed), formatTokens(plan.monthlyTokens)),
)

/** Where each row goes. A null [onProfile] leaves the person and the Profile row unclickable (nothing to open yet). */
internal class YouActions(
    val onProfile: (() -> Unit)?,
    val onGeneral: () -> Unit,
    val onMemory: () -> Unit,
    val onConnections: () -> Unit,
    val onMoney: () -> Unit,
    val onReminders: () -> Unit,
    val onLegal: () -> Unit,
    val onLogOut: () -> Unit,
    val onModels: (() -> Unit)? = null,
    val onPlan: (() -> Unit)? = null,
)

@Composable
internal fun YouContent(
    person: YouPerson?,
    plan: YouPlan?,
    actions: YouActions,
    themeMode: String,
    onThemeMode: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier.fillMaxSize().background(Ds.bg).statusBarsPadding().verticalScroll(rememberScrollState()).padding(bottom = ScreenBottom).testTag(YOU_SCREEN_TAG),
    ) {
        LargeTitle(TITLE, trailing = { ThemePickerButton(themeMode, onThemeMode) })
        Column(Modifier.padding(start = ScreenSide, end = ScreenSide, top = ScreenTop), verticalArrangement = Arrangement.spacedBy(ScreenGap)) {
            if (person != null) PhonePerson(person.name, person.detail, onClick = actions.onProfile)
            if (plan != null) {
                PhonePlanCard(
                    plan = plan.plan,
                    used = plan.used,
                    caption = plan.caption,
                    link = if (actions.onPlan != null) "Plan & usage" else null,
                    onLink = actions.onPlan,
                )
            }
            PhoneSettingsGroup(
                label = GROUP_ACCOUNT,
                rows = listOfNotNull(
                    actions.onProfile?.let { SettingsRow(ROW_PROFILE, Lucide.User, onClick = it) },
                    SettingsRow(ROW_GENERAL, Lucide.Sliders, onClick = actions.onGeneral),
                ),
            )
            PhoneSettingsGroup(
                label = GROUP_AI,
                rows = listOfNotNull(
                    actions.onModels?.let { SettingsRow("Models & providers", Lucide.Cpu, onClick = it) },
                    SettingsRow(ROW_MEMORY, Lucide.Brain, onClick = actions.onMemory),
                ),
            )
            PhoneSettingsGroup(label = GROUP_WORKSPACE, rows = listOf(SettingsRow(ROW_CONNECTIONS, Lucide.Plug, onClick = actions.onConnections)))
            PhoneSettingsGroup(
                label = GROUP_LIFE,
                rows = listOf(
                    SettingsRow(ROW_MONEY, Lucide.Wallet, onClick = actions.onMoney),
                    SettingsRow(ROW_REMINDERS, Lucide.Clock, onClick = actions.onReminders),
                ),
            )
            PhoneSettingsGroup(label = GROUP_LEGAL, rows = listOf(SettingsRow(ROW_LEGAL, Lucide.Shield, onClick = actions.onLegal)))
            PhoneLogOut(actions.onLogOut)
        }
    }
}

/**
 * The You tab on a phone. Opens General (today's settings screen), Memory, Connections, Money and Reminders over itself, and Profile through
 * [onOpenProfile] (when null the person card and the Profile row aren't drawn as links). Terms & privacy opens the legal pages on the
 * web. Log out signs out.
 */
@Composable
fun YouScreen(
    onOpenGeneral: () -> Unit,
    onOpenMemory: () -> Unit,
    onOpenConnections: () -> Unit,
    onOpenMoney: () -> Unit,
    onOpenReminders: () -> Unit,
    modifier: Modifier = Modifier,
    onOpenProfile: (() -> Unit)? = null,
    onOpenModels: (() -> Unit)? = null,
    onOpenPlan: (() -> Unit)? = null,
) {
    val appState = koinInject<AppStateStore>()
    val driver = koinInject<ChatCoreDriver>()
    val scope = rememberCoroutineScope()
    val profile by appState.profile.collectAsStateWithLifecycle()
    val themeMode by appState.theme.collectAsStateWithLifecycle()
    val brief by appState.usageBrief.collectAsStateWithLifecycle()
    val webUrl = koinInject<ApiConfig>().webUrl
    val uri = LocalUriHandler.current
    LaunchedEffect(appState) { appState.refreshAccount() }
    YouContent(
        person = profile?.toYouPerson(),
        plan = brief?.toYouPlan(),
        actions = YouActions(
            onOpenProfile, onOpenGeneral, onOpenMemory, onOpenConnections, onOpenMoney, onOpenReminders,
            onLegal = { runCatching { uri.openUri("$webUrl/legal") } },
            onLogOut = appState::signOut,
            onModels = onOpenModels,
            onPlan = onOpenPlan,
        ),
        themeMode = themeMode,
        onThemeMode = { mode ->
            scope.launch {
                Executor.run(
                    context = "you: update theme",
                    onError = { _, _ -> },
                ) {
                    driver.execute(
                        CoreCommand.UpdatePreferences(
                            patch = buildJsonObject { put("theme", mode) },
                        ),
                    )
                }
            }
        },
        modifier = modifier,
    )
}
