package com.hytte.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.Row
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
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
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
import com.composables.icons.lucide.Lucide
import com.composables.icons.lucide.X
import com.hytte.app.R
import com.hytte.app.client.Headers
import com.hytte.app.client.ServerAddress
import com.hytte.app.client.headers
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

private class Header {
    val name = TextFieldState()
    val value = TextFieldState()
}

private class Server(val address: ServerAddress, val headers: Headers)

@Composable
private fun LoginForm() {
    val address = rememberTextFieldState()
    val headers = remember { mutableStateListOf<Header>() }
    var server by remember { mutableStateOf<Server?>(null) }
    BackHandler(server != null) { server = null }
    Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
        when (val found = server) {
            null -> ServerStep(address, headers) { server = it }
            else -> AccountStep(found) { server = null }
        }
    }
}

@Composable
private fun ColumnScope.ServerStep(address: TextFieldState, typed: MutableList<Header>, proceed: (Server) -> Unit) {
    val submission = rememberSubmission()
    val keyboard = LocalSoftwareKeyboardController.current
    val invalidServer = stringResource(R.string.login_invalidServer)
    val invalidHeader = stringResource(R.string.login_invalidHeader)

    fun submit() {
        keyboard?.hide()
        val validAddress = serverAddress(address.text.toString())
        val validHeaders = headers(typed.associate { it.name.text.toString() to it.value.text.toString() })
        if (validAddress == null || validHeaders == null) {
            submission.problem = if (validAddress == null) invalidServer else invalidHeader
            return
        }
        submission.run(
            work = { findServer(validAddress, validHeaders) },
            done = { proceed(Server(validAddress, validHeaders)) },
        )
    }

    Field(
        address,
        stringResource(R.string.login_server),
        placeholder = "hytte.example.org",
        keyboard = KeyboardType.Uri,
        onDone = if (typed.isEmpty()) ::submit else null,
    )
    typed.forEach { header ->
        key(header) {
            HeaderRow(header, onDone = if (header == typed.last()) ::submit else null) { typed.remove(header) }
        }
    }
    Problem(submission.problem)
    PrimaryButton(stringResource(R.string.login_next), busy = submission.isBusy, onClick = ::submit)
    TextLink(stringResource(R.string.login_addHeader), Modifier.align(Alignment.CenterHorizontally)) {
        typed.add(Header())
    }
}

@Composable
private fun HeaderRow(header: Header, onDone: (() -> Unit)?, remove: () -> Unit) = Row(
    horizontalArrangement = Arrangement.spacedBy(8.dp),
    verticalAlignment = Alignment.Bottom,
) {
    Box(Modifier.weight(1f)) {
        Field(header.name, stringResource(R.string.login_headerName), keyboard = KeyboardType.Ascii)
    }
    Box(Modifier.weight(1f)) {
        Field(header.value, stringResource(R.string.login_headerValue), keyboard = KeyboardType.Ascii, onDone = onDone)
    }
    RoundButton(
        Lucide.X,
        stringResource(R.string.login_removeHeader),
        Modifier.padding(bottom = 4.dp),
        onClick = remove,
    )
}

@Composable
private fun ColumnScope.AccountStep(server: Server, changeServer: () -> Unit) {
    val submission = rememberSubmission()
    val uris = LocalUriHandler.current
    val keyboard = LocalSoftwareKeyboardController.current
    val email = rememberTextFieldState()
    val password = remember { TextFieldState() }
    val wrong = stringResource(R.string.login_wrong)

    fun submit() {
        keyboard?.hide()
        submission.run(
            mapOf(HTTP_UNAUTHORIZED to wrong),
            work = { logIn(server.address, server.headers, email.text.trim().toString(), password.text.toString()) },
        )
    }

    Text(server.address, color = LocalPalette.current.soft)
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
        uris.openUri(passwordResetPage(server.address))
    }
    TextLink(
        stringResource(R.string.login_changeServer),
        Modifier.align(Alignment.CenterHorizontally),
        onClick = changeServer,
    )
}
