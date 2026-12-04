package ai.nomi.designsystem.navigation

import ai.nomi.designsystem.icon.NomiGlyph
import ai.nomi.designsystem.icon.NomiIcons
import ai.nomi.designsystem.resources.Res
import ai.nomi.designsystem.resources.feature_billing
import ai.nomi.designsystem.resources.feature_billing_about
import ai.nomi.designsystem.resources.feature_chats
import ai.nomi.designsystem.resources.feature_chats_about
import ai.nomi.designsystem.resources.feature_connections
import ai.nomi.designsystem.resources.feature_connections_about
import ai.nomi.designsystem.resources.feature_crew
import ai.nomi.designsystem.resources.feature_crew_about
import ai.nomi.designsystem.resources.feature_home
import ai.nomi.designsystem.resources.feature_home_about
import ai.nomi.designsystem.resources.feature_memory
import ai.nomi.designsystem.resources.feature_memory_about
import ai.nomi.designsystem.resources.feature_models
import ai.nomi.designsystem.resources.feature_models_about
import ai.nomi.designsystem.resources.feature_money
import ai.nomi.designsystem.resources.feature_money_about
import ai.nomi.designsystem.resources.feature_notifications
import ai.nomi.designsystem.resources.feature_notifications_about
import ai.nomi.designsystem.resources.feature_preferences
import ai.nomi.designsystem.resources.feature_preferences_about
import ai.nomi.designsystem.resources.feature_profile
import ai.nomi.designsystem.resources.feature_profile_about
import ai.nomi.designsystem.resources.feature_projects
import ai.nomi.designsystem.resources.feature_projects_about
import ai.nomi.designsystem.resources.feature_reminders
import ai.nomi.designsystem.resources.feature_reminders_about
import ai.nomi.designsystem.resources.feature_showcase
import ai.nomi.designsystem.resources.feature_showcase_about
import ai.nomi.designsystem.resources.section_account
import ai.nomi.designsystem.resources.section_crew
import ai.nomi.designsystem.resources.section_life
import ai.nomi.designsystem.resources.section_main
import org.jetbrains.compose.resources.StringResource

data class NomiFeature(
    val id: String,
    val label: StringResource,
    val description: StringResource,
    val glyph: NomiGlyph,
    val isPermanent: Boolean = false,
)

object NomiFeatures {
    val PermanentIds = listOf("home", "chats", "projects")
    val PinnableIds = listOf("money", "reminders", "memory", "notifications", "crew", "connections", "models", "billing", "showcase")
    val DefaultPins = listOf("money", "reminders", "memory", "notifications")

    val All: Map<String, NomiFeature> = mapOf(
        "home" to NomiFeature("home", Res.string.feature_home, Res.string.feature_home_about, NomiIcons.Home, isPermanent = true),
        "chats" to NomiFeature("chats", Res.string.feature_chats, Res.string.feature_chats_about, NomiIcons.Chat, isPermanent = true),
        "projects" to NomiFeature("projects", Res.string.feature_projects, Res.string.feature_projects_about, NomiIcons.Folder, isPermanent = true),
        "showcase" to NomiFeature("showcase", Res.string.feature_showcase, Res.string.feature_showcase_about, NomiIcons.Sparkle),
        "money" to NomiFeature("money", Res.string.feature_money, Res.string.feature_money_about, NomiIcons.Wallet),
        "reminders" to NomiFeature("reminders", Res.string.feature_reminders, Res.string.feature_reminders_about, NomiIcons.Clock),
        "memory" to NomiFeature("memory", Res.string.feature_memory, Res.string.feature_memory_about, NomiIcons.Memory),
        "notifications" to NomiFeature("notifications", Res.string.feature_notifications, Res.string.feature_notifications_about, NomiIcons.Bell),
        "crew" to NomiFeature("crew", Res.string.feature_crew, Res.string.feature_crew_about, NomiIcons.Person),
        "connections" to NomiFeature("connections", Res.string.feature_connections, Res.string.feature_connections_about, NomiIcons.Link),
        "models" to NomiFeature("models", Res.string.feature_models, Res.string.feature_models_about, NomiIcons.Sparkle),
        "billing" to NomiFeature("billing", Res.string.feature_billing, Res.string.feature_billing_about, NomiIcons.Card),
        "preferences" to NomiFeature("preferences", Res.string.feature_preferences, Res.string.feature_preferences_about, NomiIcons.Settings),
        "profile" to NomiFeature("profile", Res.string.feature_profile, Res.string.feature_profile_about, NomiIcons.Person),
    )

    data class Section(val title: StringResource, val ids: List<String>)

    val Sections = listOf(
        Section(Res.string.section_main, listOf("home", "chats", "projects", "showcase")),
        Section(Res.string.section_life, listOf("money", "reminders", "memory", "notifications")),
        Section(Res.string.section_crew, listOf("crew", "connections", "models")),
        Section(Res.string.section_account, listOf("billing", "preferences", "profile")),
    )
}
