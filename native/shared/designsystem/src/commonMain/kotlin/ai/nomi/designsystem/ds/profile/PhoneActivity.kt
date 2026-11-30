package ai.nomi.designsystem.ds.profile

import ai.nomi.designsystem.ds.Ds
import ai.nomi.designsystem.ds.DsShapes
import ai.nomi.designsystem.ds.DsText
import ai.nomi.designsystem.ds.dsOutline
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

// The phone Profile's activity (frontend-new `ds/profile/PhoneActivity.svelte`, with `ds/settings/PhoneStatGrid.svelte` for its numbers), in dp
// (1 Tailwind unit = 4): two numbers side by side, then the last 13 weeks as a card, the total over the weeks and the busiest day under them. A
// phone shows a quarter, not a year: a year at this width is too small to read.

const val PHONE_STAT_TILE_TAG = "phone-stat-tile"
const val PHONE_ACTIVITY_WEEK_TAG = "phone-activity-week"
const val PHONE_ACTIVITY_DAY_TAG = "phone-activity-day"
const val PHONE_ACTIVITY_NOTE_TAG = "phone-activity-note"

/** A number on the phone Profile: what it is, the figure, and a note under it. */
data class PhoneStatTile(val label: String, val value: String, val note: String)

/** One day of the heatmap: its date (`YYYY-MM-DD`), its tokens, and its shade from 0 (none) to [HEAT_LEVELS]. */
data class HeatDay(val date: String, val tokens: Long, val level: Int)

/** The shades above none: heat-1 to heat-4. */
const val HEAT_LEVELS = 4

private const val FILL = 1f
private const val TILES_PER_ROW = 2

// The stack 14 apart; the numbers two to a row, 10 apart, each 14 in and 4 between its lines.
private val ActivityGap = 14.dp
private val TileGap = 10.dp
private val TilePad = 14.dp
private val TileLines = 4.dp

// The card 14 in, 10 between the total, the weeks and the note; the weeks 4 apart, the days 18 high and 4 apart.
private val CardPad = 14.dp
private val CardGap = 10.dp
private val CellGap = 4.dp
private val CellHeight = 18.dp

/** A day's shade by its [level]: surface-2 for none, then heat-1 to heat-4. */
@Composable
fun heatShade(level: Int): Color = when (level.coerceIn(0, HEAT_LEVELS)) {
    0 -> Ds.surface2
    1 -> Ds.heat1
    2 -> Ds.heat2
    3 -> Ds.heat3
    else -> Ds.heat4
}

/**
 * The person's activity on the phone Profile: the [tiles] two to a row (left out when there are none), then a card with the [total] at 14, the
 * [weeks] (Monday at the top, `null` for the days after today) filling the width, and the [note] (the busiest day) in mono under them.
 */
@Composable
fun PhoneActivity(tiles: List<PhoneStatTile>, total: String, weeks: List<List<HeatDay?>>, modifier: Modifier = Modifier, note: String? = null) {
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(ActivityGap)) {
        if (tiles.isNotEmpty()) PhoneStatGrid(tiles)
        Column(
            Modifier.fillMaxWidth().clip(DsShapes.xl).background(Ds.surface).dsOutline(Ds.border, DsShapes.xl).padding(CardPad),
            verticalArrangement = Arrangement.spacedBy(CardGap),
        ) {
            DsText(total, Ds.phoneSm, Ds.text)
            // One picture to a screen reader, named by the total; the days themselves are hidden.
            Row(Modifier.fillMaxWidth().clearAndSetSemantics { contentDescription = total }, horizontalArrangement = Arrangement.spacedBy(CellGap)) {
                weeks.forEach { week ->
                    Column(Modifier.weight(FILL).testTag(PHONE_ACTIVITY_WEEK_TAG), verticalArrangement = Arrangement.spacedBy(CellGap)) {
                        week.forEach { day ->
                            if (day != null) {
                                Box(Modifier.testTag(PHONE_ACTIVITY_DAY_TAG).fillMaxWidth().height(CellHeight).clip(DsShapes.xs2).background(heatShade(day.level)))
                            } else {
                                Box(Modifier.fillMaxWidth().height(CellHeight))
                            }
                        }
                    }
                }
            }
            if (note != null) DsText(note, Ds.label, Ds.text3, Modifier.testTag(PHONE_ACTIVITY_NOTE_TAG))
        }
    }
}

/** Numbers two to a row, 10 apart: what it is at 12, the figure at 20 in mono, its note in mono under it (wrapping, not cut). */
@Composable
fun PhoneStatGrid(tiles: List<PhoneStatTile>, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(TileGap)) {
        tiles.chunked(TILES_PER_ROW).forEach { row ->
            // A row is as tall as its tallest tile, like the web's grid.
            Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(TileGap)) {
                row.forEach { tile -> StatTile(tile, Modifier.weight(FILL).fillMaxHeight()) }
                repeat(TILES_PER_ROW - row.size) { Box(Modifier.weight(FILL)) }
            }
        }
    }
}

@Composable
private fun StatTile(tile: PhoneStatTile, modifier: Modifier) {
    Column(
        modifier.testTag(PHONE_STAT_TILE_TAG).clip(DsShapes.xl).background(Ds.surface).dsOutline(Ds.border, DsShapes.xl).padding(TilePad),
        verticalArrangement = Arrangement.spacedBy(TileLines),
    ) {
        DsText(tile.label, Ds.caption, Ds.text3)
        DsText(tile.value, Ds.heading.copy(fontFamily = Ds.mono.fontFamily), Ds.text, singleLine = true, weight = FontWeight.Normal)
        DsText(tile.note, Ds.label, Ds.text3)
    }
}
