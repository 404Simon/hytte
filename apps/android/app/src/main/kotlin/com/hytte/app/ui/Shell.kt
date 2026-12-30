package com.hytte.app.ui

import androidx.compose.animation.Crossfade
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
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
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.movableContentOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.composables.icons.lucide.Inbox
import com.composables.icons.lucide.Lucide
import com.composables.icons.lucide.Plus
import com.composables.icons.lucide.Search
import com.composables.icons.lucide.UserRound
import com.hytte.app.R
import com.hytte.app.client.Destination
import com.hytte.app.mayNotify
import java.time.LocalDate
import java.time.LocalDateTime

private const val PHONE_DAYS = 3
private const val VIEW_FADE_MILLIS = 150
val WideFrom = 600.dp
private val TabBarHeight = 64.dp
private val FrameShape = RoundedCornerShape(24.dp)
private val RailWidth = 76.dp
private val LogoShape = RoundedCornerShape(8.dp)
private val RailItemShape = RoundedCornerShape(18.dp)

@Composable
fun Shell() {
    val language by rememberUpdatedState(LocalCopy.current.overview.language)
    val hytte = LocalHytte.current
    val scope = rememberCoroutineScope()
    val notices = remember { Notices(scope, hytte) { language } }
    val pages = rememberPages()
    AskForNotifications()
    CompositionLocalProvider(LocalNotices provides notices, LocalPages provides pages) { Frame(pages) }
}

@Composable
private fun AskForNotifications() {
    val context = LocalContext.current
    val ask = rememberNotificationRequest {}
    val remindsHere = LocalCopy.current.overview.reminders
    LaunchedEffect(Unit) { if (remindsHere && !context.mayNotify()) ask() }
}

private class NavigationItem(
    val icon: ImageVector,
    val label: String,
    val isSelected: Boolean,
    val count: Int = 0,
    val show: () -> Unit,
)

@Composable
private fun Frame(pages: Pages) = Box(Modifier.fillMaxSize()) {
    val palette = LocalPalette.current
    val wide = LocalWindowInfo.current.containerDpSize.width >= WideFrom
    val state = rememberCalendarState(wide, LocalNow.current.toLocalDate())
    val create = rememberCreate(state)
    val links = LocalLinks.current
    LaunchedEffect(links.current) {
        when (val destination = links.current) {
            is Destination.Event -> {
                links.current = null
                state.opened = destination.v1
            }
            is Destination.Google -> pages.show(Route.Settings)
            null -> {}
        }
    }
    OpenImports(state)
    val views = CalendarView.entries.map { view ->
        val isSelected = pages.current == null && view == state.view
        NavigationItem(view.icon, stringResource(view.label), isSelected) {
            pages.show(null)
            state.view = view
        }
    }
    val search = NavigationItem(
        Lucide.Search,
        stringResource(R.string.search_title),
        pages.root == Route.Search,
    ) { pages.show(Route.Search) }
    val inbox = NavigationItem(
        Lucide.Inbox,
        stringResource(R.string.inbox_title),
        pages.root == Route.Inbox,
        LocalCopy.current.overview.inboxCount.toInt(),
    ) { pages.show(Route.Inbox) }
    val settings = NavigationItem(
        Lucide.UserRound,
        stringResource(R.string.settings_title),
        pages.root == Route.Settings,
    ) { pages.show(Route.Settings) }
    val content = remember {
        movableContentOf<Boolean, Dp, (LocalDate, LocalDateTime?) -> Unit> { wide, bottom, create ->
            Content(state, pages, wide, bottom, create)
        }
    }
    if (wide) {
        val frame = Modifier.padding(start = RailWidth, top = 8.dp, end = 8.dp, bottom = 8.dp)
        Box(Modifier.fillMaxSize().background(palette.side).systemBarsPadding()) {
            SidebarStage(pages, RailWidth, FrameShape, frame, { hidden ->
                Rail(views + search, listOf(inbox, settings), hidden, { pages.open(OpenSidebar) }) {
                    create(state.day, null)
                }
            }) { content(true, 24.dp, create) }
        }
    } else {
        val navigation = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()
        Box(Modifier.fillMaxSize().background(palette.side)) {
            SidebarStage(pages) {
                content(false, navigation + TabBarHeight + 32.dp, create)
                TabBar(views + inbox, Modifier.align(Alignment.BottomCenter)) { create(state.day, null) }
            }
        }
    }
    EventSheet(state, wide)
    NoticeArea(Modifier.align(Alignment.BottomCenter).navigationBarsPadding().padding(bottom = if (wide) 24.dp else 96.dp))
    EventDialogs(state)
    if (pages.current != Route.Inbox) InvitePrompt()
}

@Composable
private fun Content(
    state: CalendarState,
    pages: Pages,
    wide: Boolean,
    bottom: Dp,
    create: (LocalDate, LocalDateTime?) -> Unit,
) {
    val route = pages.current
    if (route != null) return PageContent(route, pages, state, wide, bottom)
    val daysInWeek = if (wide) WEEK else PHONE_DAYS
    Column(Modifier.fillMaxSize().background(LocalPalette.current.panel)) {
        CalendarHeader(state, wide, daysInWeek, pages::open)
        Crossfade(state.view, animationSpec = tween(VIEW_FADE_MILLIS), label = "view") { view ->
            when (view) {
                CalendarView.MONTH -> MonthView(state, wide, bottom)
                CalendarView.WEEK -> WeekView(state, wide, daysInWeek, bottom) { create(it.toLocalDate(), it) }
                CalendarView.AGENDA -> Agenda(state.day, bottom) { state.opened = it }
            }
        }
    }
}

@Composable
private fun Rail(
    views: List<NavigationItem>,
    pages: List<NavigationItem>,
    modifier: Modifier,
    openSidebar: () -> Unit,
    create: () -> Unit,
) = Column(
    modifier.width(RailWidth).fillMaxHeight().padding(vertical = 16.dp),
    Arrangement.spacedBy(8.dp),
    Alignment.CenterHorizontally,
) {
    WithHiddenDot(LocalPalette.current.side) { label ->
        LogoMark(
            Modifier.clip(LogoShape).clickable(role = Role.Button, onClick = openSidebar)
                .semantics { contentDescription = label },
        )
    }
    CreateButton(Modifier.padding(vertical = 8.dp), create)
    views.forEach { RailItem(it) }
    Spacer(Modifier.weight(1f))
    pages.forEach { RailItem(it) }
}

@Composable
private fun RailItem(item: NavigationItem) {
    val palette = LocalPalette.current
    Box(
        Modifier.size(52.dp).clip(RailItemShape).background(if (item.isSelected) palette.hover else Color.Transparent)
            .selectable(item.isSelected, role = Role.Tab, onClick = item.show),
        Alignment.Center,
    ) { ItemIcon(item, item.label, if (item.isSelected) palette.ink else palette.soft) }
}

@Composable
private fun TabBar(items: List<NavigationItem>, modifier: Modifier, create: () -> Unit) = Row(
    modifier.navigationBarsPadding().padding(12.dp).shadow(16.dp, CircleShape)
        .background(LocalPalette.current.panel.copy(alpha = 0.95f)).fillMaxWidth().height(TabBarHeight).padding(6.dp),
    Arrangement.spacedBy(2.dp),
) {
    val palette = LocalPalette.current
    items.forEach { item ->
        val ink = if (item.isSelected) palette.ink else palette.soft
        Column(
            Modifier.weight(1f).height(TabBarHeight - 12.dp).clip(CircleShape)
                .background(if (item.isSelected) palette.hover else Color.Transparent)
                .selectable(item.isSelected, role = Role.Tab, onClick = item.show),
            Arrangement.Center,
            Alignment.CenterHorizontally,
        ) {
            ItemIcon(item, null, ink)
            Text(item.label, color = ink, style = TinyStrong)
        }
    }
    CreateButton(onClick = create)
}

@Composable
private fun ItemIcon(item: NavigationItem, label: String?, ink: Color) = Box {
    Icon(item.icon, label, Modifier.size(22.dp), ink)
    Badge(item.count, Modifier.offset(12.dp, (-6).dp))
}

@Composable
private fun CreateButton(modifier: Modifier = Modifier, onClick: () -> Unit) {
    val palette = LocalPalette.current
    Box(
        modifier.size(52.dp).clip(CircleShape).background(palette.accent).clickable(role = Role.Button, onClick = onClick),
        Alignment.Center,
    ) { Icon(Lucide.Plus, stringResource(R.string.editor_create), Modifier.size(24.dp), palette.onAccent) }
}
