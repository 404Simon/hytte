package com.hytte.app

import android.app.Application
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import com.hytte.app.client.CalendarView
import com.hytte.app.client.DefaultReminders
import com.hytte.app.client.Preferences
import com.hytte.app.ui.CalendarRow
import java.time.Duration
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowSystemClock

private const val NAME = "Concerts"

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36], application = Application::class)
class CalendarRowTest {
    @get:Rule
    val compose = createComposeRule()

    private var isShown by mutableStateOf(true)
    private val toggledOnly = mutableListOf<Boolean>()

    @Before
    fun show() = compose.setContent {
        CalendarRow(calendar(isShown), Modifier, show = { isShown = it }, toggleOnly = { toggledOnly += it })
    }

    @Test
    fun `a tap hides the calendar at once`() {
        tap()
        assertEquals(false, isShown)
        assertEquals(emptyList<Boolean>(), toggledOnly)
    }

    @Test
    fun `a double tap asks for only this calendar`() {
        tap()
        tap()
        assertEquals(listOf(true), toggledOnly)
    }

    @Test
    fun `two slow taps hide and show the calendar`() {
        tap()
        ShadowSystemClock.advanceBy(Duration.ofSeconds(1))
        tap()
        assertEquals(true, isShown)
        assertEquals(emptyList<Boolean>(), toggledOnly)
    }

    @Test
    fun `two double taps in a row toggle twice`() {
        repeat(4) { tap() }
        assertEquals(2, toggledOnly.size)
    }

    private fun tap() {
        compose.onNodeWithText(NAME).performClick()
        compose.waitForIdle()
    }
}

private fun calendar(isShown: Boolean) = CalendarView(
    id = NAME,
    name = NAME,
    color = "#3366cc",
    sharedColor = "#3366cc",
    preferences = Preferences(color = null, reminders = DefaultReminders(allDay = emptyList(), timed = emptyList())),
    isListed = true,
    isShown = isShown,
    takesEvents = true,
    access = null,
)
