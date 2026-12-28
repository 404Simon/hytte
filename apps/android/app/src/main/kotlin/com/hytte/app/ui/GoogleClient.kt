package com.hytte.app.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import com.composables.icons.lucide.ExternalLink
import com.composables.icons.lucide.Lucide
import com.hytte.app.R

private const val CONSOLE = "https://console.cloud.google.com"

private val Steps = listOf(
    "/projectcreate" to R.string.admin_google_steps_project,
    "/apis/library/calendar-json.googleapis.com" to R.string.admin_google_steps_api,
    "/auth/overview" to R.string.admin_google_steps_consent,
    "/auth/audience" to R.string.admin_google_steps_testers,
    "/auth/clients/create" to R.string.admin_google_steps_client,
)

@Composable
fun GoogleClient(client: String?, refresh: () -> Unit) {
    var isChanging by remember { mutableStateOf(false) }
    Section(stringResource(R.string.admin_google_title)) {
        Soft(client?.let { stringResource(R.string.admin_google_configured, it) } ?: stringResource(R.string.admin_google_text))
        SmallButton(stringResource(if (client == null) R.string.admin_google_guide else R.string.admin_google_change)) {
            isChanging = true
        }
    }
    if (isChanging) ClientSheet({ isChanging = false }, refresh)
}

@Composable
private fun ClientSheet(close: () -> Unit, refresh: () -> Unit) {
    val id = remember { TextFieldState() }
    val secret = remember { TextFieldState() }
    val submission = rememberSubmission()
    val hytte = LocalHytte.current
    val redirect = remember { hytte.googleRedirect() }

    fun save() {
        val clientId = id.filled() ?: return
        val clientSecret = secret.filled() ?: return
        submission.run(work = { setGoogleClient(clientId, clientSecret) }) {
            refresh()
            close()
        }
    }

    Sheet(stringResource(R.string.admin_google_title), close) {
        Guide()
        if (redirect != null) Labelled(stringResource(R.string.admin_google_redirect)) { LinkField(redirect) }
        Soft(stringResource(R.string.admin_google_warning))
        Soft(stringResource(R.string.admin_google_publish))
        Field(id, stringResource(R.string.admin_google_clientId), keyboard = KeyboardType.Ascii)
        Field(secret, stringResource(R.string.admin_google_clientSecret), keyboard = KeyboardType.Password, onDone = ::save)
        Problem(submission.problem)
        PrimaryButton(stringResource(R.string.common_save), busy = submission.isBusy, onClick = ::save)
    }
}

@Composable
private fun Guide() = Column {
    val browser = LocalUriHandler.current
    val palette = LocalPalette.current
    Steps.forEachIndexed { index, (path, text) ->
        Row(
            Modifier.fillMaxWidth().heightIn(min = 48.dp)
                .clickable(role = Role.Button) { browser.openUri("$CONSOLE$path") },
            Arrangement.spacedBy(12.dp),
            Alignment.CenterVertically,
        ) {
            Text("${index + 1}.", color = palette.soft, style = SmallStrong)
            Text(stringResource(text), Modifier.weight(1f), style = Strong)
            Icon(Lucide.ExternalLink, null, Modifier.size(16.dp), palette.soft)
        }
    }
}
