package com.hytte.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.hytte.app.R
import kotlinx.coroutines.launch

private const val SIDEBAR_SHARE = 0.8f
private const val HALF_OPEN = 0.5f
private val MaxSidebarWidth = 320.dp
private val FlingSpeed = 400.dp
private val StageCorner = 32.dp
private val StageShadow = 24.dp
private val Settle = spring<Float>(Spring.DampingRatioNoBouncy, Spring.StiffnessMediumLow)

@Composable
fun SidebarStage(
    pages: Pages,
    covered: Dp = 0.dp,
    shape: Shape? = null,
    modifier: Modifier = Modifier,
    beneath: @Composable (Modifier) -> Unit = {},
    content: @Composable BoxScope.() -> Unit,
) {
    val isOpen = pages.isSidebarOpen
    val openness = remember { Animatable(if (isOpen) 1f else 0f) }
    val isVisible by remember { derivedStateOf { openness.value > 0f } }
    val width = minOf(LocalWindowInfo.current.containerDpSize.width * SIDEBAR_SHARE, MaxSidebarWidth)
    val distance = with(LocalDensity.current) { (width - covered).toPx() }
    val hidden = if (isOpen) Modifier.clearAndSetSemantics {} else Modifier

    LaunchedEffect(isOpen) { openness.animateTo(if (isOpen) 1f else 0f, Settle) }
    BackHandler(isOpen, pages::back)

    beneath(hidden)
    if (isOpen || isVisible) {
        val fade = if (covered > 0.dp) Modifier.graphicsLayer { alpha = openness.value } else Modifier
        Sidebar(pages, Modifier.width(width).fillMaxHeight().then(fade))
    }
    Box(
        modifier.fillMaxSize().graphicsLayer {
            translationX = openness.value * distance
            clip = shape != null || openness.value > 0f
            this.shape = shape ?: RoundedCornerShape(StageCorner * openness.value)
            shadowElevation = if (shape == null) StageShadow.toPx() * openness.value else 0f
        },
    ) {
        Box(Modifier.fillMaxSize().then(hidden), content = content)
        if (isOpen) CloseArea(openness, distance, pages::back)
    }
}

@Composable
private fun CloseArea(openness: Animatable<Float, *>, distance: Float, close: () -> Unit) {
    val scope = rememberCoroutineScope()
    val label = stringResource(R.string.sidebar_close)
    val fling = with(LocalDensity.current) { FlingSpeed.toPx() }
    val drag = rememberDraggableState { moved ->
        scope.launch { openness.snapTo((openness.value + moved / distance).coerceIn(0f, 1f)) }
    }
    Box(
        Modifier.fillMaxSize()
            .draggable(
                drag,
                Orientation.Horizontal,
                onDragStopped = { speed ->
                    val isClosing = speed < -fling || (speed < fling && openness.value < HALF_OPEN)
                    if (isClosing) close()
                    openness.animateTo(if (isClosing) 0f else 1f, Settle, speed / distance)
                },
            )
            .clickable(interactionSource = null, indication = null, role = Role.Button, onClick = close)
            .semantics { contentDescription = label },
    )
}
