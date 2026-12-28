package com.hytte.app.ui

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
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.hytte.app.Copy
import com.hytte.app.R
import com.hytte.app.client.OccurrenceId
import java.time.LocalDate

private const val DAYS = 90

@Composable
fun Agenda(copy: Copy, day: LocalDate, bottom: Dp, open: (OccurrenceId) -> Unit) {
    val days by produceState<List<DayTiles>?>(null, copy, day) { value = groupByDay(copy.tiles(day, DAYS), day) }
    val shown = days ?: return
    if (shown.isEmpty()) return Nothing(Modifier.padding(horizontal = 20.dp))
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(16.dp, 0.dp, 16.dp, bottom)) {
        items(shown, { it.day.toEpochDay() }) { AgendaDay(it, open) }
    }
}

@Composable
private fun AgendaDay(day: DayTiles, open: (OccurrenceId) -> Unit) = Row(Modifier.padding(vertical = 12.dp)) {
    val format = dayFormat()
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
