package com.hytte.app.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import com.composables.icons.lucide.Lucide
import com.composables.icons.lucide.Plus
import com.hytte.app.R
import com.hytte.app.client.AccountId
import com.hytte.app.client.Destination
import com.hytte.app.client.GoogleAccount
import com.hytte.app.client.GoogleCalendar
import java.net.HttpURLConnection.HTTP_BAD_GATEWAY
import java.net.HttpURLConnection.HTTP_FORBIDDEN
import java.net.HttpURLConnection.HTTP_NOT_FOUND

@Composable
fun GoogleAccounts() {
    val copy = LocalCopy.current
    val links = LocalLinks.current
    var version by remember { mutableIntStateOf(0) }
    val google = fetched(copy, version) { google() }
    var openedId by remember { mutableStateOf<AccountId?>(null) }
    val submission = rememberSubmission()
    val logIn = rememberGoogleLogin(submission)
    val cancelled = stringResource(R.string.google_cancelled)
    val messages = mapOf(
        HTTP_FORBIDDEN to stringResource(R.string.google_missingAccess),
        HTTP_NOT_FOUND to cancelled,
        HTTP_BAD_GATEWAY to stringResource(R.string.google_failed),
    )
    LaunchedEffect(links.current) {
        val answer = links.current as? Destination.Google ?: return@LaunchedEffect
        links.current = null
        val login = answer.v1
        if (login == null) {
            submission.problem = cancelled
        } else {
            submission.run(messages, { finishGoogleLogin(login) }) {
                version++
                openedId = it
            }
        }
    }
    val connect: @Composable () -> Unit = {
        if (google?.configured == true) {
            RoundButton(Lucide.Plus, stringResource(R.string.google_connect), onClick = logIn)
        }
    }
    Section(stringResource(R.string.google_title), connect) {
        Soft(stringResource(if (google?.configured == false) R.string.google_notConfigured else R.string.google_text))
        google?.accounts?.forEach { account ->
            val warning = if (account.expired) stringResource(R.string.google_expired) else null
            LinkRow(account.email, warning) { openedId = account.id }
        }
        Problem(submission.problem)
    }
    val opened = google?.accounts?.find { it.id == openedId } ?: return
    AccountSheet(opened, logIn, { openedId = null }) { version++ }
}

@Composable
private fun rememberGoogleLogin(submission: Submission): () -> Unit {
    val browser = LocalUriHandler.current
    val messages = mapOf(HTTP_BAD_GATEWAY to stringResource(R.string.google_failed))
    return { submission.run(messages, { startGoogleLogin() }) { page -> page?.let(browser::openUri) } }
}

@Composable
private fun AccountSheet(account: GoogleAccount, logIn: () -> Unit, close: () -> Unit, refresh: () -> Unit) {
    var isDisconnecting by remember { mutableStateOf(false) }
    if (isDisconnecting) {
        return ConfirmSheet(
            stringResource(R.string.google_disconnectTitle, account.email),
            stringResource(R.string.google_disconnectText),
            stringResource(R.string.google_disconnect),
            close,
            work = { disconnectGoogle(account.id) },
            done = refresh,
        )
    }
    Sheet(stringResource(R.string.google_title), close) {
        Text(account.email, style = Strong, maxLines = 1, overflow = TextOverflow.Ellipsis)
        if (account.expired) {
            Problem(stringResource(R.string.google_expired))
            PrimaryButton(stringResource(R.string.google_renew)) {
                close()
                logIn()
            }
        } else {
            ChosenCalendars(account.id)
        }
        QuietButton(stringResource(R.string.google_disconnect)) { isDisconnecting = true }
    }
}

@Composable
private fun ChosenCalendars(account: AccountId) = Column {
    var calendars by remember { mutableStateOf<List<GoogleCalendar>>(emptyList()) }
    val loading = rememberSubmission()
    val messages = mapOf(HTTP_BAD_GATEWAY to stringResource(R.string.google_failed))
    LaunchedEffect(account) { loading.run(messages, { googleCalendars(account) }) { calendars = it } }
    Soft(stringResource(R.string.google_choose))
    calendars.forEach { calendar ->
        key(calendar.id) {
            val submission = rememberSubmission()
            val subscription = calendar.subscriptionId
            Toggle(calendar.name, (subscription != null) != submission.isBusy) {
                submission.run(
                    messages,
                    {
                        if (subscription == null) addGoogleCalendar(account, calendar.id)
                        else deleteSubscription(subscription)
                        googleCalendars(account)
                    },
                ) { calendars = it }
            }
            Problem(submission.problem)
        }
    }
    Problem(loading.problem)
}
