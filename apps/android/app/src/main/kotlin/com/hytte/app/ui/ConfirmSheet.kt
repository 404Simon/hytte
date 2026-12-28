package com.hytte.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import com.hytte.app.R
import com.hytte.app.client.Hytte

@Composable
fun <T> ConfirmSheet(
    title: String,
    text: String,
    label: String,
    close: () -> Unit,
    messages: Map<Int, String> = emptyMap(),
    work: suspend Hytte.() -> T,
    done: () -> Unit = {},
) {
    val submission = rememberSubmission()
    Sheet(
        title,
        close,
        footer = {
            QuietButton(stringResource(R.string.common_cancel), Modifier.weight(1f), onClick = close)
            PrimaryButton(label, Modifier.weight(1f), submission.isBusy) {
                submission.run(messages, work) {
                    close()
                    done()
                }
            }
        },
    ) {
        Soft(text)
        Problem(submission.problem)
    }
}
