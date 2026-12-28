package com.hytte.app.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.colorspace.ColorSpaces
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.text.ExperimentalTextApi
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.LineHeightStyle
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import androidx.core.graphics.toColorInt
import com.hytte.app.R
import com.hytte.app.client.Theme
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.min
import kotlin.math.sin

@OptIn(ExperimentalTextApi::class)
private fun variable(resource: Int, weight: FontWeight) =
    Font(resource, weight, variationSettings = FontVariation.Settings(FontVariation.weight(weight.weight)))

private val Figtree = FontFamily(
    listOf(FontWeight.Normal, FontWeight.Medium, FontWeight.SemiBold, FontWeight.Bold)
        .map { variable(R.font.figtree, it) },
)
private val Sofia = FontFamily(variable(R.font.sofiasansextracondensed, FontWeight.ExtraBold))

val Body = TextStyle(fontFamily = Figtree, fontSize = 16.sp, lineHeight = 24.sp, fontFeatureSettings = "tnum")
val Strong = Body.copy(fontWeight = FontWeight.SemiBold)
val Bold = Body.copy(fontWeight = FontWeight.Bold)
val Small = Body.copy(fontSize = 14.sp, lineHeight = 20.sp)
val SmallStrong = Small.copy(fontWeight = FontWeight.SemiBold)
val SmallBold = Small.copy(fontWeight = FontWeight.Bold)
val Tiny = Body.copy(fontSize = 12.sp, lineHeight = 16.sp, fontWeight = FontWeight.Medium)
val TinyStrong = Tiny.copy(fontWeight = FontWeight.SemiBold)

fun poster(size: TextUnit) = TextStyle(
    fontFamily = Sofia,
    fontWeight = FontWeight.ExtraBold,
    fontSize = size,
    lineHeight = 0.92.em,
    letterSpacing = (-0.005).em,
    lineHeightStyle = LineHeightStyle(LineHeightStyle.Alignment.Center, LineHeightStyle.Trim.None),
)

private val PickerTypography = Typography().run {
    copy(
        displayLarge = displayLarge.copy(fontFamily = Figtree),
        bodyLarge = Body,
    )
}

fun oklch(lightness: Float, chroma: Float, hue: Float): Color {
    val radians = Math.toRadians(hue.toDouble())
    val oklab = Color(
        lightness,
        chroma * cos(radians).toFloat(),
        chroma * sin(radians).toFloat(),
        colorSpace = ColorSpaces.Oklab,
    )
    return oklab.convert(ColorSpaces.Srgb)
}

@Immutable
class Palette(val dark: Boolean) {
    val panel = pick(oklch(0.992f, 0.002f, 240f), oklch(0.185f, 0.014f, 268f))
    val side = pick(oklch(0.945f, 0.007f, 245f), oklch(0.135f, 0.012f, 268f))
    val raised = pick(oklch(0.965f, 0.005f, 245f), oklch(0.235f, 0.016f, 268f))
    val hover = pick(oklch(0.93f, 0.009f, 245f), oklch(0.275f, 0.018f, 268f))
    val field = pick(raised, hover)
    val lifted = pick(oklch(0.895f, 0.012f, 245f), oklch(0.325f, 0.02f, 268f))
    val ink = pick(oklch(0.22f, 0.02f, 265f), oklch(0.965f, 0.006f, 70f))
    val soft = pick(oklch(0.47f, 0.02f, 260f), oklch(0.75f, 0.014f, 265f))
    val faint = pick(oklch(0.5f, 0.016f, 255f), oklch(0.68f, 0.016f, 265f))
    val accent = pick(oklch(0.55f, 0.19f, 31f), oklch(0.72f, 0.165f, 37f))
    val onAccent = pick(oklch(0.99f, 0.01f, 60f), oklch(0.2f, 0.05f, 35f))
    val accentText = pick(oklch(0.52f, 0.19f, 31f), oklch(0.77f, 0.145f, 40f))
    val window = pick(oklch(0.85f, 0.16f, 84f), oklch(0.97f, 0.06f, 88f))
    val popup = if (dark) raised else panel
    val scrim = pick(oklch(0.2f, 0.03f, 265f).copy(alpha = 0.4f), oklch(0.08f, 0.01f, 265f).copy(alpha = 0.6f))
    val danger = pick(oklch(0.48f, 0.17f, 12f), oklch(0.78f, 0.13f, 12f))

    fun <T> pick(light: T, night: T) = if (dark) night else light
}

@Immutable
data class Tones(val slab: Color, val ink: Color, val soft: Color, val bar: Color) {
    fun faded(palette: Palette) = copy(slab = lerp(palette.panel, slab, 0.45f), ink = soft)
}

fun tones(palette: Palette, color: String): Tones {
    val (_, a, b) = Color(color.toColorInt()).convert(ColorSpaces.Oklab)
    val chroma = hypot(a, b)
    val hue = Math.toDegrees(atan2(b, a).toDouble()).toFloat()
    fun tone(lightness: Float, most: Float) = oklch(lightness, min(chroma, most), hue)
    val bar = min(chroma * 1.2f, palette.barChroma)
    return if (palette.dark) {
        Tones(tone(0.42f, 0.115f), tone(0.965f, 0.02f), tone(0.85f, 0.05f), oklch(0.74f, bar, hue))
    } else {
        Tones(tone(0.87f, 0.09f), tone(0.3f, 0.09f), tone(0.42f, 0.09f), oklch(0.66f, bar, hue))
    }
}

private val Palette.barChroma get() = if (dark) 0.15f else 0.175f

val LocalPalette = staticCompositionLocalOf { Palette(dark = false) }

@Composable
fun isDark(theme: Theme) = when (theme) {
    Theme.SYSTEM -> isSystemInDarkTheme()
    Theme.LIGHT -> false
    Theme.DARK -> true
}

@Composable
fun HytteTheme(dark: Boolean, content: @Composable () -> Unit) {
    val palette = remember(dark) { Palette(dark) }
    val scheme = (if (dark) darkColorScheme() else lightColorScheme()).copy(
        primary = palette.accent,
        onPrimary = palette.onAccent,
        background = palette.panel,
        onBackground = palette.ink,
        surface = palette.panel,
        onSurface = palette.ink,
        onSurfaceVariant = palette.soft,
        surfaceTint = palette.popup,
        surfaceContainerHigh = palette.popup,
        surfaceContainerHighest = palette.hover,
        primaryContainer = palette.accent,
        onPrimaryContainer = palette.onAccent,
        outline = palette.faint,
        outlineVariant = palette.hover,
        error = palette.danger,
    )
    MaterialTheme(scheme, typography = PickerTypography) {
        CompositionLocalProvider(
            LocalPalette provides palette,
            LocalContentColor provides palette.ink,
            LocalTextStyle provides Body,
            content = content,
        )
    }
}
