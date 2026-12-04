package ai.nomi.app

import ai.nomi.app.screens.projects.NewProjectState
import ai.nomi.app.screens.projects.PhoneProjectDetailContent
import ai.nomi.app.screens.projects.ProjectsContent
import ai.nomi.app.screens.projects.ProjectsUiState
import ai.nomi.designsystem.ds.ProjectWorkspaceShimmer
import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.feature.chat.ChatComposerState
import ai.nomi.feature.chat.ChatContent
import ai.nomi.feature.chats.ChatsContent
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.test.Test

class ShimmerAndTransitionsTest {
    @get:Rule val rule = createComposeRule()

    @Test
    fun chatListShowsShimmerWhileLoading() {
        rule.setContent {
            NomiTheme(reducedMotion = true) {
                ChatsContent(chats = null, refreshing = false, onRefresh = {}, onOpenChat = {})
            }
        }
        rule.onNodeWithContentDescription("Loading chats").assertExists()
    }

    @Test
    fun chatScreenShowsShimmerWhileLoading() {
        rule.setContent {
            NomiTheme(reducedMotion = true) {
                ChatContent(
                    title = "Saturday plan",
                    chat = null,
                    composer = ChatComposerState(),
                    onDraftChange = {},
                    onSend = {},
                    onSuggestion = {},
                    onBack = {},
                )
            }
        }
        rule.onNodeWithContentDescription("Loading messages").assertExists()
    }

    @Test
    fun projectDetailShowsShimmerWhileLoading() {
        rule.setContent {
            NomiTheme(reducedMotion = true) {
                CompositionLocalProvider(LocalWindowWidth provides 390.dp) {
                    PhoneProjectDetailContent(
                        state = ProjectsUiState.Loading,
                        projectId = "p1",
                        onBack = {},
                        onOpenChat = {},
                        onAsk = { _, _, _ -> },
                        onRetry = {},
                        webUrl = null,
                    )
                }
            }
        }
        rule.onNodeWithContentDescription("Loading a project").assertExists()
    }

    @Test
    fun desktopProjectListShowsShimmerCardsWhileLoading() {
        rule.setContent {
            NomiTheme(reducedMotion = true) {
                CompositionLocalProvider(LocalWindowWidth provides 1280.dp) {
                    ProjectsContent(
                        state = ProjectsUiState.Loading,
                        newProject = NewProjectState(),
                        onPrompt = {},
                        onStartBuilding = {},
                        onQuery = {},
                        onFilter = {},
                        onToggleSort = {},
                        onOpenChat = {},
                    )
                }
            }
        }
        rule.onNodeWithContentDescription("Loading projects").assertExists()
    }

    @Test
    fun projectWorkspaceShimmerRendersOpeningLabel() {
        rule.setContent {
            NomiTheme(reducedMotion = true) {
                ProjectWorkspaceShimmer()
            }
        }
        rule.onNodeWithContentDescription("Opening project").assertExists()
    }
}
