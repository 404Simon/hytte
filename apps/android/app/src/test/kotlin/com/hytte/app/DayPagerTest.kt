package com.hytte.app

import android.app.Application
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.TouchInjectionScope
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performTouchInput
import com.hytte.app.ui.CalendarState
import com.hytte.app.ui.CalendarView
import com.hytte.app.ui.DayPager
import com.hytte.app.ui.MonthPaging
import com.hytte.app.ui.rememberDayPager
import java.time.LocalDate
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

private const val PAGER = "pager"
private const val FRAME_MILLIS = 16L
private val MARCH = LocalDate.of(2026, 3, 11)
private val APRIL = LocalDate.of(2026, 4, 1)
private val FEBRUARY = LocalDate.of(2026, 2, 1)

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [37], application = Application::class, qualifiers = "w400dp-h800dp")
class DayPagerTest {
    @get:Rule
    val compose = createComposeRule()

    private val state = CalendarState(CalendarView.MONTH, MARCH, null)
    private val paging = MonthPaging(MARCH)
    private var settled = 0

    @Before
    fun show() = compose.setContent {
        val pager = rememberDayPager(state, paging)
        settled = pager.settledPage
        DayPager(pager, Modifier.testTag(PAGER)) { Box(Modifier.fillMaxSize()) }
    }

    @Test
    fun `a flick opens the next month`() {
        swipe { drag(share = -0.3f, frames = 5) }
        assertShows(APRIL)
    }

    @Test
    fun `a short flick opens the next month`() {
        swipe { drag(share = -0.1f, frames = 3) }
        assertShows(APRIL)
    }

    @Test
    fun `a flick to the right opens the month before`() {
        swipe { drag(share = 0.3f, frames = 5) }
        assertShows(FEBRUARY)
    }

    @Test
    fun `a slow drag over a quarter of the screen opens the next month`() {
        swipe { drag(share = -0.25f, frames = 60) }
        assertShows(APRIL)
    }

    @Test
    fun `a slow small drag stays on the month`() {
        swipe { drag(share = -0.15f, frames = 60) }
        assertShows(MARCH)
    }

    @Test
    fun `a drag pulled back stays on the month`() {
        swipe {
            drag(share = -0.6f, frames = 30)
            drag(share = 0.55f, frames = 60)
        }
        assertShows(MARCH)
    }

    @Test
    fun `quick flicks open one month each`() {
        repeat(3) {
            swipe { drag(share = -0.3f, frames = 5) }
            compose.mainClock.advanceTimeBy(10 * FRAME_MILLIS)
        }
        assertShows(LocalDate.of(2026, 6, 1))
    }

    @Test
    fun `a chosen day moves the pager to its month`() {
        val chosen = LocalDate.of(2026, 8, 20)
        compose.runOnIdle { state.day = chosen }
        assertShows(chosen)
    }

    private fun swipe(moves: TouchInjectionScope.() -> Unit) {
        compose.mainClock.autoAdvance = false
        val pager = compose.onNodeWithTag(PAGER)
        pager.performTouchInput { down(center) }
        pager.performTouchInput(moves)
        pager.performTouchInput { up() }
    }

    private fun TouchInjectionScope.drag(share: Float, frames: Int) =
        repeat(frames) { moveBy(Offset(width * share / frames, 0f), FRAME_MILLIS) }

    private fun assertShows(day: LocalDate) {
        compose.mainClock.autoAdvance = true
        compose.runOnIdle {
            assertEquals(day, state.day)
            assertEquals(paging.pageOf(day), settled)
        }
    }
}
