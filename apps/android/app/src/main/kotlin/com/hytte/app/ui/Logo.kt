package com.hytte.app.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

const val CABIN_SIZE = 512f

val Cabin = drawing(
    "M120 96a16 16 0 0 1 16-16h48a16 16 0 0 1 16 16v103l40-33a25 25 0 0 1 32 0l109 90a30 30 0 0 1 11 23v137" +
        "a16 16 0 0 1-16 16h-48a16 16 0 0 1-16-16V298l-56-46-56 46v118a16 16 0 0 1-16 16h-48a16 16 0 0 1-16-16z",
)

fun drawing(path: String) = PathParser().parsePathString(path).toPath()

@Composable
fun LogoMark(modifier: Modifier = Modifier) {
    val palette = LocalPalette.current
    Canvas(modifier.size(36.dp)) {
        scale(size.width / CABIN_SIZE, Offset.Zero) {
            drawRoundRect(palette.accent, size = Size(CABIN_SIZE, CABIN_SIZE), cornerRadius = CornerRadius(116f))
            drawPath(Cabin, palette.onAccent)
            drawCircle(palette.window, 46f, Offset(256f, 380f))
        }
    }
}

@Composable
fun Logo(modifier: Modifier = Modifier) = Row(
    modifier,
    Arrangement.spacedBy(10.dp),
    Alignment.CenterVertically,
) {
    LogoMark()
    Text("hytte", Modifier.padding(bottom = 4.dp), style = poster(36.sp))
}
