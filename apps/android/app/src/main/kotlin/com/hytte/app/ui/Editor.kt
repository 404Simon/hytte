package com.hytte.app.ui

import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.clearText
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.hytte.app.client.Audience
import com.hytte.app.client.CalendarId
import com.hytte.app.client.Draft
import com.hytte.app.client.Email
import com.hytte.app.client.EventView
import com.hytte.app.client.OccurrenceId
import com.hytte.app.client.ProjectView
import com.hytte.app.client.Repeat
import com.hytte.app.client.RepeatEnd
import com.hytte.app.client.Rule
import com.hytte.app.client.Scope
import com.hytte.app.client.TitleReader
import com.hytte.app.client.UserId
import com.hytte.app.client.When
import com.hytte.app.client.draftFollowing
import com.hytte.app.client.draftInviting
import com.hytte.app.client.draftStarting
import java.time.LocalDate
import java.time.LocalDateTime

private const val USUAL_COUNT = 10u
private const val MOST_SUGGESTIONS = 4

enum class EndKind { NEVER, UNTIL, COUNT }

val RepeatEnd.kind
    get() = when (this) {
        RepeatEnd.Never -> EndKind.NEVER
        is RepeatEnd.Until -> EndKind.UNTIL
        is RepeatEnd.Count -> EndKind.COUNT
    }

class ScopeChoice(val event: OccurrenceId, val draft: Draft, val scopes: List<Scope>)

@Stable
class Editor(
    val event: EventView?,
    private val initial: Draft,
    val targets: List<ProjectView>,
    private val knownGuests: List<Email>,
    private val titles: TitleReader?,
) {
    var draft by mutableStateOf(initial)
        private set
    var found by mutableStateOf<When?>(null)
        private set
    var choice by mutableStateOf<ScopeChoice?>(null)
    val title = TextFieldState(initial.title)
    val location = TextFieldState(initial.location)
    val description = TextFieldState(initial.description)
    val guest = TextFieldState()
    val count = TextFieldState("${(initial.repeat?.end as? RepeatEnd.Count)?.count ?: USUAL_COUNT}")

    val readsTitle get() = titles != null
    val project get() = targets.find { project -> project.calendars.any { it.id == draft.calendar } }
    val calendar get() = project?.calendars?.find { it.id == draft.calendar }
    val invitesByEmail get() = project?.isPersonal == true && calendar?.access != null

    val suggestions: List<Email>
        get() {
            val typed = guest.text.trim().toString().lowercase()
            if (typed.isEmpty()) return emptyList()
            return knownGuests.filter { typed in it && it !in draft.guests }.take(MOST_SUGGESTIONS)
        }

    fun readTitle(today: LocalDate) {
        val typed = title.text.trim().toString()
        val sentence = titles?.read(typed, today, initial.start.toLocalDate())
        draft = draft.copy(title = sentence?.title.orEmpty().ifEmpty { typed })
        if (sentence?.`when` == found) return
        found = sentence?.`when`
        found?.let { draft = draftFollowing(draft, it) }
    }

    fun choose(calendar: CalendarId) {
        val before = project?.id
        draft = draft.copy(calendar = calendar)
        if (project?.id != before) invite(Audience.Everyone)
    }

    fun setAllDay(allDay: Boolean) {
        draft = draft.copy(allDay = allDay)
    }

    fun start(moment: LocalDateTime) {
        draft = draftStarting(draft, moment)
    }

    fun end(moment: LocalDateTime) {
        draft = draft.copy(end = moment)
    }

    fun repeat(rule: Rule?) {
        val end = draft.repeat?.end ?: RepeatEnd.Never
        draft = draft.copy(repeat = rule?.let { Repeat(it, end) })
    }

    fun repeatUntil(end: RepeatEnd) {
        draft = draft.copy(repeat = draft.repeat?.copy(end = end))
    }

    fun repeatUntil(kind: EndKind) = repeatUntil(
        when (kind) {
            EndKind.NEVER -> RepeatEnd.Never
            EndKind.UNTIL -> RepeatEnd.Until(draft.start.toLocalDate().plusMonths(1))
            EndKind.COUNT -> RepeatEnd.Count(USUAL_COUNT)
        },
    )

    fun invite(audience: Audience) {
        draft = draft.copy(audience = audience)
    }

    fun invite(member: UserId, isInvited: Boolean) {
        val chosen = (draft.audience as? Audience.Chosen)?.v1 ?: return
        invite(Audience.Chosen(if (isInvited) chosen + member else chosen - member))
    }

    fun addGuest(email: String = guest.text.toString()) {
        draft = draftInviting(draft, email)
        guest.clearText()
    }

    fun removeGuest(email: String) {
        draft = draft.copy(guests = draft.guests - email)
    }

    fun setVideoCall(videoCall: Boolean) {
        draft = draft.copy(videoCall = videoCall)
    }

    fun finished(): Draft? {
        val typed = draft.copy(location = "${location.text}", description = "${description.text}")
        val counted = if (typed.repeat?.end is RepeatEnd.Count) {
            val count = count.text.trim().toString().toUIntOrNull()?.takeIf { it > 0u } ?: return null
            typed.copy(repeat = typed.repeat?.copy(end = RepeatEnd.Count(count)))
        } else {
            typed
        }
        return if (invitesByEmail) draftInviting(counted, "${guest.text}")
        else counted.copy(guests = initial.guests, videoCall = initial.videoCall)
    }

    fun isUnchanged(finished: Draft) = event != null && finished == initial
}
