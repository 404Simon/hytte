package com.hytte.app.ui

import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import com.composables.icons.lucide.Lucide
import com.composables.icons.lucide.Plus
import com.hytte.app.R
import com.hytte.app.client.CalendarDetails
import com.hytte.app.client.CalendarId
import com.hytte.app.client.CalendarView
import com.hytte.app.client.DefaultReminders
import com.hytte.app.client.Preferences
import com.hytte.app.client.ProjectView
import com.hytte.app.client.usualColor

@Composable
fun Calendars(project: ProjectView) {
    var isCreating by remember { mutableStateOf(false) }
    var openedId by remember { mutableStateOf<CalendarId?>(null) }
    val create: @Composable () -> Unit = {
        if (project.isManaged) {
            RoundButton(Lucide.Plus, stringResource(R.string.calendars_create), onClick = { isCreating = true })
        }
    }
    Section(stringResource(R.string.calendars_title), create) {
        if (project.calendars.isEmpty()) Soft(stringResource(R.string.projects_noCalendars))
        project.calendars.forEach { calendar -> SlabRow(calendar.name, calendar.color) { openedId = calendar.id } }
    }
    val opened = project.calendars.find { it.id == openedId }
    if (isCreating) NewCalendarSheet(project) { isCreating = false }
    if (opened != null) CalendarSheet(project, opened) { openedId = null }
}

@Stable
private class CalendarForm(calendar: CalendarView?) {
    val before = calendar?.preferences ?: Preferences(null, DefaultReminders(emptyList(), emptyList()))
    val name = TextFieldState(calendar?.name.orEmpty())
    var color by mutableStateOf(calendar?.sharedColor ?: usualColor())
    var timed by mutableStateOf(before.reminders.timed.toSet())
    var allDay by mutableStateOf(before.reminders.allDay.toSet())

    fun details() = name.filled()?.let { CalendarDetails(color, it) }

    fun preferences() = before.copy(reminders = DefaultReminders(allDay.sorted(), timed.sorted()))
}

@Composable
private fun NewCalendarSheet(project: ProjectView, close: () -> Unit) {
    val pages = LocalPages.current
    val form = remember { CalendarForm(null) }
    val submission = rememberSubmission()

    fun save() {
        val details = form.details() ?: return
        submission.run(work = { createCalendar(project.id, details, form.preferences()) }) { close() }
    }

    Sheet(stringResource(R.string.calendars_create), close) {
        DetailFields(form)
        DefaultReminderFields(form, close)
        Problem(submission.problem)
        PrimaryButton(stringResource(R.string.common_save), busy = submission.isBusy, onClick = ::save)
        TextLink(stringResource(R.string.subscriptions_open)) { pages.show(Route.Settings) }
    }
}

@Composable
private fun CalendarSheet(project: ProjectView, calendar: CalendarView, close: () -> Unit) {
    val pages = LocalPages.current
    val form = remember { CalendarForm(calendar) }
    val submission = rememberSubmission()
    val notices = LocalNotices.current
    val deleted = stringResource(R.string.calendars_deleted, calendar.name)
    val isSubscribed = calendar.access != null
    val isEditable = project.isManaged && !isSubscribed
    var isRemoving by remember { mutableStateOf(false) }

    fun save() {
        val details = form.details() ?: return
        submission.run(
            work = {
                if (isEditable) changeCalendar(project.id, calendar.id, details)
                prefer(project.id, calendar.id, form.preferences())
            },
        ) { close() }
    }

    fun delete() = submission.run(work = { deleteCalendar(project.id, calendar.id) }) { trashed ->
        notices.show(deleted) { restore(trashed) }
        close()
    }

    if (isRemoving) return RemoveSheet(project, calendar, close)
    Sheet(if (project.isManaged) stringResource(R.string.calendars_edit, calendar.name) else calendar.name, close) {
        if (isSubscribed) Soft(stringResource(R.string.subscriptions_readOnly))
        Toggle(stringResource(R.string.sidebar_shown), calendar.isListed) { isListed ->
            notices.attempt({ listCalendar(calendar.id, isListed) })
        }
        if (isEditable) DetailFields(form)
        DefaultReminderFields(form, close)
        Problem(submission.problem)
        PrimaryButton(stringResource(R.string.common_save), busy = submission.isBusy, onClick = ::save)
        val danger = LocalPalette.current.danger
        if (isEditable) {
            QuietButton(stringResource(R.string.calendars_delete), enabled = !submission.isBusy, ink = danger, onClick = ::delete)
        } else if (project.isPersonal) {
            TextLink(stringResource(R.string.subscriptions_manage)) { pages.show(Route.Settings) }
        } else if (project.isManaged) {
            QuietButton(stringResource(R.string.subscriptions_remove), ink = danger) { isRemoving = true }
        }
    }
}

@Composable
private fun RemoveSheet(project: ProjectView, calendar: CalendarView, close: () -> Unit) = ConfirmSheet(
    stringResource(R.string.subscriptions_removeTitle, calendar.name),
    stringResource(R.string.subscriptions_removeText),
    stringResource(R.string.subscriptions_remove),
    close,
    work = { deleteCalendar(project.id, calendar.id) },
)

@Composable
private fun DetailFields(form: CalendarForm) {
    Field(form.name, stringResource(R.string.calendars_name))
    ColorField(form.color) { form.color = it }
}

@Composable
private fun DefaultReminderFields(form: CalendarForm, close: () -> Unit) {
    val (allDay, timed) = form.before.reminders
    ReminderChips(stringResource(R.string.reminders_timed), timed, false, form.timed) { form.timed = it }
    ReminderChips(stringResource(R.string.reminders_allDay), allDay, true, form.allDay) { form.allDay = it }
    DeviceHint(close)
}
