package com.hytte.app

import com.hytte.app.ui.OpenSidebar
import com.hytte.app.ui.Pages
import com.hytte.app.ui.Route
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PagesTest {
    @Test
    fun `going back from a page returns to the open sidebar`() {
        val pages = Pages()
        pages.open(OpenSidebar)
        pages.open(Route.Settings)
        assertFalse(pages.isSidebarOpen)
        assertEquals(Route.Settings, pages.current)

        pages.back()
        assertTrue(pages.isSidebarOpen)
        assertNull(pages.current)

        pages.back()
        assertFalse(pages.isSidebarOpen)
    }

    @Test
    fun `the page stays behind the sidebar`() {
        val pages = Pages(listOf(Route.Inbox))
        pages.open(OpenSidebar)
        assertTrue(pages.isSidebarOpen)
        assertEquals(Route.Inbox, pages.current)
    }
}
