package com.hytte.app.ui

import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animate
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectDragGesturesAfterLongPress
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import com.hytte.app.R
import com.hytte.app.client.Hytte
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.launch

private const val SCROLL_SHARE = 0.15f
private val EdgeHeight = 56.dp
private val LiftedShape = RoundedCornerShape(16.dp)
private val LiftedShadow = 12.dp
private val Shift = spring<Float>(Spring.DampingRatioNoBouncy, Spring.StiffnessMediumLow)

class ScrollEdges(private val scroll: ScrollState) {
    private var bounds = Rect.Zero
    var pointer: Float? = null
    val viewport = Modifier.onGloballyPositioned { bounds = it.boundsInRoot() }

    fun scrollBy(edge: Float): Float {
        val pointer = pointer ?: return 0f
        val above = (bounds.top + edge - pointer).coerceIn(0f, edge)
        val below = (pointer - bounds.bottom + edge).coerceIn(0f, edge)
        return scroll.dispatchRawDelta((below - above) * SCROLL_SHARE)
    }
}

@Composable
fun <T, Id : Any> SortableColumn(
    items: List<T>,
    idOf: (T) -> Id,
    edges: ScrollEdges,
    spacing: Dp = 0.dp,
    place: suspend Hytte.(Id, Int) -> Unit,
    row: @Composable (item: T, handle: Modifier) -> Unit,
) {
    val notices = LocalNotices.current
    val haptics = LocalHapticFeedback.current
    val density = LocalDensity.current
    val heights = remember { mutableStateMapOf<Id, Int>() }
    val ids = items.map(idOf)
    val sorting = remember(ids) { Sorting(ids, with(density) { spacing.toPx() }, heights) }
    val byId = items.associateBy(idOf)

    fun save(id: Id) {
        val position = sorting.order.indexOf(id)
        if (position == ids.indexOf(id)) return
        notices.attempt({
            try {
                place(id, position)
            } finally {
                sorting.follow()
            }
        })
    }

    LaunchedEffect(sorting, sorting.dragged) {
        if (sorting.dragged == null) return@LaunchedEffect
        launch {
            snapshotFlow { sorting.target }.drop(1).collect {
                if (sorting.dragged != null) haptics.performHapticFeedback(HapticFeedbackType.SegmentTick)
            }
        }
        val edge = with(density) { EdgeHeight.toPx() }
        while (sorting.dragged != null) withFrameNanos { sorting.offset += edges.scrollBy(edge) }
    }
    Column(verticalArrangement = Arrangement.spacedBy(spacing)) {
        sorting.order.forEach { id ->
            key(id) {
                Box(Modifier.onSizeChanged { heights[id] = it.height }.movedBy(sorting, id)) {
                    row(byId.getValue(id), Modifier.sortedBy(sorting, id, edges, ::save))
                }
            }
        }
    }
}

@Composable
private fun <Id : Any> Modifier.movedBy(sorting: Sorting<Id>, id: Id): Modifier {
    val isDragged = sorting.dragged == id
    val shift by animateFloatAsState(sorting.shiftOf(id), Shift, label = "shift")
    val lift by animateFloatAsState(if (isDragged) 1f else 0f, Shift, label = "lift")
    val moved = zIndex(if (isDragged) 1f else 0f).graphicsLayer {
        translationY = when (sorting.dragged) {
            null -> 0f
            id -> sorting.travel
            else -> shift
        }
        shape = LiftedShape
        shadowElevation = LiftedShadow.toPx() * lift
    }
    return if (isDragged) moved.background(LocalPalette.current.raised, LiftedShape) else moved
}

@Composable
private fun <Id : Any> Modifier.sortedBy(
    sorting: Sorting<Id>,
    id: Id,
    edges: ScrollEdges,
    save: (Id) -> Unit,
): Modifier {
    val scope = rememberCoroutineScope()
    val haptics = LocalHapticFeedback.current
    val currentSave by rememberUpdatedState(save)
    val position = sorting.order.indexOf(id)
    val up = stringResource(R.string.sidebar_moveUp)
    val down = stringResource(R.string.sidebar_moveDown)
    var coordinates by remember { mutableStateOf<LayoutCoordinates?>(null) }

    fun moveTo(target: Int): Boolean {
        sorting.place(id, target)
        save(id)
        return true
    }

    fun settle() {
        if (sorting.dragged != id || edges.pointer == null) return
        edges.pointer = null
        scope.launch {
            animate(sorting.travel, sorting.landing, animationSpec = Shift) { offset, _ -> sorting.offset = offset }
            sorting.drop()
            currentSave(id)
        }
    }

    return semantics {
        customActions = listOfNotNull(
            CustomAccessibilityAction(up) { moveTo(position - 1) }.takeIf { position > 0 },
            CustomAccessibilityAction(down) { moveTo(position + 1) }.takeIf { position < sorting.order.lastIndex },
        )
    }.onGloballyPositioned { coordinates = it }.pointerInput(sorting, id) {
        detectDragGesturesAfterLongPress(
            onDragStart = { at ->
                if (sorting.dragged != null || edges.pointer != null) return@detectDragGesturesAfterLongPress
                edges.pointer = coordinates?.localToRoot(at)?.y ?: return@detectDragGesturesAfterLongPress
                haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                sorting.lift(id)
            },
            onDragEnd = ::settle,
            onDragCancel = ::settle,
        ) { change, moved ->
            change.consume()
            val pointer = edges.pointer
            if (sorting.dragged != id || pointer == null) return@detectDragGesturesAfterLongPress
            edges.pointer = pointer + moved.y
            sorting.offset += moved.y
        }
    }
}
