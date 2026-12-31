package com.hytte.app.ui

import android.os.SystemClock
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalViewConfiguration
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.composables.icons.lucide.ChevronDown
import com.composables.icons.lucide.ChevronRight
import com.composables.icons.lucide.Eye
import com.composables.icons.lucide.EyeOff
import com.composables.icons.lucide.Lucide
import com.composables.icons.lucide.Plus
import com.composables.icons.lucide.UserRound
import com.hytte.app.R
import com.hytte.app.client.CalendarView
import com.hytte.app.client.ProjectView

private val RowHeight = 48.dp
private val RowShape = RoundedCornerShape(12.dp)
private val MarkShape = RoundedCornerShape(7.dp)

private val ProjectView.listedCalendars get() = calendars.filter { it.isListed }

private class Tap(val at: Long, val wasShown: Boolean)

@Composable
private fun listedProjects() = LocalCopy.current.overview.projects.filter { it.isListed }

@Composable
fun Sidebar(pages: Pages, modifier: Modifier) = Column(
    modifier.background(LocalPalette.current.side).pointerInput(Unit) {}.systemBarsPadding().padding(16.dp),
    Arrangement.spacedBy(24.dp),
) {
    var isCreating by remember { mutableStateOf(false) }
    Logo(Modifier.clip(RowShape).clickable(role = Role.Button) { pages.show(null) })
    val scroll = rememberScrollState()
    val edges = remember { ScrollEdges(scroll) }
    Column(Modifier.weight(1f).then(edges.viewport).verticalScroll(scroll), Arrangement.spacedBy(16.dp)) {
        SortableColumn(
            listedProjects(),
            { it.id },
            edges,
            16.dp,
            place = { id, position -> placeProject(id, position.toUShort()) },
        ) { project, handle ->
            ProjectGroup(project, edges, handle) { pages.open(Route.Project(project.id)) }
        }
        ActionRow(Lucide.Plus, stringResource(R.string.projects_create)) { isCreating = true }
    }
    ActionRow(Lucide.UserRound, stringResource(R.string.settings_title)) { pages.open(Route.Settings) }
    if (isCreating) NewProjectSheet({ isCreating = false }) { pages.open(Route.Project(it)) }
}

@Composable
private fun ProjectGroup(project: ProjectView, edges: ScrollEdges, handle: Modifier, open: () -> Unit) = Column {
    val palette = LocalPalette.current
    val notices = LocalNotices.current
    val calendars = project.listedCalendars
    val isFolded = project.id in LocalCopy.current.overview.foldedProjects
    Row(Modifier.fillMaxWidth().height(RowHeight), verticalAlignment = Alignment.CenterVertically) {
        if (calendars.isEmpty()) {
            Spacer(Modifier.size(RowHeight))
        } else {
            val foldLabel = stringResource(R.string.sidebar_calendarsOf, project.name)
            val chevron = if (isFolded) Lucide.ChevronRight else Lucide.ChevronDown
            RowToggle(chevron, foldLabel, !isFolded) { notices.attempt({ toggleFolded(project.id) }) }
        }
        Box(
            Modifier.weight(1f).height(RowHeight).clip(RowShape).clickable(role = Role.Button, onClick = open).then(handle),
            Alignment.CenterStart,
        ) { Text(project.name, color = palette.ink, style = Bold, maxLines = 1, overflow = TextOverflow.Ellipsis) }
        if (calendars.isNotEmpty()) {
            val areShown = calendars.any { it.isShown }
            val ids = calendars.map { it.id }
            val label = stringResource(R.string.sidebar_show, project.name)
            RowToggle(if (areShown) Lucide.Eye else Lucide.EyeOff, label, areShown) {
                notices.attempt({ showCalendars(ids, it) })
            }
        }
    }
    if (!isFolded) {
        SortableColumn(
            calendars,
            { it.id },
            edges,
            place = { id, position -> placeCalendar(project.id, id, position.toUShort()) },
        ) { calendar, handle ->
            CalendarRow(
                calendar,
                handle,
                show = { notices.attempt({ showCalendars(listOf(calendar.id), it) }) },
                toggleOnly = { wasShown -> notices.attempt({ toggleOnlyCalendar(calendar.id, wasShown) }) },
            )
        }
    }
}

@Composable
private fun RowToggle(icon: ImageVector, label: String, isOn: Boolean, change: (Boolean) -> Unit) = Box(
    Modifier.size(RowHeight).clip(CircleShape).toggleable(isOn, role = Role.Switch, onValueChange = change),
    Alignment.Center,
) { Icon(icon, label, Modifier.size(18.dp), LocalPalette.current.faint) }

@Composable
fun CalendarRow(
    calendar: CalendarView,
    handle: Modifier,
    show: (Boolean) -> Unit,
    toggleOnly: (wasShown: Boolean) -> Unit,
) {
    val doubleTapMillis = LocalViewConfiguration.current.doubleTapTimeoutMillis
    var firstTap by remember { mutableStateOf<Tap?>(null) }
    val palette = LocalPalette.current
    val tones = remember(palette, calendar.color) { tones(palette, calendar.color) }
    Row(
        Modifier.fillMaxWidth().height(RowHeight).clip(RowShape)
            .toggleable(calendar.isShown, role = Role.Checkbox) { isShown ->
                val now = SystemClock.uptimeMillis()
                val first = firstTap?.takeIf { now - it.at < doubleTapMillis }
                firstTap = if (first == null) Tap(now, wasShown = !isShown) else null
                if (first == null) show(isShown) else toggleOnly(first.wasShown)
            }.then(handle)
            .padding(horizontal = 14.dp),
        Arrangement.spacedBy(14.dp),
        Alignment.CenterVertically,
    ) {
        val fill = if (calendar.isShown) tones.bar else Color.Transparent
        Spacer(Modifier.size(20.dp).background(fill, MarkShape).border(2.dp, tones.bar, MarkShape))
        Text(
            calendar.name,
            color = if (calendar.isShown) palette.soft else palette.faint,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
private fun ActionRow(icon: ImageVector, label: String, onClick: () -> Unit) = Row(
    Modifier.fillMaxWidth().height(RowHeight).clip(RowShape).clickable(role = Role.Button, onClick = onClick)
        .padding(horizontal = 13.dp),
    Arrangement.spacedBy(13.dp),
    Alignment.CenterVertically,
) {
    val soft = LocalPalette.current.soft
    Icon(icon, null, Modifier.size(22.dp), soft)
    Text(label, color = soft, style = Strong)
}

@Composable
fun WithHiddenDot(ring: Color, button: @Composable BoxScope.(label: String) -> Unit) = Box {
    val isIncomplete = listedProjects().any { project -> project.listedCalendars.any { !it.isShown } }
    val title = stringResource(R.string.sidebar_title)
    button(if (isIncomplete) "$title (${stringResource(R.string.sidebar_incomplete)})" else title)
    if (isIncomplete) {
        Spacer(
            Modifier.align(Alignment.TopEnd).offset(3.dp, (-3).dp).size(12.dp).background(ring, CircleShape)
                .padding(2.dp).background(LocalPalette.current.accent, CircleShape),
        )
    }
}
