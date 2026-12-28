package com.hytte.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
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
fun TileCard(tile: Tile, modifier: Modifier = Modifier, onClick: () -> Unit) {
    val tones = tonesOf(tile)
    Row(
        modifier.fillMaxWidth().clip(Shape).background(tones.slab).clickable(onClick = onClick)
            .padding(16.dp, 12.dp),
        Arrangement.spacedBy(12.dp),
        Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(tile.title, color = tones.ink, style = poster(26.sp))
            Text(tile.place, color = tones.soft, style = SmallStrong, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        Column(horizontalAlignment = Alignment.End) {
            Text(if (tile.isRibbon) tile.times else time(tile.start), color = tones.ink, style = Strong)
            if (!tile.isRibbon) Text(time(tile.end), color = tones.soft, style = SmallStrong)
        }
    }
}
