package ai.nomi.app.screens.you

import ai.nomi.data.AppearanceRepository
import ai.nomi.data.SessionGate
import ai.nomi.data.UsageRepository
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.mobile.LargeTitle
import ai.nomi.designsystem.ds.mobile.ThemePickerButton
import ai.nomi.designsystem.ds.settings.PhoneLogOut
import ai.nomi.designsystem.ds.settings.PhonePerson
import ai.nomi.designsystem.ds.settings.PhonePlanCard
import ai.nomi.designsystem.ds.settings.PhoneSettingsGroup
import ai.nomi.designsystem.ds.settings.SettingsRow
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.network.ApiConfig
import ai.nomi.network.ProfileDto
import ai.nomi.network.UsageBriefDto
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
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.koin.compose.koinInject
import ai.nomi.app.resources.Res
import ai.nomi.designsystem.resources.Res as DsRes
import ai.nomi.designsystem.resources.ds_plan_free
import ai.nomi.app.resources.you_caption
import ai.nomi.app.resources.you_detail_username
import ai.nomi.app.resources.you_group_account
import ai.nomi.app.resources.you_group_ai
import ai.nomi.app.resources.you_group_life
import ai.nomi.app.resources.you_group_workspace
import ai.nomi.app.resources.you_plan
import ai.nomi.app.resources.you_row_connections
import ai.nomi.app.resources.you_row_general
import ai.nomi.app.resources.you_row_legal
import ai.nomi.app.resources.you_row_memory
import ai.nomi.app.resources.you_row_money
import ai.nomi.app.resources.you_row_profile
import ai.nomi.app.resources.you_row_reminders
import ai.nomi.app.resources.you_title
import org.jetbrains.compose.resources.stringResource
import ai.nomi.app.resources.you_group_legal

// The You tab on a phone: the page of frontend-new `(app)/settings/+page.svelte` (the `phone.current` branch). Native has no Crew, Models, Plan or
// Workspaces screens, so those rows (and the plan link) are left out; Memory, Connections, Money and Reminders are native's own. Legal's
// "Terms & privacy" opens the legal pages on the web (native has no legal screen); its icon is Shield (native's Lucide set has no Scale).

const val YOU_SCREEN_TAG = "you-screen"

private val TITLE: String

    @Composable get() = stringResource(Res.string.you_title)
private val GROUP_ACCOUNT: String
    @Composable get() = stringResource(Res.string.you_group_account)
private val GROUP_AI: String
    @Composable get() = stringResource(Res.string.you_group_ai)
private val GROUP_WORKSPACE: String
    @Composable get() = stringResource(Res.string.you_group_workspace)
private val GROUP_LIFE: String
    @Composable get() = stringResource(Res.string.you_group_life)
private val GROUP_LEGAL: String
    @Composable get() = stringResource(Res.string.you_group_legal)
private val ROW_PROFILE: String
    @Composable get() = stringResource(Res.string.you_row_profile)
private val ROW_GENERAL: String
    @Composable get() = stringResource(Res.string.you_row_general)
private val ROW_MEMORY: String
    @Composable get() = stringResource(Res.string.you_row_memory)
private val ROW_CONNECTIONS: String
    @Composable get() = stringResource(Res.string.you_row_connections)
private val ROW_MONEY: String
    @Composable get() = stringResource(Res.string.you_row_money)
private val ROW_REMINDERS: String
    @Composable get() = stringResource(Res.string.you_row_reminders)
private val ROW_LEGAL: String
    @Composable get() = stringResource(Res.string.you_row_legal)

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

@Composable
internal fun ProfileDto.toYouPerson(): YouPerson = YouPerson(
    name = displayName?.ifBlank { null } ?: username ?: email,
    detail = username?.takeIf { it.isNotBlank() }?.let { stringResource(Res.string.you_detail_username, it) } ?: ROW_PROFILE,
)

internal class YouPlan(val plan: String, val used: Float, val caption: String)

@Composable
internal fun UsageBriefDto.toYouPlan(): YouPlan = YouPlan(
    plan = stringResource(Res.string.you_plan, plan.name ?: stringResource(DsRes.string.ds_plan_free)),
    used = if (plan.monthlyTokens > 0) minOf(tokensUsed.toFloat() / plan.monthlyTokens, 1f) else 0f,
    caption = stringResource(Res.string.you_caption, formatTokens(tokensUsed), formatTokens(plan.monthlyTokens)),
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
            if (plan != null) PhonePlanCard(plan.plan, plan.used, plan.caption)
            PhoneSettingsGroup(
                label = GROUP_ACCOUNT,
                rows = listOfNotNull(
                    actions.onProfile?.let { SettingsRow(ROW_PROFILE, Lucide.User, onClick = it) },
                    SettingsRow(ROW_GENERAL, Lucide.Sliders, onClick = actions.onGeneral),
                ),
            )
            PhoneSettingsGroup(label = GROUP_AI, rows = listOf(SettingsRow(ROW_MEMORY, Lucide.Brain, onClick = actions.onMemory)))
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
) {
    val appearance = koinInject<AppearanceRepository>()
    val usage = koinInject<UsageRepository>()
    val gate = koinInject<SessionGate>()
    val profile by appearance.profile.collectAsStateWithLifecycle()
    val themeMode by appearance.theme.collectAsStateWithLifecycle()
    val brief by usage.brief.collectAsStateWithLifecycle()
    val webUrl = koinInject<ApiConfig>().webUrl
    val uri = LocalUriHandler.current
    LaunchedEffect(usage) { usage.refresh() }
    YouContent(
        person = profile?.toYouPerson(),
        plan = brief?.toYouPlan(),
        actions = YouActions(
            onOpenProfile, onOpenGeneral, onOpenMemory, onOpenConnections, onOpenMoney, onOpenReminders,
            onLegal = { runCatching { uri.openUri("$webUrl/legal") } },
            onLogOut = gate::signOut,
        ),
        themeMode = themeMode,
        onThemeMode = appearance::selectTheme,
        modifier = modifier,
    )
}
