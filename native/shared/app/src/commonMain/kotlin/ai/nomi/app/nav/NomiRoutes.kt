package ai.nomi.app.nav

import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

private const val SCHEME_SEPARATOR = "://"

/** Web links carry a host before the path; the app's own scheme (`nomi://chat/abc`) starts the path right away. */
private val WEB_SCHEMES = setOf("http", "https")
private const val PATH_SEPARATOR = '/'
private const val SEGMENT_CHAT = "chat"
private const val SEGMENT_PROJECTS = "projects"
private const val SEGMENT_NOTIFICATIONS = "notifications"
private const val SEGMENT_MONEY = "money"
private const val SEGMENT_REMINDERS = "reminders"
private const val SEGMENT_MEMORY = "memory"
private const val SEGMENT_CONNECTIONS = "connections"
private const val SEGMENT_SETTINGS = "settings"
private const val SEGMENT_DESIGN_SYSTEM = "design-system"
private const val CHAT_PATH_SEGMENTS = 2
private const val CHAT_ID_SEGMENT = 1
private const val PERCENT = '%'
private const val HEX_RADIX = 16
private const val ESCAPE_LENGTH = 3

/**
 * Percent-decodes a path segment as UTF-8 (`%2F` → `/`, `%C3%A9` → `é`). A `%` not followed by two hex digits is
 * kept as it is.
 */
internal fun String.decodePercent(): String {
    if (PERCENT !in this) return this
    val bytes = ArrayList<Byte>(length)
    var index = 0
    while (index < length) {
        val escaped = if (this[index] == PERCENT && index + ESCAPE_LENGTH <= length) {
            substring(index + 1, index + ESCAPE_LENGTH).toIntOrNull(HEX_RADIX)
        } else {
            null
        }
        if (escaped != null) {
            bytes += escaped.toByte()
            index += ESCAPE_LENGTH
        } else {
            this[index].toString().encodeToByteArray().forEach { bytes += it }
            index++
        }
    }
    return bytes.toByteArray().decodeToString()
}

/** Every screen the shell can show. Home is always the root of a signed-in back stack. */
@Serializable
sealed interface NomiRoute : NavKey {
    companion object {
        /**
         * Where an in-app link goes (island click, bubble tap, push tap): `/chat/{id}` → [Chat], `/notifications` →
         * [Notifications], any other path → [Home]. Accepts a bare path, a web URL or a `nomi://` link; ids are
         * percent-decoded. Null for an empty link.
         */
        fun fromLink(link: String): NomiRoute? {
            val trimmed = link.trim()
            if (trimmed.isEmpty()) return null
            val path = if (SCHEME_SEPARATOR in trimmed) {
                val scheme = trimmed.substringBefore(SCHEME_SEPARATOR).lowercase()
                val rest = trimmed.substringAfter(SCHEME_SEPARATOR)
                if (scheme in WEB_SCHEMES) rest.substringAfter(PATH_SEPARATOR, missingDelimiterValue = "") else rest
            } else {
                trimmed
            }
            // Split before decoding, so an encoded '/' inside an id stays part of the id.
            val segments = path.substringBefore('?').substringBefore('#').split(PATH_SEPARATOR).filter { it.isNotEmpty() }
            return when {
                segments.size == CHAT_PATH_SEGMENTS && segments.first() == SEGMENT_CHAT ->
                    Chat(segments[CHAT_ID_SEGMENT].decodePercent())
                segments.firstOrNull() == SEGMENT_PROJECTS -> Projects
                segments.firstOrNull() == SEGMENT_NOTIFICATIONS -> Notifications
                segments.firstOrNull() == SEGMENT_MONEY -> Money
                segments.firstOrNull() == SEGMENT_REMINDERS -> Reminders
                segments.firstOrNull() == SEGMENT_MEMORY -> Memory
                segments.firstOrNull() == SEGMENT_CONNECTIONS -> Connections
                segments.firstOrNull() == SEGMENT_DESIGN_SYSTEM -> DesignSystem
                segments.firstOrNull() == SEGMENT_SETTINGS -> Settings
                else -> Home
            }
        }
    }
}

@Serializable data object SignIn : NomiRoute

@Serializable data object Home : NomiRoute

@Serializable data object Chats : NomiRoute

/** A blank chat, whose first message makes the chat (`chat/new`). */
@Serializable data object NewChat : NomiRoute

@Serializable data class Chat(val sessionId: String) : NomiRoute

@Serializable data object Projects : NomiRoute

/** A project on a phone, full-screen inside the Projects tab (the web's phone `selected` branch); a wide window shows it as a sheet instead. */
@Serializable data class ProjectDetail(val projectId: String) : NomiRoute

@Serializable data object Money : NomiRoute

@Serializable data object Reminders : NomiRoute

@Serializable data object Memory : NomiRoute

@Serializable data object Notifications : NomiRoute

@Serializable data object Connections : NomiRoute

/** On desktop the one settings screen; on a phone it's the You tab. */
@Serializable data object Settings : NomiRoute

/** Today's native settings screen on a phone, pushed over You (its "General" row), until phase 4 redraws it. */
@Serializable data object GeneralSettings : NomiRoute

/** The person's Profile on a phone, pushed over You (its person card and Account › Profile row). */
@Serializable data object Profile : NomiRoute

@Serializable data object Models : NomiRoute

@Serializable data object Plan : NomiRoute

/** The design system's components, as on the web's /design-system sheets (from Settings › About). */
@Serializable data object DesignSystem : NomiRoute

/** The routes that sit directly on Home: choosing one resets the back stack to Home + it. */
val TopLevelRoutes: List<NomiRoute> = listOf(Home, Chats, Projects, Money, Reminders, Settings)

/** The phone tab bar's five tabs, in order (`tabs` in frontend-new's `(app)/+layout.svelte`). */
val PhoneTabs: List<NomiRoute> = listOf(Home, Chats, Projects, Notifications, Settings)

/** Reached from the You tab on a phone, so You stays the current tab while one is open. */
private val YouRoutes: Set<NomiRoute> = setOf(Settings, GeneralSettings, Profile, Models, Plan, Money, Reminders, Memory, Connections, DesignSystem)

/**
 * Whether the phone's tab bar is hidden over this back stack: a chat, a blank chat or an open project (its detail, or its chat) is a
 * screen inside a tab, with its own bar. The pages under You keep the five tabs, as on the web; one that opens a screen of its own says so
 * through [LocalPhoneInside]. The one place to add a route that hides it.
 */
val List<NomiRoute>.hidesTabBar: Boolean
    get() = lastOrNull().let { it is Chat || it is NewChat || it is ProjectDetail }

/** Whether the in-app companion bubble is hidden: on a chat or a blank chat only. */
val List<NomiRoute>.hidesBubble: Boolean
    get() = lastOrNull().let { it is Chat || it is NewChat }

/** The phone tab this back stack is on: the route right above Home, folding the You pages into You. */
val List<NomiRoute>.currentPhoneTab: NomiRoute
    get() = getOrNull(1)?.let { if (it in PhoneTabs) it else if (it in YouRoutes) Settings else null } ?: Home

/** The full list of destinations shown in the wide-window sidebar and mobile drawer. */
val SidebarRoutes: List<NomiRoute> = listOf(Home, Chats, Projects, Money, Reminders, Memory, Notifications, Connections, Settings)


