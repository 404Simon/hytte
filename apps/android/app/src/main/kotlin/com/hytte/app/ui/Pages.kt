package com.hytte.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.composables.icons.lucide.ArrowLeft
import com.composables.icons.lucide.Lucide
import com.hytte.app.R
import java.io.Serializable

enum class Route : Serializable { INBOX, SETTINGS }

@Stable
class Pages(routes: List<Route> = emptyList()) {
    private val stack = mutableStateListOf(*routes.toTypedArray())
    val current get() = stack.lastOrNull()

    fun show(route: Route?) {
        stack.clear()
        route?.let(stack::add)
    }

    fun back() {
        stack.removeAt(stack.lastIndex)
    }

    companion object {
        val Saver = listSaver<Pages, Route>(save = { it.stack.toList() }, restore = ::Pages)
    }
}

@Composable
fun rememberPages() = rememberSaveable(saver = Pages.Saver) { Pages() }

@Composable
fun PageContent(route: Route, state: CalendarState, back: () -> Unit, wide: Boolean, bottom: Dp) {
    BackHandler(onBack = back)
    val frame = PageFrame(back, wide, bottom)
    when (route) {
        Route.INBOX -> InboxPage(frame) { state.opened = it }
        Route.SETTINGS -> SettingsPage(frame)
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
    Modifier.fillMaxSize().background(LocalPalette.current.panel).imePadding().verticalScroll(rememberScrollState())
        .then(if (frame.wide) Modifier else Modifier.statusBarsPadding())
        .padding(24.dp, 16.dp, 24.dp, frame.bottom),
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
