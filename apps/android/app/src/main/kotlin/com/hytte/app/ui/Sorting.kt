package com.hytte.app.ui

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

@Stable
class Sorting<Id : Any>(private val listed: List<Id>, private val spacing: Float, private val heights: Map<Id, Int>) {
    private var placed by mutableStateOf<List<Id>?>(null)
    val order get() = placed ?: listed

    var dragged by mutableStateOf<Id?>(null)
        private set
    var offset by mutableFloatStateOf(0f)

    val target: Int
        get() {
            val from = order.indexOf(dragged)
            val neighbors = if (offset > 0) from + 1..order.lastIndex else from - 1 downTo 0
            var rest = if (offset > 0) offset else -offset
            var target = from
            for (index in neighbors) {
                val step = stepOver(order[index])
                if (rest < step / 2) break
                rest -= step
                target = index
            }
            return target
        }

    val travel get() = offset.coerceIn(distanceTo(0), distanceTo(order.lastIndex))

    val landing get() = distanceTo(target)

    fun shiftOf(id: Id): Float {
        val dragged = dragged ?: return 0f
        val from = order.indexOf(dragged)
        return when (order.indexOf(id)) {
            in from + 1..target -> -stepOver(dragged)
            in target..<from -> stepOver(dragged)
            else -> 0f
        }
    }

    fun lift(id: Id) {
        offset = 0f
        dragged = id
    }

    fun drop() {
        val id = dragged ?: return
        place(id, target)
        dragged = null
        offset = 0f
    }

    fun place(id: Id, position: Int) {
        placed = (order - id).toMutableList().apply { add(position, id) }
    }

    fun follow() {
        placed = null
    }

    private fun distanceTo(position: Int): Float {
        val from = order.indexOf(dragged)
        return if (position > from) heightOf(order.subList(from + 1, position + 1))
        else -heightOf(order.subList(position, from))
    }

    private fun heightOf(ids: List<Id>) = ids.fold(0f) { sum, id -> sum + stepOver(id) }

    private fun stepOver(id: Id) = heights.getOrDefault(id, 0) + spacing
}
