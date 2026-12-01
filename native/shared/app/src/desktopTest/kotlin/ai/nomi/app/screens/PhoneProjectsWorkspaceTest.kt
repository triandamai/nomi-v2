package ai.nomi.app.screens

import ai.nomi.app.screens.projects.NewProjectState
import ai.nomi.app.screens.projects.PhoneProjectsContent
import ai.nomi.app.screens.projects.ProjectsUiState
import ai.nomi.app.screens.projects.WorkspacesState
import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.theme.NomiTheme
import ai.nomi.network.WorkspaceDto
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.test.Test

private const val NOW = 1_785_000_000_000L
private val Phone = 375.dp

/** The phone's Projects with workspaces that loaded but none chosen (the first-workspace pick failed): the chip still offers the choice. */
class PhoneProjectsWorkspaceTest {
    @get:Rule val rule = createComposeRule()

    @Test
    fun aListWithNoneChosenKeepsTheChipAndSaysToChoose() {
        val workspaces = WorkspacesState(listOf(WorkspaceDto("o1", "Budi Santoso", "owner", 1, 3)), chosenId = null)
        rule.setContent {
            NomiTheme(accent = "green", dark = false, reducedMotion = true) {
                CompositionLocalProvider(LocalWindowWidth provides Phone) {
                    PhoneProjectsContent(
                        ProjectsUiState.Ready(emptyList()), NewProjectState(), {}, {}, {}, {}, {}, {}, {}, null, "system", {}, NOW,
                        workspaces = workspaces, onChooseWorkspace = { _, _, _ -> },
                    )
                }
            }
        }
        rule.onNodeWithContentDescription("Workspace: Choose a workspace").assertExists()
        rule.onNodeWithText("Choose where your projects live").assertExists()
        rule.onNodeWithText("Projects belong to a workspace, so the people in it can build them with you.").assertExists()
    }
}
