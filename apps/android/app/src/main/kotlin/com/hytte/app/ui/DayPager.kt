package com.hytte.app.ui

import androidx.compose.foundation.pager.PagerState
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import java.time.LocalDate
import java.time.temporal.ChronoUnit
import kotlinx.coroutines.flow.drop

private const val MIDDLE = 10_000

interface Paging {
    fun pageOf(day: LocalDate): Int
    fun firstOn(page: Int): LocalDate
}

class MonthPaging(day: LocalDate) : Paging {
    private val base = startOfMonth(day)

    override fun pageOf(day: LocalDate) = MIDDLE + ChronoUnit.MONTHS.between(base, startOfMonth(day)).toInt()
    override fun firstOn(page: Int): LocalDate = base.plusMonths((page - MIDDLE).toLong())
}

class WeekPaging(private val base: LocalDate, private val length: Int) : Paging {
    override fun pageOf(day: LocalDate) =
        MIDDLE + Math.floorDiv(ChronoUnit.DAYS.between(base, day), length.toLong()).toInt()

    override fun firstOn(page: Int): LocalDate = base.plusDays((page - MIDDLE).toLong() * length)
}

@Composable
fun rememberDayPager(state: CalendarState, paging: Paging, dayOn: (Int) -> LocalDate): PagerState {
    val pager = rememberPagerState(remember { paging.pageOf(state.day) }) { 2 * MIDDLE }
    val page = paging.pageOf(state.day)
    LaunchedEffect(page) { if (page != pager.settledPage) pager.animateScrollToPage(page) }
    LaunchedEffect(pager, paging) {
        snapshotFlow { pager.settledPage }.drop(1).collect { if (it != paging.pageOf(state.day)) state.day = dayOn(it) }
    }
    return pager
}
