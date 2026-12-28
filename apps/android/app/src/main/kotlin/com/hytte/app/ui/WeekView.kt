package com.hytte.app.ui

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.hytte.app.client.BlockView
import com.hytte.app.client.OccurrenceId
import com.hytte.app.client.RibbonView
import com.hytte.app.client.Week
import java.time.LocalDate
import java.time.LocalDateTime
import java.time.LocalTime
import java.time.temporal.ChronoField

private const val HOURS = 24
private const val HALF_HOUR = 30
private const val LAST_HALF_HOUR = HOURS * 2L - 1
private const val MORNING = 7.5f
private const val SHORT = 45
private const val HOUR_LONG = 60
private const val LONG = 90
private val Hour = 56.dp
private val Lane = 29.dp
private val MostLanes = 116.dp
private val BlockShape = RoundedCornerShape(13.dp)
private val ColumnShape = RoundedCornerShape(16.dp)
private val RibbonShape = RoundedCornerShape(9.dp)

@Composable
fun WeekView(state: CalendarState, wide: Boolean, daysInWeek: Int, bottom: Dp, create: (LocalDateTime) -> Unit) {
    val copy = LocalCopy.current
    val today = LocalNow.current.toLocalDate()
    val paging = remember(daysInWeek) { WeekPaging(if (daysInWeek == WEEK) startOfWeek(today) else today, daysInWeek) }
    val pager = rememberDayPager(state, paging, paging::firstOn)
    val morning = with(LocalDensity.current) { (Hour * MORNING).roundToPx() }
    val scroll = rememberScrollState(morning)
    val hours = if (wide) 52.dp else 42.dp
    HorizontalPager(pager, Modifier.fillMaxSize(), beyondViewportPageCount = 1) { page ->
        val first = paging.firstOn(page)
        val week by produceState<Week?>(null, copy, first) { value = copy.week(first, daysInWeek) }
        Column(Modifier.padding(end = if (wide) 14.dp else 8.dp)) {
            Row(Modifier.padding(start = hours)) {
                daysFrom(first, daysInWeek).forEach { DayName(it, Modifier.weight(1f)) }
            }
            week?.let {
                Ribbons(it.ribbons, daysInWeek, Modifier.padding(start = hours)) { id -> state.opened = id }
                Timetable(it, wide, hours, scroll, bottom, create) { id -> state.opened = id }
            }
        }
    }
}

@Composable
private fun DayName(day: LocalDate, modifier: Modifier) {
    val palette = LocalPalette.current
    val format = dayFormat()
    val isToday = day == LocalNow.current.toLocalDate()
    val label = format.longDay(day)
    Row(
        modifier.padding(start = 8.dp, bottom = 8.dp).semantics(mergeDescendants = true) {
            heading()
            contentDescription = label
        },
    ) {
        Text(
            "${day.dayOfMonth}",
            Modifier.alignByBaseline(),
            if (isToday) palette.accentText else palette.ink,
            style = poster(32.sp),
        )
        Text(
            format.shortWeekday(day),
            Modifier.alignByBaseline().padding(start = 6.dp),
            if (isToday) palette.accentText else palette.faint,
            style = SmallStrong,
            maxLines = 1,
        )
    }
}

@Composable
private fun Ribbons(ribbons: List<RibbonView>, columns: Int, modifier: Modifier, open: (OccurrenceId) -> Unit) {
    val lanes = ribbons.maxOfOrNull { it.lane.toInt() + 1 } ?: return
    BoxWithConstraints(modifier.heightIn(max = MostLanes).verticalScroll(rememberScrollState())) {
        val column = maxWidth / columns
        Box(Modifier.fillMaxWidth().height(Lane * lanes + 5.dp))
        ribbons.forEach { ribbon ->
            val tones = tonesOf(ribbon.tile)
            Text(
                ribbon.tile.title,
                Modifier.offset(column * ribbon.firstColumn, Lane * ribbon.lane.toInt())
                    .width(column * (ribbon.lastColumn - ribbon.firstColumn + 1)).height(26.dp)
                    .padding(horizontal = 4.dp).clip(RibbonShape).background(tones.slab)
                    .clickable { open(ribbon.tile.id) }.padding(8.dp, 4.dp),
                tones.ink,
                style = TinyStrong,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
private fun Timetable(
    week: Week,
    wide: Boolean,
    hours: Dp,
    scroll: ScrollState,
    bottom: Dp,
    create: (LocalDateTime) -> Unit,
    open: (OccurrenceId) -> Unit,
) = Box(Modifier.fillMaxSize().verticalScroll(scroll).padding(bottom = bottom)) {
    (1..<HOURS).forEach { hour ->
        Text(
            time(LocalTime.of(hour, 0)),
            Modifier.width(hours - 8.dp).offset(y = Hour * hour - 8.dp),
            LocalPalette.current.faint,
            style = Tiny,
            textAlign = TextAlign.End,
        )
    }
    Row(Modifier.padding(start = hours).height(Hour * HOURS)) {
        week.days.forEach { DayColumn(it.day, it.blocks, wide, Modifier.weight(1f), create, open) }
    }
}

@Composable
private fun DayColumn(
    day: LocalDate,
    blocks: List<BlockView>,
    wide: Boolean,
    modifier: Modifier,
    create: (LocalDateTime) -> Unit,
    open: (OccurrenceId) -> Unit,
) {
    val startCreating by rememberUpdatedState(create)
    val accent = LocalPalette.current.accent
    val now = LocalNow.current
    val isToday = day == now.toLocalDate()
    val side = if (wide) 4.dp else 2.dp
    BoxWithConstraints(
        modifier.fillMaxHeight().padding(horizontal = side)
            .background(accent.copy(alpha = if (isToday) 0.07f else 0f), ColumnShape)
            .pointerInput(day) {
                detectTapGestures { tap ->
                    val halfHour = (tap.y / (Hour.toPx() / 2)).toLong().coerceIn(0, LAST_HALF_HOUR)
                    startCreating(day.atStartOfDay().plusMinutes(halfHour * HALF_HOUR))
                }
            },
    ) {
        blocks.forEach { TimeBlock(it, maxWidth, wide) { open(it.tile.id) } }
        if (isToday) NowLine(Hour * (now.get(ChronoField.MINUTE_OF_DAY) / 60f))
    }
}

@Composable
private fun BoxScope.NowLine(top: Dp) {
    val accent = LocalPalette.current.accent
    Box(Modifier.align(Alignment.TopStart).offset(y = top).fillMaxWidth().height(2.5.dp).background(accent, CircleShape))
    Box(Modifier.align(Alignment.TopStart).offset((-6).dp, top - 4.dp).size(11.dp).background(accent, CircleShape))
}

@Composable
private fun TimeBlock(block: BlockView, available: Dp, wide: Boolean, onClick: () -> Unit) {
    val tones = tonesOf(block.tile)
    val minutes = (block.toMinute - block.fromMinute).toInt()
    val width = available / block.columns.toInt()
    Column(
        Modifier.offset(width * block.column.toInt(), Hour * (block.fromMinute / 60f))
            .size(width, Hour * (minutes / 60f) - 2.dp)
            .border(2.dp, LocalPalette.current.panel, BlockShape).padding(1.dp)
            .clip(BlockShape).background(tones.slab).clickable(onClick = onClick)
            .padding(9.dp, if (minutes < SHORT) 1.dp else 7.dp),
    ) {
        Text(
            block.tile.title,
            color = tones.ink,
            style = poster(if (minutes < SHORT) 16.sp else 20.sp),
            maxLines = if (minutes <= HOUR_LONG) 1 else minutes / HOUR_LONG + 1,
        )
        if (minutes >= HOUR_LONG) Detail(if (wide) block.tile.times else time(block.tile.start), tones)
        if (minutes >= LONG && wide) Detail(block.tile.place, tones)
    }
}

@Composable
private fun Detail(text: String, tones: Tones) =
    Text(text, color = tones.soft, style = TinyStrong, maxLines = 1, overflow = TextOverflow.Ellipsis)
