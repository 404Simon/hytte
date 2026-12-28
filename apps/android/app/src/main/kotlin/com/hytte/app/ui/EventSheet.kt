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
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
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
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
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
import androidx.compose.ui.semantics.Role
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
import com.composables.icons.lucide.Pencil
import com.composables.icons.lucide.Phone
import com.composables.icons.lucide.Repeat
import com.composables.icons.lucide.TextAlignStart
import com.composables.icons.lucide.Trash2
import com.composables.icons.lucide.UserRound
import com.composables.icons.lucide.Video
import com.composables.icons.lucide.X
import com.hytte.app.R
import com.hytte.app.client.Answer
import com.hytte.app.client.Call
import com.hytte.app.client.CallKind
import com.hytte.app.client.EventView
import com.hytte.app.client.ExtrasView
import com.hytte.app.client.Failure
import com.hytte.app.client.Member
import com.hytte.app.client.Person
import com.hytte.app.client.ProjectId
import com.hytte.app.client.reminderText
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

@Composable
fun BoxScope.EventSheet(state: CalendarState, wide: Boolean) {
    val copy = LocalCopy.current
    var event by remember { mutableStateOf<EventView?>(null) }
    val members = membersOf(event?.projectId)
    LaunchedEffect(copy, state.opened, members) { event = state.opened?.let { copy.event(it, members) } }
    var shown by remember { mutableStateOf<EventView?>(null) }
    event?.let { shown = it }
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
        shown?.let { EventDetails(it, state, frame.fillMaxHeight(), wide, close) }
    }
}

@Composable
fun membersOf(project: ProjectId?): List<Member> {
    val hytte = LocalHytte.current
    val members by produceState(emptyList(), project) {
        value = emptyList()
        value = try {
            withContext(Dispatchers.Default) { project?.let { hytte.members(it) }.orEmpty() }
        } catch (_: Failure) {
            emptyList()
        }
    }
    return members
}

@Composable
private fun EventDetails(
    event: EventView,
    state: CalendarState,
    modifier: Modifier,
    wide: Boolean,
    close: () -> Unit,
) {
    val palette = LocalPalette.current
    val edit = rememberEdit(state)
    val tones = remember(palette, event.color) { tones(palette, event.color) }
    Box(modifier.background(palette.panel).pointerInput(Unit) { detectTapGestures {} }) {
        Box(Modifier.fillMaxWidth().height(480.dp).background(Brush.verticalGradient(listOf(tones.slab, palette.panel))))
        Column(
            Modifier.fillMaxSize().verticalScroll(rememberScrollState())
                .then(if (wide) Modifier else Modifier.statusBarsPadding().navigationBarsPadding())
                .semantics { paneTitle = event.title },
        ) {
            Row(Modifier.padding(14.dp), Arrangement.spacedBy(8.dp)) {
                val fill = palette.panel.copy(alpha = 0.45f)
                RoundButton(Lucide.X, stringResource(R.string.common_close), fill = fill, onClick = close)
                Spacer(Modifier.weight(1f))
                if (event.isEditable) {
                    RoundButton(Lucide.Pencil, stringResource(R.string.event_edit), fill = fill) { edit(event) }
                    RoundButton(Lucide.Trash2, stringResource(R.string.event_delete), fill = fill) {
                        state.dialog = EventDialog.Delete(event)
                    }
                }
            }
            SelectionContainer {
                Column(Modifier.padding(24.dp, 24.dp, 24.dp, 40.dp)) {
                    Text(event.title, Modifier.semantics { heading() }, style = poster(60.sp))
                    Text(event.`when`, Modifier.padding(top = 12.dp), style = Strong)
                    event.extras?.calls?.find { it.kind == CallKind.VIDEO }?.let { JoinCall(it) }
                    if (event.isAsked) Answers(event, tones)
                    if (event.people.isNotEmpty()) Guests(event.people, tones)
                    Rows(event) { state.dialog = EventDialog.Remind(event) }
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
private fun Answers(event: EventView, tones: Tones) {
    val submission = rememberSubmission()
    val free = LocalPalette.current.panel.copy(alpha = 0.55f)
    Column(Modifier.padding(top = 24.dp), Arrangement.spacedBy(8.dp)) {
        Row(Modifier.selectableGroup(), Arrangement.spacedBy(8.dp)) {
            Answer.entries.forEach { answer ->
                val isGiven = answer == event.answer
                Box(
                    Modifier.weight(1f).height(48.dp).clip(CircleShape).background(if (isGiven) tones.ink else free)
                        .selectable(isGiven, !submission.isBusy, Role.RadioButton) {
                            submission.run(work = { answer(event.event, event.answeredDate, answer) })
                        },
                    Alignment.Center,
                ) {
                    val ink = if (isGiven) tones.slab else LocalPalette.current.ink
                    Text(stringResource(answerOf(answer)), color = ink, style = Bold)
                }
            }
        }
        Problem(submission.problem)
    }
}

private fun answerOf(answer: Answer) = when (answer) {
    Answer.YES -> R.string.event_answers_yes
    Answer.MAYBE -> R.string.event_answers_maybe
    Answer.NO -> R.string.event_answers_no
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
private fun Rows(event: EventView, remind: () -> Unit) = Column(
    Modifier.padding(top = 28.dp),
    Arrangement.spacedBy(16.dp),
) {
    val language = LocalCopy.current.overview.language
    val reminders = event.reminders.run {
        minutes.joinToString("\n") { reminderText(it, isAllDay, language) }
    }
    if (event.location.isNotEmpty()) TextRow(Lucide.MapPin, withLinks(event.location))
    event.repeat?.let { TextRow(Lucide.Repeat, it) }
    IconRow(Lucide.Bell, Modifier.fillMaxWidth().clickable(role = Role.Button, onClick = remind)) {
        Text(reminders.ifEmpty { stringResource(R.string.reminders_none) })
    }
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
