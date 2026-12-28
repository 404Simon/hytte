package com.hytte.app.ui

import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import com.hytte.app.R
import com.hytte.app.client.ProjectId
import com.hytte.app.client.ProjectRole
import com.hytte.app.client.ProjectView
import com.hytte.app.client.TrashView

@Composable
fun ProjectPage(id: ProjectId, frame: PageFrame, openSettings: () -> Unit) {
    val project = LocalCopy.current.overview.projects.find { it.id == id }
    val isOwner = project?.role == ProjectRole.OWNER
    Page(
        project?.name.orEmpty(),
        frame,
        left = {
            if (project != null) {
                Calendars(project, openSettings)
                Visibility(project)
                if (isOwner && !project.isPersonal) Manage(id, project.name, frame.back)
            }
        },
        right = {
            if (project != null) {
                if (!project.isPersonal) People(id, project.name, isOwner, frame.back)
                if (project.isManaged) Trash(project)
            }
        },
    )
}

@Composable
private fun Visibility(project: ProjectView) = Section(stringResource(R.string.projects_onlyForYou)) {
    val submission = rememberSubmission()
    Toggle(stringResource(R.string.sidebar_shown), project.isListed) { isListed ->
        submission.run(work = { listProject(project.id, isListed) })
    }
    Problem(submission.problem)
}

@Composable
fun Manage(id: ProjectId, name: String, back: () -> Unit) = Section(stringResource(R.string.projects_manage)) {
    val newName = remember { TextFieldState(name) }
    val submission = rememberSubmission()
    val notices = LocalNotices.current
    val saved = stringResource(R.string.projects_saved)
    var isDeleting by remember { mutableStateOf(false) }

    fun rename() {
        val filled = newName.filled() ?: return
        submission.run(work = { renameProject(id, filled) }) { notices.show(saved) }
    }

    Field(newName, stringResource(R.string.projects_rename), onDone = ::rename)
    Problem(submission.problem)
    PrimaryButton(stringResource(R.string.common_save), busy = submission.isBusy, onClick = ::rename)
    QuietButton(stringResource(R.string.projects_delete), ink = LocalPalette.current.danger) { isDeleting = true }
    if (isDeleting) {
        ConfirmSheet(
            stringResource(R.string.projects_deleteTitle, name),
            stringResource(R.string.projects_deleteText),
            stringResource(R.string.projects_delete),
            { isDeleting = false },
            work = { deleteProject(id) },
            done = back,
        )
    }
}

@Composable
private fun Trash(project: ProjectView) = Section(stringResource(R.string.projects_trash)) {
    val copy = LocalCopy.current
    val trash = fetched(copy) { trash(project.id, copy.overview.language) } ?: return@Section
    Soft(stringResource(if (trash.isEmpty()) R.string.projects_trashEmpty else R.string.projects_trashText))
    trash.forEach { item -> key(item.deleted) { TrashEntry(item) } }
}

@Composable
private fun TrashEntry(item: TrashView) {
    val submission = rememberSubmission()
    Entry(item.title, item.detail) {
        SmallButton(stringResource(R.string.projects_restore), enabled = !submission.isBusy) {
            submission.run(work = { restore(item.deleted) })
        }
    }
    Problem(submission.problem)
}
