package com.hytte.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import com.hytte.app.client.Failure
import com.hytte.app.client.Language
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

@Stable
class Submission(private val scope: CoroutineScope, private val language: Language) {
    var isBusy by mutableStateOf(false)
        private set
    var problem by mutableStateOf<String?>(null)

    fun run(messages: Map<Int, String> = emptyMap(), action: suspend () -> Unit) {
        if (isBusy) return
        isBusy = true
        problem = null
        scope.launch {
            try {
                action()
            } catch (failure: Failure) {
                problem = failure.explain(language, messages.mapKeys { (status, _) -> status.toUShort() })
            } finally {
                isBusy = false
            }
        }
    }
}

@Composable
fun rememberSubmission(): Submission {
    val scope = rememberCoroutineScope()
    val language = LocalCopy.current.overview.language
    return remember(language) { Submission(scope, language) }
}
