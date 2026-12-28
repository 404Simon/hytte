package com.hytte.app.ui

import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import com.hytte.app.R
import com.hytte.app.client.Answer
import com.hytte.app.client.AnswerFilter
import com.hytte.app.client.CalendarId
import com.hytte.app.client.EventSearch
import com.hytte.app.client.Filters
import com.hytte.app.client.KnownPerson
import com.hytte.app.client.Repetition
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

val NoFilters = Filters(emptySet(), null, null, null, AnswerFilter.Any, Repetition.ANY)

private val Answers = listOf(AnswerFilter.Any) +
    listOf(Answer.YES, Answer.MAYBE, Answer.NO, null).map { AnswerFilter.Is(it) }

@Composable
fun SearchFilters(filters: Filters, search: EventSearch?, change: (Filters) -> Unit) = Column(
    Modifier.fillMaxWidth().background(LocalPalette.current.raised, RoundedCornerShape(24.dp)).padding(16.dp),
    Arrangement.spacedBy(16.dp),
) {
    CalendarFilter(filters.calendars) { change(filters.copy(calendars = it)) }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalArrangement = Arrangement.spacedBy(16.dp)) {
        val from = stringResource(R.string.search_from)
        val to = stringResource(R.string.search_to)
        Labelled(from) {
            DayButton(from, filters.from) { day ->
                change(filters.copy(from = day, to = filters.to?.takeIf { it >= day }))
            }
        }
        Labelled(to) {
            DayButton(to, filters.to) { day ->
                change(filters.copy(to = day, from = filters.from?.takeIf { it <= day }))
            }
        }
        PersonFilter(filters.email, search) { change(filters.copy(email = it)) }
        SelectFilter(R.string.search_answer, filters.answer, Answers, { stringResource(textOf(it)) }) {
            change(filters.copy(answer = it))
        }
        SelectFilter(R.string.search_repetition, filters.repetition, Repetition.entries, { stringResource(textOf(it)) }) {
            change(filters.copy(repetition = it))
        }
    }
    if (filters != NoFilters) QuietButton(stringResource(R.string.search_clear)) { change(NoFilters) }
}

@Composable
private fun CalendarFilter(chosen: Set<CalendarId>, choose: (Set<CalendarId>) -> Unit) =
    Labelled(stringResource(R.string.search_calendars)) {
        val projects = LocalCopy.current.overview.projects.filter { it.calendars.isNotEmpty() }
        projects.forEach { project ->
            val ids = project.calendars.map { it.id }.toSet()
            val isComplete = chosen.containsAll(ids)
            Text(
                project.name,
                Modifier.toggleable(isComplete, role = Role.Checkbox) { choose(if (it) chosen + ids else chosen - ids) }
                    .padding(top = 4.dp),
                style = SmallBold,
            )
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                project.calendars.forEach { calendar ->
                    val isChosen = calendar.id in chosen
                    val toggle = Modifier.toggleable(isChosen, role = Role.Checkbox) {
                        choose(if (it) chosen + calendar.id else chosen - calendar.id)
                    }
                    Chip(calendar.name, isChosen, toggle, calendar.color)
                }
            }
        }
    }

@Composable
private fun PersonFilter(email: String?, search: EventSearch?, choose: (String?) -> Unit) {
    val people by produceState(emptyList<KnownPerson>(), search) {
        value = withContext(Dispatchers.Default) { search?.people().orEmpty() }
    }
    val names = remember(people) { people.associate { it.email to it.name } }
    val anyone = stringResource(R.string.search_anyone)
    SelectFilter(R.string.search_person, email, listOf(null) + names.keys, { names[it] ?: anyone }, choose)
}

@Composable
private fun <T> SelectFilter(
    @StringRes title: Int,
    value: T,
    options: List<T>,
    text: @Composable (T) -> String,
    choose: (T) -> Unit,
) {
    val label = stringResource(title)
    Labelled(label) { Select(label, value, options, text, choose) }
}

private fun textOf(filter: AnswerFilter) = when (filter) {
    AnswerFilter.Any -> R.string.search_anyAnswer
    is AnswerFilter.Is -> when (filter.v1) {
        Answer.YES -> R.string.event_answered_yes
        Answer.MAYBE -> R.string.event_answered_maybe
        Answer.NO -> R.string.event_answered_no
        null -> R.string.event_answered_none
    }
}

private fun textOf(repetition: Repetition) = when (repetition) {
    Repetition.ANY -> R.string.search_repetitions_any
    Repetition.REPEATING -> R.string.search_repetitions_repeating
    Repetition.SINGLE -> R.string.search_repetitions_single
}
