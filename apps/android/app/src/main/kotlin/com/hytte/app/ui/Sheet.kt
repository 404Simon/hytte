package com.hytte.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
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
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties

private val Corner = 32.dp
private val FullWindow = DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false)

@Composable
fun Sheet(
    title: String,
    close: () -> Unit,
    footer: (@Composable RowScope.() -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) = Dialog(close, FullWindow) {
    val wide = LocalWindowInfo.current.containerDpSize.width >= WideFrom
    Box(
        Modifier.fillMaxSize().background(LocalPalette.current.scrim)
            .clickable(remember { MutableInteractionSource() }, null, onClick = close)
            .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal))
            .padding(top = 24.dp),
        if (wide) Alignment.Center else Alignment.BottomCenter,
    ) {
        val bottom = WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom)
        val shape = if (wide) RoundedCornerShape(Corner) else RoundedCornerShape(topStart = Corner, topEnd = Corner)
        val frame = if (wide) Modifier.windowInsetsPadding(bottom).padding(bottom = 24.dp).widthIn(max = 448.dp) else Modifier
        Column(
            frame.fillMaxWidth().clip(shape).background(LocalPalette.current.popup)
                .pointerInput(Unit) { detectTapGestures {} }
                .then(if (wide) Modifier else Modifier.windowInsetsPadding(bottom)),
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
