package com.hytte.app.ui

import androidx.compose.foundation.pager.PagerState
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.platform.LocalWindowInfo
import java.time.LocalDate
import java.time.Month
import java.time.temporal.ChronoUnit
import kotlinx.coroutines.launch

private const val MIDDLE = 10_000

interface Paging {
    fun pageOf(day: LocalDate): Int
    fun firstOn(page: Int): LocalDate
    fun dayOn(page: Int): LocalDate = firstOn(page)
}

class MonthPaging(private val today: LocalDate) : Paging {
    private val base = startOfMonth(today)

    override fun pageOf(day: LocalDate) = MIDDLE + ChronoUnit.MONTHS.between(base, startOfMonth(day)).toInt()
    override fun firstOn(page: Int): LocalDate = base.plusMonths((page - MIDDLE).toLong())
    override fun dayOn(page: Int) = firstIn(firstOn(page), today)
}

class WeekPaging(private val base: LocalDate, private val length: Int) : Paging {
    override fun pageOf(day: LocalDate) =
        MIDDLE + Math.floorDiv(ChronoUnit.DAYS.between(base, day), length.toLong()).toInt()

    override fun firstOn(page: Int): LocalDate = base.plusDays((page - MIDDLE).toLong() * length)
}

class MonthSwipe(private val pager: PagerState, private val paging: MonthPaging) {
    val month: Month get() = paging.firstOn(pager.currentPage).month
    val offset get() = pager.currentPageOffsetFraction
}

@Composable
fun rememberDayPager(state: CalendarState, paging: Paging): PagerState {
    val pager = rememberPagerState(remember { paging.pageOf(state.day) }) { 2 * MIDDLE }
    val page = paging.pageOf(state.day)
    val windowSize = LocalWindowInfo.current.containerSize
    LaunchedEffect(pager, paging, page, windowSize) {
        val isSwipedHere = pager.isScrollInProgress && pager.targetPage == page
        if (!isSwipedHere) launch { pager.animateScrollToPage(page) }.join()
        snapshotFlow { pager.targetPage }.collect { if (it != page) state.day = state.dayOn(it, paging) }
    }
    return pager
}
