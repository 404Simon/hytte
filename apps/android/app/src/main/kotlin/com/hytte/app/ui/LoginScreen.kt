package com.hytte.app.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.isImeVisible
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.autofill.ContentType
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentType
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.hytte.app.R
import com.hytte.app.client.ServerAddress
import com.hytte.app.client.passwordResetPage
import com.hytte.app.client.serverAddress
import java.net.HttpURLConnection.HTTP_UNAUTHORIZED

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun LoginScreen() {
    val isTyping = WindowInsets.isImeVisible
    Column(
        Modifier.fillMaxSize().background(LocalPalette.current.panel).imePadding().verticalScroll(rememberScrollState()),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(Modifier.fillMaxWidth()) {
            Landscape(LocalNow.current.month, Modifier.matchParentSize())
            Column {
                Logo(Modifier.safeDrawingPadding().padding(20.dp))
                AnimatedVisibility(!isTyping) { Spacer(Modifier.height(180.dp)) }
            }
        }
        Column(Modifier.widthIn(max = 384.dp).padding(24.dp, 16.dp).navigationBarsPadding()) {
            AnimatedVisibility(!isTyping) {
                Text(
                    stringResource(R.string.login_title),
                    Modifier.padding(bottom = 28.dp).semantics { heading() },
                    style = poster(72.sp),
                )
            }
            LoginForm()
        }
    }
}

@Composable
private fun LoginForm() {
    val submission = rememberSubmission()
    val uris = LocalUriHandler.current
    val keyboard = LocalSoftwareKeyboardController.current
    val server = rememberTextFieldState()
    val email = rememberTextFieldState()
    val password = remember { TextFieldState() }
    val wrong = stringResource(R.string.login_wrong)
    val invalidServer = stringResource(R.string.login_invalidServer)

    fun address(): ServerAddress? {
        val address = serverAddress(server.text.toString())
        submission.problem = if (address == null) invalidServer else null
        return address
    }

    fun submit() {
        keyboard?.hide()
        val address = address() ?: return
        submission.run(
            mapOf(HTTP_UNAUTHORIZED to wrong),
            work = { logIn(address, email.text.trim().toString(), password.text.toString()) },
        )
    }

    Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
        Field(
            server,
            stringResource(R.string.login_server),
            placeholder = "hytte.example.org",
            keyboard = KeyboardType.Uri,
        )
        Field(
            email,
            stringResource(R.string.account_email),
            Modifier.semantics { contentType = ContentType.Username },
            keyboard = KeyboardType.Email,
        )
        Field(
            password,
            stringResource(R.string.account_password),
            Modifier.semantics { contentType = ContentType.Password },
            keyboard = KeyboardType.Password,
            onDone = ::submit,
        )
        Problem(submission.problem)
        PrimaryButton(stringResource(R.string.login_submit), busy = submission.isBusy, onClick = ::submit)
        TextLink(stringResource(R.string.login_forgot), Modifier.align(Alignment.CenterHorizontally)) {
            address()?.let { uris.openUri(passwordResetPage(it)) }
        }
    }
}
