package com.hytte.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.hytte.app.Copy
import com.hytte.app.R
import com.hytte.app.client.Hytte

private const val PHONE_DAYS = 3
val WideFrom = 600.dp
private val TabBarHeight = 64.dp
private val FrameShape = RoundedCornerShape(24.dp)
private val RailItemShape = RoundedCornerShape(18.dp)

@Composable
fun Shell(hytte: Hytte, copy: Copy) = Box(Modifier.fillMaxSize()) {
    val palette = LocalPalette.current
    val wide = LocalWindowInfo.current.containerDpSize.width >= WideFrom
    val state = rememberCalendarState(wide, LocalNow.current.toLocalDate())
    if (wide) {
        Row(Modifier.fillMaxSize().background(palette.side).systemBarsPadding()) {
            Rail(state)
            Box(Modifier.padding(top = 8.dp, end = 8.dp, bottom = 8.dp).clip(FrameShape)) {
                CalendarPage(copy, state, wide = true, bottom = 24.dp)
            }
        }
    } else {
        val navigation = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()
        CalendarPage(copy, state, wide = false, bottom = navigation + TabBarHeight + 32.dp)
        TabBar(state, Modifier.align(Alignment.BottomCenter))
    }
    if (!copy.overview.online) OfflineNotice(Modifier.align(Alignment.BottomCenter), if (wide) 24.dp else 96.dp)
    EventSheet(hytte, copy, state, wide)
}

@Composable
private fun CalendarPage(copy: Copy, state: CalendarState, wide: Boolean, bottom: Dp) {
    val daysInWeek = if (wide) WEEK else PHONE_DAYS
    Column(Modifier.fillMaxSize().background(LocalPalette.current.panel)) {
        CalendarHeader(state, wide, daysInWeek)
        when (state.view) {
            CalendarView.MONTH -> MonthView(copy, state, wide, bottom)
            CalendarView.WEEK -> WeekView(copy, state, wide, daysInWeek, bottom)
            CalendarView.AGENDA -> Agenda(copy, state.day, bottom) { state.opened = it }
        }
    }
}

@Composable
private fun Rail(state: CalendarState) = Column(
    Modifier.width(76.dp).padding(vertical = 16.dp),
    Arrangement.spacedBy(8.dp),
    Alignment.CenterHorizontally,
) {
    val palette = LocalPalette.current
    LogoMark(Modifier.padding(bottom = 12.dp))
    CalendarView.entries.forEach { view ->
        val selected = view == state.view
        Box(
            Modifier.size(52.dp).clip(RailItemShape).background(if (selected) palette.hover else Color.Transparent)
                .selectable(selected, role = Role.Tab) { state.view = view },
            Alignment.Center,
        ) {
            Icon(view.icon, stringResource(view.label), Modifier.size(22.dp), if (selected) palette.ink else palette.soft)
        }
    }
}

@Composable
private fun TabBar(state: CalendarState, modifier: Modifier) = Row(
    modifier.navigationBarsPadding().padding(12.dp).shadow(16.dp, CircleShape)
        .background(LocalPalette.current.panel.copy(alpha = 0.95f)).fillMaxWidth().height(TabBarHeight).padding(6.dp),
    Arrangement.spacedBy(2.dp),
) {
    val palette = LocalPalette.current
    CalendarView.entries.forEach { view ->
        val selected = view == state.view
        val ink = if (selected) palette.ink else palette.soft
        Column(
            Modifier.weight(1f).height(TabBarHeight - 12.dp).clip(CircleShape)
                .background(if (selected) palette.hover else Color.Transparent)
                .selectable(selected, role = Role.Tab) { state.view = view },
            Arrangement.Center,
            Alignment.CenterHorizontally,
        ) {
            Icon(view.icon, null, Modifier.size(20.dp), ink)
            Text(stringResource(view.label), color = ink, style = TinyStrong)
        }
    }
}

@Composable
private fun OfflineNotice(modifier: Modifier, bottom: Dp) = Box(
    modifier.navigationBarsPadding().padding(bottom = bottom).height(44.dp)
        .background(LocalPalette.current.ink, CircleShape).padding(horizontal = 20.dp)
        .semantics { liveRegion = LiveRegionMode.Polite },
    Alignment.Center,
) { Text(stringResource(R.string.connection_offline), color = LocalPalette.current.panel, style = Strong) }
