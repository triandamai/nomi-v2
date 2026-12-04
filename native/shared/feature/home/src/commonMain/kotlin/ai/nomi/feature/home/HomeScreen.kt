package ai.nomi.feature.home

import ai.nomi.designsystem.i18n.timeAgo
import ai.nomi.data.Session
import ai.nomi.designsystem.component.Composer
import ai.nomi.designsystem.component.ComposerPlatform
import ai.nomi.designsystem.component.LocalComposerPlatform
import ai.nomi.designsystem.component.NomiButton
import ai.nomi.designsystem.component.NomiButtonSize
import ai.nomi.designsystem.component.NomiButtonVariant
import ai.nomi.designsystem.component.NomiListPanel
import ai.nomi.designsystem.component.NomiRow
import ai.nomi.designsystem.component.NomiSectionHeader
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsBottomSheet
import ai.nomi.designsystem.ds.DsSheetOption
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.SuggestionRow
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.ds.thread.PhoneAskCard
import ai.nomi.designsystem.ds.thread.PhoneAskTarget
import ai.nomi.designsystem.ds.thread.PhoneHomeHero
import ai.nomi.designsystem.ds.thread.Starter
import ai.nomi.designsystem.ds.thread.Starters
import ai.nomi.designsystem.shape.AgentIdentity
import ai.nomi.designsystem.shape.AgentShape
import ai.nomi.designsystem.shape.MorphingMark
import ai.nomi.designsystem.shape.NomiIdentity
import ai.nomi.designsystem.shape.ShapeMotion
import ai.nomi.designsystem.shape.agentIdentity
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.theme.toFittedBrush
import ai.nomi.feature.files.ComposerFiles
import ai.nomi.feature.files.ComposerUpload
import ai.nomi.feature.files.UploadStatus
import ai.nomi.feature.files.blockedLine
import ai.nomi.feature.files.blockedReason
import ai.nomi.feature.files.rememberFilePicker
import ai.nomi.network.CrewMemberDto
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlin.time.Clock
import ai.nomi.designsystem.i18n.resolve
import ai.nomi.designsystem.i18n.untitledChat
import ai.nomi.feature.home.resources.Res
import ai.nomi.feature.home.resources.home_all_chats
import ai.nomi.feature.home.resources.home_desktop_hint
import ai.nomi.feature.home.resources.home_done
import ai.nomi.feature.home.resources.home_needs_you
import ai.nomi.feature.home.resources.home_no_messages
import ai.nomi.feature.home.resources.home_placeholder
import ai.nomi.feature.home.resources.home_recent
import ai.nomi.feature.home.resources.home_recent_empty
import ai.nomi.feature.home.resources.home_start
import ai.nomi.feature.home.resources.home_suggest_saturday
import ai.nomi.feature.home.resources.home_suggest_spending
import ai.nomi.feature.home.resources.home_suggest_stretch
import ai.nomi.feature.home.resources.home_suggest_website
import ai.nomi.feature.home.resources.home_working
import ai.nomi.feature.home.resources.home_your_crew
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource
import ai.nomi.feature.home.resources.home_phone_to_title

const val HOME_SCREEN_TAG = "home-screen"

/** `.home__row--narrow`: the stage layout's centred column. */
private val NarrowMaxWidth = 720.dp
private val WideMaxWidth = 1180.dp
private val PagePadding = 20.dp
private val SectionGap = 36.dp
private val AskGap = 20.dp
private val ChipGap = 8.dp
private val HeroMarkSize = 76.dp
private val HeroGap = 14.dp
private val HeroTopPadding = 32.dp
private const val HERO_STEP_MS = 1600L
private val HeroSequence = listOf("cookie9", "sunny12", "flower5", "clover4")
private const val HERO_WIDTH_SHARE = 0.07f
private const val HERO_MIN_SP = 40f
private const val HERO_MAX_SP = 64f
private const val HERO_LINE_HEIGHT = 1.02f
private const val HERO_TRACKING_EM = -0.035f
private const val SUB_SCALE = 0.4f
private const val SUB_WEIGHT = 650
private val RecentAvatar = 32.dp

/** Things to ask, each with the crew member it goes to (`SuggestionRow`, "→ dana"). */
private val Suggestions = listOf(
    Res.string.home_suggest_spending to Crew.Dana,
    Res.string.home_suggest_saturday to Crew.Rena,
    Res.string.home_suggest_website to Crew.Koda,
    Res.string.home_suggest_stretch to Crew.Kala,
)

@Composable
fun HomeScreen(
    viewModel: HomeViewModel,
    onOpenChat: (String) -> Unit,
    onOpenChats: () -> Unit,
    onOpenReminders: () -> Unit = {},
    onOpenPlans: () -> Unit = {},
    modifier: Modifier = Modifier,
) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val files by viewModel.files.collectAsStateWithLifecycle()
    val removedLine by viewModel.removedLine.collectAsStateWithLifecycle()
    val picker = rememberFilePicker(viewModel::attach)
    HomeContent(
        state = state,
        files = files,
        filesNote = removedLine?.resolve(),
        onAttach = picker.takeIf { viewModel.canAttach },
        onRetryFile = viewModel::retryFile,
        onRemoveFile = viewModel::removeFile,
        onDraftChange = viewModel::onDraftChange,
        onSend = { viewModel.startChat(onStarted = onOpenChat) },
        onStartWith = { text -> viewModel.startChat(text, onOpenChat) },
        onSuggestion = viewModel::useSuggestion,
        onOpenChat = onOpenChat,
        onOpenChats = onOpenChats,
        onOpenReminders = onOpenReminders,
        onOpenPlans = onOpenPlans,
        modifier = modifier,
    )
}

/** Configurable Home page supporting stage, classic, and today layouts. */
@Composable
fun HomeContent(
    state: HomeUiState,
    onDraftChange: (String) -> Unit,
    onSend: () -> Unit,
    onSuggestion: (String) -> Unit,
    onOpenChat: (String) -> Unit,
    onOpenChats: () -> Unit,
    modifier: Modifier = Modifier,
    onOpenReminders: () -> Unit = {},
    onOpenPlans: () -> Unit = {},
    nowMs: Long = Clock.System.now().toEpochMilliseconds(),
    onStartWith: (String) -> Unit = { text -> onDraftChange(text); onSend() },
    /** The files picked for the chat's first message (the phone's ask card). */
    files: List<ComposerUpload> = emptyList(),
    /** "bca-oct-2026.pdf removed · 1 file ready", after a file that didn't make it was taken out. */
    filesNote: String? = null,
    /** Opens the system's file picker from the phone's ask card; null leaves Attach out. */
    onAttach: (() -> Unit)? = null,
    onRetryFile: (String) -> Unit = {},
    onRemoveFile: (String) -> Unit = {},
) {
    if (isPhoneLayout()) {
        PhoneHome(state, onDraftChange, onSend, onStartWith, modifier, PhoneFiles(files, filesNote, onAttach, onRetryFile, onRemoveFile))
        return
    }
    BoxWithConstraints(modifier.fillMaxSize().background(NomiTheme.extendedColors.ground).testTag(HOME_SCREEN_TAG)) {
        val heroSp = (maxWidth.value * HERO_WIDTH_SHARE).coerceIn(HERO_MIN_SP, HERO_MAX_SP)
        val isWide = maxWidth >= 840.dp
        Column(
            Modifier.fillMaxSize().imePadding().verticalScroll(rememberScrollState()).safeDrawingPadding().padding(PagePadding),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            when (state.homeLayout) {
                "classic" -> ClassicLayout(
                    state = state,
                    isWide = isWide,
                    nowMs = nowMs,
                    onDraftChange = onDraftChange,
                    onSend = onSend,
                    onSuggestion = onSuggestion,
                    onOpenChat = onOpenChat,
                    onOpenChats = onOpenChats,
                    onOpenReminders = onOpenReminders,
                    onOpenPlans = onOpenPlans,
                )
                "today" -> TodayLayout(
                    state = state,
                    isWide = isWide,
                    nowMs = nowMs,
                    onDraftChange = onDraftChange,
                    onSend = onSend,
                    onOpenChat = onOpenChat,
                    onOpenChats = onOpenChats,
                    onOpenReminders = onOpenReminders,
                    onOpenPlans = onOpenPlans,
                )
                else -> StageLayout(
                    state = state,
                    heroSp = heroSp,
                    nowMs = nowMs,
                    onDraftChange = onDraftChange,
                    onSend = onSend,
                    onSuggestion = onSuggestion,
                    onOpenChat = onOpenChat,
                    onOpenChats = onOpenChats,
                    onOpenReminders = onOpenReminders,
                    onOpenPlans = onOpenPlans,
                )
            }
        }
    }
}

// Copy from frontend-new/messages/en.json: phone_home_to_title, home_placeholder.
private const val NOMI_NAME = "Nomi"
/** A second tap on a starter this soon after the first sends nothing (the ask card has the same 500ms settle). */
private const val START_SETTLE_MS = 500L
private val PhoneStartersSide = 16.dp
private val PhoneStartersBottom = 24.dp
private val PhoneAskSide = 16.dp
private val PhoneAskTop = 8.dp
private val PhoneAskBottom = 16.dp
private val PhoneSheetMascot = 20.dp

/** The mention the web adds to a message that goes to a crew member (`withMention`). */
private fun withMention(text: String, name: String): String =
    if (name == NOMI_NAME || text.trimStart().startsWith("@$name", ignoreCase = true)) text else "@$name $text"

/** The ask card's files and what its + , Retry and Remove do. */
private class PhoneFiles(val list: List<ComposerUpload>, val note: String?, val onAttach: (() -> Unit)?, val onRetry: (String) -> Unit, val onRemove: (String) -> Unit)

/**
 * Home on a phone, as the web's: Nomi and the greeting over a fading grid with the starters, centred, and the ask card held at the foot
 * above the keyboard. No status cards. The To chip shows once the crew has loaded; native has no model list here, so that control isn't
 * drawn. The card's + attaches files, each uploading at once; the chat waits for them.
 */
@Composable
private fun PhoneHome(
    state: HomeUiState,
    onDraftChange: (String) -> Unit,
    onSend: () -> Unit,
    onStartWith: (String) -> Unit,
    modifier: Modifier,
    files: PhoneFiles,
) {
    var to by remember { mutableStateOf<String?>(null) }
    var sheet by remember { mutableStateOf(false) }
    val members = state.crew.filter { it.name != NOMI_NAME }
    val target = to?.takeIf { name -> members.any { it.name == name } } ?: NOMI_NAME
    var lastStartMs by remember { mutableStateOf(0L) }
    fun start(text: String) {
        onDraftChange(withMention(text, target))
        onSend()
    }
    // A starter goes to its own crew member, whoever the To chip names, and leaves the typed draft alone (`start(picks[i].text)`).
    val suggestionTexts = Suggestions.map { (prompt, _) -> stringResource(prompt) }
    fun startStarter(index: Int) {
        val now = Clock.System.now().toEpochMilliseconds()
        if (now - lastStartMs < START_SETTLE_MS) return
        lastStartMs = now
        onStartWith(withMention(suggestionTexts[index], Suggestions[index].second.name))
    }
    val starters = remember(suggestionTexts) { Suggestions.mapIndexed { i, (_, crew) -> Starter(crew, suggestionTexts[i], "→ ${crew.name.lowercase()}") } }
    Column(modifier.fillMaxSize().background(Ds.bg).statusBarsPadding().imePadding().testTag(HOME_SCREEN_TAG)) {
        Column(Modifier.weight(FILL).fillMaxWidth().verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.Center) {
            PhoneHomeHero(state.greeting.resolve(), state.subtitle.resolve())
            Starters(starters, onPick = ::startStarter, modifier = Modifier.padding(start = PhoneStartersSide, end = PhoneStartersSide, bottom = PhoneStartersBottom))
        }
        Column(Modifier.fillMaxWidth().background(Ds.bg).padding(start = PhoneAskSide, end = PhoneAskSide, top = PhoneAskTop, bottom = PhoneAskBottom)) {
            state.error?.let { DsText(it.resolve(), Ds.caption, Ds.danger, Modifier.padding(bottom = PhoneAskTop)) }
            PhoneAskCard(
                value = state.draft,
                onValueChange = onDraftChange,
                placeholder = stringResource(Res.string.home_placeholder),
                onSend = { start(it) },
                to = PhoneAskTarget(members.firstOrNull { it.name == target }?.let { Crew.forAgentType(it.agentType) } ?: Crew.Nomi, target),
                onTo = { sheet = true },
                busy = state.sending,
                roomy = true,
                onAttach = files.onAttach,
                attached = files.list.any { it.status == UploadStatus.Ready },
                blocked = blockedReason(files.list) != null,
                files = if (files.list.isEmpty() && files.note == null) null else {
                    {
                        ComposerFiles(
                            files.list, files.note, phone = true, onRetry = files.onRetry, onRemove = files.onRemove,
                            blocked = blockedLine(blockedReason(files.list))?.resolve(),
                        )
                    }
                },
            )
        }
    }
    DsBottomSheet(open = sheet, onDismiss = { sheet = false }, title = stringResource(Res.string.home_phone_to_title)) {
        DsSheetOption(NOMI_NAME, { to = null; sheet = false }, chosen = target == NOMI_NAME, lead = { Mascot(Crew.Nomi, PhoneSheetMascot) })
        members.forEach { member ->
            DsSheetOption(member.name, { to = member.name; sheet = false }, chosen = target == member.name, lead = { Mascot(Crew.forAgentType(member.agentType), PhoneSheetMascot) })
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun StageLayout(
    state: HomeUiState,
    heroSp: Float,
    nowMs: Long,
    onDraftChange: (String) -> Unit,
    onSend: () -> Unit,
    onSuggestion: (String) -> Unit,
    onOpenChat: (String) -> Unit,
    onOpenChats: () -> Unit,
    onOpenReminders: () -> Unit,
    onOpenPlans: () -> Unit,
) {
    Column(Modifier.widthIn(max = NarrowMaxWidth).fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(SectionGap)) {
        Hero(state, heroSp)
        Column(verticalArrangement = Arrangement.spacedBy(AskGap)) {
            Composer(
                value = state.draft,
                onValueChange = onDraftChange,
                onSend = onSend,
                placeholder = stringResource(Res.string.home_placeholder),
                sendLabel = stringResource(Res.string.home_start),
                sending = state.sending,
                hint = if (LocalComposerPlatform.current == ComposerPlatform.Desktop) stringResource(Res.string.home_desktop_hint) else "",
            )
            state.error?.let { Text(it.resolve(), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.error) }
            Column(Modifier.fillMaxWidth()) {
                Suggestions.forEach { (prompt, crew) -> val text = stringResource(prompt); SuggestionRow(crew, text, { onSuggestion(text) }, route = "→ ${crew.name.lowercase()}") }
            }
        }
        if (state.crew.isNotEmpty()) CrewStrip(state)
        HomeStatusCards(
            summary = state.summary,
            onOpenReminders = onOpenReminders,
            onOpenPlans = onOpenPlans,
            onOpenChat = onOpenChat,
        )
        Recent(state.recent.take(5), nowMs, onOpenChat, onOpenChats)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ClassicLayout(
    state: HomeUiState,
    isWide: Boolean,
    nowMs: Long,
    onDraftChange: (String) -> Unit,
    onSend: () -> Unit,
    onSuggestion: (String) -> Unit,
    onOpenChat: (String) -> Unit,
    onOpenChats: () -> Unit,
    onOpenReminders: () -> Unit,
    onOpenPlans: () -> Unit,
) {
    Column(Modifier.widthIn(max = WideMaxWidth).fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(SectionGap)) {
        if (isWide) {
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(24.dp),
            ) {
                Column(Modifier.weight(1.5f), verticalArrangement = Arrangement.spacedBy(AskGap)) {
                    LargeGreeting(state)
                    Composer(
                        value = state.draft,
                        onValueChange = onDraftChange,
                        onSend = onSend,
                        placeholder = stringResource(Res.string.home_placeholder),
                        sendLabel = stringResource(Res.string.home_start),
                        sending = state.sending,
                        hint = if (LocalComposerPlatform.current == ComposerPlatform.Desktop) stringResource(Res.string.home_desktop_hint) else "",
                    )
                    state.error?.let { Text(it.resolve(), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.error) }
                    Column(Modifier.fillMaxWidth()) {
                        Suggestions.forEach { (prompt, crew) -> val text = stringResource(prompt); SuggestionRow(crew, text, { onSuggestion(text) }, route = "→ ${crew.name.lowercase()}") }
                    }
                }
                if (state.crew.isNotEmpty()) {
                    Column(Modifier.weight(1f)) {
                        CrewCardsGrid(state.crew.take(4))
                    }
                }
            }
        } else {
            Column(verticalArrangement = Arrangement.spacedBy(AskGap)) {
                LargeGreeting(state)
                Composer(
                    value = state.draft,
                    onValueChange = onDraftChange,
                    onSend = onSend,
                    placeholder = stringResource(Res.string.home_placeholder),
                    sendLabel = stringResource(Res.string.home_start),
                    sending = state.sending,
                    hint = if (LocalComposerPlatform.current == ComposerPlatform.Desktop) stringResource(Res.string.home_desktop_hint) else "",
                )
                state.error?.let { Text(it.resolve(), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.error) }
                Column(Modifier.fillMaxWidth()) {
                    Suggestions.forEach { (prompt, crew) -> val text = stringResource(prompt); SuggestionRow(crew, text, { onSuggestion(text) }, route = "→ ${crew.name.lowercase()}") }
                }
            }
            if (state.crew.isNotEmpty()) {
                CrewCardsGrid(state.crew.take(4))
            }
        }

        HomeStatusCards(
            summary = state.summary,
            onOpenReminders = onOpenReminders,
            onOpenPlans = onOpenPlans,
            onOpenChat = onOpenChat,
        )

        RecentCardsGrid(
            sessions = state.recent.take(6),
            nowMs = nowMs,
            onOpenChat = onOpenChat,
            onOpenChats = onOpenChats,
        )
    }
}

@Composable
private fun TodayLayout(
    state: HomeUiState,
    isWide: Boolean,
    nowMs: Long,
    onDraftChange: (String) -> Unit,
    onSend: () -> Unit,
    onOpenChat: (String) -> Unit,
    onOpenChats: () -> Unit,
    onOpenReminders: () -> Unit,
    onOpenPlans: () -> Unit,
) {
    Column(Modifier.widthIn(max = WideMaxWidth).fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(SectionGap)) {
        LargeGreeting(state)

        HomeStatusCards(
            summary = state.summary,
            onOpenReminders = onOpenReminders,
            onOpenPlans = onOpenPlans,
            onOpenChat = onOpenChat,
        )

        if (isWide) {
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(24.dp),
            ) {
                Column(Modifier.weight(1.4f), verticalArrangement = Arrangement.spacedBy(SectionGap)) {
                    Column(verticalArrangement = Arrangement.spacedBy(AskGap)) {
                        Composer(
                            value = state.draft,
                            onValueChange = onDraftChange,
                            onSend = onSend,
                            placeholder = stringResource(Res.string.home_placeholder),
                            sendLabel = stringResource(Res.string.home_start),
                            sending = state.sending,
                            hint = if (LocalComposerPlatform.current == ComposerPlatform.Desktop) stringResource(Res.string.home_desktop_hint) else "",
                        )
                        state.error?.let { Text(it.resolve(), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.error) }
                    }
                    Recent(state.recent.take(5), nowMs, onOpenChat, onOpenChats)
                }
                if (state.crew.isNotEmpty()) {
                    Column(Modifier.weight(1f)) {
                        CrewCardsGrid(state.crew.take(6))
                    }
                }
            }
        } else {
            Column(verticalArrangement = Arrangement.spacedBy(AskGap)) {
                Composer(
                    value = state.draft,
                    onValueChange = onDraftChange,
                    onSend = onSend,
                    placeholder = stringResource(Res.string.home_placeholder),
                    sendLabel = stringResource(Res.string.home_start),
                    sending = state.sending,
                    hint = if (LocalComposerPlatform.current == ComposerPlatform.Desktop) stringResource(Res.string.home_desktop_hint) else "",
                )
                state.error?.let { Text(it.resolve(), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.error) }
            }
            if (state.crew.isNotEmpty()) {
                CrewCardsGrid(state.crew.take(6))
            }
            Recent(state.recent.take(5), nowMs, onOpenChat, onOpenChats)
        }
    }
}

@Composable
private fun LargeGreeting(state: HomeUiState) {
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(
            state.greeting.resolve(),
            style = MaterialTheme.typography.headlineMedium.copy(fontWeight = FontWeight.Bold),
            color = MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.semantics { heading() },
        )
        Text(
            state.subtitle.resolve(),
            style = MaterialTheme.typography.bodyLarge,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

@Composable
private fun Hero(state: HomeUiState, sizeSp: Float) {
    Column(
        Modifier.fillMaxWidth().padding(top = HeroTopPadding),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(HeroGap),
    ) {
        MorphingMark(HeroMarkSize, HeroSequence, HERO_STEP_MS, face = true)
        Text(
            state.greeting.resolve(),
            style = MaterialTheme.typography.displayLarge.copy(
                fontSize = sizeSp.sp,
                lineHeight = (sizeSp * HERO_LINE_HEIGHT).sp,
                letterSpacing = HERO_TRACKING_EM.em,
                textAlign = TextAlign.Center,
            ),
            color = MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.semantics { heading() },
        )
        Text(
            state.subtitle.resolve(),
            style = MaterialTheme.typography.displayLarge.copy(
                fontSize = (sizeSp * SUB_SCALE).sp,
                lineHeight = (sizeSp * SUB_SCALE * HERO_LINE_HEIGHT).sp,
                fontWeight = FontWeight(SUB_WEIGHT),
                textAlign = TextAlign.Center,
            ),
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

/** `.crew--strip .crew__item`. */
private val CrewCardWidth = 196.dp
private val CrewCardBadgedWidth = 248.dp
private val CrewAvatar = 40.dp
private val CrewGap = 10.dp
private val CrewCardGap = 12.dp
private const val CREW_PANEL_ALPHA = 0.72f
private const val CREW_ROLE_ALPHA = 0.8f
private const val CREW_IDLE_ALPHA = 0.6f
private const val CREW_NAME_WEIGHT = 650
private const val BADGE_WEIGHT = 700

private fun CrewMemberDto.identity(): AgentIdentity {
    val shape = shape
    val tone = tone
    return if (isDynamic && shape != null && tone != null) AgentIdentity(shape, tone, ShapeMotion.fromKey(motion)) else agentIdentity(agentType)
}

@Composable
private fun CrewStrip(state: HomeUiState) {
    Column(verticalArrangement = Arrangement.spacedBy(CrewCardGap)) {
        NomiSectionHeader(stringResource(Res.string.home_your_crew)) {
            if (state.workingCount > 0) {
                Text(pluralStringResource(Res.plurals.home_working, state.workingCount, state.workingCount), style = NomiTheme.metaStyle, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(CrewGap)) {
            state.crew.forEach { CrewCard(it) }
        }
    }
}

@Composable
private fun CrewCardsGrid(crew: List<CrewMemberDto>) {
    Column(verticalArrangement = Arrangement.spacedBy(CrewCardGap)) {
        NomiSectionHeader(stringResource(Res.string.home_your_crew))
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            crew.forEach { member ->
                CrewCard(member, modifier = Modifier.fillMaxWidth())
            }
        }
    }
}

@Composable
private fun CrewCard(member: CrewMemberDto, modifier: Modifier = Modifier) {
    val colors = MaterialTheme.colorScheme
    val badge = when (member.state) {
        "waiting" -> stringResource(Res.string.home_needs_you)
        "done" -> stringResource(Res.string.home_done)
        else -> null
    }
    val defaultWidth = if (badge != null) CrewCardBadgedWidth else CrewCardWidth
    Row(
        modifier
            .then(if (modifier == Modifier) Modifier.width(defaultWidth) else Modifier)
            .clip(MaterialTheme.shapes.extraLarge)
            .background(colors.surfaceContainerLowest.copy(alpha = CREW_PANEL_ALPHA))
            .padding(start = CrewGap, top = CrewGap, bottom = CrewGap, end = CrewCardGap),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(CrewCardGap),
    ) {
        val identity = member.identity()
        AgentShape(identity, CrewAvatar, working = member.state == "working", face = identity == NomiIdentity)
        Column(Modifier.weight(FILL)) {
            Text(member.name, style = MaterialTheme.typography.bodyLarge.copy(fontWeight = FontWeight(CREW_NAME_WEIGHT)), color = colors.onSurface, maxLines = 1)
            Text(
                if (member.state == "idle") member.role else member.status,
                style = MaterialTheme.typography.bodyMedium,
                color = colors.onSurface.copy(alpha = if (member.state == "idle") CREW_IDLE_ALPHA else CREW_ROLE_ALPHA),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        badge?.let { CrewBadge(it, ember = member.state == "waiting") }
    }
}

private val BadgePaddingH = 10.dp
private const val DONE_BADGE_ALPHA = 0.14f
private const val FILL = 1f
private val BadgePaddingV = 4.dp

@Composable
private fun CrewBadge(text: String, ember: Boolean) {
    val gradient = NomiTheme.gradients.ember
    val shape = MaterialTheme.shapes.extraLarge
    val ink = if (ember) Color(gradient.onColor) else MaterialTheme.colorScheme.onSurface
    Box(
        Modifier
            .clip(shape)
            .then(if (ember) Modifier.background(gradient.toFittedBrush()) else Modifier.background(MaterialTheme.colorScheme.onSurface.copy(alpha = DONE_BADGE_ALPHA)))
            .padding(horizontal = BadgePaddingH, vertical = BadgePaddingV),
    ) {
        Text(text, style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight(BADGE_WEIGHT)), color = ink)
    }
}

@Composable
private fun Recent(sessions: List<Session>, nowMs: Long, onOpenChat: (String) -> Unit, onOpenChats: () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(CrewCardGap)) {
        NomiSectionHeader(stringResource(Res.string.home_recent)) {
            NomiButton(onClick = onOpenChats, variant = NomiButtonVariant.Text, size = NomiButtonSize.Small) { Text(stringResource(Res.string.home_all_chats)) }
        }
        if (sessions.isEmpty()) {
            Text(stringResource(Res.string.home_recent_empty), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
        } else {
            NomiListPanel {
                sessions.forEach { session ->
                    NomiRow(
                        title = session.title.ifBlank { untitledChat() },
                        line = session.lastMessagePreview.ifBlank { stringResource(Res.string.home_no_messages) },
                        meta = timeAgo(session.updatedAt, nowMs),
                        emphasized = session.unread,
                        onClick = { onOpenChat(session.id) },
                        leading = { AgentShape(NomiIdentity, RecentAvatar) },
                    )
                }
            }
        }
    }
}

@Composable
private fun RecentCardsGrid(
    sessions: List<Session>,
    nowMs: Long,
    onOpenChat: (String) -> Unit,
    onOpenChats: () -> Unit,
) {
    Column(verticalArrangement = Arrangement.spacedBy(CrewCardGap)) {
        NomiSectionHeader(stringResource(Res.string.home_recent)) {
            NomiButton(onClick = onOpenChats, variant = NomiButtonVariant.Text, size = NomiButtonSize.Small) { Text(stringResource(Res.string.home_all_chats)) }
        }
        if (sessions.isEmpty()) {
            Text(stringResource(Res.string.home_recent_empty), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
        } else {
            BoxWithConstraints(Modifier.fillMaxWidth()) {
                val isWide = maxWidth >= 540.dp
                val columns = if (isWide) 2 else 1
                val chunked = sessions.chunked(columns)
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    chunked.forEach { rowSessions ->
                        Row(
                            Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            rowSessions.forEach { session ->
                                RecentCard(
                                    session = session,
                                    nowMs = nowMs,
                                    onClick = { onOpenChat(session.id) },
                                    modifier = Modifier.weight(1f),
                                )
                            }
                            if (rowSessions.size < columns) {
                                Spacer(Modifier.weight(1f))
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun RecentCard(
    session: Session,
    nowMs: Long,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier = modifier
            .clip(MaterialTheme.shapes.extraLarge)
            .background(MaterialTheme.colorScheme.surfaceContainerLowest)
            .clickable(onClick = onClick)
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            AgentShape(NomiIdentity, 28.dp)
            Text(
                timeAgo(session.updatedAt, nowMs),
                style = NomiTheme.metaStyle,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        Text(
            session.title.ifBlank { untitledChat() },
            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
            color = MaterialTheme.colorScheme.onSurface,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        Text(
            session.lastMessagePreview.ifBlank { stringResource(Res.string.home_no_messages) },
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
        )
    }
}
