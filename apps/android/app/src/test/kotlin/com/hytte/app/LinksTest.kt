package com.hytte.app

import com.hytte.app.ui.linksIn
import org.junit.Assert.assertEquals
import org.junit.Test

class LinksTest {
    @Test
    fun `links end before the punctuation`() {
        val notes = "Menu: https://example.org/menu. Map (http://example.org/map), bring cake"

        assertEquals(
            listOf("https://example.org/menu", "http://example.org/map"),
            linksIn(notes).map(notes::substring),
        )
    }
}
