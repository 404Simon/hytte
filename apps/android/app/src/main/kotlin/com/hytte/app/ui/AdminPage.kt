package com.hytte.app.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import com.hytte.app.R
import com.hytte.app.client.Email
import com.hytte.app.client.InviteView
import com.hytte.app.client.ProjectId
import com.hytte.app.client.Role
import com.hytte.app.client.SharedProject
import com.hytte.app.client.User
import java.net.HttpURLConnection.HTTP_BAD_GATEWAY
import java.net.HttpURLConnection.HTTP_CONFLICT
import java.net.HttpURLConnection.HTTP_NOT_IMPLEMENTED

@Composable
fun AdminPage(frame: PageFrame, open: (Route) -> Unit) {
    val language = LocalCopy.current.overview.language
    var version by remember { mutableIntStateOf(0) }
    val refresh: () -> Unit = { version++ }
    val admin = fetched(version) { admin(language) }
    Page(
        stringResource(R.string.admin_title),
        frame,
        left = { admin?.let { Users(it.people, refresh) } },
        right = {
            if (admin != null) {
                OpenInvites(admin.invites, refresh)
                OwnersInvite(admin.ownersInvite, refresh)
                SharedProjects(admin.projects) { open(Route.SharedProject(it)) }
                GoogleClient(admin.googleClient, refresh)
            }
        },
    )
}

@Composable
fun SharedProjectPage(id: ProjectId, frame: PageFrame) {
    val project = fetched(id) { sharedProjects().find { it.id == id } }
    Page(
        project?.name.orEmpty(),
        frame,
        left = { project?.let { People(id, it.name, isManaged = true, frame.back) } },
        right = { project?.let { Manage(id, it.name, frame.back) } },
    )
}

@Composable
private fun Users(people: List<User>, refresh: () -> Unit) = Section(stringResource(R.string.admin_people)) {
    people.forEach { user -> key(user.id) { UserEntry(user, refresh) } }
}

@Composable
private fun UserEntry(user: User, refresh: () -> Unit) {
    val messages = mapOf(HTTP_CONFLICT to stringResource(R.string.admin_lastAdmin))
    val submission = rememberSubmission()
    var isRemoving by remember { mutableStateOf(false) }
    var resetLink by remember { mutableStateOf<String?>(null) }
    val reset = stringResource(R.string.admin_reset)
    Entry(user.name, user.email) {
        val label = stringResource(R.string.admin_roleOf, user.name)
        Select(label, user.role, Role.entries.reversed(), { stringResource(textOf(it)) }) { role ->
            submission.run(messages, { changeUserRole(user.id, role) }) { refresh() }
        }
        SmallButton(reset, enabled = !submission.isBusy) {
            submission.run(work = { passwordResetLink(user.id) }) { resetLink = it }
        }
        SmallButton(stringResource(R.string.admin_remove)) { isRemoving = true }
    }
    Problem(submission.problem)
    resetLink?.let { link ->
        SharedLinkSheet(reset, stringResource(R.string.admin_resetFor, user.name), link) { resetLink = null }
    }
    if (isRemoving) {
        ConfirmSheet(
            stringResource(R.string.admin_removeTitle, user.name),
            stringResource(R.string.admin_removeText),
            stringResource(R.string.admin_remove),
            { isRemoving = false },
            messages,
            { removeUser(user.id) },
            refresh,
        )
    }
}

private fun textOf(role: Role) = when (role) {
    Role.MEMBER -> R.string.admin_roles_member
    Role.ADMIN -> R.string.admin_roles_admin
}

@Composable
private fun OpenInvites(invites: List<InviteView>, refresh: () -> Unit) {
    var isInviting by remember { mutableStateOf(false) }
    Section(
        stringResource(R.string.admin_openInvites),
        { SmallButton(stringResource(R.string.admin_invite)) { isInviting = true } },
    ) {
        invites.forEach { invite -> key(invite.id) { OpenInvite(invite, refresh) } }
    }
    if (isInviting) InvitePersonSheet({ isInviting = false }, refresh)
}

@Composable
private fun OpenInvite(invite: InviteView, refresh: () -> Unit) {
    val submission = rememberSubmission()
    Entry(invite.name, invite.until) {
        SmallButton(stringResource(R.string.projects_revoke), enabled = !submission.isBusy) {
            submission.run(work = { revokePersonInvite(invite.id) }) { refresh() }
        }
    }
    Problem(submission.problem)
}

@Composable
private fun InvitePersonSheet(close: () -> Unit, refresh: () -> Unit) {
    val email = remember { TextFieldState() }
    val submission = rememberSubmission()
    var link by remember { mutableStateOf<String?>(null) }
    val title = stringResource(R.string.admin_inviteTitle)
    val messages = mapOf(
        HTTP_CONFLICT to stringResource(R.string.admin_taken),
        HTTP_NOT_IMPLEMENTED to stringResource(R.string.admin_mailDisabled),
        HTTP_BAD_GATEWAY to stringResource(R.string.admin_mailFailed),
    )

    fun submit() = submission.run(messages, { invitePerson(email.filled()) }) {
        link = it
        refresh()
    }

    link?.let { return SharedLinkSheet(title, stringResource(R.string.admin_linkReady), it, close) }
    Sheet(title, close) {
        Field(email, stringResource(R.string.admin_email), keyboard = KeyboardType.Email, onDone = ::submit)
        Text(stringResource(R.string.admin_emailHint), color = LocalPalette.current.soft, style = Small)
        Problem(submission.problem)
        PrimaryButton(stringResource(R.string.admin_create), busy = submission.isBusy, onClick = ::submit)
    }
}

@Composable
private fun OwnersInvite(isAllowed: Boolean, refresh: () -> Unit) = Column {
    val submission = rememberSubmission()
    Toggle(stringResource(R.string.admin_ownersInvite), isAllowed) { allowed ->
        submission.run(work = { letOwnersInvite(allowed) }) { refresh() }
    }
    Problem(submission.problem)
}

@Composable
private fun SharedProjects(projects: List<SharedProject>, open: (ProjectId) -> Unit) =
    Section(stringResource(R.string.admin_projects)) {
        if (projects.isEmpty()) Soft(stringResource(R.string.admin_noProjects))
        projects.forEach { project -> LinkRow(project.name) { open(project.id) } }
    }
