package com.hytte.app.ui

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.TextFieldDecorator
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.composables.icons.lucide.Lucide
import com.composables.icons.lucide.Plus
import com.composables.icons.lucide.X
import com.hytte.app.CalendarFileTypes
import com.hytte.app.R
import com.hytte.app.client.Audience
import com.hytte.app.client.Draft
import com.hytte.app.client.Member
import com.hytte.app.client.OccurrenceId
import com.hytte.app.client.Repeat
import com.hytte.app.client.RepeatEnd
import com.hytte.app.client.Rule
import com.hytte.app.client.Scope
import com.hytte.app.client.ruleText
import com.hytte.app.client.usualRules
import com.hytte.app.importFiles
import java.net.HttpURLConnection.HTTP_CONFLICT
import kotlinx.coroutines.launch

private const val HTTP_UNPROCESSABLE = 422

@Composable
fun EditorSheet(
    state: CalendarState,
    editor: Editor,
    close: () -> Unit,
    skip: (() -> Unit)? = null,
    notes: List<String> = emptyList(),
) {
    val notices = LocalNotices.current
    val today = LocalNow.current.toLocalDate()
    val submission = rememberSubmission()
    val focus = remember { FocusRequester() }
    val invalid = stringResource(R.string.editor_invalid)
    val messages = mapOf(HTTP_CONFLICT to stringResource(R.string.editor_cannotMove), HTTP_UNPROCESSABLE to invalid)
    val created = stringResource(R.string.editor_created, editor.calendar?.name.orEmpty())
    val changed = stringResource(R.string.editor_changed)

    fun saveNew(draft: Draft) = submission.run(messages, { create(draft) }) { id ->
        state.day = draft.start.toLocalDate()
        notices.show(created) { delete(id, Scope.ALL) }
        (skip ?: close)()
    }

    fun saveChange(id: OccurrenceId, draft: Draft, scope: Scope) =
        submission.run(messages, { change(id, draft, scope) }) { changedId ->
            state.opened = changedId
            notices.show(changed)
            close()
        }

    fun submit() {
        editor.readTitle(today)
        val draft = editor.finished()
        val event = editor.event
        when {
            editor.draft.title.isEmpty() -> focus.requestFocus()
            draft == null -> submission.problem = invalid
            editor.isUnchanged(draft) -> close()
            event == null -> saveNew(draft)
            event.repeat == null -> saveChange(event.id, draft, Scope.ALL)
            else -> submission.run(work = { scopesFor(event.id, draft) }) { editor.choice = ScopeChoice(event.id, draft, it) }
        }
    }

    LaunchedEffect(editor) {
        if (editor.readsTitle) focus.requestFocus()
    }
    LaunchedEffect(editor.title.text) { editor.readTitle(today) }

    val title = stringResource(if (editor.event == null) R.string.editor_create else R.string.editor_change)
    val choice = editor.choice
    if (choice != null) {
        Sheet(title, close) {
            Text(stringResource(R.string.editor_whichOnes), color = LocalPalette.current.soft)
            ScopeButtons(choice.scopes, !submission.isBusy) { saveChange(choice.event, choice.draft, it) }
            Problem(submission.problem)
            QuietButton(stringResource(R.string.common_back)) { editor.choice = null }
        }
    } else {
        Sheet(
            title,
            close,
            footer = {
                val leave = if (skip == null) R.string.common_cancel else R.string.imports_skip
                QuietButton(stringResource(leave), Modifier.weight(1f), onClick = skip ?: close)
                val label = if (editor.event == null) R.string.editor_add else R.string.common_save
                PrimaryButton(stringResource(label), Modifier.weight(1f), submission.isBusy, ::submit)
            },
        ) {
            notes.forEach { Soft(it) }
            if (editor.readsTitle) {
                SentenceField(editor, focus)
                ImportButton(close)
            } else {
                Field(editor.title, stringResource(R.string.editor_title), Modifier.focusRequester(focus))
            }
            Calendars(editor)
            Times(editor)
            Repeats(editor)
            Field(editor.location, stringResource(R.string.editor_location))
            Field(
                editor.description,
                stringResource(R.string.editor_description),
                lines = TextFieldLineLimits.MultiLine(minHeightInLines = 3),
            )
            Audiences(editor)
            if (editor.invitesByEmail) Guests(editor)
            Problem(submission.problem)
        }
    }
}

@Composable
fun ScopeButtons(scopes: List<Scope>, enabled: Boolean, choose: (Scope) -> Unit) = Column(
    verticalArrangement = Arrangement.spacedBy(8.dp),
) {
    scopes.forEach { scope ->
        val label = when (scope) {
            Scope.THIS -> R.string.event_scopes_this
            Scope.FOLLOWING -> R.string.event_scopes_following
            Scope.ALL -> R.string.event_scopes_all
        }
        QuietButton(stringResource(label), enabled = enabled) { choose(scope) }
    }
}

@Composable
private fun SentenceField(editor: Editor, focus: FocusRequester) = Column(
    verticalArrangement = Arrangement.spacedBy(4.dp),
) {
    val palette = LocalPalette.current
    val label = stringResource(R.string.editor_title)
    val example = stringResource(R.string.editor_example)
    val draft = editor.draft
    val hint = if (editor.found == null) {
        stringResource(R.string.editor_hint)
    } else {
        val time = if (draft.allDay) null else time(draft.start)
        listOfNotNull(draft.title, LocalDayFormat.current.longDay(draft.start), time).joinToString(" · ")
    }
    BasicTextField(
        editor.title,
        Modifier.fillMaxWidth().focusRequester(focus).semantics { contentDescription = label },
        textStyle = poster(36.sp).copy(color = palette.ink),
        keyboardOptions = KeyboardOptions(KeyboardCapitalization.Sentences, imeAction = ImeAction.Done),
        lineLimits = TextFieldLineLimits.SingleLine,
        cursorBrush = SolidColor(palette.accent),
        decorator = TextFieldDecorator { content ->
            if (editor.title.text.isEmpty()) Text(example, color = palette.faint, style = poster(36.sp), maxLines = 1)
            content()
        },
    )
    Text(hint, color = palette.soft, style = Small)
}

@Composable
private fun ImportButton(close: () -> Unit) {
    val context = LocalContext.current
    val links = LocalLinks.current
    val scope = rememberCoroutineScope()
    val picker = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { files ->
        if (files.isEmpty()) return@rememberLauncherForActivityResult
        scope.launch {
            links.imported = context.importFiles(files)
            close()
        }
    }
    SmallButton(stringResource(R.string.imports_open)) { picker.launch(CalendarFileTypes) }
}

@Composable
private fun Calendars(editor: Editor) = Labelled(stringResource(R.string.editor_calendar)) {
    FlowRow(
        Modifier.selectableGroup(),
        Arrangement.spacedBy(8.dp),
        Arrangement.spacedBy(8.dp),
    ) {
        editor.targets.flatMap { it.calendars }.forEach { calendar ->
            val isChosen = calendar.id == editor.draft.calendar
            val choose = Modifier.selectable(isChosen, role = Role.RadioButton) { editor.choose(calendar.id) }
            Chip(calendar.name, isChosen, choose, calendar.color)
        }
    }
}

@Composable
private fun Times(editor: Editor) = Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
    val draft = editor.draft
    val starts = stringResource(R.string.editor_starts)
    val ends = stringResource(R.string.editor_ends)
    Toggle(stringResource(R.string.calendar_allDay), draft.allDay, editor::setAllDay)
    Line(starts) {
        DayButton(starts, draft.start.toLocalDate()) { editor.start(it.atTime(draft.start.toLocalTime())) }
        if (!draft.allDay) {
            TimeButton(stringResource(R.string.editor_startTime), draft.start.toLocalTime()) {
                editor.start(draft.start.with(it))
            }
        }
    }
    Line(ends) {
        DayButton(ends, draft.end.toLocalDate()) { editor.end(it.atTime(draft.end.toLocalTime())) }
        if (!draft.allDay) {
            TimeButton(stringResource(R.string.editor_endTime), draft.end.toLocalTime()) {
                editor.end(draft.end.with(it))
            }
        }
    }
}

@Composable
private fun Repeats(editor: Editor) = Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
    val language = LocalCopy.current.overview.language
    val label = stringResource(R.string.editor_repeats)
    val repeat = editor.draft.repeat
    val rules = remember(repeat) { (listOf<Rule?>(null) + usualRules() + repeat?.rule).distinct() }
    Line(label) {
        Select(
            label,
            repeat?.rule,
            rules,
            { rule -> rule?.let { ruleText(it, language) } ?: stringResource(R.string.editor_repeatsNever) },
            editor::repeat,
        )
    }
    if (repeat != null) RepeatEnds(editor, repeat)
}

@Composable
private fun RepeatEnds(editor: Editor, repeat: Repeat) {
    val label = stringResource(R.string.editor_repeatEnds)
    Line(label) {
        Select(label, repeat.end.kind, EndKind.entries, { stringResource(textOf(it)) }, editor::repeatUntil)
    }
    when (val end = repeat.end) {
        RepeatEnd.Never -> {}
        is RepeatEnd.Until -> {
            val lastDay = stringResource(R.string.editor_lastDay)
            Line(lastDay) { DayButton(lastDay, end.date) { editor.repeatUntil(RepeatEnd.Until(it)) } }
        }
        is RepeatEnd.Count ->
            Field(editor.count, stringResource(R.string.editor_howOften), keyboard = KeyboardType.Number)
    }
}

private fun textOf(kind: EndKind) = when (kind) {
    EndKind.NEVER -> R.string.editor_repeatEnd_never
    EndKind.UNTIL -> R.string.editor_repeatEnd_until
    EndKind.COUNT -> R.string.editor_repeatEnd_count
}

@Composable
private fun Audiences(editor: Editor) {
    val shared = editor.project?.takeUnless { it.isPersonal }
    val members = membersOf(shared?.id)
    if (members.size < 2) return
    val audience = editor.draft.audience
    Labelled(stringResource(R.string.editor_audience)) {
        val options = listOf(R.string.editor_audiences_everyone, R.string.editor_audiences_chosen)
        Choice(options.map { stringResource(it) }, if (audience is Audience.Chosen) 1 else 0) { index ->
            editor.invite(if (index == 0) Audience.Everyone else Audience.Chosen(members.map(Member::id)))
        }
        if (audience is Audience.Chosen) {
            members.forEach { member ->
                Toggle(member.name, member.id in audience.v1) { editor.invite(member.id, it) }
            }
        }
    }
}

@Composable
private fun Guests(editor: Editor) = Labelled(stringResource(R.string.editor_guests)) {
    val palette = LocalPalette.current
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.Bottom) {
        Column(Modifier.weight(1f)) {
            Field(
                editor.guest,
                stringResource(R.string.account_email),
                placeholder = stringResource(R.string.editor_guestExample),
                keyboard = KeyboardType.Email,
                onDone = editor::addGuest,
            )
        }
        RoundButton(
            Lucide.Plus,
            stringResource(R.string.editor_addGuest),
            Modifier.padding(bottom = 4.dp),
            palette.hover,
            editor::addGuest,
        )
    }
    editor.suggestions.forEach { email ->
        Text(
            email,
            Modifier.fillMaxWidth().clickable(role = Role.Button) { editor.addGuest(email) }.padding(16.dp, 12.dp),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
    editor.draft.guests.forEach { email ->
        Row(Modifier.heightIn(min = 44.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(email, Modifier.weight(1f), style = Strong, maxLines = 1, overflow = TextOverflow.Ellipsis)
            RoundButton(Lucide.X, stringResource(R.string.editor_removeGuest, email)) { editor.removeGuest(email) }
        }
    }
    Text(stringResource(R.string.editor_guestHint), color = palette.soft, style = Small)
    Toggle(stringResource(R.string.editor_videoCall), editor.draft.videoCall, editor::setVideoCall)
}
