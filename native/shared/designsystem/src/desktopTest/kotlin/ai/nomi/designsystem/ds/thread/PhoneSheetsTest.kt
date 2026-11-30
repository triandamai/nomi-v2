package ai.nomi.designsystem.ds.thread

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.DsBottomSheet
import ai.nomi.designsystem.ds.assertColor
import ai.nomi.designsystem.ds.chat.ChatHarness
import ai.nomi.designsystem.ds.chat.ClarifyAnswer
import ai.nomi.designsystem.ds.chat.ClarifyOption
import ai.nomi.designsystem.ds.chat.ClarifyQuestion
import ai.nomi.designsystem.ds.chat.DislikeReason
import ai.nomi.designsystem.ds.chat.MoveProject
import ai.nomi.designsystem.ds.chat.ShareScope
import ai.nomi.designsystem.ds.chat.ShareSettings
import ai.nomi.designsystem.ds.chat.c
import ai.nomi.designsystem.ds.chat.hasRole
import ai.nomi.designsystem.ds.chat.light
import ai.nomi.designsystem.ds.textStyle
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.UriHandler
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasAnyChild
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlin.math.abs
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotEquals
import kotlin.test.assertTrue
import org.junit.Rule

/**
 * Flow / Mobile Chat → the phone's sheets (frontend-new `thread/phoneFlows.svelte.test.ts`' sheet cases, and `phoneControls`,
 * `phoneConnectSheet` and `phoneMoveSheet`). Rulings: a computed style is the style the text was laid out with; `aria-pressed` is a toggle
 * that is on; "no button" is "no node with a click action"; the web's form post and links are the callbacks (Connect, Sign in) or the
 * platform's URI handler (the share targets); the tag's capitals (RECOMMENDED, DEFAULT) are the capitals the tag draws; the checked radio's focus on open is the sheet's own focus (the web moves it into the group).
 */
@OptIn(ExperimentalTestApi::class)
class PhoneSheetsTest {
    @get:Rule val rule = createComposeRule()
    private val bed = ChatHarness(rule)

    private fun text(value: String) = rule.onNodeWithText(value, useUnmergedTree = true)
    private fun button(label: String) = rule.onNode(hasClickAction() and hasText(label))
    private fun radio(label: String) = rule.onNode(hasRole(Role.RadioButton) and hasText(label, substring = true))
    private fun field(name: String) = rule.onNode(hasContentDescription(name) and hasSetTextAction())
    private fun SemanticsNodeInteraction.rect() = fetchSemanticsNode().boundsInRoot
    private fun Float.inDp(): Float = with(rule.density) { toDp() }.value
    private fun SemanticsNodeInteraction.height() = rect().height.inDp()
    private fun assertDp(expected: Float, actual: Float, what: String) = assertTrue(abs(expected - actual) <= 0.6f, "$what: expected $expected, was $actual")
    /** The colour drawn at (x, y) inside this node (a sheet is its own window, so the node is captured, not the root). */
    private fun pixel(node: SemanticsNodeInteraction, x: Dp, y: Dp): Color =
        node.captureToImage().toPixelMap().let { with(rule.density) { it[x.roundToPx(), y.roundToPx()] } }
    private val heading = SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading)

    private val questions = listOf(
        ClarifyQuestion("Question 1", "How do you want to get there?", listOf(ClarifyOption("Whoosh train", "45 min"), ClarifyOption("Drive"), ClarifyOption("Travel shuttle"))),
        ClarifyQuestion("Question 2", "Which weekend?", listOf(ClarifyOption("1–2 Nov", recommended = true), ClarifyOption("8–9 Nov"))),
        ClarifyQuestion("Question 3", "What should the plan cover?", listOf(ClarifyOption("Train times"), ClarifyOption("Where to stay"), ClarifyOption("Food spots")), multiple = true),
    )

    // PhoneClarifySheet

    @Test
    fun `asks one question at a time, nothing picked and Next waits, until a pick`() {
        bed.show(width = 390.dp) { PhoneClarifySheet(true, "Bandung weekend", questions, onFinish = {}, onClose = {}) }
        rule.onNodeWithContentDescription("Before I plan").assertExists()
        text("Bandung weekend · 1 of 3").assertExists()
        val question = rule.onNode(heading and hasText("How do you want to get there?"), useUnmergedTree = true)
        assertEquals(20.sp, question.textStyle().fontSize)
        rule.onAllNodes(hasRole(Role.RadioButton)).fetchSemanticsNodes().forEach { assertEquals(false, it.config.getOrNull(SemanticsProperties.Selected)) }
        button("Next").assertIsNotEnabled()
        text("Drive").performClick()
        button("Next").assertIsEnabled().performClick()
        text("Bandung weekend · 2 of 3").assertExists()
        // A recommended option starts picked, tagged.
        radio("1–2 Nov").assertIsSelected()
        text("RECOMMENDED").assertExists()
    }

    @Test
    fun `takes the person’s own answer, the options fold away, Next waits for text`() {
        bed.show(width = 390.dp) { PhoneClarifySheet(true, "Bandung weekend", questions, onFinish = {}, onClose = {}) }
        button("Something else…").performClick()
        field("Your own answer").assertIsFocused()
        rule.onAllNodes(hasRole(Role.RadioButton)).assertCountEquals(0)
        button("Next").assertIsNotEnabled()
        button("Back").assertExists()
        field("Your own answer").performTextInput("Rp 3,5 jt max")
        button("Next").assertIsEnabled()
        button("Show the 3 suggestions").performClick()
        rule.onAllNodes(hasRole(Role.RadioButton))[0].assertIsFocused()
    }

    @Test
    fun `ticks many of many and counts them, Skip takes the recommendation as a default, the review goes back`() {
        var finished: ClarifyProgress? = null
        bed.show(width = 390.dp) { PhoneClarifySheet(true, "Bandung weekend", questions, onFinish = { finished = it }, onClose = {}) }
        text("Whoosh train").performClick()
        button("Next").performClick()
        button("Skip").performClick()
        // Answered segments are accent, the current one text, the rest border-strong.
        val segments = rule.onAllNodesWithTag(PHONE_CLARIFY_SEGMENT_TAG, useUnmergedTree = true)
        assertColor(c(light.accent), pixel(segments[0], 20.dp, 2.dp), "answered 1")
        assertColor(c(light.accent), pixel(segments[1], 20.dp, 2.dp), "answered 2")
        assertColor(c(light.text), pixel(segments[2], 20.dp, 2.dp), "current")
        button("Review 0").assertIsNotEnabled()
        // Many of many: plain rows 6 apart, a 22 box that fills with text once ticked, never accent.
        val rows = rule.onAllNodes(hasRole(Role.Checkbox))
        assertDp(6f, (rows[1].rect().top - rows[0].rect().bottom).inDp(), "rows 6 apart")
        assertNotEquals(c(light.accentBg), pixel(rows[0], 100.dp, 20.dp))
        text("Train times").performClick()
        text("Food spots").performClick()
        val ticked = rule.onAllNodesWithTag(PHONE_CLARIFY_BOX_TAG, useUnmergedTree = true)[0]
        assertDp(22f, ticked.rect().width.inDp(), "box width")
        assertColor(c(light.text), pixel(ticked, 3.dp, 11.dp), "ticked fill")
        assertColor(c(light.surface), pixel(ticked, 0.dp, 0.dp), "round corner")
        assertColor(c(light.borderStrong), pixel(rows[0], 100.dp, 0.dp), "row stroke")
        button("Review 2").performClick()

        rule.onNodeWithContentDescription("Your answers").assertExists()
        text("Nothing runs yet").assertExists()
        rule.onNodeWithContentDescription("Change Which weekend?: 1–2 Nov").assertExists()
        text("DEFAULT").assertExists()
        text("You skipped question 2, so I picked 1–2 Nov.").assertExists()
        rule.onNodeWithContentDescription("Change How do you want to get there?: Whoosh train").performClick()
        text("Bandung weekend · 1 of 3").assertExists()
        radio("Whoosh train").assertIsSelected()
        button("Next").performClick()
        button("Next").performClick()
        button("Review 2").performClick()
        button("Make the plan").performClick()
        assertEquals(
            ClarifyProgress(3, listOf(ClarifyAnswer.Choice(0), ClarifyAnswer.Choice(0), ClarifyAnswer.Choices(listOf(0, 2))), listOf(false, true, false)),
            finished,
        )
    }

    @Test
    fun `a skip with nothing recommended reads Skipped, with no note`() {
        bed.show(width = 390.dp) { PhoneClarifySheet(true, "Trip", listOf(questions[0]), onFinish = {}, onClose = {}) }
        button("Skip").performClick()
        rule.onNodeWithContentDescription("Change How do you want to get there?: Skipped").assertExists()
        rule.onAllNodesWithText("You skipped", substring = true, useUnmergedTree = true).assertCountEquals(0)
    }

    // PhoneRunSheet

    @Test
    fun `starts on the recommended way, and Run plan gives the one chosen`() {
        var ran = -1
        bed.show(width = 390.dp) {
            PhoneRunSheet(
                true, "5 steps · Nomi, Dana, Tara",
                listOf(
                    PhoneRunOption("Run it, ask before anything leaves Nomi", recommended = true),
                    PhoneRunOption("Research only"),
                    PhoneRunOption("Keep planning", "Tell Nomi what to change"),
                ),
                onRun = { ran = it }, onClose = {},
            )
        }
        rule.onNodeWithContentDescription("Run this plan?").assertExists()
        text("5 steps · Nomi, Dana, Tara").assertExists()
        radio("Run it").assertIsSelected()
        text("Keep planning").performClick()
        button("Run plan").performClick()
        assertEquals(2, ran)
    }

    // PhoneFormSheet

    @Test
    fun `says when a date has passed, and Save waits until it’s fixed`() {
        var submitted: Map<String, Any>? = null
        bed.show(width = 390.dp, coarsePointer = true) {
            PhoneFormSheet(
                open = true,
                title = "New reminder",
                subtitle = "Kala · prefilled from chat",
                fields = listOf(
                    PhoneFormField("what", "What", PhoneFormFieldType.Text, required = true),
                    PhoneFormField("date", "Date", PhoneFormFieldType.Date, required = true),
                    PhoneFormField("repeat", "Repeat", PhoneFormFieldType.Select, required = false, options = listOf("Once", "Weekly", "Monthly", "Yearly")),
                ),
                values = mapOf("what" to "Pay kos rent", "date" to "2026-10-25", "repeat" to "Monthly"),
                today = "2026-11-17",
                onSubmit = { submitted = it },
                onClose = {},
            )
        }
        rule.onNodeWithContentDescription("New reminder").assertExists()
        text("That date has passed.").assertExists()
        assertTrue(SemanticsProperties.Error in field("Date").fetchSemanticsNode().config, "the date is flagged invalid")
        assertEquals(bed.mono, field("Date").textStyle().fontFamily)
        assertNotEquals(bed.mono, field("What").textStyle().fontFamily)
        button("Save").assertIsNotEnabled().performClick()
        assertEquals(null, submitted)
        radio("Monthly").assertIsSelected()
        // The segment keeps the pen's 34 and takes a 44 target on a finger.
        radio("Weekly").performTouchInput { click(Offset(width / 2f, -4.dp.toPx())) }
        radio("Weekly").assertIsSelected()
        radio("Monthly").performClick()
        field("Date").performTextReplacement("2026-11-25")
        text("That date has passed.").assertDoesNotExist()
        button("Save").assertIsEnabled().performClick()
        assertEquals(mapOf("what" to "Pay kos rent", "date" to "2026-11-25", "repeat" to "Monthly"), submitted)
    }

    // PhoneApprovalSheet

    @Test
    fun `shows everything that goes out, with no Edit and no Don’t ask again`() {
        var approved = 0
        bed.show(width = 390.dp) {
            PhoneApprovalSheet(
                open = true,
                title = "Send this email?",
                subtitle = "Tara · via your Gmail",
                fields = listOf(ApprovalField("To", "bu.sri@example.com"), ApprovalField("Subject", "Transfer sewa November")),
                body = "Selamat siang Bu Sri",
                attachment = "bukti-transfer-nov.jpg",
                approveLabel = "Approve & send",
                onApprove = { approved++ },
                onClose = {},
            )
        }
        rule.onNodeWithContentDescription("Send this email?").assertExists()
        text("bu.sri@example.com").assertExists()
        rule.onAllNodes(hasRole(Role.Switch)).assertCountEquals(0)
        rule.onAllNodes(hasClickAction() and hasText("Edit")).assertCountEquals(0)
        button("Approve & send").performClick()
        assertEquals(1, approved)
    }

    // PhoneSignedOutSheet

    @Test
    fun `can’t be dismissed, keeps the draft, focuses Sign in again`() {
        var signedIn = 0
        bed.show(width = 390.dp) { PhoneSignedOutSheet(true, onSignIn = { signedIn++ }, draft = "Find Whoosh trains for Sat 1 Nov…") }
        rule.onNodeWithContentDescription("You've been signed out").assertExists()
        text("kept").assertExists()
        button("Sign in again").assertIsFocused()
        rule.onAllNodes(hasContentDescription("Close")).assertCountEquals(0)
        button("Sign in again").performKeyInput { pressKey(Key.Escape) }
        rule.onNodeWithContentDescription("You've been signed out").assertExists()
        button("Sign in again").performClick()
        assertEquals(1, signedIn)
    }

    // PhoneConnectSheet

    @Test
    fun `starts Google’s sign-in for the services asked, coming back to this chat`() {
        var started: Pair<List<String>, String>? = null
        bed.show(width = 390.dp) {
            PhoneConnectSheet(
                true, Crew.Tara, "Tara", "Calendar", PhoneConnectProvider.Google, listOf("calendar"), RESUME,
                onAnswer = {}, onConnect = { services, resume -> started = services to resume }, onOpenConnections = {}, onClose = {},
            )
        }
        rule.onNodeWithContentDescription("Connect Google Calendar").assertExists()
        text("Tara needs it to answer you").assertExists()
        text("Nothing is created or changed without asking").assertExists()
        assertDp(46f, button("Connect with Google").height(), "connect height")
        button("Connect with Google").performClick()
        assertEquals(listOf("calendar") to RESUME, started)
    }

    @Test
    fun `lets the person answer instead, and sends any other app to Connections`() {
        var answered = 0
        var opened = 0
        var closed = 0
        bed.show(width = 390.dp) {
            PhoneConnectSheet(
                true, Crew.Raga, "Raga", "Hevy", PhoneConnectProvider.Other, emptyList(), RESUME,
                onAnswer = { answered++ }, onConnect = { _, _ -> }, onOpenConnections = { opened++ }, onClose = { closed++ },
            )
        }
        button("Open Connections").performClick()
        assertEquals(1, opened)
        button("I’ll tell Raga myself").performClick()
        assertEquals(1 to 1, answered to closed)
    }

    // PhoneMoveSheet

    private val projects = listOf(
        MoveProject("p1", "budget-keluarga", "Keluarga workspace", "Keluarga"),
        MoveProject("p2", "salah-daily-tracker", "Personal workspace"),
    )

    @Test
    fun `lists the projects at the pen’s sizes and says who will see a shared one`() {
        bed.show(width = 390.dp) { PhoneMoveSheet(true, projects, onMove = {}, onClose = {}) }
        assertDp(54f, radio("budget-keluarga").height(), "row height")
        assertEquals(bed.mono, text("budget-keluarga").textStyle().fontFamily)
        assertDp(40f, rule.onNodeWithTag(PHONE_MOVE_SEARCH_TAG, useUnmergedTree = true).height(), "search height")
        button("Move chat").assertIsNotEnabled()
        radio("budget-keluarga").performClick()
        radio("budget-keluarga").assertIsSelected()
        text("Keluarga members will see this chat. Memory and money records stay personal.").assertExists()
        assertDp(46f, button("Move chat").height(), "move height")
    }

    @Test
    fun `filters as it’s typed and moves to the one picked`() {
        var moved: String? = null
        var closed = 0
        bed.show(width = 390.dp) { PhoneMoveSheet(true, projects, current = "p1", onMove = { moved = it }, onClose = { closed++ }) }
        field("Search projects").performTextInput("salah")
        radio("budget-keluarga").assertDoesNotExist()
        radio("salah-daily-tracker").performClick()
        button("Move chat").performClick()
        assertEquals("p2" to 1, moved to closed)
    }

    // PhoneDislikeSheet

    @Test
    fun `picks reasons as chips, takes a note and whether to include the chat, and sends`() {
        var sent: Triple<List<DislikeReason>, String, Boolean>? = null
        bed.show(width = 390.dp) { PhoneDislikeSheet(true, onSend = { reasons, note, includeChat -> sent = Triple(reasons, note, includeChat) }, onClose = {}) }
        text("Unsafe or harmful").assertDoesNotExist()
        val accurate = rule.onNode(hasClickAction() and hasText("Not accurate"))
        accurate.performClick().assertIsOn()
        assertColor(c(light.text), pixel(accurate, 8.dp, 18.dp), "chosen chip")
        field("What should it have said?").performTextInput("It counted office lunches.")
        rule.onNode(hasRole(Role.Switch) and hasContentDescription("Include the whole chat")).performClick()
        button("Send feedback").performClick()
        assertEquals(Triple(listOf(DislikeReason.Inaccurate), "It counted office lunches.", true), sent)
    }

    // PhoneShareSheet

    @Test
    fun `shares a reply or the whole chat, masked or not, and copies the link from the accent tile`() {
        val changes = mutableListOf<ShareSettings>()
        val opened = mutableListOf<String>()
        var copied = 0
        bed.show(width = 390.dp) {
            CompositionLocalProvider(LocalUriHandler provides object : UriHandler { override fun openUri(uri: String) { opened += uri } }) {
                PhoneShareSheet(
                    open = true,
                    excerpt = "Rp ••• on food in October, up 20% from September.",
                    chatMessages = 6,
                    url = "https://nomi.app/shared/abc",
                    expiry = "Expires in 7 days",
                    settings = ShareSettings(ShareScope.Reply, mask = true, anyone = true),
                    onChange = { changes += it },
                    onCopy = { copied++ },
                    onClose = {},
                )
            }
        }
        radio("This reply").assertIsSelected()
        radio("Whole chat · 6").performClick()
        assertEquals(ShareSettings(ShareScope.Chat, mask = true, anyone = true), changes.last())
        rule.onNode(hasRole(Role.Switch) and hasContentDescription("Hide amounts and names")).performClick()
        assertEquals(ShareSettings(ShareScope.Reply, mask = false, anyone = true), changes.last())
        assertColor(c(light.accent), pixel(button("Copy link"), 26.dp, 4.dp), "copy tile")
        button("Copy link").performClick()
        assertEquals(1, copied)
        button("WhatsApp").performClick()
        button("Telegram").performClick()
        button("Mail").performClick()
        assertEquals(
            listOf("https://wa.me/?text=https%3A%2F%2Fnomi.app%2Fshared%2Fabc", "https://t.me/share/url?url=https%3A%2F%2Fnomi.app%2Fshared%2Fabc", "mailto:?body=https%3A%2F%2Fnomi.app%2Fshared%2Fabc"),
            opened,
        )
    }

    @Test
    fun `draws More and changing the expiry only when they have something to do`() {
        bed.show(width = 390.dp) { PhoneShareSheet(true, "x", 2, "https://nomi.app/s", "Expires in 7 days", ShareSettings(), onChange = {}, onCopy = {}, onClose = {}) }
        button("More").assertDoesNotExist()
        rule.onAllNodes(hasClickAction() and hasAnyChild(hasText("expires in 7 days")), useUnmergedTree = true).assertCountEquals(0)
    }

    @Test
    fun `the share sheet offers More and the expiry when it can`() {
        var more = 0
        var expiry = 0
        bed.show(width = 390.dp) { PhoneShareSheet(true, "x", 2, "https://nomi.app/s", "Expires in 7 days", ShareSettings(), onChange = {}, onCopy = {}, onClose = {}, onExpiry = { expiry++ }, onMore = { more++ }) }
        button("More").performClick()
        rule.onNode(hasClickAction() and hasAnyChild(hasText("expires in 7 days")), useUnmergedTree = true).performClick()
        assertEquals(1 to 1, more to expiry)
    }

    // Your message lifted over its sheet (Message controls nzT7f)

    @Test
    fun `holds the bubble right-aligned 12 above the sheet, 16 from the edge, stroked border-strong with the lift shadow`() {
        var dismissed = 0
        bed.show(width = 390.dp) {
            DsBottomSheet(true, { dismissed++ }, "Message", lifted = { PhoneMessageBubble("How much did I spend on food in October? @Dana", lifted = true) }) { Box {} }
        }
        val node = rule.onNodeWithTag(PHONE_BUBBLE_TAG, useUnmergedTree = true)
        val bubble = node.rect()
        val sheet = rule.onNode(SemanticsMatcher.keyIsDefined(SemanticsProperties.VerticalScrollAxisRange), useUnmergedTree = true).rect()
        val frame = rule.onNodeWithContentDescription("Message").rect()
        assertDp(12f, (sheet.top - bubble.bottom).inDp(), "12 above the sheet")
        assertDp(16f, (frame.right - bubble.right).inDp(), "16 from the edge")
        assertDp(278f, bubble.width.inDp(), "278 wide")
        assertColor(c(light.borderStrong), pixel(node, 100.dp, 0.dp), "border-strong stroke")
        assertColor(c(light.surface2), pixel(node, 6.dp, 30.dp), "surface-2 fill")
        val corner = pixel(node, 1.dp, 1.dp)
        assertNotEquals(c(light.surface2), corner, "the 18 radius leaves the corner unfilled")
        assertNotEquals(c(light.borderStrong), corner, "the 18 radius leaves the corner unstroked")
        // A tap beside the bubble closes the sheet, as the scrim does.
        // (Touch injection doesn't reach a dialog window here, so the row's click action stands for the tap.)
        val beside = rule.onAllNodes(hasClickAction(), useUnmergedTree = true).fetchSemanticsNodes()
            .single { it.boundsInRoot.top == frame.top && it.boundsInRoot.height < frame.height }
        beside.config[SemanticsActions.OnClick].action?.invoke()
        assertEquals(1, dismissed)
    }

    @Test
    fun `an empty question list goes straight to the review without crashing`() {
        bed.show(width = 390.dp) { PhoneClarifySheet(true, "Trip", emptyList(), onFinish = {}, onClose = {}) }
        rule.onNodeWithContentDescription("Your answers").assertExists()
        button("Make the plan").assertExists()
    }

    @Test
    fun `focuses the checked radio on open, then the next question's after Next, and the one a review row changes`() {
        bed.show(width = 390.dp) { PhoneClarifySheet(true, "Trip", questions, onFinish = {}, onClose = {}) }
        rule.onAllNodes(hasRole(Role.RadioButton))[0].assertIsFocused()
        text("Drive").performClick()
        button("Next").performClick()
        radio("1–2 Nov").assertIsFocused()
    }

    @Test
    fun `focuses the question a review row changes, on its checked radio`() {
        val done = ClarifyProgress(3, listOf(ClarifyAnswer.Choice(1), ClarifyAnswer.Choice(1), ClarifyAnswer.Choices(listOf(0))), listOf(false, false, false))
        bed.show(width = 390.dp) { PhoneClarifySheet(true, "Trip", questions, onFinish = {}, onClose = {}, progress = done) }
        rule.onNodeWithContentDescription("Change Which weekend?: 8–9 Nov").performClick()
        radio("8–9 Nov").assertIsFocused()
    }

    @Test
    fun `the form’s menu trigger takes the accent edge when focused`() {
        bed.show(width = 390.dp) {
            PhoneFormSheet(
                true, "Plan", listOf(PhoneFormField("what", "What", PhoneFormFieldType.Text, required = false), PhoneFormField("repeat", "Repeat", PhoneFormFieldType.Select, required = false, options = listOf("Once", "Daily", "Weekly", "Monthly", "Yearly"))),
                onSubmit = {}, onClose = {},
            )
        }
        val trigger = rule.onNode(hasContentDescription("Repeat") and hasClickAction())
        field("What").assertIsFocused()
        assertColor(c(light.borderStrong), pixel(trigger, 60.dp, 0.dp), "rest edge")
        trigger.performSemanticsAction(SemanticsActions.RequestFocus)
        trigger.assertIsFocused()
        assertColor(c(light.accent), pixel(trigger, 60.dp, 0.dp), "focused edge")
    }

    private companion object {
        const val RESUME = "11111111-2222-3333-4444-555555555555"
    }
}
