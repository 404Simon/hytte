package com.hytte.app.ui

import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import com.composables.icons.lucide.Lucide
import com.composables.icons.lucide.Plus
import com.hytte.app.R
import com.hytte.app.client.Access
import com.hytte.app.client.CalendarDetails
import com.hytte.app.client.SubscriptionId
import com.hytte.app.client.SubscriptionView
import com.hytte.app.client.usualColor
import java.net.HttpURLConnection.HTTP_BAD_GATEWAY
import java.net.HttpURLConnection.HTTP_ENTITY_TOO_LARGE

private const val UNPROCESSABLE = 422

@Composable
fun Subscriptions() {
    val copy = LocalCopy.current
    var version by remember { mutableIntStateOf(0) }
    val refresh: () -> Unit = { version++ }
    val subscriptions = fetched(copy, version) { subscriptions(copy.overview.language) }.orEmpty()
    var isCreating by remember { mutableStateOf(false) }
    var openedId by remember { mutableStateOf<SubscriptionId?>(null) }
    Section(
        stringResource(R.string.subscriptions_title),
        { RoundButton(Lucide.Plus, stringResource(R.string.subscriptions_create), onClick = { isCreating = true }) },
    ) {
        Soft(stringResource(R.string.subscriptions_text))
        subscriptions.forEach { subscription ->
            SlabRow(subscription.name, subscription.color, subscription.status) { openedId = subscription.id }
        }
    }
    val opened = subscriptions.find { it.id == openedId }
    if (isCreating) NewSubscriptionSheet({ isCreating = false }, refresh)
    if (opened != null) SubscriptionSheet(opened, { openedId = null }, refresh)
}

@Composable
private fun NewSubscriptionSheet(close: () -> Unit, refresh: () -> Unit) {
    val address = remember { TextFieldState() }
    val name = remember { TextFieldState() }
    var color by remember { mutableStateOf(usualColor()) }
    val submission = rememberSubmission()
    val notices = LocalNotices.current
    val created = stringResource(R.string.subscriptions_created, "${name.text}")
    val messages = mapOf(
        HTTP_ENTITY_TOO_LARGE to stringResource(R.string.subscriptions_tooLarge),
        UNPROCESSABLE to stringResource(R.string.subscriptions_notACalendar),
        HTTP_BAD_GATEWAY to stringResource(R.string.subscriptions_unreachable),
    )

    fun submit() {
        val source = address.filled() ?: return
        val details = CalendarDetails(color, name.filled() ?: return)
        submission.run(messages, { subscribe(source, details) }) {
            refresh()
            notices.show(created)
            close()
        }
    }

    Sheet(stringResource(R.string.subscriptions_create), close) {
        Field(address, stringResource(R.string.subscriptions_address), keyboard = KeyboardType.Uri)
        Text(stringResource(R.string.subscriptions_addressHint), color = LocalPalette.current.soft, style = Small)
        Field(name, stringResource(R.string.calendars_name))
        ColorField(color) { color = it }
        Problem(submission.problem)
        PrimaryButton(stringResource(R.string.subscriptions_subscribe), busy = submission.isBusy, onClick = ::submit)
    }
}

@Composable
private fun SubscriptionSheet(subscription: SubscriptionView, close: () -> Unit, refresh: () -> Unit) {
    val name = remember { TextFieldState(subscription.name) }
    var color by remember { mutableStateOf(subscription.color) }
    var isDeleting by remember { mutableStateOf(false) }
    val submission = rememberSubmission()

    fun save() {
        val details = CalendarDetails(color, name.filled() ?: return)
        submission.run(work = { changeSubscription(subscription.id, details) }) {
            refresh()
            close()
        }
    }

    if (isDeleting) {
        return ConfirmSheet(
            stringResource(R.string.subscriptions_deleteTitle, subscription.name),
            stringResource(R.string.subscriptions_deleteText),
            stringResource(R.string.subscriptions_delete),
            close,
            work = { deleteSubscription(subscription.id) },
            done = refresh,
        )
    }
    Sheet(subscription.name, close) {
        Places(subscription, refresh)
        Field(name, stringResource(R.string.calendars_name))
        ColorField(color) { color = it }
        Problem(submission.problem)
        PrimaryButton(stringResource(R.string.common_save), busy = submission.isBusy, onClick = ::save)
        QuietButton(stringResource(R.string.subscriptions_delete), ink = LocalPalette.current.danger) { isDeleting = true }
    }
}

@Composable
private fun Places(subscription: SubscriptionView, refresh: () -> Unit) {
    val submission = rememberSubmission()
    val projects = LocalCopy.current.overview.projects.filter { it.isManaged || it.id in subscription.links }
    val offered = listOf(null, Access.BUSY, Access.DETAILS) + listOfNotNull(Access.EDIT.takeIf { subscription.isEditable })
    Labelled(stringResource(R.string.subscriptions_projects)) {
        Text(stringResource(R.string.subscriptions_accessHint), color = LocalPalette.current.soft, style = Small)
        projects.forEach { project ->
            Line(project.name) {
                Select(project.name, subscription.links[project.id], offered, { stringResource(textOf(it)) }) { access ->
                    submission.run(work = { showSubscription(subscription.id, project.id, access) }) { refresh() }
                }
            }
        }
        Problem(submission.problem)
    }
}

private fun textOf(access: Access?) = when (access) {
    null -> R.string.subscriptions_access_none
    Access.BUSY -> R.string.subscriptions_access_busy
    Access.DETAILS -> R.string.subscriptions_access_details
    Access.EDIT -> R.string.subscriptions_access_edit
}
