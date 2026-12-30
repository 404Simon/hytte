package com.hytte.app.ui

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.hytte.app.R
import com.hytte.app.client.OccurrenceId
import java.time.LocalDate

private const val DAYS = 90
private const val SLIDE_MILLIS = 140

private class Listing(val from: LocalDate, val days: List<DayTiles>)

@Composable
fun Agenda(day: LocalDate, bottom: Dp, open: (OccurrenceId) -> Unit) {
    val copy = LocalCopy.current
    val listing by produceState<Listing?>(null, copy, day) {
        value = Listing(day, groupByDay(copy.tiles(day, DAYS), day))
    }
    val slide = with(LocalDensity.current) { 32.dp.roundToPx() }
    AnimatedContent(
        listing ?: return,
        Modifier.fillMaxSize(),
        transitionSpec = {
            val side = if (targetState.from > initialState.from) slide else -slide
            val enter = slideInHorizontally(tween(SLIDE_MILLIS)) { side } + fadeIn(tween(SLIDE_MILLIS), 0.3f)
            enter togetherWith fadeOut(snap()) using null
        },
        contentKey = { it.from },
        label = "agenda",
    ) { shown ->
        if (shown.days.isEmpty()) return@AnimatedContent Nothing(Modifier.padding(horizontal = 20.dp))
        LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(16.dp, 0.dp, 16.dp, bottom)) {
            items(shown.days, { it.day.toEpochDay() }) { AgendaDay(it, open) }
        }
    }
}

@Composable
private fun AgendaDay(day: DayTiles, open: (OccurrenceId) -> Unit) = Row(Modifier.padding(vertical = 12.dp)) {
    val format = LocalDayFormat.current
    val palette = LocalPalette.current
    val isToday = day.day == LocalNow.current.toLocalDate()
    val ink = if (isToday) palette.accentText else palette.ink
    val name = if (isToday) stringResource(R.string.calendar_today) else format.shortWeekday(day.day)
    val label = format.longDay(day.day)
    Column(
        Modifier.width(66.dp).semantics(mergeDescendants = true) {
            heading()
            contentDescription = label
        },
    ) {
        Text("${day.day.dayOfMonth}", color = ink, style = poster(42.sp))
        Text(name, color = ink, style = SmallStrong)
    }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        day.tiles.forEach { TileCard(it) { open(it.id) } }
    }
}

@Composable
fun Nothing(modifier: Modifier = Modifier) =
    Text(stringResource(R.string.calendar_nothing), modifier.padding(vertical = 12.dp), LocalPalette.current.faint)
