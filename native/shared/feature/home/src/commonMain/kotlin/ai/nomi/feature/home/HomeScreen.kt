package ai.nomi.feature.home

import ai.nomi.core.timeAgo
import ai.nomi.data.Session
import ai.nomi.designsystem.component.COMPOSER_MAX_LINES
import ai.nomi.designsystem.component.ComposerKeyAction
import ai.nomi.designsystem.component.ComposerPlatform
import ai.nomi.designsystem.component.LocalComposerPlatform
import ai.nomi.designsystem.component.composerKeyAction
import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsBottomSheet
import ai.nomi.designsystem.ds.DsIcon
import ai.nomi.designsystem.ds.DsSheetOption
import ai.nomi.designsystem.ds.Mascot
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.ds.thread.PHONE_HOME_MARK_TAG
import ai.nomi.designsystem.ds.thread.PhoneAskCard
import ai.nomi.designsystem.ds.thread.PhoneAskTarget
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.shape.AgentIdentity
import ai.nomi.designsystem.shape.AgentShape
import ai.nomi.designsystem.shape.FaceMood
import ai.nomi.designsystem.shape.NomiIdentity
import ai.nomi.designsystem.shape.ShapeMotion
import ai.nomi.designsystem.shape.agentIdentity
import ai.nomi.designsystem.v4.Nv
import ai.nomi.designsystem.v4.NvAuraBackdrop
import ai.nomi.designsystem.v4.NvAuraHalo
import ai.nomi.designsystem.v4.NvBadge
import ai.nomi.designsystem.v4.NvBadgeTone
import ai.nomi.designsystem.v4.NvButton
import ai.nomi.designsystem.v4.NvButtonSize
import ai.nomi.designsystem.v4.NvButtonVariant
import ai.nomi.designsystem.v4.NvCard
import ai.nomi.designsystem.v4.NvCardElevation
import ai.nomi.designsystem.v4.NvComposerFrame
import ai.nomi.designsystem.v4.NvModalSurface
import ai.nomi.designsystem.v4.NvModelPickerContent
import ai.nomi.designsystem.v4.NvShapes
import ai.nomi.designsystem.v4.NvStarterChip
import ai.nomi.designsystem.v4.NvStarterChips
import ai.nomi.designsystem.v4.NvType
import ai.nomi.designsystem.v4.tabular
import ai.nomi.feature.files.ComposerFiles
import ai.nomi.feature.files.ComposerUpload
import ai.nomi.feature.files.UploadStatus
import ai.nomi.feature.files.blockedLine
import ai.nomi.feature.files.blockedReason
import ai.nomi.feature.files.rememberFilePicker
import ai.nomi.data.CrewMemberDto
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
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
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlin.time.Clock

const val HOME_SCREEN_TAG = "home-screen"

private val NarrowMaxWidth = 720.dp
private val WideMaxWidth = 1180.dp
private val PagePadding = 20.dp
private val SectionGap = 32.dp
private val AskGap = 16.dp
private val HeroMarkSize = 96.dp
private val HeroHaloSize = 220.dp
private val PhoneHeroHaloSize = 200.dp
private val DesktopAuraWashHeight = 420.dp
private val PhoneAuraWashHeight = 360.dp
private val HeroGap = 16.dp
private val HeroTopPadding = 36.dp
private val PhoneHeroTopPadding = 32.dp
private val PhoneHeroBottomPadding = 24.dp
private val PhoneIntroMaxWidth = 320.dp
private val GreetingMarkSize = 44.dp
private val GreetingHaloSize = 88.dp
private const val HERO_WIDTH_SHARE = 0.055f
private const val HERO_MIN_SP = 36f
private const val HERO_MAX_SP = 50f
private const val HERO_LINE_HEIGHT = 1.08f
private const val HERO_TRACKING_EM = -0.03f
private val ComposerMinHeight = 68.dp
private val ComposerPadX = 16.dp
private val ComposerPadTop = 14.dp
private val ComposerPadBottom = 10.dp
private val PhoneAskFrameShape = RoundedCornerShape(19.5.dp)
private val RecentAvatar = 32.dp
private val RecentCardAvatar = 28.dp
private val CrewCardWidth = 200.dp
private val CrewCardBadgedWidth = 264.dp
private val CrewAvatar = 36.dp
private val CrewGap = 10.dp
private val CrewCardGap = 12.dp
private val UnreadDotSize = 6.dp
private const val FILL = 1f

private const val PLACEHOLDER = "Ask Nomi, or hand something to the crew…"
private const val START_LABEL = "Start chat"
private const val DESKTOP_HINT = "Enter to send · Shift+Enter for a new line"
private const val PHONE_TO_TITLE = "Send to"
private const val NOMI_NAME = "Nomi"
private const val START_SETTLE_MS = 500L
private val PhoneStartersSide = 16.dp
private val PhoneStartersTop = 12.dp
private val PhoneStartersBottom = 20.dp
private val PhoneAskSide = 16.dp
private val PhoneAskTop = 8.dp
private val PhoneAskBottom = 8.dp
private val PhoneSheetMascot = 20.dp
private val PhoneRecentTrayShape = RoundedCornerShape(topStart = 20.dp, topEnd = 20.dp)
private val PhoneRecentCardWidth = 216.dp
private val PhoneRecentCardShape = RoundedCornerShape(14.dp)
private val PhoneRecentMascot = 18.dp

private val Suggestions = listOf(
    "Plan my Saturday" to Crew.Rena,
    "Summarize this week’s spending" to Crew.Dana,
    "Start a small website project" to Crew.Koda,
    "Remind me to stretch at 4pm" to Crew.Kala,
)

private fun starterChips(): List<NvStarterChip> =
    Suggestions.mapIndexed { index, (label, crew) ->
        NvStarterChip(id = index.toString(), label = label, crew = crew, prompt = label)
    }

private fun withMention(text: String, name: String): String =
    if (name == NOMI_NAME || text.trimStart().startsWith("@$name", ignoreCase = true)) text else "@$name $text"

private fun heroMood(state: HomeUiState): FaceMood = when {
    state.sending -> FaceMood.Thinking
    state.draft.isNotBlank() -> FaceMood.Happy
    else -> FaceMood.Idle
}

private class PhoneFiles(
    val list: List<ComposerUpload>,
    val note: String?,
    val onAttach: (() -> Unit)?,
    val onRetry: (String) -> Unit,
    val onRemove: (String) -> Unit,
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
        filesNote = removedLine,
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
        onSelectModel = viewModel::selectModel,
        modifier = modifier,
    )
}

/** Configurable Home page supporting stage, classic, and today layouts on Nomi v4 surfaces. */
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
    onSelectModel: ((String) -> Unit)? = null,
) {
    if (isPhoneLayout()) {
        PhoneHome(
            state = state,
            nowMs = nowMs,
            onDraftChange = onDraftChange,
            onSend = onSend,
            onStartWith = onStartWith,
            onOpenChat = onOpenChat,
            onOpenChats = onOpenChats,
            onSelectModel = onSelectModel,
            modifier = modifier,
            files = PhoneFiles(files, filesNote, onAttach, onRetryFile, onRemoveFile),
        )
        return
    }
    val bg = Nv.bg
    val chips = remember { starterChips() }
    BoxWithConstraints(modifier.fillMaxSize().background(bg).testTag(HOME_SCREEN_TAG)) {
        val heroSp = (maxWidth.value * HERO_WIDTH_SHARE).coerceIn(HERO_MIN_SP, HERO_MAX_SP)
        val isWide = maxWidth >= 840.dp
        val auraActive = state.sending || state.workingCount > 0
        HomeAuraWash(
            bg = bg,
            active = auraActive,
            modifier = Modifier.fillMaxWidth().height(DesktopAuraWashHeight).align(Alignment.TopCenter),
        )
        Column(
            Modifier
                .fillMaxSize()
                .imePadding()
                .verticalScroll(rememberScrollState())
                .safeDrawingPadding()
                .padding(PagePadding),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            when (state.homeLayout) {
                "classic" -> ClassicLayout(
                    state = state,
                    chips = chips,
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
                    chips = chips,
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

@Composable
private fun HomeAuraWash(bg: Color, active: Boolean = false, modifier: Modifier = Modifier) {
    Box(modifier) {
        NvAuraBackdrop(Modifier.matchParentSize(), active = active)
        Box(
            Modifier
                .matchParentSize()
                .background(
                    Brush.verticalGradient(
                        0f to Color.Transparent,
                        0.55f to Color.Transparent,
                        1f to bg,
                    ),
                ),
        )
    }
}

@Composable
private fun PhoneHome(
    state: HomeUiState,
    nowMs: Long,
    onDraftChange: (String) -> Unit,
    onSend: () -> Unit,
    onStartWith: (String) -> Unit,
    onOpenChat: (String) -> Unit,
    onOpenChats: () -> Unit,
    onSelectModel: ((String) -> Unit)?,
    modifier: Modifier,
    files: PhoneFiles,
) {
    val bg = Nv.bg
    var to by remember { mutableStateOf<String?>(null) }
    var sheet by remember { mutableStateOf(false) }
    var modelSheet by remember { mutableStateOf(false) }
    var askFocused by remember { mutableStateOf(false) }
    val members = state.crew.filter { it.name != NOMI_NAME }
    val target = to?.takeIf { name -> members.any { it.name == name } } ?: NOMI_NAME
    var lastStartMs by remember { mutableStateOf(0L) }
    fun start(text: String) {
        onDraftChange(withMention(text, target))
        onSend()
    }
    fun startStarter(index: Int) {
        val now = Clock.System.now().toEpochMilliseconds()
        if (now - lastStartMs < START_SETTLE_MS) return
        lastStartMs = now
        val (text, owner) = Suggestions[index]
        onStartWith(withMention(text, owner.name))
    }
    val chips = remember { starterChips() }

    val auraActive = state.sending || state.workingCount > 0

    Box(modifier.fillMaxSize().background(bg).testTag(HOME_SCREEN_TAG)) {
        HomeAuraWash(
            bg = bg,
            active = auraActive,
            modifier = Modifier.fillMaxWidth().height(PhoneAuraWashHeight).align(Alignment.TopCenter),
        )
        Column(Modifier.fillMaxSize().statusBarsPadding().imePadding()) {
            Column(
                Modifier.weight(FILL).fillMaxWidth().verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.Top,
            ) {
                PhoneV4Hero(
                    title = state.greeting,
                    intro = "",
                    mood = heroMood(state),
                    active = auraActive,
                )
                Column(
                    Modifier
                        .fillMaxWidth()
                        .padding(start = PhoneAskSide, end = PhoneAskSide, top = PhoneAskTop, bottom = PhoneAskBottom),
                ) {
                    state.error?.let {
                        HomeErrorBanner(it, Modifier.padding(bottom = PhoneAskTop))
                    }
                    NvComposerFrame(
                        focused = askFocused,
                        active = auraActive,
                        shape = PhoneAskFrameShape,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        PhoneAskCard(
                            value = state.draft,
                            onValueChange = onDraftChange,
                            placeholder = PLACEHOLDER,
                            onSend = { start(it) },
                            modifier = Modifier.onFocusChanged { askFocused = it.hasFocus },
                            to = PhoneAskTarget(
                                members.firstOrNull { it.name == target }?.let { Crew.forAgentType(it.agentType) } ?: Crew.Nomi,
                                target,
                            ),
                            onTo = { sheet = true },
                            model = state.modelLabel,
                            onModel = if (state.models.isNotEmpty() && onSelectModel != null) ({ modelSheet = true }) else null,
                            busy = state.sending,
                            roomy = true,
                            onAttach = files.onAttach,
                            attached = files.list.any { it.status == UploadStatus.Ready },
                            blocked = blockedReason(files.list) != null,
                            files = if (files.list.isEmpty() && files.note == null) null else {
                                {
                                    ComposerFiles(
                                        files.list,
                                        files.note,
                                        phone = true,
                                        onRetry = files.onRetry,
                                        onRemove = files.onRemove,
                                        blocked = blockedLine(blockedReason(files.list)),
                                    )
                                }
                            },
                        )
                    }
                }
                NvStarterChips(
                    chips = chips,
                    onPick = { chip -> startStarter(chip.id.toInt()) },
                    modifier = Modifier.padding(
                        start = PhoneStartersSide,
                        top = PhoneStartersTop,
                        bottom = PhoneStartersBottom,
                    ),
                )
            }
            if (state.recent.isNotEmpty()) {
                PhoneRecentTray(
                    sessions = state.recent.take(5),
                    nowMs = nowMs,
                    onOpenChat = onOpenChat,
                    onOpenChats = onOpenChats,
                )
            }
        }
    }
    DsBottomSheet(open = sheet, onDismiss = { sheet = false }, title = PHONE_TO_TITLE) {
        DsSheetOption(NOMI_NAME, { to = null; sheet = false }, chosen = target == NOMI_NAME, lead = { Mascot(Crew.Nomi, PhoneSheetMascot) })
        members.forEach { member ->
            DsSheetOption(
                member.name,
                { to = member.name; sheet = false },
                chosen = target == member.name,
                lead = { Mascot(Crew.forAgentType(member.agentType), PhoneSheetMascot) },
            )
        }
    }
    if (modelSheet && state.models.isNotEmpty() && onSelectModel != null) {
        NvModalSurface(
            onDismiss = { modelSheet = false },
            title = "Model",
        ) {
            NvModelPickerContent(
                options = state.models,
                onSelect = { key ->
                    onSelectModel(key)
                    modelSheet = false
                },
            )
        }
    }
}

@Composable
private fun PhoneRecentTray(
    sessions: List<Session>,
    nowMs: Long,
    onOpenChat: (String) -> Unit,
    onOpenChats: () -> Unit,
) {
    var expanded by remember { mutableStateOf(true) }
    Column(
        Modifier
            .fillMaxWidth()
            .clip(PhoneRecentTrayShape)
            .background(Nv.surface)
            .border(1.dp, Nv.border, PhoneRecentTrayShape)
            .padding(top = 8.dp, bottom = 14.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Box(
            Modifier
                .align(Alignment.CenterHorizontally)
                .width(36.dp)
                .height(4.dp)
                .clip(CircleShape)
                .background(Nv.borderStrong),
        )
        Row(
            Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Row(
                Modifier
                    .clip(NvShapes.sm)
                    .clickable(role = Role.Button, onClick = { expanded = !expanded })
                    .padding(vertical = 2.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text(
                    text = "Recent",
                    style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                    color = Nv.text,
                )
                Box(
                    Modifier
                        .clip(CircleShape)
                        .background(Nv.surface2)
                        .padding(horizontal = 7.dp, vertical = 2.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = sessions.size.toString(),
                        style = NvType.meta.tabular(),
                        color = Nv.text2,
                    )
                }
                DsIcon(
                    if (expanded) Lucide.ChevronUp else Lucide.ChevronDown,
                    14.dp,
                    Nv.text3,
                )
            }
            Text(
                text = "All crew",
                style = NvType.meta.copy(fontWeight = FontWeight.Medium),
                color = Nv.text2,
                modifier = Modifier
                    .clip(NvShapes.sm)
                    .clickable(role = Role.Button, onClick = onOpenChats)
                    .padding(horizontal = 4.dp, vertical = 2.dp),
            )
        }
        if (expanded) {
            Row(
                Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState())
                    .padding(horizontal = 16.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                sessions.forEach { session ->
                    val title = session.title.ifBlank { "New chat" }
                    Column(
                        Modifier
                            .width(PhoneRecentCardWidth)
                            .clip(PhoneRecentCardShape)
                            .background(Nv.bg)
                            .border(1.dp, Nv.border, PhoneRecentCardShape)
                            .clickable(role = Role.Button, onClick = { onOpenChat(session.id) })
                            .padding(12.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Row(
                            Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Mascot(Crew.of(title.trim()), PhoneRecentMascot)
                            Text(
                                text = title,
                                style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                                color = Nv.text,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.weight(FILL),
                            )
                            Text(
                                text = timeAgo(session.updatedAt, nowMs),
                                style = NvType.meta.tabular(),
                                color = Nv.text3,
                            )
                        }
                        Text(
                            text = session.lastMessagePreview.ifBlank { "No messages yet" },
                            style = NvType.meta,
                            color = Nv.text2,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun PhoneV4Hero(
    title: String,
    intro: String,
    mood: FaceMood,
    active: Boolean = false,
) {
    Column(
        Modifier
            .fillMaxWidth()
            .padding(start = 24.dp, end = 24.dp, top = PhoneHeroTopPadding, bottom = PhoneHeroBottomPadding),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Box(Modifier.size(HeroMarkSize), contentAlignment = Alignment.Center) {
            NvAuraHalo(Modifier.requiredSize(PhoneHeroHaloSize), size = PhoneHeroHaloSize, active = active)
            AgentShape(
                identity = NomiIdentity,
                size = HeroMarkSize,
                face = true,
                live = true,
                mood = mood,
                modifier = Modifier.testTag(PHONE_HOME_MARK_TAG),
            )
        }
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(
                text = title,
                style = MaterialTheme.typography.displayLarge.copy(
                    fontSize = 26.sp,
                    lineHeight = 32.sp,
                    fontWeight = FontWeight.SemiBold,
                    letterSpacing = (-0.5f).sp,
                    textAlign = TextAlign.Center,
                ),
                color = Nv.text,
                modifier = Modifier.semantics { heading() },
            )
            if (intro.isNotBlank()) {
                Text(
                    text = intro,
                    style = NvType.body.copy(textAlign = TextAlign.Center),
                    color = Nv.text2,
                    modifier = Modifier.widthIn(max = PhoneIntroMaxWidth),
                )
            }
        }
    }
}

@Composable
private fun StageLayout(
    state: HomeUiState,
    chips: List<NvStarterChip>,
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
            HomeComposer(
                value = state.draft,
                onValueChange = onDraftChange,
                onSend = onSend,
                placeholder = PLACEHOLDER,
                sendLabel = START_LABEL,
                sending = state.sending,
                active = state.sending || state.workingCount > 0,
                hint = if (LocalComposerPlatform.current == ComposerPlatform.Desktop) DESKTOP_HINT else null,
            )
            state.error?.let { HomeErrorBanner(it) }
            NvStarterChips(
                chips = chips,
                onPick = { chip -> onSuggestion(chip.prompt) },
            )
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

@Composable
private fun ClassicLayout(
    state: HomeUiState,
    chips: List<NvStarterChip>,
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
                    HomeComposer(
                        value = state.draft,
                        onValueChange = onDraftChange,
                        onSend = onSend,
                        placeholder = PLACEHOLDER,
                        sendLabel = START_LABEL,
                        sending = state.sending,
                        active = state.sending || state.workingCount > 0,
                        hint = if (LocalComposerPlatform.current == ComposerPlatform.Desktop) DESKTOP_HINT else null,
                    )
                    state.error?.let { HomeErrorBanner(it) }
                    NvStarterChips(
                        chips = chips,
                        onPick = { chip -> onSuggestion(chip.prompt) },
                    )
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
                HomeComposer(
                    value = state.draft,
                    onValueChange = onDraftChange,
                    onSend = onSend,
                    placeholder = PLACEHOLDER,
                    sendLabel = START_LABEL,
                    sending = state.sending,
                    active = state.sending || state.workingCount > 0,
                    hint = if (LocalComposerPlatform.current == ComposerPlatform.Desktop) DESKTOP_HINT else null,
                )
                state.error?.let { HomeErrorBanner(it) }
                NvStarterChips(
                    chips = chips,
                    onPick = { chip -> onSuggestion(chip.prompt) },
                )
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
                        HomeComposer(
                            value = state.draft,
                            onValueChange = onDraftChange,
                            onSend = onSend,
                            placeholder = PLACEHOLDER,
                            sendLabel = START_LABEL,
                            sending = state.sending,
                            active = state.sending || state.workingCount > 0,
                            hint = if (LocalComposerPlatform.current == ComposerPlatform.Desktop) DESKTOP_HINT else null,
                        )
                        state.error?.let { HomeErrorBanner(it) }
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
                HomeComposer(
                    value = state.draft,
                    onValueChange = onDraftChange,
                    onSend = onSend,
                    placeholder = PLACEHOLDER,
                    sendLabel = START_LABEL,
                    sending = state.sending,
                    active = state.sending || state.workingCount > 0,
                    hint = if (LocalComposerPlatform.current == ComposerPlatform.Desktop) DESKTOP_HINT else null,
                )
                state.error?.let { HomeErrorBanner(it) }
            }
            if (state.crew.isNotEmpty()) {
                CrewCardsGrid(state.crew.take(6))
            }
            Recent(state.recent.take(5), nowMs, onOpenChat, onOpenChats)
        }
    }
}

@Composable
private fun HomeComposer(
    value: String,
    onValueChange: (String) -> Unit,
    onSend: () -> Unit,
    placeholder: String,
    sendLabel: String,
    sending: Boolean,
    hint: String?,
    modifier: Modifier = Modifier,
    active: Boolean = sending,
    platform: ComposerPlatform = LocalComposerPlatform.current,
) {
    val focusManager = LocalFocusManager.current
    val keyboard = LocalSoftwareKeyboardController.current
    var focused by remember { mutableStateOf(false) }
    var field by remember { mutableStateOf(TextFieldValue(value)) }
    if (field.text != value) field = TextFieldValue(value)
    val canSend = value.isNotBlank() && !sending

    val send = {
        if (canSend) {
            if (platform == ComposerPlatform.Mobile) {
                keyboard?.hide()
                focusManager.clearFocus()
            }
            onSend()
        }
    }

    NvComposerFrame(
        focused = focused,
        active = active,
        modifier = modifier.fillMaxWidth(),
    ) {
        Column(Modifier.fillMaxWidth()) {
            BasicTextField(
                value = field,
                onValueChange = { next ->
                    field = next
                    if (next.text != value) onValueChange(next.text)
                },
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(min = ComposerMinHeight)
                    .onFocusChanged { focused = it.hasFocus }
                    .onPreviewKeyEvent { event ->
                        if (event.type != KeyEventType.KeyDown) return@onPreviewKeyEvent false
                        when (composerKeyAction(event.key, event.isShiftPressed, platform, composing = field.composition != null)) {
                            ComposerKeyAction.Send -> {
                                send()
                                true
                            }
                            ComposerKeyAction.Newline, ComposerKeyAction.Ignore -> false
                        }
                    },
                enabled = !sending,
                textStyle = NvType.body.copy(color = Nv.text),
                cursorBrush = SolidColor(Nv.accent),
                minLines = 2,
                maxLines = COMPOSER_MAX_LINES,
                keyboardOptions = KeyboardOptions(
                    capitalization = KeyboardCapitalization.Sentences,
                    imeAction = if (platform == ComposerPlatform.Mobile) ImeAction.Send else ImeAction.Default,
                ),
                keyboardActions = KeyboardActions(onSend = { send() }),
                decorationBox = { inner ->
                    Box(
                        Modifier.padding(start = ComposerPadX, end = ComposerPadX, top = ComposerPadTop, bottom = 8.dp),
                        contentAlignment = Alignment.TopStart,
                    ) {
                        if (value.isEmpty()) {
                            Text(placeholder, style = NvType.body, color = Nv.text3)
                        }
                        inner()
                    }
                },
            )
            Row(
                Modifier
                    .fillMaxWidth()
                    .padding(start = ComposerPadX, end = ComposerPadBottom, bottom = ComposerPadBottom, top = 2.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = hint.orEmpty(),
                    style = NvType.meta,
                    color = Nv.text3,
                    modifier = Modifier.weight(FILL),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                NvButton(
                    label = sendLabel,
                    onClick = send,
                    variant = NvButtonVariant.Primary,
                    size = NvButtonSize.Md,
                    enabled = canSend,
                    loading = sending,
                    trailingIcon = Lucide.ArrowUp,
                )
            }
        }
    }
}

@Composable
private fun HomeErrorBanner(message: String, modifier: Modifier = Modifier) {
    Row(
        modifier
            .fillMaxWidth()
            .clip(NvShapes.md)
            .background(Nv.dangerSoft, NvShapes.md)
            .border(1.dp, Nv.danger.copy(alpha = 0.28f), NvShapes.md)
            .padding(horizontal = 12.dp, vertical = 10.dp)
            .semantics { liveRegion = LiveRegionMode.Polite },
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        DsIcon(Lucide.CircleAlert, 15.dp, Nv.danger)
        Text(text = message, style = NvType.meta.copy(fontWeight = FontWeight.Medium), color = Nv.text)
    }
}

@Composable
private fun LargeGreeting(state: HomeUiState) {
    Row(
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(GreetingMarkSize), contentAlignment = Alignment.Center) {
            NvAuraHalo(
                Modifier.requiredSize(GreetingHaloSize),
                size = GreetingHaloSize,
                active = state.sending || state.workingCount > 0,
            )
            AgentShape(
                identity = NomiIdentity,
                size = GreetingMarkSize,
                face = true,
                live = true,
                mood = heroMood(state),
            )
        }
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(
                text = state.greeting,
                style = MaterialTheme.typography.headlineMedium.copy(
                    fontWeight = FontWeight.SemiBold,
                    letterSpacing = (-0.5f).sp,
                ),
                color = Nv.text,
                modifier = Modifier.semantics { heading() },
            )
            Text(
                text = state.subtitle,
                style = NvType.body,
                color = Nv.text2,
            )
        }
    }
}

@Composable
private fun Hero(state: HomeUiState, sizeSp: Float) {
    Column(
        Modifier.fillMaxWidth().padding(top = HeroTopPadding),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(HeroGap),
    ) {
        Box(Modifier.size(HeroMarkSize), contentAlignment = Alignment.Center) {
            NvAuraHalo(
                Modifier.requiredSize(HeroHaloSize),
                size = HeroHaloSize,
                active = state.sending || state.workingCount > 0,
            )
            AgentShape(
                identity = NomiIdentity,
                size = HeroMarkSize,
                face = true,
                live = true,
                mood = heroMood(state),
                modifier = Modifier.testTag(PHONE_HOME_MARK_TAG),
            )
        }
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(
                text = state.greeting,
                style = MaterialTheme.typography.displayLarge.copy(
                    fontSize = sizeSp.sp,
                    lineHeight = (sizeSp * HERO_LINE_HEIGHT).sp,
                    fontWeight = FontWeight.SemiBold,
                    letterSpacing = HERO_TRACKING_EM.em,
                    textAlign = TextAlign.Center,
                ),
                color = Nv.text,
                modifier = Modifier.semantics { heading() },
            )
            Text(
                text = state.subtitle,
                style = NvType.body.copy(
                    fontSize = 16.sp,
                    lineHeight = 23.sp,
                    textAlign = TextAlign.Center,
                ),
                color = Nv.text2,
                modifier = Modifier.widthIn(max = 520.dp),
            )
        }
    }
}

@Composable
private fun HomeSectionHeader(
    title: String,
    modifier: Modifier = Modifier,
    trailing: @Composable () -> Unit = {},
) {
    Row(
        modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            text = title,
            style = NvType.title,
            color = Nv.text,
            modifier = Modifier.weight(FILL).semantics { heading() },
        )
        trailing()
    }
}

private fun CrewMemberDto.identity(): AgentIdentity {
    val shape = shape
    val tone = tone
    return if (isDynamic && shape != null && tone != null) {
        AgentIdentity(shape, tone, ShapeMotion.fromKey(motion))
    } else {
        agentIdentity(agentType)
    }
}

@Composable
private fun CrewStrip(state: HomeUiState) {
    Column(verticalArrangement = Arrangement.spacedBy(CrewCardGap)) {
        HomeSectionHeader("Your crew") {
            if (state.workingCount > 0) {
                Text(
                    text = "${state.workingCount} working",
                    style = NvType.meta.tabular(),
                    color = Nv.text3,
                )
            }
        }
        Row(
            Modifier.horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(CrewGap),
        ) {
            state.crew.forEach { CrewCard(it) }
        }
    }
}

@Composable
private fun CrewCardsGrid(crew: List<CrewMemberDto>) {
    Column(verticalArrangement = Arrangement.spacedBy(CrewCardGap)) {
        HomeSectionHeader("Your crew")
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            crew.forEach { member ->
                CrewCard(member, modifier = Modifier.fillMaxWidth())
            }
        }
    }
}

@Composable
private fun CrewCard(member: CrewMemberDto, modifier: Modifier = Modifier) {
    val badge = when (member.state) {
        "waiting" -> "Needs you"
        "done" -> "Done"
        else -> null
    }
    val defaultWidth = if (badge != null) CrewCardBadgedWidth else CrewCardWidth
    NvCard(
        modifier = if (modifier == Modifier) Modifier.width(defaultWidth) else modifier,
        elevation = NvCardElevation.Flat,
        shape = NvShapes.lg,
        contentPadding = PaddingValues(start = CrewGap, top = CrewGap, bottom = CrewGap, end = CrewCardGap),
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(CrewGap),
        ) {
            val identity = member.identity()
            AgentShape(identity, CrewAvatar, working = member.state == "working", face = identity == NomiIdentity)
            Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(
                    text = member.name,
                    style = NvType.control.copy(fontWeight = FontWeight.SemiBold),
                    color = Nv.text,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    text = if (member.state == "idle") member.role else member.status,
                    style = NvType.meta,
                    color = if (member.state == "idle") Nv.text3 else Nv.text2,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            if (badge != null) {
                NvBadge(
                    label = badge,
                    tone = if (member.state == "waiting") NvBadgeTone.Warn else NvBadgeTone.Accent,
                    dot = member.state == "waiting",
                )
            }
        }
    }
}

@Composable
private fun Recent(
    sessions: List<Session>,
    nowMs: Long,
    onOpenChat: (String) -> Unit,
    onOpenChats: () -> Unit,
) {
    Column(verticalArrangement = Arrangement.spacedBy(CrewCardGap)) {
        HomeSectionHeader("Recent") {
            NvButton(
                label = "All chats",
                onClick = onOpenChats,
                variant = NvButtonVariant.Ghost,
                size = NvButtonSize.Sm,
            )
        }
        if (sessions.isEmpty()) {
            Text(
                text = "Nothing yet — your chats will show up here.",
                style = NvType.body,
                color = Nv.text3,
            )
        } else {
            NvCard(
                elevation = NvCardElevation.Flat,
                shape = NvShapes.lg,
                contentPadding = PaddingValues(6.dp),
            ) {
                sessions.forEachIndexed { index, session ->
                    if (index > 0) {
                        HorizontalDivider(
                            thickness = 1.dp,
                            color = Nv.border,
                            modifier = Modifier.padding(horizontal = 10.dp),
                        )
                    }
                    Row(
                        Modifier
                            .fillMaxWidth()
                            .heightIn(min = 52.dp)
                            .clip(NvShapes.md)
                            .clickable(role = Role.Button) { onOpenChat(session.id) }
                            .padding(horizontal = 10.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        AgentShape(NomiIdentity, RecentAvatar)
                        Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Row(
                                horizontalArrangement = Arrangement.spacedBy(6.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text(
                                    text = session.title.ifBlank { "New chat" },
                                    style = NvType.control.copy(
                                        fontWeight = if (session.unread) FontWeight.SemiBold else FontWeight.Medium,
                                    ),
                                    color = Nv.text,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier.weight(FILL, fill = false),
                                )
                                if (session.unread) {
                                    Box(Modifier.size(UnreadDotSize).clip(CircleShape).background(Nv.accent))
                                }
                            }
                            Text(
                                text = session.lastMessagePreview.ifBlank { "No messages yet" },
                                style = NvType.meta,
                                color = Nv.text3,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        Text(
                            text = timeAgo(session.updatedAt, nowMs),
                            style = NvType.meta.tabular(),
                            color = Nv.text3,
                            maxLines = 1,
                        )
                    }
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
        HomeSectionHeader("Recent") {
            NvButton(
                label = "All chats",
                onClick = onOpenChats,
                variant = NvButtonVariant.Ghost,
                size = NvButtonSize.Sm,
            )
        }
        if (sessions.isEmpty()) {
            Text(
                text = "Nothing yet — your chats will show up here.",
                style = NvType.body,
                color = Nv.text3,
            )
        } else {
            BoxWithConstraints(Modifier.fillMaxWidth()) {
                val columns = if (maxWidth >= 540.dp) 2 else 1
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
                                    modifier = Modifier.weight(FILL),
                                )
                            }
                            if (rowSessions.size < columns) {
                                Spacer(Modifier.weight(FILL))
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
    NvCard(
        modifier = modifier
            .clip(NvShapes.lg)
            .clickable(role = Role.Button, onClick = onClick),
        elevation = NvCardElevation.Flat,
        shape = NvShapes.lg,
        contentPadding = PaddingValues(16.dp),
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                AgentShape(NomiIdentity, RecentCardAvatar)
                Text(
                    text = timeAgo(session.updatedAt, nowMs),
                    style = NvType.meta.tabular(),
                    color = Nv.text3,
                )
            }
            Text(
                text = session.title.ifBlank { "New chat" },
                style = NvType.control.copy(
                    fontWeight = if (session.unread) FontWeight.SemiBold else FontWeight.Medium,
                ),
                color = Nv.text,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = session.lastMessagePreview.ifBlank { "No messages yet" },
                style = NvType.meta,
                color = Nv.text2,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}
