package ai.nomi.app.screens

import ai.nomi.app.screens.projects.Loadable
import ai.nomi.app.screens.projects.PROJECT_TAB_CHAT
import ai.nomi.app.screens.projects.PROJECT_TAB_CODE
import ai.nomi.app.screens.projects.PROJECT_TAB_DESIGN
import ai.nomi.app.screens.projects.PROJECT_TAB_PREVIEW
import ai.nomi.app.screens.projects.PROJECT_TAB_TERMINAL
import ai.nomi.app.screens.projects.ProjectSheet
import ai.nomi.app.screens.projects.ProjectToolsMenuSheet
import ai.nomi.app.screens.projects.ProjectWorkspaceContent
import ai.nomi.data.ProjectDeployInfo
import ai.nomi.data.ProjectFileEntry
import ai.nomi.data.ProjectInfo
import ai.nomi.data.ProjectPublishInfo
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals

private val SampleProject = ProjectInfo(
    id = "p1",
    name = "warung-kopi",
    description = "Menu & orders",
    status = "ready",
    stack = "SvelteKit",
    files = listOf(ProjectFileEntry("src/routes/+page.svelte", "text/plain", 420)),
    sessionId = "s1",
    orgName = "Budi",
    openIssues = 2,
)

private val SampleDeploy = ProjectDeployInfo(
    canPublish = true,
    url = "https://warung-kopi.nomi.app",
    publishes = listOf(ProjectPublishInfo("d1", "succeeded", "https://warung-kopi.nomi.app", null, "Budi", "2026-12-03T00:00:00Z")),
    backendSetupStep = null,
    backendSetupError = null,
)

class ProjectWorkspaceMobileTest {
    @get:Rule val rule = createComposeRule()

    @Test
    fun toolbarShowsChatPreviewSwitchPublishPillAndOpensToolsSheet() {
        var openedTool: ProjectSheet? = null
        var activeTab = PROJECT_TAB_CHAT
        rule.setContent {
            NomiTheme(accent = "green", dark = false, reducedMotion = true) {
                ProjectWorkspaceContent(
                    project = SampleProject,
                    deploy = Loadable.Ready(SampleDeploy),
                    notice = null,
                    openFile = null,
                    tab = activeTab,
                    onTabChange = { activeTab = it },
                    onBack = {},
                    onPublish = {},
                    onRetryDeploy = {},
                    onOpenTool = { openedTool = it },
                    onDismissNotice = {},
                    onOpenFile = {},
                    onCloseFile = {},
                ) {}
            }
        }

        rule.onNodeWithText("warung-kopi").assertExists()
        rule.onNodeWithText("Live · deploy #1").assertExists()
        rule.onNodeWithText("Chat").assertExists()
        rule.onNodeWithText("Preview").assertExists()
        rule.onNodeWithText("Publish").assertExists()
        // Code & Terminal are inside the Tools bottom sheet, not the main tab bar.
        rule.onNodeWithText("Code").assertDoesNotExist()
        rule.onNodeWithText("Terminal").assertDoesNotExist()

        rule.onNodeWithText("Preview").performClick()
        assertEquals(PROJECT_TAB_PREVIEW, activeTab)

        rule.onNodeWithContentDescription("Project options").performClick()
        assertEquals(ProjectSheet.Tools, openedTool)
    }

    @Test
    fun toolsBottomSheetListsDeploymentsDomainMonitorDatabaseAndUnderTheHoodScreens() {
        var openedTool: ProjectSheet? = null
        var openedScreen: String? = null
        rule.setContent {
            NomiTheme(accent = "green", dark = false, reducedMotion = true) {
                ProjectToolsMenuSheet(
                    project = SampleProject,
                    deploy = SampleDeploy,
                    onClose = {},
                    onOpenTool = { openedTool = it },
                    onOpenScreen = { openedScreen = it },
                )
            }
        }

        rule.onNodeWithText("Deployments").performClick()
        assertEquals(ProjectSheet.Deploy, openedTool)

        rule.onNodeWithText("Domain").performClick()
        assertEquals(ProjectSheet.Domain, openedTool)

        rule.onNodeWithText("Monitor & cost").performClick()
        assertEquals(ProjectSheet.Monitor, openedTool)

        rule.onNodeWithText("Database").performClick()
        assertEquals(ProjectSheet.Database, openedTool)

        rule.onNodeWithText("Issues").performClick()
        assertEquals(ProjectSheet.Issues, openedTool)

        rule.onNodeWithText("Settings").performClick()
        assertEquals(ProjectSheet.Settings, openedTool)

        rule.onNodeWithText("Code").performClick()
        assertEquals(PROJECT_TAB_CODE, openedScreen)

        rule.onNodeWithText("Design").performClick()
        assertEquals(PROJECT_TAB_DESIGN, openedScreen)

        rule.onNodeWithText("Terminal").performClick()
        assertEquals(PROJECT_TAB_TERMINAL, openedScreen)

        rule.onNodeWithText("Share").performClick()
        assertEquals(ProjectSheet.Members, openedTool)

        rule.onNodeWithText("Export").performClick()
        assertEquals(ProjectSheet.Export, openedTool)
    }
}
