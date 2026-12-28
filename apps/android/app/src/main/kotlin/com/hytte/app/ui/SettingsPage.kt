package com.hytte.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.clearText
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.hytte.app.R
import com.hytte.app.client.Language
import com.hytte.app.client.Theme
import java.net.HttpURLConnection.HTTP_FORBIDDEN

@Composable
fun SettingsPage(frame: PageFrame) = Page(
    stringResource(R.string.settings_title),
    frame,
    left = {
        Account()
        Looks()
    },
    right = { ChangePassword() },
)

@Composable
private fun Account() {
    val user = LocalCopy.current.overview.user ?: return
    val submission = rememberSubmission()
    Column {
        Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(user.name, style = Bold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text(user.email, color = LocalPalette.current.soft, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            QuietButton(stringResource(R.string.account_logOut), Modifier.width(120.dp), !submission.isBusy) {
                submission.run(work = { logOut() })
            }
        }
        Problem(submission.problem)
    }
}

@Composable
private fun Looks() = Column(verticalArrangement = Arrangement.spacedBy(20.dp)) {
    val overview = LocalCopy.current.overview
    val submission = rememberSubmission()
    Labelled(stringResource(R.string.settings_language)) {
        Choice(Language.entries.map(::nameOf), overview.language.ordinal) { index ->
            submission.run(work = { chooseLanguage(Language.entries[index]) })
        }
    }
    Labelled(stringResource(R.string.settings_appearance)) {
        Choice(Theme.entries.map { stringResource(textOf(it)) }, overview.theme.ordinal) { index ->
            submission.run(work = { chooseTheme(Theme.entries[index]) })
        }
    }
    Problem(submission.problem)
}

private fun nameOf(language: Language) = when (language) {
    Language.DE -> "Deutsch"
    Language.EN -> "English"
}

private fun textOf(theme: Theme) = when (theme) {
    Theme.SYSTEM -> R.string.settings_themes_system
    Theme.LIGHT -> R.string.settings_themes_light
    Theme.DARK -> R.string.settings_themes_dark
}

@Composable
private fun ChangePassword() = Section(stringResource(R.string.settings_changePassword)) {
    val current = remember { TextFieldState() }
    val new = remember { TextFieldState() }
    val submission = rememberSubmission()
    val notices = LocalNotices.current
    val messages = mapOf(HTTP_FORBIDDEN to stringResource(R.string.settings_wrongPassword))
    val changed = stringResource(R.string.settings_passwordChanged)

    fun submit() = submission.run(messages, { changePassword("${current.text}", "${new.text}") }) {
        current.clearText()
        new.clearText()
        notices.show(changed)
    }

    Field(current, stringResource(R.string.settings_currentPassword), keyboard = KeyboardType.Password)
    Field(new, stringResource(R.string.account_newPassword), keyboard = KeyboardType.Password, onDone = ::submit)
    Text(stringResource(R.string.account_passwordHint), color = LocalPalette.current.soft, style = Small)
    Problem(submission.problem)
    PrimaryButton(stringResource(R.string.account_savePassword), busy = submission.isBusy, onClick = ::submit)
}
