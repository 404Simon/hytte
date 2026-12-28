package com.hytte.app.ui

import androidx.compose.animation.core.animateDpAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.hytte.app.Copy
import com.hytte.app.R
import com.hytte.app.client.OccurrenceId
import com.hytte.app.client.Tile
import java.time.LocalDate

private const val DOTS = 4
private val PhoneRow = 50.dp
private val DayShape = RoundedCornerShape(16.dp)

@Composable
fun MonthView(copy: Copy, state: CalendarState, wide: Boolean, bottom: Dp) {
    if (wide) {
        Row(Modifier.fillMaxSize()) {
            Month(copy, state, Modifier.weight(1.12f).fillMaxHeight().padding(bottom = 8.dp), fillsHeight = true)
            NextDays(copy, state.day, bottom, Modifier.weight(1f)) { state.opened = it }
        }
    } else {
        Column(Modifier.fillMaxSize()) {
            Month(copy, state, Modifier.fillMaxWidth(), fillsHeight = false)
            NextDays(copy, state.day, bottom, Modifier.weight(1f)) { state.opened = it }
        }
    }
}

@Composable
private fun Month(copy: Copy, state: CalendarState, modifier: Modifier, fillsHeight: Boolean) {
    val today = LocalNow.current.toLocalDate()
    val paging = remember { MonthPaging(today) }
    val pager = rememberDayPager(state, paging) { firstIn(paging.firstOn(it), today) }
    val height by animateDpAsState(PhoneRow * weeksOfMonth(state.day), label = "month")
    Column(modifier) {
        WeekdayRow(today, startOfMonth(state.day) == startOfMonth(today))
        HorizontalPager(
            pager,
            if (fillsHeight) Modifier.weight(1f) else Modifier.height(height),
            beyondViewportPageCount = 1,
            verticalAlignment = Alignment.Top,
        ) { page ->
            MonthGrid(copy, paging.firstOn(page), state, fillsHeight)
        }
    }
}

@Composable
private fun WeekdayRow(today: LocalDate, showsToday: Boolean) = Row(
    Modifier.fillMaxWidth().padding(horizontal = 8.dp).padding(bottom = 4.dp),
) {
    val format = dayFormat()
    val palette = LocalPalette.current
    daysFrom(startOfWeek(today), WEEK).forEach { day ->
        Text(
            format.shortWeekday(day),
            Modifier.weight(1f),
            if (day == today && showsToday) palette.accentText else palette.faint,
            style = TinyStrong,
            textAlign = TextAlign.Center,
        )
    }
}

@Composable
private fun MonthGrid(copy: Copy, month: LocalDate, state: CalendarState, fillsHeight: Boolean) {
    val first = startOfWeek(month)
    val weeks = weeksOfMonth(month)
    val tiles by produceState(emptyList(), copy) { value = copy.tiles(first, weeks * WEEK) }
    Column(Modifier.padding(horizontal = 8.dp)) {
        repeat(weeks) { week ->
            Row(if (fillsHeight) Modifier.weight(1f) else Modifier.height(PhoneRow)) {
                daysFrom(first.plusWeeks(week.toLong()), WEEK).forEach { day ->
                    DayCell(
                        day,
                        remember(tiles) { tiles.filter { isIn(it, day) }.take(DOTS) },
                        isInMonth = startOfMonth(day) == month,
                        isShown = day == state.day,
                        Modifier.weight(1f).fillMaxHeight(),
                    ) { state.day = day }
                }
            }
        }
    }
}

@Composable
private fun DayCell(
    day: LocalDate,
    tiles: List<Tile>,
    isInMonth: Boolean,
    isShown: Boolean,
    modifier: Modifier,
    show: () -> Unit,
) {
    val palette = LocalPalette.current
    val isToday = day == LocalNow.current.toLocalDate()
    val label = dayFormat().longDay(day)
    val ink = when {
        isToday -> palette.onAccent
        isInMonth -> palette.ink
        else -> palette.faint
    }
    Column(
        modifier.clip(DayShape).background(if (isShown) palette.raised else Color.Transparent)
            .selectable(isShown, onClick = show).semantics { contentDescription = label }.padding(top = 4.dp),
        Arrangement.spacedBy(2.dp),
        Alignment.CenterHorizontally,
    ) {
        Box(
            Modifier.size(34.dp).background(if (isToday) palette.accent else Color.Transparent, CircleShape),
            Alignment.Center,
        ) { Text("${day.dayOfMonth}", color = ink, style = poster(26.sp)) }
        Row(horizontalArrangement = Arrangement.spacedBy(3.dp)) {
            tiles.forEach { tile ->
                val bar = remember(palette, tile.color) { tones(palette, tile.color).bar }
                Spacer(Modifier.size(if (tile.isRibbon) 12.dp else 6.dp, 6.dp).background(bar, CircleShape))
            }
        }
    }
}

@Composable
private fun NextDays(copy: Copy, day: LocalDate, bottom: Dp, modifier: Modifier, open: (OccurrenceId) -> Unit) {
    val days by produceState(emptyList(), copy, day) {
        val busy = groupByDay(copy.tiles(day, WEEK), day)
        value = if (busy.firstOrNull()?.day == day) busy else listOf(DayTiles(day, emptyList())) + busy
    }
    LazyColumn(
        modifier.fillMaxSize(),
        contentPadding = PaddingValues(16.dp, 8.dp, 16.dp, bottom),
        verticalArrangement = Arrangement.spacedBy(20.dp),
    ) {
        items(days, { it.day.toEpochDay() }) { DaySection(it, open) }
    }
}

@Composable
private fun DaySection(day: DayTiles, open: (OccurrenceId) -> Unit) = Column(
    verticalArrangement = Arrangement.spacedBy(8.dp),
) {
    val number = SpanStyle(LocalPalette.current.faint)
    val name = when (day.day) {
        LocalNow.current.toLocalDate() -> stringResource(R.string.calendar_today)
        LocalNow.current.toLocalDate().plusDays(1) -> stringResource(R.string.calendar_tomorrow)
        else -> dayFormat().weekday(day.day)
    }
    Text(
        buildAnnotatedString {
            append("$name ")
            withStyle(number) { append("${day.day.dayOfMonth}") }
        },
        Modifier.padding(horizontal = 4.dp).semantics { heading() },
        style = poster(30.sp),
    )
    if (day.tiles.isEmpty()) Nothing(Modifier.padding(horizontal = 4.dp))
    day.tiles.forEach { TileCard(it) { open(it.id) } }
}
