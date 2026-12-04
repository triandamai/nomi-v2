package ai.nomi.app

import ai.nomi.designsystem.i18n.UiText
import ai.nomi.app.screens.projects.NewProjectState
import ai.nomi.app.screens.projects.ProjectFilter
import ai.nomi.app.screens.projects.ProjectSort
import ai.nomi.app.screens.projects.ProjectsContent
import ai.nomi.app.screens.projects.ProjectsUiState
import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.network.ProjectDto
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals

private val Live = ProjectDto(
    id = "p1", sessionId = "s1", name = "Kasir Warung Budi", description = "Kasir dan stok untuk warung", status = "ready",
    updatedAt = "2026-07-26T08:00:00Z", createdBy = "Budi Santoso", chatsCount = 2, deploysCount = 4, deployUrl = "https://kasir-budi.nomi.app",
)
private val Failed = ProjectDto(
    id = "p2", sessionId = "s2", name = "Katalog Batik", description = null, status = "ready", openIssues = 2,
    updatedAt = "2026-07-25T08:00:00Z", createdBy = "Budi Santoso",
)

/** The phone's Projects screen (frontend-new `(app)/projects/+page.svelte`, `phone.current`): its empty, failed, loading and listed states. */
@OptIn(ExperimentalTestApi::class)
class PhoneProjectsScreenTest {
    @get:Rule val rule = createComposeRule()

    private fun show(
        state: ProjectsUiState,
        onOpenChat: (String) -> Unit = {},
        onRetry: (() -> Unit)? = null,
        onQuery: (String) -> Unit = {},
        onFilter: (ProjectFilter) -> Unit = {},
        onSort: ((ProjectSort) -> Unit)? = null,
    ) = rule.setContent {
        NomiTheme(reducedMotion = true, coarsePointer = true) {
            CompositionLocalProvider(LocalWindowWidth provides 390.dp) {
                ProjectsContent(state, NewProjectState(), {}, {}, onQuery, onFilter, {}, onOpenChat, onSort = onSort, onRetry = onRetry, onThemeMode = {})
            }
        }
    }

    @Test
    fun no_projects_shows_the_first_project_state_and_no_search() {
        show(ProjectsUiState.Ready(emptyList()))
        rule.onNodeWithText("Projects").assertIsDisplayed()
        rule.onNodeWithText("No projects yet").assertIsDisplayed()
        rule.onNodeWithText("Describe an app and Koda builds it, with its own code, URL and chats.").assertIsDisplayed()
        rule.onNode(hasText("New project") and hasClickAction()).assertIsDisplayed()
        rule.onAllNodesWithContentDescription("Search projects").assertCountEquals(0)
    }

    @Test
    fun a_failed_load_says_so_with_its_reason_and_retries() {
        var retries = 0
        show(ProjectsUiState.Error(UiText.Raw("503 from Nomi’s server")), onRetry = { retries++ })
        rule.onNodeWithText("Couldn’t load your projects").assertIsDisplayed()
        rule.onNodeWithText("Your apps are still live; only this list failed.").assertIsDisplayed()
        rule.onNodeWithText("503 from Nomi’s server").assertIsDisplayed()
        // The search and the filters wait with it.
        rule.onNodeWithContentDescription("Search projects").assertIsDisplayed()
        rule.onNodeWithContentDescription("Show projects").assertIsDisplayed()
        rule.onNode(hasText("Retry") and hasClickAction()).performClick()
        assertEquals(1, retries)
    }

    @Test
    fun loading_shows_three_loading_cards_with_the_search_and_filters() {
        show(ProjectsUiState.Loading)
        rule.onAllNodesWithContentDescription("Loading a project").assertCountEquals(3)
        rule.onNodeWithContentDescription("Search projects").assertIsDisplayed()
        rule.onNodeWithContentDescription("Show projects").assertIsDisplayed()
    }

    @Test
    fun a_search_and_filter_typed_while_loading_carry_into_the_list() {
        var state by androidx.compose.runtime.mutableStateOf<ProjectsUiState>(ProjectsUiState.Loading)
        var query = ""
        var filter: ProjectFilter? = null
        rule.setContent {
            NomiTheme(reducedMotion = true, coarsePointer = true) {
                CompositionLocalProvider(LocalWindowWidth provides 390.dp) {
                    ProjectsContent(state, NewProjectState(), {}, {}, { query = it }, { filter = it }, {}, {}, onThemeMode = {})
                }
            }
        }
        rule.onNode(androidx.compose.ui.test.hasSetTextAction()).performTextInput("kasir")
        rule.onNode(hasText("Live") and androidx.compose.ui.test.isSelectable()).performClick()
        rule.runOnIdle { state = ProjectsUiState.Ready(listOf(Live, Failed)) }
        rule.waitForIdle()
        assertEquals("kasir", query)
        assertEquals(ProjectFilter.Live, filter)
    }

    @Test
    fun a_list_shows_the_projects_with_needs_you_first_while_anything_does() {
        show(ProjectsUiState.Ready(listOf(Live, Failed)))
        rule.onNodeWithText("Kasir Warung Budi").assertIsDisplayed()
        rule.onNodeWithText("Katalog Batik").assertIsDisplayed()
        val lefts = listOf("Needs you", "All", "Live", "Building").map { label -> rule.onNode(hasText(label) and androidx.compose.ui.test.isSelectable()).fetchSemanticsNode().boundsInRoot.left }
        assertEquals(lefts.sorted(), lefts)
        rule.onNodeWithText("Started by Budi Santoso").assertIsDisplayed()
    }

    @Test
    fun a_search_with_no_match_says_what_it_looked_for_and_clears() {
        var query = "kasir"
        show(ProjectsUiState.Ready(listOf(Failed), query = "kasir"), onQuery = { query = it })
        rule.onNodeWithText("No projects match “kasir”").assertIsDisplayed()
        rule.onAllNodesWithText("Katalog Batik").assertCountEquals(0)
        rule.onNode(hasText("Clear search") and hasClickAction()).performClick()
        assertEquals("", query)
    }

    @Test
    fun the_menu_opens_the_workspace_and_visits_only_a_live_project() {
        val opened = mutableListOf<String>()
        show(ProjectsUiState.Ready(listOf(Live)), onOpenChat = { opened += it })
        rule.onNodeWithContentDescription("Kasir Warung Budi actions").performClick()
        rule.onNodeWithText("Visit live site").assertIsDisplayed()
        rule.onNodeWithText("Open workspace").performClick()
        assertEquals(listOf("s1"), opened)
    }

    @Test
    fun a_project_with_an_80_character_name_keeps_its_more_button_on_screen() {
        val name = "Aplikasi kasir dan stok barang untuk toko kelontong Pak Budi Santoso di Surabaya".take(80)
        show(ProjectsUiState.Ready(listOf(Live.copy(name = name))))
        rule.onNodeWithContentDescription("$name actions").assertIsDisplayed()
    }

    @Test
    fun the_sort_button_is_drawn_only_with_a_sort_to_run() {
        show(ProjectsUiState.Ready(listOf(Live)))
        rule.onAllNodesWithContentDescription("Sort").assertCountEquals(0)
    }

    @Test
    fun the_sort_sheet_picks_an_order() {
        var picked: ProjectSort? = null
        show(ProjectsUiState.Ready(listOf(Live)), onSort = { picked = it })
        rule.onNodeWithContentDescription("Sort").performClick()
        rule.onNodeWithText("Name · A–Z").performClick()
        assertEquals(ProjectSort.Name, picked)
    }
}
