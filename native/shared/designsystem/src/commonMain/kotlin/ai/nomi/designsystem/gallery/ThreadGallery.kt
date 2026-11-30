package ai.nomi.designsystem.gallery

import ai.nomi.designsystem.ds.*
import ai.nomi.designsystem.ds.chat.ClarifyOption
import ai.nomi.designsystem.ds.chat.ClarifyQuestion
import ai.nomi.designsystem.ds.chat.DislikeReason
import ai.nomi.designsystem.ds.chat.MoveProject
import ai.nomi.designsystem.ds.chat.ShareSettings
import ai.nomi.designsystem.ds.chat.ChatAction
import ai.nomi.designsystem.ds.chat.StoppedTask
import ai.nomi.designsystem.ds.chat.TaskState
import ai.nomi.designsystem.ds.chat.DecisionOption
import ai.nomi.designsystem.ds.chat.ReplyFeedback
import ai.nomi.designsystem.ds.thread.*
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.foundation.layout.height
import androidx.compose.ui.unit.dp

private val GapSmall = 8.dp
private val ViewerHeight = 260.dp

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Wrap(content: @Composable () -> Unit) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(GapSmall), verticalArrangement = Arrangement.spacedBy(GapSmall), itemVerticalAlignment = Alignment.CenterVertically) { content() }
}

private const val SAMPLE_BYTES_MENU = 1_258_291L
private const val SAMPLE_BYTES_PHOTO = 2_411_724L

/** The thread (a chat's own screen): the reply, composer, files, phone flows and phone sheets, with the same story data as the web's stories. */
internal fun SectionsBuilder.thread() {
    section("Reply") {
        AgentReply(Crew.Dana, "Dana", meta = "14:06 · deepseek-flash") {
            Prose("Bulan November kamu menghabiskan **Rp 1.284.000** untuk kopi, naik 18% dari Oktober.\n\n- Latte oat paling sering dipesan\n- Hari Sabtu paling boros")
        }
        AgentReply(Crew.Koda, "Koda", dimmed = true, phone = true) { Prose("Harga di halaman menu sudah memakai rupiah.", phone = true, dimmed = true) }
        var feedback by remember { mutableStateOf<ReplyFeedback?>(null) }
        ReplyBar(
            "Bulan November kamu menghabiskan Rp 1.284.000 untuk kopi.", { feedback = it; true }, { true },
            meta = "14:06 · deepseek-flash", feedback = feedback, onRegenerate = {}, onShare = {}, onDelete = {},
        )
        FailedReply(
            "Bulan November kamu menghabiskan", "Couldn't finish this reply",
            details = listOf(ErrorDetail("provider", "DeepSeek"), ErrorDetail("reason", "The model stopped answering.", strong = true)),
            actions = listOf(ErrorAction("Switch model", Lucide.Refresh) {}), onRetry = {},
        )
        TurnNote(Lucide.Clock, "Replied after a retry · 14:07")
        TurnNote(Lucide.Alert, "The first try failed, then went through", kind = TurnNoteKind.Box, tone = TurnNoteTone.Danger, action = TurnNoteAction("Details") {})
    }
    section("Composer") {
        var text by remember { mutableStateOf("Berapa total belanja kopi bulan ini?") }
        ChatComposer(
            text, { text = it }, { text = "" }, "Message Nomi…", onAttach = {}, onMic = {}, model = "deepseek-flash", onModel = {},
            mentions = listOf(ComposerAgent(Crew.Dana, "Dana", "Finance"), ComposerAgent(Crew.Koda, "Koda", "Builder")),
        )
        ChatComposer("", {}, {}, "Message Nomi…", sending = true, onStop = {})
        ChatComposer("", {}, {}, "Message Nomi…", blocked = "You're offline. Messages send when you're back.")
        PhoneComposer(text, { text = it }, { text = "" }, "Message Nomi…", onAttach = {}, onMic = {}, model = "deepseek-flash", onModel = {}, onCrew = {})
        PhoneComposer("", {}, {}, "Message Nomi…", sending = true, onStop = {}, notice = "transcribed from 0:14 of audio")
        val starters = listOf(
            Starter(Crew.Dana, "Berapa pengeluaran kopi bulan ini?", "dana"),
            Starter(Crew.Kala, "Ingatkan aku bayar listrik Jumat", "kala"),
            Starter(Crew.Koda, "Buat halaman menu warung kopi", "koda"),
        )
        Starters(starters, {})
        PhoneStarters(starters, {})
        ChatTopBar("Harga menu kopi", meta = "Dana · 14:06", onRename = {}, onPick = {}, onShare = {}, onMenu = {})
        ChatTopBar("Harga menu kopi", pinned = true, renaming = true, onRename = {}, onPick = {})
        PhoneChatNavBar("Harga menu kopi", {}, who = ComposerAgent(Crew.Dana, "Dana"), onMenu = {})
        PhoneChatNavBar("New chat", null)
    }
    section("Files") {
        val menu = ThreadFile("menu-kopi.pdf", SAMPLE_BYTES_MENU, "application/pdf", null)
        ComposerFile(menu.name, FileStatus.Ready, menu.meta(), onRemove = {}, onPreview = {})
        ComposerFile("struk-november.pdf", FileStatus.Uploading, "PDF · 2,4 MB", progress = 0.45f, onRemove = {})
        ComposerFile("foto-warung.jpg", FileStatus.Failed, "Upload failed", onRetry = {}, onRemove = {})
        ComposerFile("rekap.xlsx", FileStatus.Rejected, "Can't read this type", onRemove = {})
        ComposerFile("menu-kopi.pdf", FileStatus.Ready, menu.meta(), phone = true, onMore = {})
        SentFiles(listOf(menu.sentItem(onOpen = {}), ThreadFile("foto-warung.jpg", SAMPLE_BYTES_PHOTO, "image/jpeg", null).sentItem(locked = true)))
        SentFiles(listOf(menu.sentItem(onOpen = {})), phone = true, align = SentFilesAlign.Start)
        FileNote("foto-warung.jpg is a picture. This model can't read pictures.", icon = Lucide.Alert)
        FileNote("menu-kopi.pdf · 12 pages", mono = true, phone = true, align = FileNoteAlign.End)
        ModelFix({}, {})
        ModelFix({}, {}, phone = true)
        FileViewer("menu-kopi.pdf", "PDF · 1,2 MB", FileViewerStatus.Ready, {}, Modifier.height(ViewerHeight), text = "Kopi susu Rp 18.000\nLatte oat Rp 23.000\nRoti bakar Rp 15.000", onDownload = {})
        FileViewer("struk-november.pdf", "PDF · 2,4 MB", FileViewerStatus.Loading, {}, Modifier.height(ViewerHeight), step = "Reading the file", elapsed = "00:03")
        FileViewer("rekap.xlsx", "XLSX · 88 KB", FileViewerStatus.Error, {}, Modifier.height(ViewerHeight), error = FileViewerError("Nomi couldn't open this file.", "unsupported_type"), onRetry = {})
        VisionModelMenu(
            listOf(VisionGroup("Nomi credits", listOf(VisionModel("gemini-flash", "gemini-flash", "Nomi credits · reads images"), VisionModel("gpt-vision", "gpt-vision", "Nomi credits · reads images")))),
            {}, {}, {}, onOpenSettings = {},
        )
    }
    section("Phone flows") {
        PhoneMessageBubble("Tolong total belanja kopi bulan November.")
        PhoneMessageBubble("Kirim laporan ke Bu Sri", failed = true, onRetry = {})
        PhonePendingMessage("Tambahkan roti bakar ke menu", PendingStatus.Queued, "Waiting for the crew to finish", action = PendingAction("Cancel") {})
        PhonePendingMessage("Publish menu sekarang", failed = true, onRetry = {}, onDiscard = {})
        PhoneMessageEditor("Harga kopi susu jadi Rp 18.000", "v2", {}, {})
        PhoneCrewWorking(listOf(Crew.Dana, Crew.Koda), onStop = {})
        PhoneCutNotice(12, {}, onRestart = {})
        PhoneQuickReplies(listOf("Ya, kirim", "Ubah dulu", "Jangan sekarang"), {}, label = "Quick replies")
        PhoneFlowBar("Plan ready", "Review", {}, icon = Lucide.ListChecks)
        PhoneDraftPlan(
            "Saturday pre-orders", "Begini rencanaku untuk pesanan hari Sabtu.",
            listOf(
                PhonePlanStep("Kumpulkan pesanan dari formulir", PhonePlanOwner(Crew.Koda, "Koda")),
                PhonePlanStep("Hitung kebutuhan bahan", PhonePlanOwner(Crew.Dana, "Dana")),
                PhonePlanStep("Ingatkan aku Jumat 18:00", PhonePlanOwner(Crew.Kala, "Kala"), added = true),
            ),
            version = 2, estimate = "About 3 min · 3 crew",
        )
        PhoneDecision("Ambil di warung atau diantar?", listOf(DecisionOption("Ambil di warung", "Siap dalam 10 menit", suggested = true), DecisionOption("Diantar", "GoSend atau Grab")), {})
        PhoneErrorCard(
            "Couldn't publish", sentence = "Vercel menolak build ini.", meta = "deepseek-flash · req_8f2a", tag = "402",
            primary = PhoneErrorAction("Open Vercel billing", Lucide.ArrowUpRight, {}), secondary = PhoneErrorAction("Try again", Lucide.Refresh, {}),
        )
        PhoneFormCard("Pre-order form", "Nama: Bu Sri · 12 cup · Sabtu", {}, owner = PhonePlanOwner(Crew.Koda, "Koda"))
        PhoneSupervisor(listOf(StoppedTask(Crew.Koda, "Tulis halaman menu", TaskState.Done), StoppedTask(Crew.Dana, "Hitung bahan", TaskState.Stopped, "Berhenti di langkah 2")), onResume = {})
    }
    section("Phone sheets") {
        var open by remember { mutableStateOf<String?>(null) }
        val close = { open = null }
        Wrap {
            listOf("Approval", "Connect", "Dislike", "Form", "Move", "Run", "Signed out", "Clarify", "Share").forEach { DsPhonePill(it, { open = it }) }
        }
        PhoneApprovalSheet(
            open == "Approval", "Send this email?", listOf(ApprovalField("To", "sri@warungkopi.id"), ApprovalField("Subject", "Laporan kopi November")),
            "Send", close, close, subtitle = "Dana · via your Gmail", body = "Hai Bu Sri, laporan November terlampir.", attachment = "november-report.pdf",
        )
        PhoneConnectSheet(open == "Connect", Crew.Dana, "Dana", "Gmail", PhoneConnectProvider.Google, listOf("Gmail", "Calendar"), "Kirim laporan ke Bu Sri", close, { _, _ -> close() }, close, close)
        PhoneDislikeSheet(open == "Dislike", { _, _, _ -> close() }, close)
        PhoneFormSheet(
            open == "Form", "Pre-order form",
            listOf(
                PhoneFormField("name", "Nama", PhoneFormFieldType.Text, true, placeholder = "Bu Sri"),
                PhoneFormField("cups", "Jumlah cup", PhoneFormFieldType.Number, true),
                PhoneFormField("size", "Ukuran", PhoneFormFieldType.Select, false, options = listOf("Kecil", "Sedang", "Besar")),
            ),
            { close() }, close, subtitle = "Koda filled this from the chat",
        )
        PhoneMoveSheet(open == "Move", listOf(MoveProject("1", "Warung Kopi", "Personal"), MoveProject("2", "Toko Online", "Personal", "3 people")), { close() }, close, current = "1")
        PhoneRunSheet(open == "Run", "3 steps · Koda, Dana, Kala", listOf(PhoneRunOption("Run all steps", "Selesai dalam 3 menit", recommended = true), PhoneRunOption("Ask before each step")), { close() }, close)
        PhoneSignedOutSheet(open == "Signed out", close, draft = "Berapa pengeluaran kopi bulan ini?")
        PhoneClarifySheet(
            open == "Clarify", "Harga menu kopi",
            listOf(ClarifyQuestion("Format", "Harga ditampilkan dalam apa?", listOf(ClarifyOption("Rupiah penuh", "Rp 18.000", recommended = true), ClarifyOption("Ribuan", "18k")), other = true)),
            { close() }, close,
        )
        var share by remember { mutableStateOf(ShareSettings()) }
        PhoneShareSheet(open == "Share", "Bulan November kamu menghabiskan Rp 1.284.000 untuk kopi.", 8, "nomi.app/s/kopi-nov", "7 days", share, { share = it }, close, close)
    }
}
