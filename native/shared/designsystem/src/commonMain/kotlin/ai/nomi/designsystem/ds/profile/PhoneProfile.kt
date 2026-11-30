package ai.nomi.designsystem.ds.profile

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.dsOutline
import ai.nomi.designsystem.ds.settings.initialsOf
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

// The phone Profile's person (frontend-new `ds/profile/PhoneProfileHeader.svelte`), in dp (1 Tailwind unit = 4). Native has no image loader and no
// image picker, so the picture is always the initials and there is no Change photo button. The activity (`PhoneActivity`) is left out: the
// native profile carries no activity or stats.

const val PHONE_PROFILE_AVATAR_TAG = "phone-profile-avatar"

private const val FILL = 1f

// Inset [4,20,18,20], 14 between the picture and the words, the picture 72, the words 4 apart.
private val HeaderSide = 20.dp
private val HeaderTop = 4.dp
private val HeaderBottom = 18.dp
private val HeaderGap = 14.dp
private val HeaderAvatar = 72.dp
private val HeaderLines = 4.dp

/**
 * The person at the top of Profile: the picture round at 72 (the initials at 22 / 500 on surface-2, over a border), 14 from the [name]
 * at 22 / 600 as the page's title, and the mono [line] under it (the username and when they joined). Both ellipsize on one line.
 */
@Composable
fun PhoneProfileHeader(name: String, line: String, modifier: Modifier = Modifier) {
    Row(
        modifier.fillMaxWidth().padding(start = HeaderSide, end = HeaderSide, top = HeaderTop, bottom = HeaderBottom),
        horizontalArrangement = Arrangement.spacedBy(HeaderGap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier.testTag(PHONE_PROFILE_AVATAR_TAG).size(HeaderAvatar).clip(DsShapes.full).background(Ds.surface2).dsOutline(Ds.border, DsShapes.full),
            contentAlignment = Alignment.Center,
        ) {
            DsText(initialsOf(name), Ds.phoneDisplay, Ds.text, weight = FontWeight.Medium)
        }
        Column(Modifier.weight(FILL), verticalArrangement = Arrangement.spacedBy(HeaderLines)) {
            DsText(name, Ds.phoneDisplay, Ds.text, Modifier.semantics { heading() }, singleLine = true)
            DsText(line, Ds.label.copy(fontFamily = Ds.mono.fontFamily), Ds.text3, singleLine = true)
        }
    }
}
