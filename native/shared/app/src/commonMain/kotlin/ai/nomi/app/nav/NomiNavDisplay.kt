package ai.nomi.app.nav

import ai.nomi.designsystem.ds.mobile.isPhoneLayout
import ai.nomi.designsystem.gallery.DesignSystemGallery
import androidx.compose.ui.unit.dp
import androidx.compose.ui.Alignment
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.background
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.designsystem.shape.NomiIdentity
import ai.nomi.designsystem.shape.AgentShape
import ai.nomi.designsystem.layout.NomiPage
import ai.nomi.feature.auth.SignInScreen
import ai.nomi.app.rememberGoogleSignIn
import ai.nomi.app.screens.projects.ChatDestination
import ai.nomi.data.ProjectWorkspaceRepository
import ai.nomi.network.ApiConfig
import androidx.compose.runtime.LaunchedEffect
import org.koin.compose.koinInject
import ai.nomi.feature.chats.ChatsScreen
import ai.nomi.feature.chat.NewChatScreen
import ai.nomi.feature.home.HomeScreen
import ai.nomi.app.screens.connections.ConnectionsScreen
import ai.nomi.app.screens.memory.MemoryScreen
import ai.nomi.app.screens.money.MoneyScreen
import ai.nomi.app.screens.reminders.RemindersScreen
import ai.nomi.feature.notifications.NotificationsScreen
import ai.nomi.feature.settings.SettingsScreen
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshots.SnapshotStateList
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.lifecycle.viewmodel.navigation3.rememberViewModelStoreNavEntryDecorator
import androidx.navigation3.runtime.entryProvider
import androidx.navigation3.runtime.rememberSaveableStateHolderNavEntryDecorator
import androidx.navigation3.ui.NavDisplay
import org.koin.compose.viewmodel.koinViewModel
import org.koin.core.parameter.parametersOf

/**
 * The app's screens over [backStack]. Each entry gets its own ViewModel store, cleared when the entry leaves the
 * back stack, so a chat's realtime binding (made by its ViewModel) lives exactly as long as the chat is stacked.
 * When [wide], Chats and the Chat opened from it share the window (list-detail).
 */
@Composable
fun NomiNavDisplay(
    backStack: SnapshotStateList<NomiRoute>,
    modifier: Modifier = Modifier,
    wide: Boolean = isWideWindow(),
) {
    val listDetail = remember(wide) { ListDetailSceneStrategy<NomiRoute>(enabled = wide, placeholder = { NoChatSelected() }) }
    val openLink: (String) -> Unit = { link -> NomiRoute.fromLink(link)?.let(backStack::open) }
    // One Projects list for the list and a project's screen: opening a project shows it at once, with no second fetch or spinner.
    val projects: ai.nomi.app.screens.projects.ProjectsViewModel = koinViewModel()
    val density = LocalDensity.current
    val reducedMotion = NomiTheme.reducedMotion
    val pages = remember(density, reducedMotion) { PageTransitions(density, reducedMotion) }
    NavDisplay(
        backStack = backStack,
        modifier = modifier,
        onBack = { backStack.back() },
        entryDecorators = listOf(
            rememberSaveableStateHolderNavEntryDecorator(),
            rememberViewModelStoreNavEntryDecorator(),
        ),
        sceneStrategies = listOf(listDetail),
        transitionSpec = pages.forward(),
        popTransitionSpec = pages.back(),
        predictivePopTransitionSpec = pages.predictiveBack(),
        entryProvider = entryProvider {
            entry<SignIn> { SignInScreen(koinViewModel(), openGoogle = rememberGoogleSignIn()) }
            entry<Home> {
                HomeScreen(
                    viewModel = koinViewModel(),
                    onOpenChat = backStack::openChat,
                    onOpenChats = { backStack.selectTopLevel(Chats) },
                    onOpenReminders = { backStack.selectTopLevel(Reminders) },
                    onOpenPlans = { backStack.selectTopLevel(Projects) },
                )
            }
            entry<Chats>(metadata = ListPaneMetadata) {
                ChatsScreen(
                    koinViewModel(),
                    onOpenChat = backStack::openChat,
                    selectedId = (backStack.lastOrNull() as? Chat)?.sessionId,
                )
            }
            entry<NewChat>(metadata = DetailPaneMetadata) {
                NewChatScreen(
                    viewModel = koinViewModel(),
                    // Like the web's replaceState: the new chat takes this screen's place.
                    onStarted = { id -> backStack.replaceWithChat(id) },
                    onBack = { backStack.back() },
                )
            }
            entry<Chat>(metadata = DetailPaneMetadata) { key ->
                val projects = koinInject<ProjectWorkspaceRepository>()
                ChatDestination(
                    workspace = koinViewModel(key = "$PROJECT_KEY_PREFIX${key.sessionId}") { parametersOf(key.sessionId) },
                    chat = koinViewModel(key = key.sessionId) { parametersOf(key.sessionId) },
                    knownProject = projects.isProjectChat(key.sessionId),
                    onBack = { backStack.back() },
                )
            }
            entry<Projects> {
                LaunchedEffect(Unit) { projects.refresh() }
                ai.nomi.app.screens.projects.ProjectsScreen(projects, onOpenChat = backStack::openChat, onOpenProject = backStack::openProject)
            }
            entry<ProjectDetail> { key ->
                // Pops only while this is the top screen: a chat opened over it, or a pop already made, is left alone.
                val leave = { if (backStack.lastOrNull() == key) backStack.back() }
                // The detail is a phone's screen: a window that has grown past it goes back to the project list.
                if (isPhoneLayout()) {
                    ai.nomi.app.screens.projects.PhoneProjectDetailScreen(
                        projects, key.projectId, onBack = { leave() }, onOpenChat = backStack::openChat, webUrl = koinInject<ApiConfig>().webUrl,
                    )
                } else {
                    LaunchedEffect(Unit) { leave() }
                }
            }
            entry<Money> { MoneyScreen(koinViewModel()) }
            entry<Reminders> { RemindersScreen(koinViewModel()) }
            entry<Memory> { MemoryScreen(koinViewModel()) }
            entry<Notifications> { NotificationsScreen(koinViewModel(), onOpenLink = openLink) }
            entry<Connections> { ConnectionsScreen(koinViewModel()) }
            entry<Settings> {
                SettingsScreen(koinViewModel(), onOpenConnections = { backStack.open(Connections) }, onOpenDesignSystem = { backStack.open(DesignSystem) })
            }
            entry<DesignSystem> { DesignSystemGallery(onBack = { backStack.back() }) }
        },
    )
}


/** Keeps a chat's workspace view model apart from its chat view model on the same entry. */
private const val PROJECT_KEY_PREFIX = "project:"
/** Room for two panes: the window is not a phone's (the one [isPhoneLayout] rule the screens share). */
@Composable
fun isWideWindow(): Boolean = !isPhoneLayout()

private val NoChatAvatar = 56.dp
private val NoChatGap = 12.dp

/** The detail pane before a chat is picked (wide windows). */
@Composable
private fun NoChatSelected() {
    Column(
        Modifier.fillMaxSize().background(NomiTheme.extendedColors.ground),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(NoChatGap, Alignment.CenterVertically),
    ) {
        AgentShape(NomiIdentity, NoChatAvatar, face = true)
        Text("Pick a chat to read it here.", style = MaterialTheme.typography.bodyLarge, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}
