package com.hytte.app

import com.hytte.app.client.Tile
import com.hytte.app.ui.CalendarState
import com.hytte.app.ui.CalendarView
import com.hytte.app.ui.MonthPaging
import com.hytte.app.ui.WeekPaging
import com.hytte.app.ui.firstIn
import com.hytte.app.ui.groupByDay
import com.hytte.app.ui.weeksOfMonth
import java.time.LocalDate
import org.junit.Assert.assertEquals
import org.junit.Test

private val TODAY = LocalDate.of(2026, 3, 11)

class DaysTest {
    @Test
    fun `a month shows every week it touches`() {
        assertEquals(4, weeksOfMonth(LocalDate.of(2027, 2, 1)))
        assertEquals(6, weeksOfMonth(LocalDate.of(2026, 3, 11)))
    }

    @Test
    fun `an event that began earlier is on the first day`() {
        val trip = tile("trip", LocalDate.of(2026, 3, 9), LocalDate.of(2026, 3, 13))
        val dinner = tile("dinner", LocalDate.of(2026, 3, 12))
        val lunch = tile("lunch", TODAY)

        val days = groupByDay(listOf(trip, dinner, lunch), TODAY)

        assertEquals(
            listOf(TODAY to listOf("trip", "lunch"), TODAY.plusDays(1) to listOf("dinner")),
            days.map { day -> day.day to day.tiles.map { it.title } },
        )
    }

    @Test
    fun `the current month opens on today and others on the first`() {
        assertEquals(TODAY, firstIn(LocalDate.of(2026, 3, 1), TODAY))
        assertEquals(LocalDate.of(2026, 4, 1), firstIn(LocalDate.of(2026, 4, 30), TODAY))
    }

    @Test
    fun `pages before and after today are whole weeks and months`() {
        val monday = LocalDate.of(2026, 3, 9)
        val weeks = WeekPaging(monday, 7)
        assertEquals(weeks.pageOf(TODAY), weeks.pageOf(LocalDate.of(2026, 3, 15)))
        assertEquals(monday.minusWeeks(1), weeks.firstOn(weeks.pageOf(LocalDate.of(2026, 3, 8))))

        val months = MonthPaging(TODAY)
        assertEquals(LocalDate.of(2026, 2, 1), months.firstOn(months.pageOf(LocalDate.of(2026, 2, 28))))
    }

    @Test
    fun `a month left by a swipe keeps its chosen day`() {
        val months = MonthPaging(TODAY)
        val state = CalendarState(CalendarView.MONTH, TODAY, null)
        val march = months.pageOf(TODAY)
        val chosen = LocalDate.of(2026, 3, 20)

        state.day = chosen
        state.day = state.dayOn(march + 1, months)

        assertEquals(LocalDate.of(2026, 4, 1), state.day)
        assertEquals(chosen, state.dayOn(march, months))
    }
}

private fun tile(title: String, first: LocalDate, last: LocalDate = first) = Tile(
    id = title,
    title = title,
    place = "",
    color = "#3366cc",
    times = "",
    start = first.atTime(18, 0),
    end = last.atTime(19, 0),
    firstDay = first,
    lastDay = last,
    isRibbon = first != last,
    isAllDay = false,
    repeats = false,
)
