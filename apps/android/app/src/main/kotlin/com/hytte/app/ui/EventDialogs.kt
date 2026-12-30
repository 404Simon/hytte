package com.hytte.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import com.hytte.app.R
import com.hytte.app.client.EventView
import com.hytte.app.client.Hytte
import com.hytte.app.client.Scope
import com.hytte.app.client.TitleReader
import java.time.LocalDate
import java.time.LocalDateTime

sealed interface EventDialog {
    class Edit(val editor: Editor) : EventDialog
    class Import(val editors: List<Editor>, val isComplete: Boolean) : EventDialog
    class Delete(val event: EventView) : EventDialog
    class Remind(val event: EventView) : EventDialog
}

@Composable
fun EventDialogs(state: CalendarState) {
    val close = { state.dialog = null }
    when (val dialog = state.dialog) {
        is EventDialog.Edit -> EditorSheet(state, dialog.editor, close)
        is EventDialog.Import -> ImportSheet(state, dialog, close)
        is EventDialog.Delete -> DeleteSheet(state, dialog.event, close)
        is EventDialog.Remind -> ReminderSheet(state, dialog.event, close)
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
fun OpenImports(state: CalendarState) {
    val links = LocalLinks.current
    val notices = LocalNotices.current
    val overview = LocalCopy.current.overview
    val noCalendar = stringResource(R.string.editor_noCalendar)
    val empty = stringResource(R.string.imports_empty)
    val isReady = overview.projects.isNotEmpty() && state.dialog == null
    LaunchedEffect(links.imported, isReady) {
        val imported = links.imported?.takeIf { isReady } ?: return@LaunchedEffect
        links.imported = null
        val editors: Hytte.() -> List<Editor>? = {
            importedDrafts(imported)?.map { draft ->
                Editor(null, draft, targets(null, overview.language), knownGuests(), null)
            }
        }
        notices.attempt(editors) {
            when {
                it == null -> notices.show(noCalendar)
                it.isEmpty() -> notices.show(empty)
                else -> state.dialog = EventDialog.Import(it, imported.isComplete())
            }
        }
    }
}

@Composable
private fun ImportSheet(state: CalendarState, dialog: EventDialog.Import, close: () -> Unit) {
    var index by remember(dialog) { mutableIntStateOf(0) }
    val count = dialog.editors.size
    val notes = listOfNotNull(
        stringResource(R.string.imports_position, "${index + 1}", "$count").takeIf { count > 1 },
        stringResource(R.string.imports_incomplete).takeUnless { dialog.isComplete },
    )
    val skip = { index += 1 }.takeIf { index < count - 1 }
    key(dialog, index) { EditorSheet(state, dialog.editors[index], close, skip, notes) }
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
private fun ReminderSheet(state: CalendarState, event: EventView, close: () -> Unit) {
    val submission = rememberSubmission()
    val (minutes, isAllDay, isOwn) = event.reminders
    var picked by remember { mutableStateOf(minutes.toSet()) }

    fun save(minutes: List<Int>?) = submission.run(work = { setReminders(event.event, minutes) }) { close() }

    Sheet(stringResource(R.string.reminders_title), close) {
        ReminderChips(stringResource(R.string.reminders_when), minutes, isAllDay, picked) { picked = it }
        DeviceHint {
            close()
            state.opened = null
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
