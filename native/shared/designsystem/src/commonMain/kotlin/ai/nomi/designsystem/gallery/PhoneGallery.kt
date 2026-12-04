package ai.nomi.designsystem.gallery

import ai.nomi.designsystem.ds.Crew
import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsPhonePill
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.mobile.SheetHeader
import ai.nomi.designsystem.ds.mobile.LargeTitle
import ai.nomi.designsystem.ds.mobile.PhoneBackBar
import ai.nomi.designsystem.ds.mobile.Tab
import ai.nomi.designsystem.ds.mobile.TabBar
import ai.nomi.designsystem.ds.mobile.THEME_MODE_DARK
import ai.nomi.designsystem.ds.mobile.THEME_MODE_SYSTEM
import ai.nomi.designsystem.ds.mobile.ThemePickerButton
import ai.nomi.designsystem.ds.projects.PhoneAskBar
import ai.nomi.designsystem.ds.projects.PhoneEmptyAction
import ai.nomi.designsystem.ds.projects.PhoneFilterOption
import ai.nomi.designsystem.ds.projects.PhoneFilters
import ai.nomi.designsystem.ds.projects.PhoneList
import ai.nomi.designsystem.ds.projects.PhoneListRow
import ai.nomi.designsystem.ds.projects.PhoneLoadError
import ai.nomi.designsystem.ds.projects.PhoneProjectCard
import ai.nomi.designsystem.ds.projects.PhoneProjectCardLoading
import ai.nomi.designsystem.ds.projects.PhoneProjectChat
import ai.nomi.designsystem.ds.projects.PhoneProjectDetail
import ai.nomi.designsystem.ds.projects.PhoneProjectDot
import ai.nomi.designsystem.ds.projects.PhoneProjectEmpty
import ai.nomi.designsystem.ds.projects.PhoneProjectMenu
import ai.nomi.designsystem.ds.projects.PhoneProjectSearch
import ai.nomi.designsystem.ds.projects.PhoneProjectStatus
import ai.nomi.designsystem.ds.projects.PhoneProjectsHeader
import ai.nomi.designsystem.ds.projects.PhoneProjectsLabels
import ai.nomi.designsystem.ds.projects.PhoneWorkspace
import ai.nomi.designsystem.ds.projects.PhoneWorkspaceList
import ai.nomi.designsystem.ds.projects.ProjectActions
import ai.nomi.designsystem.ds.projects.ProjectParts
import ai.nomi.designsystem.ds.profile.HEAT_LEVELS
import ai.nomi.designsystem.ds.profile.HeatDay
import ai.nomi.designsystem.ds.profile.PhoneActivity
import ai.nomi.designsystem.ds.profile.PhoneProfileHeader
import ai.nomi.designsystem.ds.profile.PhoneStatTile
import ai.nomi.designsystem.ds.settings.PhoneLogOut
import ai.nomi.designsystem.ds.settings.PhonePerson
import ai.nomi.designsystem.ds.settings.PhonePlanCard
import ai.nomi.designsystem.ds.settings.PhoneSettingsGroup
import ai.nomi.designsystem.ds.settings.SettingsRow
import ai.nomi.designsystem.ds.thread.PhoneAskCard
import ai.nomi.designsystem.ds.thread.PhoneAskTarget
import ai.nomi.designsystem.ds.thread.PhoneHomeHero
import ai.nomi.designsystem.icon.Lucide
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp

private val HeroHeight = 300.dp
private val DetailHeight = 640.dp
private val WorkspaceSheetBottom = 8.dp

private val GalleryTabs = listOf(
    Tab("home", "Home", Lucide.House),
    Tab("chats", "Chats", Lucide.MessageCircle),
    Tab("projects", "Projects", Lucide.Folder, current = true),
    Tab("inbox", "Inbox", Lucide.Inbox),
    Tab("you", "You", Lucide.User),
)

/** The phone's screens, piece by piece: the chrome, Home, Projects and a project, You and Profile (frontend-new's `Phone*` components). */
internal fun SectionsBuilder.phone() {
    section("Chrome") {
        TabBar("Main", GalleryTabs, {})
        LargeTitle("Projects", trailing = { ThemePickerButton(THEME_MODE_SYSTEM, {}) })
        LargeTitle("You", trailing = { ThemePickerButton(THEME_MODE_DARK, {}) })
        PhoneBackBar("You", {}, trailing = { DsPhonePill("Save", {}) })
        PhoneBackBar("Projects", {})
    }
    section("Home") {
        Box(Modifier.fillMaxWidth().height(HeroHeight)) { PhoneHomeHero("Selamat sore, Budi.", "Ceritakan apa yang mau kamu buat hari ini.") }
        var text by remember { mutableStateOf("") }
        PhoneAskCard(
            text, { text = it }, "Tanya Nomi apa saja…", {},
            to = PhoneAskTarget(Crew.Dana, "Dana"), onTo = {}, model = "deepseek-flash", onModel = {}, onAttach = {},
        )
        var typed by remember { mutableStateOf("Buat halaman menu warung kopi") }
        PhoneAskCard(typed, { typed = it }, "Tanya Nomi apa saja…", {}, to = PhoneAskTarget(Crew.Koda, "Koda"), onTo = {})
    }
    section("Projects") {
        PhoneProjectsHeader(
            "Projects", PhoneProjectsLabels("Workspace", "3 people", "Invite", "New"),
            workspace = "Warung Budi", members = 3, onWorkspace = {}, onInvite = {}, onNew = {}, themeMode = THEME_MODE_SYSTEM, onThemeMode = {},
        )
        PhoneProjectSearch("", {}, "Search projects", "Sort", onSort = {})
        PhoneProjectSearch("kopi", {}, "Search projects", "Sort", onSort = {})
        PhoneFilters(
            "Filter projects",
            listOf(PhoneFilterOption("all", "All", 4), PhoneFilterOption("live", "Live", 2), PhoneFilterOption("building", "Building", 1), PhoneFilterOption("draft", "Draft", 1)),
            "live", {},
        )
        PhoneProjectCard(
            "warung-kopi-budi", "Pesan kopi dari meja, bayar di kasir.", Crew.Koda, PhoneProjectStatus.Live, "Updated 26 Jul 2026 · 4 deploys",
            url = "warung-kopi-budi.nomi.app", onOpen = {}, onAction = {}, onMore = {}, onVisit = {},
        )
        PhoneProjectCard("kasir-warung-budi", "Kasir dan stok untuk warung.", Crew.Dana, PhoneProjectStatus.Building, "Updated 2h ago", detail = "Koda is writing the till screen", onOpen = {}, onMore = {})
        PhoneProjectCard("katalog-batik", null, Crew.Rena, PhoneProjectStatus.Failed, "Updated 26 Jul 2026", detail = "The last deploy failed · #6 is still live", onOpen = {}, onAction = {}, onMore = {})
        PhoneProjectCard("rekap-kas-umkm", "Rekap kas harian, Rp 249.000 per hari.", Crew.Kala, PhoneProjectStatus.Attention, "Updated 3d ago", questions = 2, onOpen = {}, onAction = {})
        PhoneProjectCard("draf-undangan", "Undangan acara 17 Agustus.", Crew.Maya, PhoneProjectStatus.Draft, "Started by Budi Santoso", onOpen = {})
        PhoneProjectCardLoading()
        PhoneList(label = "Deploys") {
            PhoneListRow("Live on warung-kopi-budi.nomi.app", lead = "#4", meta = "26 Jul 2026 · 1m 12s", onClick = {})
            PhoneListRow("src/routes/menu/+page.svelte", icon = Lucide.File, mono = true, meta = "2.1 KB", onClick = {}, last = true)
        }
        PhoneProjectMenu(
            ProjectActions({}, {}, {}, {}, {}, {}, {}, {}, {}, {}), live = true,
        )
    }
    section("Workspaces") {
        // The workspace sheet as it opens over Projects: its header, the workspaces and what stays personal.
        Column(Modifier.fillMaxWidth().clip(DsShapes.sheet).background(Ds.surface).padding(bottom = WorkspaceSheetBottom)) {
            SheetHeader("Workspaces", {}, subtitle = "Projects and their chats live in a workspace")
            PhoneWorkspaceList(
                listOf(
                    PhoneWorkspace("o1", "Budi Santoso", "Owner · only you · 3 projects"),
                    PhoneWorkspace("o2", "Warung Kopi Budi", "Member · 4 members · 1 project"),
                ),
                {}, chosen = "o1",
            )
        }
    }
    section("Projects empty") {
        PhoneProjectEmpty(
            Lucide.Folder, "Belum ada project", "Ceritakan apa yang mau kamu buat, crew-mu yang mengerjakan.",
            action = PhoneEmptyAction("Start building", {}, Lucide.Plus),
        )
        PhoneProjectEmpty(Lucide.SearchX, "No match", "Nothing called “kopi” here.")
        PhoneLoadError("Network request failed", onRetry = {})
    }
    section("Project") {
        Box(Modifier.fillMaxWidth().height(DetailHeight)) {
            PhoneProjectDetail(
                "warung-kopi-budi", Crew.Koda, "live · deploy #4", PhoneProjectDot.Live,
                ProjectParts("41 files · SvelteKit", "warung-kopi-budi.nomi.app", "Postgres", "4 · last 26 Jul 2026"),
                listOf(PhoneProjectChat("Harga menu kopi", "2h", {}), PhoneProjectChat("Halaman pre-order", "3d", {})),
                "Projects", {}, {}, url = "https://warung-kopi-budi.nomi.app", onVisit = {}, onExport = {}, onMore = {},
                ask = { PhoneAskBar(placeholder = "Ask Koda to change something", onValueChange = {}, onSend = {}) },
            )
        }
    }
    section("You") {
        PhonePerson("Budi Santoso", "@budi · Profile", onClick = {})
        PhonePlanCard("Free plan", 0.0218f, "21.8K / 1M tokens this month")
        PhoneSettingsGroup(
            label = "Account",
            rows = listOf(SettingsRow("Profile", Lucide.User, onClick = {}, meta = "Budi Santoso"), SettingsRow("General", Lucide.Sliders, onClick = {})),
        )
        PhoneSettingsGroup(label = "Life", rows = listOf(SettingsRow("Money", Lucide.Wallet, onClick = {}, meta = "Rp 249.000"), SettingsRow("Reminders", Lucide.Clock, onClick = {})))
        PhoneLogOut({})
    }
    section("Profile") {
        PhoneProfileHeader("Budi Santoso", "@budi · joined 26 Jul 2026")
        PhoneSettingsGroup(
            label = "Details",
            rows = listOf(SettingsRow("Display name", Lucide.UserRound, onClick = {}, meta = "Budi Santoso"), SettingsRow("Username", Lucide.AtSign, onClick = {}, meta = "budi", mono = true)),
        )
        PhoneActivity(
            tiles = listOf(PhoneStatTile("Lifetime tokens", "412.3K", "since 26 Jul"), PhoneStatTile("Current streak", "4 days", "best is 9 — 5 to go")),
            total = "92.6K tokens in the last 13 weeks",
            weeks = GalleryWeeks,
            note = "Most active Tue",
        )
    }
}

private const val GALLERY_WEEKS = 13
private const val GALLERY_DAYS = 7
private const val GALLERY_TODAY = 3 // Thursday: the days after it are blank
private const val GALLERY_WEEKDAYS = 5 // weekends stay unshaded
private const val GALLERY_WEEK_STEP = 3
private const val GALLERY_DAY_STEP = 5

/** Thirteen weeks ending on a Thursday, shaded in a fixed pattern (the gallery has no real activity to read). */
private val GalleryWeeks: List<List<HeatDay?>> = List(GALLERY_WEEKS) { week ->
    List(GALLERY_DAYS) { day ->
        val level = if (day >= GALLERY_WEEKDAYS) 0 else (week * GALLERY_WEEK_STEP + day * GALLERY_DAY_STEP) % (HEAT_LEVELS + 1)
        if (week == GALLERY_WEEKS - 1 && day > GALLERY_TODAY) null else HeatDay("", 0, level)
    }
}
