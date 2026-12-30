package com.hytte.app.ui

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.vector.ImageVector
import com.composables.icons.lucide.CalendarDays
import com.composables.icons.lucide.Columns3
import com.composables.icons.lucide.List
import com.composables.icons.lucide.Lucide
import com.hytte.app.R
import com.hytte.app.client.OccurrenceId
import java.time.LocalDate

enum class CalendarView(@StringRes val label: Int, val icon: ImageVector) {
    MONTH(R.string.calendar_views_month, Lucide.CalendarDays),
    WEEK(R.string.calendar_views_week, Lucide.Columns3),
    AGENDA(R.string.calendar_views_agenda, Lucide.List),
}

@Stable
class CalendarState(view: CalendarView, day: LocalDate, opened: OccurrenceId?) {
    private var shownDay by mutableStateOf(day)
    private var previousDay by mutableStateOf(day)

    var view by mutableStateOf(view)
    var day: LocalDate
        get() = shownDay
        set(day) {
            if (day == shownDay) return
            previousDay = shownDay
            shownDay = day
        }
    var monthSwipe by mutableStateOf<MonthSwipe?>(null)
    var opened by mutableStateOf(opened)
    var dialog by mutableStateOf<EventDialog?>(null)

    fun step(direction: Long, daysInWeek: Int, today: LocalDate) {
        day = if (view == CalendarView.WEEK) day.plusDays(direction * daysInWeek)
        else firstIn(day.plusMonths(direction), today)
    }

    fun dayOn(page: Int, paging: Paging) =
        listOf(shownDay, previousDay).find { paging.pageOf(it) == page } ?: paging.dayOn(page)

    companion object {
        val Saver = listSaver<CalendarState, String?>(
            save = { listOf(it.view.name, it.day.toString(), it.opened) },
            restore = { (view, day, opened) ->
                CalendarState(CalendarView.valueOf(view.orEmpty()), LocalDate.parse(day), opened)
            },
        )
    }
}

fun firstIn(month: LocalDate, today: LocalDate): LocalDate {
    val first = startOfMonth(month)
    return if (first == startOfMonth(today)) today else first
}

@Composable
fun rememberCalendarState(wide: Boolean, today: LocalDate) = rememberSaveable(saver = CalendarState.Saver) {
    CalendarState(if (wide) CalendarView.MONTH else CalendarView.AGENDA, today, null)
}
