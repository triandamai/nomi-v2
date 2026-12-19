package ai.nomi.app.screens.you

import ai.nomi.core.fill
import ai.nomi.data.AppStateStore
import ai.nomi.data.Executor
import ai.nomi.data.ProfileDto
import ai.nomi.data.UsageBriefDto
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.mobile.ThemePickerButton
import ai.nomi.designsystem.ds.settings.PHONE_PERSON_AVATAR_TAG
import ai.nomi.designsystem.ds.settings.PHONE_PERSON_CHEVRON_TAG
import ai.nomi.designsystem.ds.settings.PHONE_SETTINGS_CHEVRON_TAG
import ai.nomi.designsystem.ds.settings.SettingsRow
import ai.nomi.designsystem.ds.settings.initialsOf
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvCard
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.nvCardSurface
import ai.nomi.designsystem.v4.tabular
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.CoreCommand
import ai.nomi.network.ApiConfig
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlin.math.roundToInt
import kotlinx.coroutines.launch
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.koin.compose.koinInject

const val YOU_SCREEN_TAG = "you-screen"

private const val TITLE = "You"
private const val GROUP_ACCOUNT = "Account"
private const val GROUP_AI = "AI"
private const val GROUP_WORKSPACE = "Workspace"
private const val GROUP_LIFE = "Life"
private const val GROUP_LEGAL = "Legal"
private const val ROW_PROFILE = "Profile"
private const val ROW_GENERAL = "General"
private const val ROW_MEMORY = "Memory & context"
private const val ROW_CONNECTIONS = "Connections"
private const val ROW_MONEY = "Money"
private const val ROW_REMINDERS = "Reminders"
private const val ROW_LEGAL = "Terms & privacy"
private const val DETAIL_USERNAME = "@%s · Profile"
private const val PLAN = "%s plan"
private const val CAPTION = "%s / %s tokens this month"

private val ScreenBottom = 24.dp
private val ScreenSide = 16.dp
private val ScreenTop = 4.dp
private val ScreenGap = 20.dp
private val AvatarSize = 52.dp
private val RowMinHeight = 52.dp

private const val THOUSAND = 1_000L
private const val MILLION = 1_000_000L
private const val ROUNDS_UP_TO_MILLION = 999_950L
private const val TENTHS = 10L
private const val PERCENT = 100
private const val MIN_VISIBLE_PERCENT = 2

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
        modifier
            .fillMaxSize()
            .background(Nv.bg)
            .statusBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(bottom = ScreenBottom)
            .testTag(YOU_SCREEN_TAG),
    ) {
        Row(
            Modifier
                .fillMaxWidth()
                .padding(start = 20.dp, end = 16.dp, top = 6.dp, bottom = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = TITLE,
                style = NvType.kpi.copy(fontSize = 30.sp, lineHeight = 34.sp, letterSpacing = (-0.6).sp),
                color = Nv.text,
                modifier = Modifier.weight(1f).semantics { heading() },
            )
            ThemePickerButton(themeMode, onThemeMode)
        }

        Column(
            Modifier.padding(start = ScreenSide, end = ScreenSide, top = ScreenTop),
            verticalArrangement = Arrangement.spacedBy(ScreenGap),
        ) {
            if (person != null) {
                YouPersonCard(person.name, person.detail, onClick = actions.onProfile)
            }
            if (plan != null) {
                YouPlanUsageCard(
                    plan = plan.plan,
                    used = plan.used,
                    caption = plan.caption,
                    link = if (actions.onPlan != null) "Plan & usage" else null,
                    onLink = actions.onPlan,
                )
            }
            YouSettingsGroup(
                label = GROUP_ACCOUNT,
                rows = listOfNotNull(
                    actions.onProfile?.let { SettingsRow(ROW_PROFILE, Lucide.User, onClick = it) },
                    SettingsRow(ROW_GENERAL, Lucide.Sliders, onClick = actions.onGeneral),
                ),
            )
            YouSettingsGroup(
                label = GROUP_AI,
                rows = listOfNotNull(
                    actions.onModels?.let { SettingsRow("Models & providers", Lucide.Cpu, onClick = it) },
                    SettingsRow(ROW_MEMORY, Lucide.Brain, onClick = actions.onMemory),
                ),
            )
            YouSettingsGroup(
                label = GROUP_WORKSPACE,
                rows = listOf(SettingsRow(ROW_CONNECTIONS, Lucide.Plug, onClick = actions.onConnections)),
            )
            YouSettingsGroup(
                label = GROUP_LIFE,
                rows = listOf(
                    SettingsRow(ROW_MONEY, Lucide.Wallet, onClick = actions.onMoney),
                    SettingsRow(ROW_REMINDERS, Lucide.Clock, onClick = actions.onReminders),
                ),
            )
            YouSettingsGroup(
                label = GROUP_LEGAL,
                rows = listOf(SettingsRow(ROW_LEGAL, Lucide.Shield, onClick = actions.onLegal)),
            )
            YouLogOutCard(actions.onLogOut)
        }
    }
}

@Composable
private fun YouPersonCard(
    name: String,
    detail: String,
    onClick: (() -> Unit)?,
) {
    val clickMod = if (onClick != null) Modifier.clickable(role = Role.Button, onClick = onClick) else Modifier
    Row(
        Modifier
            .fillMaxWidth()
            .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = true)
            .then(clickMod)
            .padding(14.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier
                .testTag(PHONE_PERSON_AVATAR_TAG)
                .size(AvatarSize)
                .clip(CircleShape)
                .background(Nv.surface2)
                .border(1.dp, Nv.border, CircleShape),
            contentAlignment = Alignment.Center,
        ) {
            Text(
                text = initialsOf(name),
                style = NvType.title.copy(fontSize = 17.sp, fontWeight = FontWeight.SemiBold),
                color = Nv.text,
            )
        }
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = name,
                style = NvType.title.copy(fontSize = 17.sp, fontWeight = FontWeight.SemiBold),
                color = Nv.text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = detail,
                style = NvType.meta,
                color = Nv.text3,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        if (onClick != null) {
            DsIcon(Lucide.ChevronRight, 16.dp, Nv.text3, Modifier.testTag(PHONE_PERSON_CHEVRON_TAG))
        }
    }
}

@Composable
private fun YouPlanUsageCard(
    plan: String,
    used: Float,
    caption: String,
    link: String?,
    onLink: (() -> Unit)?,
) {
    val share = used.coerceIn(0f, 1f)
    val percent = (share * PERCENT).roundToInt()
    val fill = if (share > 0f) maxOf(percent, MIN_VISIBLE_PERCENT) / PERCENT.toFloat() else 0f

    NvCard(
        modifier = Modifier.fillMaxWidth().semantics(mergeDescendants = false) { contentDescription = plan },
        contentPadding = PaddingValues(14.dp),
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = plan,
                    style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                    color = Nv.text,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
                Text(
                    text = "$percent%",
                    style = NvType.monoSm.tabular().copy(fontWeight = FontWeight.Medium),
                    color = Nv.text2,
                    maxLines = 1,
                )
            }
            Box(
                Modifier
                    .fillMaxWidth()
                    .height(5.dp)
                    .semantics {
                        contentDescription = caption
                        progressBarRangeInfo = ProgressBarRangeInfo(percent.toFloat(), 0f..PERCENT.toFloat())
                    }
                    .clip(NvShapes.pill)
                    .background(Nv.surface2),
            ) {
                Box(
                    Modifier
                        .fillMaxWidth(fill)
                        .fillMaxHeight()
                        .clip(NvShapes.pill)
                        .background(Nv.accent),
                )
            }
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = caption,
                    style = NvType.meta.tabular().copy(fontWeight = FontWeight.Medium),
                    color = Nv.accentText,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
                if (link != null && onLink != null) {
                    Row(
                        Modifier
                            .clip(NvShapes.xs)
                            .clickable(role = Role.Button, onClick = onLink)
                            .padding(vertical = 4.dp, horizontal = 2.dp),
                        horizontalArrangement = Arrangement.spacedBy(3.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = link,
                            style = NvType.meta.copy(fontWeight = FontWeight.Medium),
                            color = Nv.text,
                            maxLines = 1,
                        )
                        DsIcon(Lucide.ArrowUpRight, 12.dp, Nv.text2)
                    }
                }
            }
        }
    }
}

@Composable
private fun YouSettingsGroup(
    label: String,
    rows: List<SettingsRow>,
) {
    Column(
        Modifier.fillMaxWidth().semantics { contentDescription = label },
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
        ) {
            rows.forEachIndexed { index, row ->
                val clickMod = if (row.onClick != null) Modifier.clickable(role = Role.Button) { row.onClick?.invoke() } else Modifier
                Row(
                    Modifier
                        .fillMaxWidth()
                        .heightIn(min = RowMinHeight)
                        .then(clickMod)
                        .padding(horizontal = 14.dp, vertical = 12.dp),
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (row.icon != null) {
                        DsIcon(row.icon!!, 17.dp, if (row.danger) Nv.danger else Nv.text2)
                    }
                    Text(
                        text = row.label,
                        style = NvType.body.copy(fontWeight = FontWeight.Medium),
                        color = if (row.danger) Nv.danger else Nv.text,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    if (!row.danger && row.onClick != null) {
                        DsIcon(Lucide.ChevronRight, 14.dp, Nv.text3, Modifier.testTag(PHONE_SETTINGS_CHEVRON_TAG))
                    }
                }
                if (index < rows.lastIndex) {
                    Box(Modifier.fillMaxWidth().height(1.dp).background(Nv.border))
                }
            }
        }
    }
}

@Composable
private fun YouLogOutCard(onClick: () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = RowMinHeight)
            .nvCardSurface(shape = NvShapes.lg, fill = Nv.surface, borderColor = Nv.border, showSpecular = true)
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 14.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(Lucide.LogOut, 17.dp, Nv.danger)
        Text(
            text = "Log out",
            style = NvType.body.copy(fontWeight = FontWeight.Medium),
            color = Nv.danger,
            maxLines = 1,
        )
    }
}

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
