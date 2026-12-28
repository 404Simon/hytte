package com.hytte.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.composables.icons.lucide.Bell
import com.composables.icons.lucide.CalendarDays
import com.composables.icons.lucide.CircleDashed
import com.composables.icons.lucide.DoorOpen
import com.composables.icons.lucide.ExternalLink
import com.composables.icons.lucide.Lock
import com.composables.icons.lucide.Lucide
import com.composables.icons.lucide.MapPin
import com.composables.icons.lucide.Paperclip
import com.composables.icons.lucide.Phone
import com.composables.icons.lucide.Repeat
import com.composables.icons.lucide.TextAlignStart
import com.composables.icons.lucide.UserRound
import com.composables.icons.lucide.Video
import com.composables.icons.lucide.X
import com.hytte.app.Copy
import com.hytte.app.R
import com.hytte.app.client.Answer
import com.hytte.app.client.Call
import com.hytte.app.client.CallKind
import com.hytte.app.client.EventView
import com.hytte.app.client.ExtrasView
import com.hytte.app.client.Failure
import com.hytte.app.client.Hytte
import com.hytte.app.client.Member
import com.hytte.app.client.Person

@Composable
fun BoxScope.EventSheet(hytte: Hytte, copy: Copy, state: CalendarState, wide: Boolean) {
    val project = state.opened?.let { copy.event(it, emptyList()) }?.projectId
    val members by produceState(emptyList<Member>(), project) {
        value = emptyList()
        if (project != null) value = membersOf(hytte, project)
    }
    val event = remember(copy, state.opened, members) { state.opened?.let { copy.event(it, members) } }
    var shown by remember { mutableStateOf(event) }
    if (event != null) shown = event
    val close = { state.opened = null }
    BackHandler(event != null, close)
    if (wide) {
        AnimatedVisibility(event != null, enter = fadeIn(), exit = fadeOut()) {
            Box(
                Modifier.fillMaxSize().background(LocalPalette.current.scrim)
                    .pointerInput(Unit) { detectTapGestures { close() } },
            )
        }
    }
    AnimatedVisibility(
        event != null,
        Modifier.align(Alignment.CenterEnd),
        enter = if (wide) slideInHorizontally { it } else slideInVertically { it },
        exit = if (wide) slideOutHorizontally { it } else slideOutVertically { it },
    ) {
        val frame = if (wide) {
            Modifier.systemBarsPadding().padding(12.dp).width(400.dp).clip(RoundedCornerShape(20.dp))
        } else {
            Modifier.fillMaxWidth()
        }
        shown?.let { EventDetails(it, frame.fillMaxHeight(), wide, close) }
    }
}

private suspend fun membersOf(hytte: Hytte, project: String) = try {
    hytte.members(project)
} catch (_: Failure) {
    emptyList()
}

@Composable
private fun EventDetails(event: EventView, modifier: Modifier, wide: Boolean, close: () -> Unit) {
    val palette = LocalPalette.current
    val tones = remember(palette, event.color) { tones(palette, event.color) }
    Box(modifier.background(palette.panel).pointerInput(Unit) { detectTapGestures {} }) {
        Box(Modifier.fillMaxWidth().height(480.dp).background(Brush.verticalGradient(listOf(tones.slab, palette.panel))))
        Column(
            Modifier.fillMaxSize().verticalScroll(rememberScrollState())
                .then(if (wide) Modifier else Modifier.statusBarsPadding().navigationBarsPadding())
                .semantics { paneTitle = event.title },
        ) {
            RoundButton(
                Lucide.X,
                stringResource(R.string.common_close),
                Modifier.padding(14.dp),
                palette.panel.copy(alpha = 0.45f),
                close,
            )
            SelectionContainer {
                Column(Modifier.padding(24.dp, 24.dp, 24.dp, 40.dp)) {
                    Text(event.title, Modifier.semantics { heading() }, style = poster(60.sp))
                    Text(event.`when`, Modifier.padding(top = 12.dp), style = Strong)
                    event.extras?.calls?.find { it.kind == CallKind.VIDEO }?.let { JoinCall(it) }
                    if (event.people.isNotEmpty()) Guests(event.people, tones)
                    Rows(event)
                }
            }
        }
    }
}

@Composable
private fun JoinCall(call: Call) {
    val uris = LocalUriHandler.current
    Column(Modifier.padding(top = 24.dp), Arrangement.spacedBy(4.dp)) {
        PrimaryButton(stringResource(R.string.event_join)) { uris.openUri(call.url) }
        Code(call)
    }
}

@Composable
private fun Code(call: Call) {
    val code = call.code ?: return
    Text(stringResource(R.string.event_code, code), color = LocalPalette.current.soft, style = Small)
}

@Composable
private fun Guests(people: List<Person>, tones: Tones) = Column(
    Modifier.padding(top = 28.dp),
    Arrangement.spacedBy(10.dp),
) {
    val soft = LocalPalette.current.soft
    Text(stringResource(R.string.event_guests), color = soft, style = SmallBold)
    people.forEach { person ->
        Row(
            Modifier.fillMaxWidth(),
            Arrangement.spacedBy(12.dp),
            Alignment.CenterVertically,
        ) {
            Box(Modifier.size(32.dp).background(tones.slab, CircleShape), Alignment.Center) {
                Text(person.name.take(1).uppercase(), color = tones.ink, style = poster(18.sp))
            }
            Column(Modifier.weight(1f)) {
                Text(person.name, style = Strong, maxLines = 1, overflow = TextOverflow.Ellipsis)
                if (person.notes.isNotEmpty()) Text(person.notes, color = soft, style = Small)
            }
            Text(stringResource(answered(person.answer)), color = soft, style = SmallStrong)
        }
    }
}

private fun answered(answer: Answer?) = when (answer) {
    Answer.YES -> R.string.event_answered_yes
    Answer.MAYBE -> R.string.event_answered_maybe
    Answer.NO -> R.string.event_answered_no
    null -> R.string.event_answered_none
}

@Composable
private fun Rows(event: EventView) = Column(Modifier.padding(top = 28.dp), Arrangement.spacedBy(16.dp)) {
    if (event.location.isNotEmpty()) TextRow(Lucide.MapPin, withLinks(event.location))
    event.repeat?.let { TextRow(Lucide.Repeat, it) }
    TextRow(Lucide.Bell, event.reminders.joinToString("\n").ifEmpty { stringResource(R.string.reminders_none) })
    IconRow(Lucide.CalendarDays) {
        Column {
            Text(event.calendar)
            Text(event.project, color = LocalPalette.current.soft, style = Small)
        }
    }
    if (event.description.isNotEmpty()) TextRow(Lucide.TextAlignStart, withLinks(event.description))
    event.extras?.let { ExtraRows(it) }
}

@Composable
private fun ExtraRows(extras: ExtrasView) {
    if (extras.callRequested) TextRow(Lucide.Video, stringResource(R.string.event_callRequested))
    if (extras.rooms.isNotEmpty()) TextRow(Lucide.DoorOpen, extras.rooms.joinToString("\n"))
    extras.calls.filter { it.kind != CallKind.VIDEO }.forEach { call ->
        val label = if (call.kind == CallKind.MORE) stringResource(R.string.event_moreCalls) else call.label ?: call.url
        IconRow(Lucide.Phone) {
            Column {
                Text(linkTo(call.url, label))
                Code(call)
            }
        }
    }
    extras.attachments.forEach { TextRow(Lucide.Paperclip, linkTo(it.url, it.title.ifEmpty { it.url })) }
    extras.organizer?.let { TextRow(Lucide.UserRound, stringResource(R.string.event_organizer, it)) }
    extras.creator?.let { TextRow(Lucide.UserRound, stringResource(R.string.event_creator, it)) }
    if (extras.`private`) TextRow(Lucide.Lock, stringResource(R.string.event_private))
    if (extras.free) TextRow(Lucide.CircleDashed, stringResource(R.string.event_free))
    extras.url?.let { TextRow(Lucide.ExternalLink, linkTo(it, stringResource(R.string.event_openInGoogle))) }
}

@Composable
private fun TextRow(icon: ImageVector, text: String) = TextRow(icon, AnnotatedString(text))

@Composable
private fun TextRow(icon: ImageVector, text: AnnotatedString) = IconRow(icon) { Text(text) }
