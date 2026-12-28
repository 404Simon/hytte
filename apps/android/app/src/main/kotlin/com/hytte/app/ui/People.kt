package com.hytte.app.ui

import android.content.ClipData
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalClipboard
import androidx.compose.ui.platform.toClipEntry
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import com.hytte.app.R
import com.hytte.app.client.Email
import com.hytte.app.client.Invited
import com.hytte.app.client.Member
import com.hytte.app.client.ProjectInvite
import com.hytte.app.client.ProjectRole
import com.hytte.app.client.ProjectView
import java.net.HttpURLConnection.HTTP_BAD_GATEWAY
import java.net.HttpURLConnection.HTTP_CONFLICT
import java.net.HttpURLConnection.HTTP_FORBIDDEN
import kotlinx.coroutines.launch

val ProjectView.isOwner get() = role == ProjectRole.OWNER

@Composable
fun People(project: ProjectView, leave: () -> Unit) {
    val copy = LocalCopy.current
    var version by remember { mutableIntStateOf(0) }
    var isInviting by remember { mutableStateOf(false) }
    val members = fetched(copy, version) { members(project.id) }.orEmpty()
    val invites = fetched(copy, version, project.isOwner) {
        if (project.isOwner) projectInvites(project.id) else emptyList()
    }.orEmpty()
    val refresh: () -> Unit = { version++ }
    Section(
        stringResource(R.string.projects_members),
        { if (project.isOwner) SmallButton(stringResource(R.string.projects_invite)) { isInviting = true } },
    ) {
        members.forEach { member -> key(member.id) { MemberEntry(project, member, refresh, leave) } }
        invites.forEach { invite -> key(invite.id) { InviteEntry(project, invite, refresh) } }
    }
    if (isInviting) InviteSheet(project, { isInviting = false }, refresh)
}

@Composable
private fun MemberEntry(project: ProjectView, member: Member, refresh: () -> Unit, leave: () -> Unit) {
    val isSelf = member.id == LocalCopy.current.overview.user?.id
    val messages = mapOf(HTTP_CONFLICT to stringResource(R.string.projects_lastOwner))
    val submission = rememberSubmission()
    var isRemoving by remember { mutableStateOf(false) }
    val remove = stringResource(if (isSelf) R.string.projects_leave else R.string.projects_remove)
    Entry(member.name, member.email) {
        if (project.isOwner) {
            RoleSelect(stringResource(R.string.projects_roleOf, member.name), member.role) { role ->
                submission.run(messages, { changeRole(project.id, member.id, role) }) { refresh() }
            }
        } else {
            Soft(stringResource(textOf(member.role)))
        }
        if (project.isOwner || isSelf) SmallButton(remove) { isRemoving = true }
    }
    Problem(submission.problem)
    if (isRemoving) {
        ConfirmSheet(
            if (isSelf) stringResource(R.string.projects_leaveTitle, project.name)
            else stringResource(R.string.projects_removeTitle, member.name),
            stringResource(R.string.projects_removeText),
            remove,
            { isRemoving = false },
            messages,
            { removeMember(project.id, member.id) },
            if (isSelf) leave else refresh,
        )
    }
}

@Composable
private fun InviteEntry(project: ProjectView, invite: ProjectInvite, refresh: () -> Unit) {
    val submission = rememberSubmission()
    val role = stringResource(textOf(invite.role))
    Entry(invite.email, "${stringResource(R.string.projects_invited)} · $role") {
        SmallButton(stringResource(R.string.projects_revoke), enabled = !submission.isBusy) {
            submission.run(work = { revokeInvite(project.id, invite.id) }) { refresh() }
        }
    }
    Problem(submission.problem)
}

@Composable
private fun InviteSheet(project: ProjectView, close: () -> Unit, refresh: () -> Unit) {
    var invited by remember { mutableStateOf<Invited?>(null) }
    Sheet(stringResource(R.string.projects_inviteTitle), close) {
        when (val done = invited) {
            null -> InviteForm(project) {
                invited = it
                refresh()
            }
            else -> InviteDone(done)
        }
    }
}

@Composable
private fun InviteForm(project: ProjectView, done: (Invited) -> Unit) {
    val email = remember { TextFieldState() }
    var role by remember { mutableStateOf(ProjectRole.EDITOR) }
    val submission = rememberSubmission()
    val messages = mapOf(
        HTTP_FORBIDDEN to stringResource(R.string.projects_newPeopleBlocked),
        HTTP_CONFLICT to stringResource(R.string.projects_alreadyIn),
        HTTP_BAD_GATEWAY to stringResource(R.string.projects_mailFailed),
    )

    fun submit() {
        val filled = email.filled() ?: return
        submission.run(messages, { invite(project.id, filled, role) }, done)
    }

    Field(email, stringResource(R.string.account_email), keyboard = KeyboardType.Email, onDone = ::submit)
    Labelled(stringResource(R.string.projects_role)) {
        RoleSelect(stringResource(R.string.projects_role), role) { role = it }
    }
    Problem(submission.problem)
    PrimaryButton(stringResource(R.string.projects_invite), busy = submission.isBusy, onClick = ::submit)
}

@Composable
private fun InviteDone(invited: Invited) {
    val link = invited.link ?: return Text(stringResource(R.string.projects_inviteDone, invited.email))
    Text(stringResource(R.string.projects_linkFor, invited.email))
    LinkField(link)
}

@Composable
private fun LinkField(link: String) {
    val clipboard = LocalClipboard.current
    val scope = rememberCoroutineScope()
    var isCopied by remember { mutableStateOf(false) }
    SelectionContainer {
        Text(link, Modifier.fillMaxWidth().background(LocalPalette.current.field, RoundedCornerShape(16.dp)).padding(16.dp, 12.dp))
    }
    PrimaryButton(stringResource(if (isCopied) R.string.common_copied else R.string.common_copyLink)) {
        scope.launch {
            clipboard.setClipEntry(ClipData.newPlainText(link, link).toClipEntry())
            isCopied = true
        }
    }
}

@Composable
private fun RoleSelect(label: String, role: ProjectRole, choose: (ProjectRole) -> Unit) =
    Select(label, role, ProjectRole.entries.reversed(), { stringResource(textOf(it)) }, choose)

private fun textOf(role: ProjectRole) = when (role) {
    ProjectRole.VIEWER -> R.string.projects_roles_viewer
    ProjectRole.EDITOR -> R.string.projects_roles_editor
    ProjectRole.OWNER -> R.string.projects_roles_owner
}
