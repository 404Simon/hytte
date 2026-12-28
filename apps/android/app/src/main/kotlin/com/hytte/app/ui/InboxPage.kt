package com.hytte.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.hytte.app.R
import com.hytte.app.client.EventInviteView
import com.hytte.app.client.InboxView
import com.hytte.app.client.NewsView
import com.hytte.app.client.OccurrenceId
import com.hytte.app.client.ProjectInviteView

private val CardShape = RoundedCornerShape(24.dp)

@Composable
fun InboxPage(frame: PageFrame, open: (OccurrenceId) -> Unit) {
    val inbox by rememberInbox()
    Page(
        stringResource(R.string.inbox_title),
        frame,
        left = { inbox?.let { Invites(it, open) } },
        right = { inbox?.let { NewsList(it.news, open) } },
    )
}

@Composable
private fun rememberInbox(): State<InboxView?> {
    val copy = LocalCopy.current
    val today = LocalNow.current.toLocalDate()
    return produceState(null, copy, today) { value = copy.inbox(today) }
}

@Composable
fun InvitePrompt() {
    val inbox by rememberInbox()
    var isPostponed by rememberSaveable { mutableStateOf(false) }
    val invite = inbox?.projectInvites?.firstOrNull() ?: return
    if (isPostponed) return
    val submission = rememberSubmission()
    Sheet(invite.title, { isPostponed = true }, footer = { InviteAnswers(invite, submission) }) {
        Problem(submission.problem)
    }
}

@Composable
private fun Invites(inbox: InboxView, open: (OccurrenceId) -> Unit) = Section(stringResource(R.string.inbox_invites)) {
    inbox.projectInvites.forEach { ProjectInvite(it) }
    inbox.eventInvites.forEach { invite -> EventInvite(invite) { open(invite.next) } }
    if (inbox.projectInvites.isEmpty() && inbox.eventInvites.isEmpty()) Soft(stringResource(R.string.inbox_noInvites))
}

@Composable
private fun ProjectInvite(invite: ProjectInviteView) = Column(
    Modifier.fillMaxWidth().background(LocalPalette.current.raised, CardShape).padding(20.dp),
    Arrangement.spacedBy(16.dp),
) {
    val submission = rememberSubmission()
    Text(invite.title, style = poster(30.sp))
    Problem(submission.problem)
    Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) { InviteAnswers(invite, submission) }
}

@Composable
private fun RowScope.InviteAnswers(invite: ProjectInviteView, submission: Submission) {
    QuietButton(stringResource(R.string.invites_decline), Modifier.weight(1f), !submission.isBusy) {
        submission.run(work = { declineProjectInvite(invite.id) })
    }
    PrimaryButton(stringResource(R.string.invites_accept), Modifier.weight(1f), submission.isBusy) {
        submission.run(work = { acceptProjectInvite(invite.id) })
    }
}

@Composable
private fun EventInvite(invite: EventInviteView, open: () -> Unit) {
    val palette = LocalPalette.current
    val tones = remember(palette, invite.color) {
        invite.color?.let { tones(palette, it) } ?: Tones(palette.raised, palette.ink, palette.soft, palette.faint)
    }
    Column(
        Modifier.fillMaxWidth().clip(CardShape).background(tones.slab).clickable(onClick = open).padding(20.dp),
    ) {
        Text(invite.invited, color = tones.soft, style = SmallStrong)
        Text(invite.title, color = tones.ink, style = poster(36.sp))
        Text(invite.`when`, Modifier.padding(top = 4.dp), tones.ink, style = Strong)
        invite.repeat?.let { Text(it, color = tones.soft, style = SmallStrong) }
        Answers(invite.event, invite.date, null, tones)
    }
}

@Composable
private fun NewsList(news: List<NewsView>, open: (OccurrenceId) -> Unit) = Section(stringResource(R.string.inbox_news)) {
    val readBefore = remember { news.filter { it.isRead }.map { it.id }.toSet() }
    val newest = news.firstOrNull { !it.isRead }?.id
    val submission = rememberSubmission()
    LaunchedEffect(newest) { newest?.let { submission.run(work = { markRead(it) }) } }
    if (news.isEmpty()) Soft(stringResource(R.string.inbox_empty))
    Column { news.forEach { NewsRow(it, it.id !in readBefore, open) } }
}

@Composable
private fun NewsRow(news: NewsView, isNew: Boolean, open: (OccurrenceId) -> Unit) {
    val palette = LocalPalette.current
    val occurrence = news.occurrence
    val unread = stringResource(R.string.inbox_unread)
    Row(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(16.dp))
            .clickable(enabled = occurrence != null) { occurrence?.let(open) }.padding(vertical = 10.dp),
        Arrangement.spacedBy(12.dp),
    ) {
        Box(
            Modifier.padding(top = 8.dp).size(8.dp).background(if (isNew) palette.accent else Color.Transparent, CircleShape)
                .semantics { if (isNew) contentDescription = unread },
        )
        Column(Modifier.weight(1f)) {
            Text(news.title, style = Strong)
            news.detail?.let { Text(it, color = palette.soft, style = Small) }
        }
        Text(news.day, color = palette.faint, style = Small)
    }
}
