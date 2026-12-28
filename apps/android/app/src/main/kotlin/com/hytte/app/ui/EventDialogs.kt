package com.hytte.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.selection.toggleable
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import com.hytte.app.R
import com.hytte.app.client.EventView
import com.hytte.app.client.Hytte
import com.hytte.app.client.Scope
import com.hytte.app.client.TitleReader
import com.hytte.app.client.offeredReminders
import com.hytte.app.client.reminderText
import java.time.LocalDate
import java.time.LocalDateTime

sealed interface EventDialog {
    class Edit(val editor: Editor) : EventDialog
    class Delete(val event: EventView) : EventDialog
    class Remind(val event: EventView) : EventDialog
}

@Composable
fun EventDialogs(state: CalendarState) {
    val close = { state.dialog = null }
    when (val dialog = state.dialog) {
        is EventDialog.Edit -> EditorSheet(state, dialog.editor, close)
        is EventDialog.Delete -> DeleteSheet(state, dialog.event, close)
        is EventDialog.Remind -> ReminderSheet(dialog.event, close)
        null -> {}
    }
}

@Composable
fun rememberCreate(state: CalendarState): (LocalDate, LocalDateTime?) -> Unit {
    val notices = LocalNotices.current
    val language = LocalCopy.current.overview.language
    val now = LocalNow.current
    val noCalendar = stringResource(R.string.editor_noCalendar)
    return { day, start ->
        val editor: Hytte.() -> Editor? = {
            newDraft(day, start, now)?.let {
                Editor(null, it, targets(null, language), knownGuests(), TitleReader(language))
            }
        }
        notices.attempt(editor) {
            if (it == null) notices.show(noCalendar) else state.dialog = EventDialog.Edit(it)
        }
    }
}

@Composable
fun rememberEdit(state: CalendarState): (EventView) -> Unit {
    val notices = LocalNotices.current
    val language = LocalCopy.current.overview.language
    return { event ->
        notices.attempt({ Editor(event, draftOf(event.id), targets(event.id, language), knownGuests(), null) }) {
            state.dialog = EventDialog.Edit(it)
        }
    }
}

@Composable
private fun DeleteSheet(state: CalendarState, event: EventView, close: () -> Unit) {
    val notices = LocalNotices.current
    val submission = rememberSubmission()
    val text = stringResource(R.string.event_deleted)

    fun moveToTrash(scope: Scope) = submission.run(work = { delete(event.id, scope) }) { deleted ->
        state.opened = null
        notices.show(text) { restore(deleted) }
        close()
    }

    val repeats = event.repeat != null
    Sheet(
        stringResource(R.string.event_confirmDelete),
        close,
        footer = {
            QuietButton(stringResource(R.string.common_cancel), Modifier.weight(1f), onClick = close)
            if (!repeats) {
                PrimaryButton(stringResource(R.string.event_delete), Modifier.weight(1f), submission.isBusy) {
                    moveToTrash(Scope.ALL)
                }
            }
        },
    ) {
        if (repeats) ScopeButtons(event.scopes, !submission.isBusy, ::moveToTrash)
        Problem(submission.problem)
    }
}

@Composable
private fun ReminderSheet(event: EventView, close: () -> Unit) {
    val language = LocalCopy.current.overview.language
    val submission = rememberSubmission()
    val (minutes, isAllDay, isOwn) = event.reminders
    val offered = remember { (offeredReminders(isAllDay) + minutes).toSortedSet() }
    var picked by remember { mutableStateOf(minutes.toSet()) }

    fun save(minutes: List<Int>?) = submission.run(work = { setReminders(event.event, minutes) }) { close() }

    Sheet(stringResource(R.string.reminders_title), close) {
        Labelled(stringResource(R.string.reminders_when)) {
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                offered.forEach { minutes ->
                    val isPicked = minutes in picked
                    val pick = Modifier.toggleable(isPicked, role = Role.Checkbox) {
                        picked = if (it) picked + minutes else picked - minutes
                    }
                    Chip(reminderText(minutes, isAllDay, language), isPicked, pick)
                }
            }
        }
        Problem(submission.problem)
        PrimaryButton(stringResource(R.string.common_save), busy = submission.isBusy) { save(picked.sorted()) }
        if (isOwn) {
            QuietButton(stringResource(R.string.reminders_useDefaults, event.calendar), enabled = !submission.isBusy) {
                save(null)
            }
        }
    }
}
