package com.hytte.app.ui

import androidx.compose.foundation.layout.Spacer
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.withTransform
import java.time.Month
import kotlin.math.max
import kotlin.math.min

private const val WIDTH = 1400f
private const val HEIGHT = 230f
private const val NARROW_WIDTH = 460f
private const val NARROW_END = 1128f
private const val SKY = 216f
private const val CABIN_SCALE = 0.19f
private const val CABIN_END = 1074f
private const val GLOW = 340f
private const val SEED = 80L
private val CabinAt = Offset(966f, 125f)
private val GlowAt = Offset(256f, 360f)

private val FarHills =
    drawing("M430 230L560 160l40 14 58-86 98 76 66-36 120-74 134 96 72-34 252 130v-16z")
private val Peaks =
    drawing("M658 88l34 26-16 3-13-9-14 13-18-7zM942 54l42 30-18 4-15-10-17 14-22-10z")
private val MiddleHills =
    drawing("M330 230c120-34 200-52 290-46 110 6 160-36 260-28 150 10 250-34 520-8v82z")
private val NearHill =
    drawing("M0 206c180-14 330 10 520 4 190-7 300-16 470-8 160 8 270-10 410-3v31H0z")
private val Door = drawing("M200 432V300l56-46 56 46v132z")

private class Season(val zenith: Float, val horizon: Float, val hills: Float, val sun: Float, val snow: Boolean = false)

private fun seasonOf(month: Month) = when (month) {
    Month.JANUARY -> Season(238f, 340f, 245f, 118f, snow = true)
    Month.FEBRUARY -> Season(232f, 20f, 235f, 104f, snow = true)
    Month.MARCH -> Season(225f, 55f, 205f, 88f, snow = true)
    Month.APRIL -> Season(222f, 95f, 150f, 72f)
    Month.MAY -> Season(228f, 105f, 140f, 56f)
    Month.JUNE -> Season(232f, 90f, 146f, 44f)
    Month.JULY -> Season(236f, 75f, 150f, 48f)
    Month.AUGUST -> Season(242f, 62f, 118f, 62f)
    Month.SEPTEMBER -> Season(248f, 50f, 75f, 82f)
    Month.OCTOBER -> Season(255f, 42f, 48f, 100f)
    Month.NOVEMBER -> Season(262f, 25f, 300f, 116f, snow = true)
    Month.DECEMBER -> Season(258f, 30f, 262f, 122f, snow = true)
}

private class Colors(palette: Palette, season: Season) {
    val zenith = palette.pick(oklch(0.8f, 0.085f, season.zenith), oklch(0.2f, 0.055f, season.zenith))
    val horizon = palette.pick(oklch(0.93f, 0.075f, season.horizon), oklch(0.5f, 0.12f, season.horizon))
    val far = palette.pick(oklch(0.8f, 0.06f, season.hills), oklch(0.33f, 0.06f, season.hills))
    val middle = palette.pick(oklch(0.7f, 0.075f, season.hills), oklch(0.265f, 0.05f, season.hills))
    val peak = palette.pick(oklch(0.97f, 0.012f, 240f), oklch(0.62f, 0.04f, season.hills))
    val sun = palette.pick(oklch(0.95f, 0.12f, 88f), oklch(0.94f, 0.045f, 88f))
    val cabin = palette.pick(oklch(0.52f, 0.19f, 31f), oklch(0.5f, 0.16f, 33f))
    val lamp = oklch(0.86f, 0.16f, 84f)
    val flake = palette.pick(Color.White.copy(alpha = 0.7f), Color(0x8CEBF0FF))
    val star = Color.White.copy(alpha = 0.6f)
    private val treeHue = palette.pick(light = season.pick(218f, 152f), night = season.pick(263f, 202f))
    val nearTree = palette.pick(oklch(0.45f, 0.07f, treeHue), oklch(0.15f, 0.03f, treeHue))
    val farTree = palette.pick(oklch(0.56f, 0.07f, treeHue), oklch(0.2f, 0.035f, treeHue))
}

private fun Season.pick(snowy: Float, green: Float) = if (snow) snowy else green

private class Spot(val at: Offset, val size: Float)

private class Tree(spot: Spot, val near: Boolean) {
    val x = spot.at.x
    val shape = spruce(spot)
}

private object Scenery {
    private var state = SEED

    val trees = List(21) { index ->
        val at = Offset(690f + index * 34 + random(0f, 22f), 199f + random(0f, 6f))
        Tree(Spot(at, random(9f, 22f)), random(0f, 1f) > 0.5f)
    }.filter { it.x !in 950f..CABIN_END }
    val snowflakes = spots(46, 190f, 1f, 2.8f)
    val stars = spots(34, 90f, 0.5f, 1.5f)

    private fun spots(count: Int, depth: Float, smallest: Float, largest: Float) =
        List(count) { Spot(Offset(random(0f, WIDTH), random(0f, depth)), random(smallest, largest)) }

    private fun random(from: Float, to: Float): Float {
        state = state * 16_807 % Int.MAX_VALUE
        return from + state.toFloat() / Int.MAX_VALUE * (to - from)
    }
}

private fun spruce(spot: Spot) = Path().apply {
    moveTo(spot.at.x, spot.at.y - spot.size * 2.7f)
    listOf(
        0.62f to 1.05f, -0.26f to 0f, 0.5f to 0.85f, -0.3f to 0f, 0.42f to 0.8f,
        -1.96f to 0f, 0.42f to -0.8f, -0.3f to 0f, 0.5f to -0.85f, -0.26f to 0f,
    ).forEach { (x, y) -> relativeLineTo(x * spot.size, y * spot.size) }
    close()
}

@Composable
fun Landscape(month: Month, modifier: Modifier = Modifier) {
    val palette = LocalPalette.current
    Spacer(
        modifier.clipToBounds().drawWithCache {
            val season = seasonOf(month)
            val colors = Colors(palette, season)
            val narrow = size.width < WideFrom.toPx()
            val scale = max(size.width / if (narrow) NARROW_WIDTH else WIDTH, size.height / HEIGHT)
            val end = if (narrow) NARROW_END else WIDTH
            onDrawBehind {
                withTransform({
                    translate(size.width - end * scale, size.height - HEIGHT * scale)
                    scale(scale, scale, Offset.Zero)
                }) { scene(palette, season, colors, narrow) }
            }
        },
    )
}

private fun DrawScope.scene(palette: Palette, season: Season, colors: Colors, narrow: Boolean) {
    drawRect(Brush.verticalGradient(listOf(colors.zenith, colors.horizon), 0f, SKY), size = Size(WIDTH, SKY))
    if (palette.dark) Scenery.stars.forEach { drawCircle(colors.star, it.size, it.at) }
    drawCircle(colors.sun, 30f, if (narrow) Offset(1066f, min(season.sun, 92f)) else Offset(830f, season.sun))
    drawPath(FarHills, colors.far)
    if (season.snow) drawPath(Peaks, colors.peak)
    drawPath(MiddleHills, colors.middle)
    Scenery.trees.filter { !narrow || it.x > CABIN_END }.forEach { drawPath(it.shape, if (it.near) colors.nearTree else colors.farTree) }
    withTransform({
        translate(CabinAt.x, CabinAt.y)
        scale(CABIN_SCALE, CABIN_SCALE, Offset.Zero)
    }) {
        if (palette.dark) {
            val glow = listOf(colors.lamp.copy(alpha = 0.5f), colors.lamp.copy(alpha = 0f))
            drawCircle(Brush.radialGradient(glow, GlowAt, GLOW), GLOW, GlowAt)
        }
        drawPath(Cabin, colors.cabin)
        drawPath(Door, colors.lamp)
    }
    drawPath(NearHill, palette.panel)
    if (season.snow) Scenery.snowflakes.forEach { drawCircle(colors.flake, it.size, it.at) }
}
