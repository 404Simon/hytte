package com.hytte.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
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
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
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
import com.hytte.app.client.Failure
import com.hytte.app.client.Hytte
import com.hytte.app.client.Language
import com.hytte.app.client.ServerAddress
import com.hytte.app.client.passwordResetPage
import com.hytte.app.client.serverAddress
import java.net.HttpURLConnection.HTTP_UNAUTHORIZED
import kotlinx.coroutines.launch

@Composable
fun LoginScreen(hytte: Hytte, language: Language) = Column(
    Modifier.fillMaxSize().background(LocalPalette.current.panel).imePadding().verticalScroll(rememberScrollState()),
    horizontalAlignment = Alignment.CenterHorizontally,
) {
    Box(Modifier.fillMaxWidth()) {
        Landscape(LocalNow.current.month, Modifier.matchParentSize())
        Logo(Modifier.safeDrawingPadding().padding(20.dp).padding(bottom = 180.dp))
    }
    LoginForm(hytte, language)
}

@Composable
private fun LoginForm(hytte: Hytte, language: Language) {
    val scope = rememberCoroutineScope()
    val uris = LocalUriHandler.current
    val keyboard = LocalSoftwareKeyboardController.current
    val server = rememberTextFieldState()
    val email = rememberTextFieldState()
    val password = remember { TextFieldState() }
    var busy by remember { mutableStateOf(false) }
    var problem by remember { mutableStateOf<String?>(null) }
    val wrong = stringResource(R.string.login_wrong)
    val invalidServer = stringResource(R.string.login_invalidServer)

    fun address(): ServerAddress? {
        val address = serverAddress(server.text.toString())
        problem = if (address == null) invalidServer else null
        return address
    }

    fun submit() {
        if (busy) return
        keyboard?.hide()
        val address = address() ?: return
        busy = true
        scope.launch {
            try {
                hytte.logIn(address, email.text.trim().toString(), password.text.toString())
            } catch (failure: Failure) {
                problem = failure.explain(language, mapOf(HTTP_UNAUTHORIZED.toUShort() to wrong))
            } finally {
                busy = false
            }
        }
    }

    Column(
        Modifier.widthIn(max = 384.dp).padding(24.dp, 16.dp).navigationBarsPadding(),
        Arrangement.spacedBy(16.dp),
    ) {
        Text(
            stringResource(R.string.login_title),
            Modifier.padding(bottom = 12.dp).semantics { heading() },
            style = poster(72.sp),
        )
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
        Problem(problem)
        PrimaryButton(stringResource(R.string.login_submit), busy = busy, onClick = ::submit)
        TextLink(stringResource(R.string.login_forgot), Modifier.align(Alignment.CenterHorizontally)) {
            address()?.let { uris.openUri(passwordResetPage(it)) }
        }
    }
}
