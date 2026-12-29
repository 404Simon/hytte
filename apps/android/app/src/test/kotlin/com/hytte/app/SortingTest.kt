package com.hytte.app

import com.hytte.app.ui.Sorting
import org.junit.Assert.assertEquals
import org.junit.Test

class SortingTest {
    private val sorting = Sorting(listOf("home", "work", "band"), 10f, mapOf("home" to 100, "work" to 40, "band" to 40))

    private fun drag(id: String, offset: Float) {
        sorting.lift(id)
        sorting.offset = offset
    }

    @Test
    fun `an item passes its neighbor once it covers half of it`() {
        drag("home", 24f)
        assertEquals(0, sorting.target)

        drag("home", 25f)
        assertEquals(1, sorting.target)
    }

    @Test
    fun `passed items make room for the dragged one`() {
        drag("home", 60f)

        assertEquals(-110f, sorting.shiftOf("work"))
        assertEquals(0f, sorting.shiftOf("band"))
        assertEquals(50f, sorting.landing)
    }

    @Test
    fun `an item dragged past the start stays in the list and becomes the first`() {
        drag("band", -900f)
        assertEquals(-160f, sorting.travel)
        assertEquals(-160f, sorting.landing)

        sorting.drop()

        assertEquals(listOf("band", "home", "work"), sorting.order)
        assertEquals(0f, sorting.shiftOf("home"))
    }

    @Test
    fun `a move that was not kept returns to the listed order`() {
        sorting.place("band", 0)
        sorting.follow()

        assertEquals(listOf("home", "work", "band"), sorting.order)
    }
}
