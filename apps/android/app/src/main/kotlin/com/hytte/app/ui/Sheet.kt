package com.hytte.app.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.AnimatedVisibilityScope
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.core.MutableTransitionState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.slideInVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.DialogWindowProvider

private val Corner = 32.dp

private const val FADE_MILLIS = 120
private const val SLIDE_MILLIS = 180

@Composable
private fun Overlay(
    close: () -> Unit,
    alignment: Alignment = Alignment.Center,
    content: @Composable AnimatedVisibilityScope.() -> Unit,
) = Dialog(close, DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false)) {
    val window = (LocalView.current.parent as DialogWindowProvider).window
    SideEffect {
        window.setWindowAnimations(0)
        window.setDimAmount(0f)
    }
    val shown = remember { MutableTransitionState(false) }.apply { targetState = true }
    AnimatedVisibility(shown, enter = fadeIn(tween(FADE_MILLIS))) {
        Box(
            Modifier.fillMaxSize().background(LocalPalette.current.scrim)
                .pointerInput(close) { detectTapGestures { close() } },
            alignment,
        ) { content() }
    }
}

@Composable
fun Card(close: () -> Unit, content: @Composable ColumnScope.() -> Unit) = Overlay(close) {
    Column(
        Modifier.safeDrawingPadding().padding(16.dp).widthIn(max = 360.dp).clip(RoundedCornerShape(28.dp))
            .background(LocalPalette.current.popup).pointerInput(Unit) { detectTapGestures {} }
            .verticalScroll(rememberScrollState()).padding(16.dp),
        content = content,
    )
}

@Composable
fun Sheet(
    title: String,
    close: () -> Unit,
    footer: (@Composable RowScope.() -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    val wide = LocalWindowInfo.current.containerDpSize.width >= WideFrom
    val insets = WindowInsets.safeDrawing
    val bottom = Modifier.windowInsetsPadding(insets.only(WindowInsetsSides.Bottom))
    val shape = if (wide) RoundedCornerShape(Corner) else RoundedCornerShape(topStart = Corner, topEnd = Corner)
    val slide = if (wide) EnterTransition.None else slideInVertically(tween(SLIDE_MILLIS)) { it }
    Overlay(close, if (wide) Alignment.Center else Alignment.BottomCenter) {
        Column(
            Modifier.windowInsetsPadding(insets.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal))
                .padding(top = 24.dp)
                .then(if (wide) bottom.padding(bottom = 24.dp).widthIn(max = 448.dp) else Modifier)
                .animateEnterExit(slide)
                .fillMaxWidth().clip(shape).background(LocalPalette.current.popup)
                .pointerInput(Unit) { detectTapGestures {} }
                .then(if (wide) Modifier else bottom),
        ) {
            Column(
                Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState())
                    .padding(28.dp, 28.dp, 28.dp, if (footer == null) 28.dp else 12.dp),
                Arrangement.spacedBy(20.dp),
            ) {
                Text(title, Modifier.semantics { heading() }, style = poster(44.sp))
                content()
            }
            if (footer != null) {
                Row(
                    Modifier.padding(28.dp, 8.dp, 28.dp, if (wide) 28.dp else 16.dp),
                    Arrangement.spacedBy(12.dp),
                    content = footer,
                )
            }
        }
    }
}
