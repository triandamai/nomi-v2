package ai.nomi.feature.chat

const val RATING_UP = "up"
const val RATING_DOWN = "down"

/** What went wrong with a reply (`DislikeFeedback.svelte`), in the web's two rows. */
enum class DislikeReason(val wire: String, val label: String) {
    Inaccurate("inaccurate", "Not accurate"),
    Ignored("ignored", "Didn't do what I asked"),
    WrongCrew("wrong_crew", "Wrong crew member"),
    TooLong("too_long", "Too long"),
    Outdated("outdated", "Out of date"),
    Unsafe("unsafe", "Unsafe or harmful"),
    Other("other", "Other"),
}

/** How a reply is asked for again (`RegenerateMenu.svelte`). */
enum class RegenerateStyle(val wire: String, val label: String) {
    Again("again", "Try again"),
    Shorter("shorter", "Shorter"),
    Longer("longer", "Longer"),
    List("list", "As a list"),
}

/** A thumbs-down's details, as the form sends them. */
data class Dislike(val reasons: List<DislikeReason>, val note: String, val includeChat: Boolean)

/**
 * Where the feedback on one reply stands, beyond its stored rating: the "what went wrong" form open after a
 * thumbs-down, then the thanks ([sentWithChat]: whether the whole chat went with it).
 */
data class ReplyFeedbackState(val dislikeOpen: Boolean = false, val sentWithChat: Boolean? = null, val sending: Boolean = false)

/** What a reply's actions do; the defaults do nothing (screenshots, read-only threads). */
class ReplyHandlers(
    val rate: (messageId: String, rating: String?) -> Unit = { _, _ -> },
    val sendDislike: (messageId: String, Dislike) -> Unit = { _, _ -> },
    val closeDislike: (messageId: String) -> Unit = {},
    val delete: (messageId: String) -> Unit = {},
    val regenerate: (messageId: String, RegenerateStyle) -> Unit = { _, _ -> },
    /** Shares a link to the reply; calls back true once the link went to the share sheet or clipboard. */
    val share: (messageId: String, done: (Boolean) -> Unit) -> Unit = { _, _ -> },
)
