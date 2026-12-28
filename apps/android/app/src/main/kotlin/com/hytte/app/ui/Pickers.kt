package com.hytte.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Text
import androidx.compose.material3.TimePicker
import androidx.compose.material3.TimePickerDialog
import androidx.compose.material3.rememberTimePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import com.composables.icons.lucide.ChevronLeft
import com.composables.icons.lucide.ChevronRight
import com.composables.icons.lucide.Lucide
import com.hytte.app.R
import java.time.LocalDate
import java.time.LocalTime

private const val MOST_WEEKS = 6
private val DayRow = 44.dp

@Composable
fun DayButton(label: String, day: LocalDate, choose: (LocalDate) -> Unit) {
    var isOpen by remember { mutableStateOf(false) }
    ValueButton(label, dayFormat().shortDay(day)) { isOpen = true }
    if (isOpen) {
        DayDialog(day, { isOpen = false }) {
            isOpen = false
            choose(it)
        }
    }
}

@Composable
fun TimeButton(label: String, time: LocalTime, choose: (LocalTime) -> Unit) {
    var isOpen by remember { mutableStateOf(false) }
    ValueButton(label, time(time)) { isOpen = true }
    if (isOpen) {
        TimeDialog(label, time, { isOpen = false }) {
            isOpen = false
            choose(it)
        }
    }
}

@Composable
private fun DayDialog(chosen: LocalDate, close: () -> Unit, choose: (LocalDate) -> Unit) = Dialog(close) {
    val palette = LocalPalette.current
    val today = LocalNow.current.toLocalDate()
    var month by remember { mutableStateOf(startOfMonth(chosen)) }
    Column(
        Modifier.widthIn(max = 360.dp).clip(RoundedCornerShape(28.dp)).background(palette.popup).padding(12.dp, 16.dp),
    ) {
        Row(Modifier.padding(start = 12.dp, bottom = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(
                "${dayFormat().month(month)} ${month.year}",
                Modifier.weight(1f).semantics { heading() },
                style = poster(30.sp),
            )
            RoundButton(Lucide.ChevronLeft, stringResource(R.string.calendar_back)) { month = month.minusMonths(1) }
            RoundButton(Lucide.ChevronRight, stringResource(R.string.calendar_forward)) { month = month.plusMonths(1) }
        }
        WeekdayRow(today, month == startOfMonth(today))
        Column(Modifier.height(DayRow * MOST_WEEKS).padding(horizontal = 8.dp)) {
            repeat(weeksOfMonth(month)) { week ->
                Row(Modifier.height(DayRow)) {
                    daysFrom(startOfWeek(month).plusWeeks(week.toLong()), WEEK).forEach { day ->
                        val ink = when {
                            day == chosen -> palette.onAccent
                            day == today -> palette.accentText
                            startOfMonth(day) == month -> palette.ink
                            else -> palette.faint
                        }
                        PickedDay(day, day == chosen, ink, Modifier.weight(1f)) { choose(day) }
                    }
                }
            }
        }
    }
}

@Composable
private fun PickedDay(day: LocalDate, isChosen: Boolean, ink: Color, modifier: Modifier, choose: () -> Unit) {
    val label = dayFormat().longDay(day)
    Box(
        modifier.height(DayRow).padding(2.dp).clip(CircleShape)
            .background(if (isChosen) LocalPalette.current.accent else Color.Transparent)
            .selectable(isChosen, role = Role.Button, onClick = choose).semantics { contentDescription = label },
        Alignment.Center,
    ) { Text("${day.dayOfMonth}", color = ink, style = Strong) }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun TimeDialog(label: String, time: LocalTime, close: () -> Unit, choose: (LocalTime) -> Unit) {
    val state = rememberTimePickerState(time.hour, time.minute, is24Hour = true)
    TimePickerDialog(
        close,
        confirmButton = {
            TextLink(stringResource(android.R.string.ok)) { choose(LocalTime.of(state.hour, state.minute)) }
        },
        title = { Text(label, Modifier.padding(bottom = 20.dp), style = Bold) },
        dismissButton = { TextLink(stringResource(R.string.common_cancel), onClick = close) },
    ) { TimePicker(state) }
}
