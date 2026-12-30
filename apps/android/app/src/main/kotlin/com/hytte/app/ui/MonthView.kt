package com.hytte.app.ui

import androidx.compose.animation.core.tween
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
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.derivedStateOf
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
import com.hytte.app.R
import com.hytte.app.client.OccurrenceId
import com.hytte.app.client.Tile
import java.time.LocalDate

private const val DOTS = 4
private const val GLIDE_MILLIS = 200
private val PhoneRow = 50.dp
private val DayShape = RoundedCornerShape(16.dp)

@Composable
fun MonthView(state: CalendarState, wide: Boolean, bottom: Dp) {
    val today = LocalNow.current.toLocalDate()
    val paging = remember { MonthPaging(today) }
    val pager = rememberDayPager(state, paging)
    DisposableEffect(state, pager) {
        state.monthSwipe = MonthSwipe(pager, paging)
        onDispose { state.monthSwipe = null }
    }
    HorizontalPager(pager, Modifier.fillMaxSize(), beyondViewportPageCount = 1) { page ->
        val month = paging.firstOn(page)
        val day by remember(page) { derivedStateOf { state.dayOn(page, paging) } }
        val show = { shown: LocalDate -> state.day = shown }
        val open = { id: OccurrenceId -> state.opened = id }
        if (wide) {
            Row {
                val left = Modifier.weight(1.12f).fillMaxHeight().padding(bottom = 8.dp)
                Month(month, day, left, fillsHeight = true, show)
                NextDays(day, bottom, Modifier.weight(1f), open)
            }
        } else {
            Column {
                Month(month, day, Modifier.fillMaxWidth(), fillsHeight = false, show)
                NextDays(day, bottom, Modifier.weight(1f), open)
            }
        }
    }
}

@Composable
fun WeekdayRow(today: LocalDate, showsToday: Boolean) = Row(
    Modifier.fillMaxWidth().padding(horizontal = 8.dp).padding(bottom = 4.dp),
) {
    val format = LocalDayFormat.current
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
private fun Month(
    month: LocalDate,
    shownDay: LocalDate,
    modifier: Modifier,
    fillsHeight: Boolean,
    show: (LocalDate) -> Unit,
) {
    val copy = LocalCopy.current
    val today = LocalNow.current.toLocalDate()
    val first = startOfWeek(month)
    val weeks = weeksOfMonth(month)
    val tiles by produceState(emptyList(), copy) { value = copy.tiles(first, weeks * WEEK) }
    Column(modifier) {
        WeekdayRow(today, month == startOfMonth(today))
        repeat(weeks) { week ->
            val height = if (fillsHeight) Modifier.weight(1f) else Modifier.height(PhoneRow)
            Row(height.padding(horizontal = 8.dp)) {
                daysFrom(first.plusWeeks(week.toLong()), WEEK).forEach { day ->
                    DayCell(
                        day,
                        remember(tiles) { tiles.filter { isIn(it, day) }.take(DOTS) },
                        isInMonth = startOfMonth(day) == month,
                        isShown = day == shownDay,
                        Modifier.weight(1f).fillMaxHeight(),
                    ) { show(day) }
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
    val label = LocalDayFormat.current.longDay(day)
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
private fun NextDays(day: LocalDate, bottom: Dp, modifier: Modifier, open: (OccurrenceId) -> Unit) {
    val copy = LocalCopy.current
    val list = rememberLazyListState()
    val days by produceState(emptyList<DayTiles>(), copy, day) {
        val busy = groupByDay(copy.tiles(day, WEEK), day)
        if (value.firstOrNull()?.day != day) list.requestScrollToItem(0)
        value = if (busy.firstOrNull()?.day == day) busy else listOf(DayTiles(day, emptyList())) + busy
    }
    LazyColumn(
        modifier.fillMaxSize(),
        list,
        contentPadding = PaddingValues(16.dp, 8.dp, 16.dp, bottom),
        verticalArrangement = Arrangement.spacedBy(20.dp),
    ) {
        items(days, { it.day.toEpochDay() }) {
            val glide = Modifier.animateItem(tween(GLIDE_MILLIS), tween(GLIDE_MILLIS), tween(GLIDE_MILLIS / 2))
            DaySection(it, glide, open)
        }
    }
}

@Composable
private fun DaySection(day: DayTiles, modifier: Modifier, open: (OccurrenceId) -> Unit) = Column(
    modifier,
    verticalArrangement = Arrangement.spacedBy(8.dp),
) {
    val number = SpanStyle(LocalPalette.current.faint)
    val name = when (day.day) {
        LocalNow.current.toLocalDate() -> stringResource(R.string.calendar_today)
        LocalNow.current.toLocalDate().plusDays(1) -> stringResource(R.string.calendar_tomorrow)
        else -> LocalDayFormat.current.weekday(day.day)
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
