package ai.nomi.app.screens

import ai.nomi.app.screens.you.YouActions
import ai.nomi.app.screens.you.YouContent
import ai.nomi.app.screens.you.YouPerson
import ai.nomi.app.screens.you.YouPlan
import ai.nomi.app.screens.you.formatTokens
import ai.nomi.designsystem.ds.mobile.LocalWindowWidth
import ai.nomi.designsystem.theme.NomiTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.dp
import org.junit.Rule
import kotlin.test.Test
import kotlin.test.assertEquals

/** The You tab on a phone: the title, who's signed in, the plan and the groups, and Log out. */
class YouContentTest {
    @get:Rule val rule = createComposeRule()

    private val calls = mutableListOf<String>()
    private val actions = YouActions(
        onProfile = null,
        onGeneral = { calls += "general" },
        onMemory = { calls += "memory" },
        onConnections = { calls += "connections" },
        onMoney = { calls += "money" },
        onReminders = { calls += "reminders" },
        onLegal = { calls += "legal" },
        onLogOut = { calls += "logout" },
    )

    private fun show() = rule.setContent {
        NomiTheme(reducedMotion = true, coarsePointer = true) {
            CompositionLocalProvider(LocalWindowWidth provides 390.dp) {
                YouContent(
                    person = YouPerson("Budi Santoso", "@budi · Profile"),
                    plan = YouPlan("Free plan", 0.0218f, "21.8K / 1M tokens this month"),
                    actions = actions,
                    themeMode = "system",
                    onThemeMode = {},
                )
            }
        }
    }

    @Test
    fun it_shows_the_large_title_the_person_the_plan_and_the_groups() {
        show()
        rule.onNodeWithText("You").assertExists()
        rule.onNodeWithText("Budi Santoso", substring = true).assertExists()
        rule.onNodeWithText("Free plan").assertExists()
        rule.onNodeWithContentDescription("21.8K / 1M tokens this month").assertExists()
        rule.onNodeWithContentDescription("Theme").assertExists()
        listOf("ACCOUNT", "AI", "WORKSPACE", "LIFE", "LEGAL").forEach { rule.onNodeWithText(it).assertExists() }
    }

    @Test
    fun log_out_signs_out() {
        show()
        rule.onNodeWithText("Log out").performScrollTo().performClick()
        assertEquals(listOf("logout"), calls)
    }

    @Test
    fun each_row_opens_its_screen() {
        show()
        listOf("General", "Memory & context", "Connections", "Money", "Reminders", "Terms & privacy").forEach { rule.onNodeWithText(it).performScrollTo().performClick() }
        assertEquals(listOf("general", "memory", "connections", "money", "reminders", "legal"), calls)
    }

    @Test
    fun tokens_read_as_the_web_reads_them() {
        assertEquals("21.8K", formatTokens(21_800))
        assertEquals("1M", formatTokens(1_000_000))
        assertEquals("1M", formatTokens(999_960))
        assertEquals("2.5M", formatTokens(2_500_000))
        assertEquals("900", formatTokens(900))
    }
}
