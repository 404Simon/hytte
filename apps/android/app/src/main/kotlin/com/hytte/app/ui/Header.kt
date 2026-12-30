package com.hytte.app.ui

import androidx.compose.animation.Crossfade
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.composables.icons.lucide.ChevronLeft
import com.composables.icons.lucide.ChevronRight
import com.composables.icons.lucide.Lucide
import com.composables.icons.lucide.PanelLeft
import com.composables.icons.lucide.Search
import com.hytte.app.R
import java.time.temporal.IsoFields

private const val TITLE_FADE_MILLIS = 200

@Composable
fun CalendarHeader(state: CalendarState, wide: Boolean, daysInWeek: Int, open: (Place) -> Unit) {
    val today = LocalNow.current.toLocalDate()
    Box(Modifier.fillMaxWidth()) {
        Landscape(state.day.month, Modifier.matchParentSize(), state.monthSwipe)
        Box((if (wide) Modifier else Modifier.statusBarsPadding()).fillMaxWidth().height(if (wide) 168.dp else 148.dp)) {
            val fill = LocalPalette.current.panel.copy(alpha = 0.8f)
            Row(Modifier.padding(16.dp, if (wide) 14.dp else 6.dp), Arrangement.spacedBy(8.dp)) {
                if (!wide) {
                    WithHiddenDot(LocalPalette.current.panel) { label ->
                        RoundButton(Lucide.PanelLeft, label, fill = fill) { open(OpenSidebar) }
                    }
                }
                Steps(
                    fill,
                    back = { state.step(-1, daysInWeek, today) },
                    today = { state.day = today },
                    forward = { state.step(1, daysInWeek, today) },
                )
            }
            if (!wide) {
                val corner = Modifier.align(Alignment.TopEnd).padding(16.dp, 6.dp)
                RoundButton(Lucide.Search, stringResource(R.string.search_title), corner, fill) { open(Route.Search) }
            }
            Title(
                state,
                wide,
                Modifier.align(Alignment.BottomStart).padding(start = 20.dp, bottom = 24.dp),
            )
        }
    }
}

@Composable
private fun Title(state: CalendarState, wide: Boolean, modifier: Modifier) {
    val month = LocalDayFormat.current.month(state.day)
    val year = state.day.year
    val (title, detail) = if (wide && state.view == CalendarView.WEEK) {
        val week = state.day.get(IsoFields.WEEK_OF_WEEK_BASED_YEAR)
        stringResource(R.string.calendar_weekNumber, week) to month
    } else {
        month to if (year == LocalNow.current.year) "" else "$year"
    }
    val detailStyle = SpanStyle(LocalPalette.current.ink.copy(alpha = 0.6f))
    val text = buildAnnotatedString {
        append("$title ")
        withStyle(detailStyle) { append(detail) }
    }
    Crossfade(text, modifier, tween(TITLE_FADE_MILLIS), label = "title") { shown ->
        Text(
            shown,
            Modifier.semantics { heading() },
            style = poster(if (wide) 72.sp else 60.sp),
            maxLines = 1,
        )
    }
}

@Composable
private fun Steps(fill: Color, back: () -> Unit, today: () -> Unit, forward: () -> Unit) = Row(
    Modifier.clip(CircleShape).background(fill),
    verticalAlignment = Alignment.CenterVertically,
) {
    RoundButton(Lucide.ChevronLeft, stringResource(R.string.calendar_back), onClick = back)
    Box(
        Modifier.height(40.dp).clip(CircleShape).clickable(role = Role.Button, onClick = today)
            .padding(horizontal = 12.dp),
        Alignment.Center,
    ) { Text(stringResource(R.string.calendar_today), style = SmallBold) }
    RoundButton(Lucide.ChevronRight, stringResource(R.string.calendar_forward), onClick = forward)
}
