package com.hytte.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.composables.icons.lucide.Lucide
import com.composables.icons.lucide.Repeat
import com.hytte.app.R
import com.hytte.app.client.Tile

private val Shape = RoundedCornerShape(17.dp)

@Composable
fun tonesOf(tile: Tile): Tones {
    val palette = LocalPalette.current
    val isPast = tile.end <= LocalNow.current
    return remember(palette, tile.color, isPast) {
        tones(palette, tile.color).let { if (isPast) it.faded(palette) else it }
    }
}

@Composable
fun TileCard(tile: Tile, onClick: () -> Unit) = TileRow(tile, onClick) { tones ->
    Text(if (tile.isRibbon) tile.times else time(tile.start), color = tones.ink, style = Strong)
    if (!tile.isRibbon) Text(time(tile.end), color = tones.soft, style = SmallStrong)
}

@Composable
fun DatedTileCard(tile: Tile, onClick: () -> Unit) = TileRow(tile, onClick) { tones ->
    val format = LocalDayFormat.current
    val isThisYear = tile.firstDay.year == LocalNow.current.year
    val time = if (tile.isAllDay) stringResource(R.string.calendar_allDay) else time(tile.start)
    Text(if (isThisYear) format.shortDay(tile.firstDay) else format.date(tile.firstDay), color = tones.ink, style = Strong)
    Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
        if (tile.repeats) Icon(Lucide.Repeat, null, Modifier.size(14.dp), tones.soft)
        Text(time, color = tones.soft, style = SmallStrong)
    }
}

@Composable
private fun TileRow(tile: Tile, onClick: () -> Unit, whenContent: @Composable ColumnScope.(Tones) -> Unit) {
    val tones = tonesOf(tile)
    Row(
        Modifier.fillMaxWidth().clip(Shape).background(tones.slab).clickable(onClick = onClick)
            .padding(16.dp, 12.dp),
        Arrangement.spacedBy(12.dp),
        Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(tile.title, color = tones.ink, style = poster(26.sp))
            Text(tile.place, color = tones.soft, style = SmallStrong, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        Column(horizontalAlignment = Alignment.End) { whenContent(tones) }
    }
}
