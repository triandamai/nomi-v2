package ai.nomi.app

import ai.nomi.app.nav.Chat
import ai.nomi.app.nav.Chats
import ai.nomi.app.nav.Connections
import ai.nomi.app.nav.Home
import ai.nomi.app.nav.LocalPhoneInside
import ai.nomi.app.nav.Memory
import ai.nomi.app.nav.Money
import ai.nomi.app.nav.NewChat
import ai.nomi.app.nav.NomiNavDisplay
import ai.nomi.app.nav.NomiRoute
import ai.nomi.app.nav.Notifications
import ai.nomi.app.nav.PhoneTabs
import ai.nomi.app.nav.Projects
import ai.nomi.app.nav.Reminders
import ai.nomi.app.nav.Settings
import ai.nomi.app.nav.SidebarRoutes
import ai.nomi.app.nav.SignIn
import ai.nomi.app.nav.currentPhoneTab
import ai.nomi.app.nav.currentTopLevel
import ai.nomi.app.nav.hidesBubble
import ai.nomi.app.nav.hidesTabBar
import ai.nomi.app.nav.open
import ai.nomi.app.nav.openChat
import ai.nomi.app.nav.resetTo
import ai.nomi.app.nav.selectTopLevel
import ai.nomi.companion.BubbleDismissTarget
import ai.nomi.companion.BubblePanelGap
import ai.nomi.companion.BubblePointPx
import ai.nomi.companion.BubbleSizeDp
import ai.nomi.companion.CompanionController
import ai.nomi.companion.CompanionSound
import ai.nomi.companion.CompanionUiState
import ai.nomi.companion.MessengerBubbleHead
import ai.nomi.companion.MessengerBubbleOverlayCard
import ai.nomi.companion.PlayCompanionSounds
import ai.nomi.companion.QuickChatMaxHeight
import ai.nomi.companion.QuickChatWidth
import ai.nomi.companion.ScreenAreaPx
import ai.nomi.companion.bubbleSystemGestureExclusion
import ai.nomi.companion.clampBubblePosition
import ai.nomi.companion.isInsideDismissTarget
import ai.nomi.companion.panelPlacement
import ai.nomi.companion.snapToEdge
import ai.nomi.core.AppError
import ai.nomi.core.timeAgo
import ai.nomi.data.AppErrorCenter
import ai.nomi.data.AppStateStore
import ai.nomi.data.AttachmentPreviews
import ai.nomi.data.CompanionSignal
import ai.nomi.data.Session
import ai.nomi.data.THEME_DARK
import ai.nomi.data.THEME_LIGHT
import ai.nomi.data.toSessions
import ai.nomi.designsystem.component.ComposerPlatform
import ai.nomi.designsystem.component.LocalComposerPlatform
import ai.nomi.designsystem.component.NomiLoadingIndicator
import ai.nomi.designsystem.component.NomiSnackbarHost
import ai.nomi.designsystem.ds.DsMotion
import ai.nomi.designsystem.ds.mobile.Tab
import ai.nomi.designsystem.ds.mobile.TabBar
import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.icon.Lucide
import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.icon.NomiIcons
import ai.nomi.designsystem.layout.LocalNomiPageTopPadding
import ai.nomi.designsystem.layout.PageTopPadding
import ai.nomi.designsystem.layout.PageTopUnderBar
import ai.nomi.designsystem.navigation.NomiAccount
import ai.nomi.designsystem.navigation.NomiNavItem
import ai.nomi.designsystem.navigation.NomiRecentChat
import ai.nomi.designsystem.navigation.NomiSidebar
import ai.nomi.designsystem.navigation.NomiUsageBrief
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.driver.ChatCoreDriver
import ai.nomi.driver.ConnectionStatus
import ai.nomi.driver.DomainEvent
import ai.nomi.driver.SessionQueryFilter
import ai.nomi.driver.SnapshotData
import ai.nomi.driver.SnapshotQuery
import ai.nomi.driver.observeSnapshot
import ai.nomi.feature.chat.LocalAttachmentPreviews
import ai.nomi.feature.chat.LocalShareText
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.spring
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map
import org.koin.compose.koinInject
import kotlin.math.abs
import kotlin.math.hypot
import kotlin.math.roundToInt
import kotlin.time.Clock

private const val FILL = 1f
private const val HALF = 2
private const val INITIAL_BUBBLE_TOP_FRACTION = 0.28f
private const val DRAG_LOOK_MIN_PX = 0.5f
private const val LIQUID_SNAP_DAMPING = 0.72f
private const val LIQUID_SNAP_STIFFNESS = 380f
private const val LIQUID_STRETCH_DIVISOR = 2.2f
private const val LIQUID_MAX_STRETCH = 0.22f
private const val LIQUID_SQUISH_FACTOR = 0.55f
private const val MIN_STRETCH = 0f
private const val MAX_RECONNECT_ATTEMPTS = 10
private val SnackbarPadding = 16.dp
private val BubbleEdgeMargin = 12.dp
private val BubbleTopInset = 56.dp
private val BubbleBottomInset = 24.dp
private val DismissBottomOffset = 36.dp
private val DismissCaptureRadius = 72.dp
private const val TAB_BAR_LABEL = "Main"

private fun NomiRoute.navItem(unread: Int): NomiNavItem<NomiRoute>? = when (this) {
    Home -> NomiNavItem(this, "Home", NomiIcons.Home)
    Chats -> NomiNavItem(this, "Chats", NomiIcons.Chat)
    Projects -> NomiNavItem(this, "Projects", NomiIcons.Folder)
    Money -> NomiNavItem(this, "Money", NomiIcons.Wallet)
    Reminders -> NomiNavItem(this, "Reminders", NomiIcons.Clock)
    Memory -> NomiNavItem(this, "Memory", NomiIcons.Memory)
    Notifications -> NomiNavItem(this, "Inbox", NomiIcons.Bell, badge = unread)
    Connections -> NomiNavItem(this, "Connections", NomiIcons.Link)
    Settings -> NomiNavItem(this, "Settings", NomiIcons.Settings)
    else -> null
}

@Composable
fun NomiApp(reducedMotion: Boolean = rememberReducedMotion()) {
    val appState = koinInject<AppStateStore>()
    val errorCenter = koinInject<AppErrorCenter>()
    val errorEvent by errorCenter.current.collectAsStateWithLifecycle()
    val restored by appState.restored.collectAsStateWithLifecycle()
    val signedIn by appState.signedIn.collectAsStateWithLifecycle()
    val themeMode by appState.theme.collectAsStateWithLifecycle()
    val accentColor by appState.accentColor.collectAsStateWithLifecycle()
    val systemDark = isSystemInDarkTheme()
    val dark = when (themeMode) {
        THEME_LIGHT -> false
        THEME_DARK -> true
        else -> systemDark
    }
    LaunchedEffect(appState) { appState.bootstrap() }
    LifecycleEventEffect(Lifecycle.Event.ON_START) { appState.setAppForeground(true) }
    LifecycleEventEffect(Lifecycle.Event.ON_STOP) { appState.setAppForeground(false) }
    LaunchedEffect(signedIn, appState) {
        if (signedIn) appState.refreshAccount()
    }

    NomiTheme(accent = appState.paletteKey(accentColor), dark = dark, reducedMotion = reducedMotion) {
        if (!restored) {
            Box(Modifier.fillMaxSize().background(NomiTheme.extendedColors.ground), contentAlignment = Alignment.Center) {
                NomiLoadingIndicator(contentDescription = "Loading")
            }
        } else {
            NomiShell(signedIn)
        }
        ai.nomi.designsystem.ds.AppErrorBottomSheet(
            event = errorEvent,
            onDismiss = errorCenter::dismiss,
        )
    }
}

@Composable
internal fun NomiShell(signedIn: Boolean, initialBackStack: List<NomiRoute> = listOf(Home)) {
    val backStack = remember { mutableStateListOf<NomiRoute>().apply { addAll(if (signedIn) initialBackStack else listOf(SignIn)) } }
    LaunchedEffect(signedIn) {
        val onSignIn = backStack.lastOrNull() == SignIn
        if (signedIn && onSignIn) backStack.resetTo(Home)
        if (!signedIn && !onSignIn) backStack.resetTo(SignIn)
    }
    val phone = isPhoneLayout()
    val wide = !phone
    val inApp = signedIn && backStack.lastOrNull() != SignIn
    val appState = koinInject<AppStateStore>()
    val driver = koinInject<ChatCoreDriver>()
    val unread by appState.unreadNotifications.collectAsStateWithLifecycle()
    val errorCenter = koinInject<AppErrorCenter>()
    val connection by appState.connection.collectAsStateWithLifecycle()
    val application by appState.application.collectAsStateWithLifecycle()
    val companion = koinInject<CompanionController>()
    val companionState by companion.uiState.collectAsStateWithLifecycle()
    val bubbleEnabled by companion.bubbleEnabled.collectAsStateWithLifecycle()
    val snackbarHostState = remember { SnackbarHostState() }
    val platform = LocalComposerPlatform.current

    var dismissedInApp by remember { mutableStateOf(false) }
    LaunchedEffect(bubbleEnabled) {
        if (bubbleEnabled) dismissedInApp = false
    }
    LaunchedEffect(companionState) {
        if (companionState is CompanionUiState.Peeking) {
            dismissedInApp = false
        }
    }

    LaunchedEffect(inApp, connection) {
        if (!inApp) return@LaunchedEffect
        when (connection.status) {
            ConnectionStatus.Reconnecting -> {
                if (connection.reconnectAttempt >= MAX_RECONNECT_ATTEMPTS) {
                    snackbarHostState.currentSnackbarData?.dismiss()
                    errorCenter.report(
                        AppError.RealtimeDisconnected(attempts = MAX_RECONNECT_ATTEMPTS),
                        onRetry = null,
                    )
                } else {
                    snackbarHostState.currentSnackbarData?.dismiss()
                    val result = snackbarHostState.showSnackbar(
                        message = "Connection lost · Retrying (${connection.reconnectAttempt}/$MAX_RECONNECT_ATTEMPTS)…",
                        actionLabel = "Retry now",
                        duration = SnackbarDuration.Indefinite,
                    )
                    if (result == SnackbarResult.ActionPerformed) {
                        appState.retryConnection()
                    }
                }
            }
            ConnectionStatus.Connected -> {
                snackbarHostState.currentSnackbarData?.dismiss()
                if (errorCenter.current.value?.error is AppError.RealtimeDisconnected) {
                    errorCenter.dismiss()
                }
            }
            else -> Unit
        }
    }

    LaunchedEffect(inApp, companion) {
        if (!inApp) return@LaunchedEffect
        companion.navigationRequests.collect { link ->
            val route = NomiRoute.fromLink(link) ?: Home
            backStack.open(route)
        }
    }

    LaunchedEffect(inApp, appState) {
        if (!inApp) return@LaunchedEffect
        appState.companionSignals.collect { signal ->
            if (!shouldShowSignalSnackbar(signal, backStack, application.foregroundSessionId)) return@collect
            when (signal) {
                is CompanionSignal.NewReply -> {
                    val result = snackbarHostState.showSnackbar(
                        message = signal.preview.ifBlank { "New reply" },
                        actionLabel = "View",
                        duration = SnackbarDuration.Short,
                    )
                    if (result == SnackbarResult.ActionPerformed) backStack.openChat(signal.sessionId)
                }
                is CompanionSignal.Notification -> {
                    val result = snackbarHostState.showSnackbar(
                        message = signal.title,
                        actionLabel = "View",
                        duration = SnackbarDuration.Short,
                    )
                    if (result == SnackbarResult.ActionPerformed) {
                        val target = signal.link?.let(NomiRoute::fromLink)
                        if (target != null) backStack.open(target) else backStack.selectTopLevel(Notifications)
                    }
                }
                is CompanionSignal.NeedsYou -> {
                    val result = snackbarHostState.showSnackbar(
                        message = signal.title?.takeIf { it.isNotBlank() } ?: "A chat needs your input",
                        actionLabel = "View",
                        duration = SnackbarDuration.Short,
                    )
                    if (result == SnackbarResult.ActionPerformed) backStack.openChat(signal.sessionId)
                }
                is CompanionSignal.ChatDone -> {
                    val result = snackbarHostState.showSnackbar(
                        message = signal.title?.takeIf { it.isNotBlank() } ?: "Chat finished",
                        actionLabel = "View",
                        duration = SnackbarDuration.Short,
                    )
                    if (result == SnackbarResult.ActionPerformed) backStack.openChat(signal.sessionId)
                }
                is CompanionSignal.ChatFailed -> {
                    val result = snackbarHostState.showSnackbar(
                        message = signal.title?.takeIf { it.isNotBlank() } ?: "Something went wrong in chat",
                        actionLabel = "View",
                        duration = SnackbarDuration.Short,
                    )
                    if (result == SnackbarResult.ActionPerformed) backStack.openChat(signal.sessionId)
                }
                is CompanionSignal.Working, CompanionSignal.Idle -> Unit
            }
        }
    }

    val attachmentPreviews = koinInject<AttachmentPreviews>()
    val allSessions by remember(inApp, driver) {
        if (!inApp) {
            flowOf(emptyList<Session>())
        } else {
            driver.observeSnapshot(
                query = SnapshotQuery.Chats(SessionQueryFilter.All),
                extract = { (it as? SnapshotData.Chats)?.value },
                shouldRefresh = { env ->
                    when (env.payload) {
                        is DomainEvent.ChatCreated,
                        is DomainEvent.ChatUpdated,
                        is DomainEvent.ChatDeleted,
                        is DomainEvent.MessageCreated,
                        is DomainEvent.SynchronizationCompleted,
                        -> true
                        else -> false
                    }
                },
            ).map { it.toSessions() }.catch { emit(emptyList()) }
        }
    }.collectAsStateWithLifecycle(emptyList())
    val usageBriefDto by appState.usageBrief.collectAsStateWithLifecycle()
    val profile by appState.profile.collectAsStateWithLifecycle()
    val drawerRecentsEnabled by appState.drawerRecents.collectAsStateWithLifecycle()
    val drawerRecentsLimit by appState.drawerRecentsLimit.collectAsStateWithLifecycle()
    val recentChatItems = if (drawerRecentsEnabled) {
        val nowMs = Clock.System.now().toEpochMilliseconds()
        allSessions.take(drawerRecentsLimit).map { NomiRecentChat(it.id, it.title.ifBlank { "Untitled chat" }, timeAgo(it.updatedAt, nowMs)) }
    } else emptyList()
    val usageBrief = usageBriefDto?.let {
        NomiUsageBrief(
            planName = it.plan.name,
            tokensUsed = it.tokensUsed,
            monthlyTokens = it.plan.monthlyTokens,
            canUpgrade = it.canUpgrade,
        )
    }
    val accountData = profile?.let {
        val name = it.displayName?.ifBlank { null } ?: it.username ?: it.email
        NomiAccount(displayName = name, email = it.email, avatarUrl = it.avatarUrl)
    }
    val currentChatId = (backStack.lastOrNull() as? Chat)?.sessionId

    val sidebarNavItems = SidebarRoutes.mapNotNull { it.navItem(unread) }
    var collapsed by rememberSaveable { mutableStateOf(false) }
    val newChat = { backStack.open(NewChat) }

    val showInAppBubble = platform == ComposerPlatform.Mobile &&
        bubbleEnabled &&
        !dismissedInApp &&
        companionState !is CompanionUiState.Snoozed &&
        !backStack.hidesBubble

    val keyboardUp = WindowInsets.ime.getBottom(LocalDensity.current) > 0
    var insideScreen by remember { mutableStateOf(false) }
    val tabBarShown = inApp && phone && !backStack.hidesTabBar && !insideScreen && !keyboardUp
    val tabs = PhoneTabs.map { route -> Tab(route, route.tabLabel(), route.tabIcon(), current = route == backStack.currentPhoneTab) }

    Row(Modifier.fillMaxSize().background(NomiTheme.extendedColors.ground)) {
        if (inApp && wide) {
            NomiSidebar(
                items = sidebarNavItems,
                selected = backStack.currentTopLevel,
                onSelect = backStack::selectTopLevel,
                onNewChat = newChat,
                collapsed = collapsed,
                onToggleCollapsed = { collapsed = !collapsed },
                recents = recentChatItems,
                currentChatId = currentChatId,
                onOpenRecentChat = backStack::openChat,
                onSeeAllChats = { backStack.selectTopLevel(Chats) },
                usage = usageBrief,
                account = accountData,
                onOpenAccount = { backStack.selectTopLevel(Settings) },
                onOpenSettings = { backStack.selectTopLevel(Settings) },
                onLogOut = appState::signOut,
            )
        }
        Column(Modifier.weight(FILL).fillMaxHeight()) {
            val overTabBar = if (tabBarShown) Modifier.consumeWindowInsets(WindowInsets.navigationBars) else Modifier
            Box(Modifier.weight(FILL).then(overTabBar)) {
                CompositionLocalProvider(
                    LocalNomiPageTopPadding provides if (phone) PageTopUnderBar else PageTopPadding,
                    LocalAttachmentPreviews provides attachmentPreviews::preview,
                    LocalShareText provides rememberShareText(),
                    LocalPhoneInside provides { insideScreen = it },
                ) {
                    NomiNavDisplay(backStack, Modifier.fillMaxSize(), wide = wide)
                }
                if (showInAppBubble) {
                    InAppFloatingBubbleOverlay(
                        state = companionState,
                        companion = companion,
                        onDismissBubble = {
                            dismissedInApp = true
                            companion.stateMachine.clearUnread()
                            companion.stateMachine.collapse()
                        },
                    )
                }
                NomiSnackbarHost(snackbarHostState, Modifier.align(Alignment.BottomCenter).padding(SnackbarPadding))
            }
            val reducedMotion = NomiTheme.reducedMotion
            AnimatedVisibility(
                visible = tabBarShown,
                enter = if (reducedMotion) EnterTransition.None else slideInVertically(DsMotion.spatial()) { it } + fadeIn(DsMotion.effects()),
                exit = if (reducedMotion) ExitTransition.None else slideOutVertically(DsMotion.fast()) { it } + fadeOut(DsMotion.fast()),
            ) {
                TabBar(TAB_BAR_LABEL, tabs, onSelect = { backStack.selectTopLevel(it.key as NomiRoute) })
            }
        }
    }
}

internal fun shouldShowSignalSnackbar(
    signal: CompanionSignal,
    backStack: List<NomiRoute>,
    foregroundSessionId: String?,
): Boolean {
    val activeChatId = (backStack.lastOrNull() as? Chat)?.sessionId
    fun isViewingChat(sessionId: String): Boolean =
        activeChatId?.equals(sessionId, ignoreCase = true) == true ||
            foregroundSessionId?.equals(sessionId, ignoreCase = true) == true

    return when (signal) {
        is CompanionSignal.NewReply -> !isViewingChat(signal.sessionId)
        is CompanionSignal.NeedsYou -> !isViewingChat(signal.sessionId)
        is CompanionSignal.ChatDone -> !isViewingChat(signal.sessionId)
        is CompanionSignal.ChatFailed -> !isViewingChat(signal.sessionId)
        is CompanionSignal.Notification -> {
            if (backStack.currentTopLevel == Notifications) return false
            val target = signal.link?.let(NomiRoute::fromLink)
            !(target is Chat && isViewingChat(target.sessionId))
        }
        is CompanionSignal.Working, CompanionSignal.Idle -> false
    }
}

private fun NomiRoute.tabLabel(): String = when (this) {
    Home -> "Home"
    Chats -> "Chats"
    Projects -> "Projects"
    Notifications -> "Inbox"
    else -> "You"
}

private fun NomiRoute.tabIcon(): NomiGlyph = when (this) {
    Home -> Lucide.House
    Chats -> Lucide.MessageCircle
    Projects -> Lucide.Folder
    Notifications -> Lucide.Inbox
    else -> Lucide.User
}

@Composable
private fun InAppFloatingBubbleOverlay(
    state: CompanionUiState,
    companion: CompanionController,
    onDismissBubble: () -> Unit,
) {
    val density = LocalDensity.current
    val overview by companion.overview.collectAsStateWithLifecycle()
    val open = state is CompanionUiState.Expanded
    LaunchedEffect(open) {
        if (open) companion.refreshOverview()
    }
    PlayCompanionSounds(state, companion.sounds)
    BoxWithConstraints(Modifier.fillMaxSize()) {
        val widthPx = constraints.maxWidth
        val heightPx = constraints.maxHeight
        val bubbleSizePx = with(density) { BubbleSizeDp.roundToPx() }
        val marginPx = with(density) { BubbleEdgeMargin.roundToPx() }
        val topInsetPx = with(density) { BubbleTopInset.roundToPx() }
        val bottomInsetPx = with(density) { BubbleBottomInset.roundToPx() }
        val dismissOffsetPx = with(density) { DismissBottomOffset.roundToPx() }
        val captureRadiusPx = with(density) { DismissCaptureRadius.roundToPx() }

        val area = remember(widthPx, heightPx, marginPx, topInsetPx, bottomInsetPx) {
            ScreenAreaPx(
                widthPx = widthPx,
                heightPx = heightPx,
                marginPx = marginPx,
                topInsetPx = topInsetPx,
                bottomInsetPx = bottomInsetPx,
            )
        }

        var initialized by remember { mutableStateOf(false) }
        var posX by remember { mutableFloatStateOf((widthPx - bubbleSizePx - marginPx).toFloat()) }
        var posY by remember { mutableFloatStateOf(heightPx * INITIAL_BUBBLE_TOP_FRACTION) }
        var dockedRight by remember { mutableStateOf(true) }
        var dragging by remember { mutableStateOf(false) }
        var capturedInDismiss by remember { mutableStateOf(false) }
        var dragLook by remember { mutableStateOf<Offset?>(null) }

        LaunchedEffect(widthPx, heightPx) {
            if (widthPx > 0 && heightPx > 0) {
                if (!initialized) {
                    posX = (widthPx - bubbleSizePx - marginPx).toFloat()
                    posY = (heightPx * INITIAL_BUBBLE_TOP_FRACTION).coerceIn(
                        topInsetPx.toFloat(),
                        (heightPx - bottomInsetPx - bubbleSizePx).coerceAtLeast(topInsetPx).toFloat(),
                    )
                    dockedRight = true
                    initialized = true
                } else {
                    val snapped = snapToEdge(
                        point = BubblePointPx(posX.roundToInt(), posY.roundToInt()),
                        bubbleSizePx = bubbleSizePx,
                        area = area,
                    )
                    posX = snapped.x.toFloat()
                    posY = snapped.y.toFloat()
                    dockedRight = snapped.x >= widthPx / HALF
                }
            }
        }

        val liquidSnapSpec = remember {
            spring<Float>(
                dampingRatio = LIQUID_SNAP_DAMPING,
                stiffness = LIQUID_SNAP_STIFFNESS,
            )
        }
        val animatedAnchorX by animateFloatAsState(
            targetValue = posX,
            animationSpec = if (dragging) snap() else liquidSnapSpec,
            label = "in-app-bubble-anchor-x",
        )
        val animatedAnchorY by animateFloatAsState(
            targetValue = posY,
            animationSpec = if (dragging) snap() else liquidSnapSpec,
            label = "in-app-bubble-anchor-y",
        )
        val pullStretch = (abs(posX - animatedAnchorX) / (bubbleSizePx * LIQUID_STRETCH_DIVISOR))
            .coerceIn(MIN_STRETCH, LIQUID_MAX_STRETCH)
        val liquidStretchX = FILL + pullStretch
        val liquidStretchY = FILL - pullStretch * LIQUID_SQUISH_FACTOR

        val panelHeightPx = with(density) { QuickChatMaxHeight.roundToPx() }
        val gapPx = with(density) { BubblePanelGap.roundToPx() }
        val placement = panelPlacement(
            bubbleAnchor = BubblePointPx(posX.roundToInt(), posY.roundToInt()),
            bubbleSizePx = bubbleSizePx,
            panelHeightPx = panelHeightPx,
            gapPx = gapPx,
            area = area,
        )
        val panelMaxHeight = with(density) { placement.maxHeightPx.toDp() }
        val panelMaxWidth = with(density) { (widthPx - marginPx * 2).toDp() }.coerceAtMost(QuickChatWidth)

        Box(
            modifier = Modifier.layout { measurable, constraints ->
                val placeable = measurable.measure(constraints)
                layout(placeable.width, placeable.height) {
                    val x = (if (dragging) posX else animatedAnchorX).roundToInt()
                    val y = (if (dragging) posY else animatedAnchorY).roundToInt()
                    placeable.place(x, y)
                }
            },
        ) {
            MessengerBubbleHead(
                state = state,
                dockedRight = dockedRight,
                opensUp = placement.opensUp,
                dragging = dragging,
                lookAt = if (dragging) dragLook else null,
                liquidStretchX = liquidStretchX,
                liquidStretchY = liquidStretchY,
                onTapHead = { companion.stateMachine.toggleExpanded() },
                modifier = Modifier.bubbleSystemGestureExclusion(marginPx.toFloat()),
                onDragStart = {
                    dragging = true
                    capturedInDismiss = false
                    if (state is CompanionUiState.Expanded || state is CompanionUiState.Peeking) {
                        companion.stateMachine.collapse()
                    }
                    companion.sounds.play(CompanionSound.Lift)
                },
                onDragBy = { delta ->
                    val length = hypot(delta.x, delta.y)
                    if (length > DRAG_LOOK_MIN_PX) dragLook = Offset(delta.x / length, delta.y / length)
                    val next = clampBubblePosition(
                        point = BubblePointPx((posX + delta.x).roundToInt(), (posY + delta.y).roundToInt()),
                        bubbleSizePx = bubbleSizePx,
                        area = area,
                    )
                    posX = next.x.toFloat()
                    posY = next.y.toFloat()
                    capturedInDismiss = isInsideDismissTarget(
                        bubbleTopLeft = next,
                        bubbleSizePx = bubbleSizePx,
                        area = area,
                        bottomOffsetPx = dismissOffsetPx,
                        captureRadiusPx = captureRadiusPx,
                    )
                },
                onDragEnd = {
                    dragging = false
                    dragLook = null
                    if (capturedInDismiss) {
                        capturedInDismiss = false
                        companion.sounds.play(CompanionSound.Dismiss)
                        onDismissBubble()
                    } else {
                        companion.sounds.play(CompanionSound.Snap)
                        val snapped = snapToEdge(
                            point = BubblePointPx(posX.roundToInt(), posY.roundToInt()),
                            bubbleSizePx = bubbleSizePx,
                            area = area,
                        )
                        posX = snapped.x.toFloat()
                        posY = snapped.y.toFloat()
                        dockedRight = snapped.x >= widthPx / HALF
                    }
                },
            )
        }

        Box(
            modifier = Modifier.layout { measurable, constraints ->
                val placeable = measurable.measure(constraints)
                layout(placeable.width, placeable.height) {
                    val anchorX = posX.roundToInt()
                    val anchorY = posY.roundToInt()
                    val minX = area.marginPx
                    val maxX = (area.widthPx - placeable.width - area.marginPx).coerceAtLeast(minX)
                    val cardX = (if (dockedRight) anchorX + bubbleSizePx - placeable.width else anchorX).coerceIn(minX, maxX)
                    val minY = area.topInsetPx + area.marginPx
                    val maxY = (area.heightPx - area.bottomInsetPx - placeable.height - area.marginPx).coerceAtLeast(minY)
                    val cardY = (if (placement.opensUp) anchorY - gapPx - placeable.height else anchorY + bubbleSizePx + gapPx).coerceIn(minY, maxY)
                    placeable.place(cardX, cardY)
                }
            },
        ) {
            MessengerBubbleOverlayCard(
                state = state,
                overview = overview,
                dockedRight = dockedRight,
                opensUp = placement.opensUp,
                panelMaxWidth = panelMaxWidth,
                panelMaxHeight = panelMaxHeight,
                onTapCard = { companion.stateMachine.toggleExpanded() },
                onOpenLink = companion::openLink,
                onOpenApp = companion::openApp,
                onClose = { companion.stateMachine.collapse() },
                onDismiss = onDismissBubble,
                onAsk = companion::ask,
                onNewConversation = companion::newConversation,
                onOpenConversation = companion::openConversation,
            )
        }

        AnimatedVisibility(
            visible = dragging,
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .padding(bottom = DismissBottomOffset),
            enter = fadeIn(MaterialTheme.motionScheme.fastEffectsSpec()) + scaleIn(MaterialTheme.motionScheme.defaultSpatialSpec()),
            exit = fadeOut(MaterialTheme.motionScheme.fastEffectsSpec()) + scaleOut(MaterialTheme.motionScheme.defaultSpatialSpec()),
        ) {
            BubbleDismissTarget(captured = capturedInDismiss)
        }
    }
}

@Composable
expect fun rememberShareText(): ((String) -> Unit)?

@Composable
expect fun rememberReducedMotion(): Boolean
