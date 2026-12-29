package com.hytte.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.composables.icons.lucide.ArrowLeft
import com.composables.icons.lucide.ChevronRight
import com.composables.icons.lucide.Lucide
import com.hytte.app.R
import com.hytte.app.client.ProjectId
import java.io.Serializable

sealed interface Place : Serializable

data object OpenSidebar : Place

sealed interface Route : Place {
    data object Inbox : Route

    data object Settings : Route

    data object Search : Route

    data class Project(val id: ProjectId) : Route

    data object Admin : Route

    data class SharedProject(val id: ProjectId) : Route
}

@Stable
class Pages(places: List<Place> = emptyList()) {
    private val stack = mutableStateListOf(*places.toTypedArray())
    private val routes get() = stack.filterIsInstance<Route>()
    val root get() = routes.firstOrNull()
    val current get() = routes.lastOrNull()
    val isSidebarOpen get() = stack.lastOrNull() == OpenSidebar

    fun show(route: Route?) {
        stack.clear()
        route?.let(stack::add)
    }

    fun open(place: Place) {
        stack.add(place)
    }

    fun back() {
        stack.removeAt(stack.lastIndex)
    }

    companion object {
        val Saver = listSaver<Pages, Place>(save = { it.stack.toList() }, restore = ::Pages)
    }
}

@Composable
fun rememberPages() = rememberSaveable(saver = Pages.Saver) { Pages() }

@Composable
fun PageContent(route: Route, pages: Pages, state: CalendarState, wide: Boolean, bottom: Dp) {
    BackHandler(onBack = pages::back)
    val frame = PageFrame(pages::back, wide, bottom)
    when (route) {
        Route.Inbox -> InboxPage(frame) { state.opened = it }
        Route.Settings -> SettingsPage(frame, pages::open)
        Route.Search -> SearchPage(frame) { state.opened = it }
        is Route.Project -> ProjectPage(route.id, frame)
        Route.Admin -> AdminPage(frame, pages::open)
        is Route.SharedProject -> SharedProjectPage(route.id, frame)
    }
}

class PageFrame(val back: () -> Unit, val wide: Boolean, val bottom: Dp)

@Composable
fun Page(
    title: String,
    frame: PageFrame,
    left: @Composable ColumnScope.() -> Unit,
    right: @Composable ColumnScope.() -> Unit,
) = Column(
    Modifier.fillMaxSize().background(LocalPalette.current.panel).imePadding()
        .then(if (frame.wide) Modifier else Modifier.statusBarsPadding())
        .verticalScroll(rememberScrollState()).padding(24.dp, 16.dp, 24.dp, frame.bottom),
) {
    RoundButton(Lucide.ArrowLeft, stringResource(R.string.common_back), Modifier.padding(bottom = 12.dp), onClick = frame.back)
    Text(title, Modifier.semantics { heading() }, style = poster(64.sp))
    if (frame.wide) {
        Row(Modifier.padding(top = 32.dp), Arrangement.spacedBy(40.dp)) {
            Column(Modifier.weight(1f), Arrangement.spacedBy(40.dp), content = left)
            Column(Modifier.weight(1f), Arrangement.spacedBy(40.dp), content = right)
        }
    } else {
        Column(Modifier.padding(top = 32.dp), Arrangement.spacedBy(40.dp)) {
            left()
            right()
        }
    }
}

@Composable
fun Section(
    title: String,
    action: @Composable () -> Unit = {},
    content: @Composable ColumnScope.() -> Unit,
) = Column {
    Row(
        Modifier.fillMaxWidth().heightIn(min = 40.dp).padding(bottom = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(title, Modifier.weight(1f).semantics { heading() }, style = poster(36.sp))
        action()
    }
    Column(verticalArrangement = Arrangement.spacedBy(12.dp), content = content)
}

@Composable
fun Soft(text: String) = Text(text, color = LocalPalette.current.soft)

@Composable
fun LinkRow(label: String, warning: String? = null, open: () -> Unit) {
    val palette = LocalPalette.current
    Row(
        Modifier.fillMaxWidth().heightIn(min = 48.dp).clip(RoundedCornerShape(16.dp)).background(palette.hover)
            .clickable(role = Role.Button, onClick = open).padding(horizontal = 16.dp),
        Arrangement.spacedBy(12.dp),
        Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f).padding(vertical = 8.dp)) {
            Text(label, style = Strong, maxLines = 1, overflow = TextOverflow.Ellipsis)
            if (warning != null) Text(warning, color = palette.danger, style = Small)
        }
        Icon(Lucide.ChevronRight, null, Modifier.size(18.dp), palette.soft)
    }
}

@Composable
fun SlabRow(title: String, color: String, detail: String? = null, open: () -> Unit) {
    val palette = LocalPalette.current
    val tones = remember(palette, color) { tones(palette, color) }
    Column(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(18.dp)).background(tones.slab)
            .clickable(role = Role.Button, onClick = open).padding(16.dp, 14.dp),
    ) {
        Text(title, color = tones.ink, style = poster(30.sp))
        if (detail != null) Text(detail, color = tones.soft, style = SmallStrong)
    }
}

@Composable
fun Entry(title: String, detail: String, actions: @Composable () -> Unit) = FlowRow(
    Modifier.fillMaxWidth(),
    Arrangement.spacedBy(8.dp),
    Arrangement.spacedBy(8.dp),
    itemVerticalAlignment = Alignment.CenterVertically,
) {
    Column(Modifier.weight(1f).widthIn(min = 160.dp)) {
        Text(title, style = Bold, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Text(detail, color = LocalPalette.current.soft, style = Small, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) { actions() }
}
