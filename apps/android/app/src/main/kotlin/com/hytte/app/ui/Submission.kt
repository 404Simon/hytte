package com.hytte.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import com.hytte.app.client.Failure
import com.hytte.app.client.Hytte
import com.hytte.app.client.Language
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

@Stable
class Submission(private val scope: CoroutineScope, private val hytte: Hytte, private val language: Language) {
    var isBusy by mutableStateOf(false)
        private set
    var problem by mutableStateOf<String?>(null)

    fun <T> run(messages: Map<Int, String> = emptyMap(), work: suspend Hytte.() -> T, done: (T) -> Unit = {}) {
        if (isBusy) return
        isBusy = true
        problem = null
        scope.launch {
            try {
                done(withContext(Dispatchers.Default) { hytte.work() })
            } catch (failure: Failure) {
                problem = failure.explain(language, messages.mapKeys { (status, _) -> status.toUShort() })
            } finally {
                isBusy = false
            }
        }
    }
}

@Composable
fun <T> fetched(vararg keys: Any?, load: suspend Hytte.() -> T): T? {
    val hytte = LocalHytte.current
    val fetched by produceState<T?>(null, *keys) {
        value = try {
            withContext(Dispatchers.Default) { hytte.load() }
        } catch (_: Failure) {
            value
        }
    }
    return fetched
}

@Composable
fun rememberSubmission(): Submission {
    val scope = rememberCoroutineScope()
    val language = LocalCopy.current.overview.language
    val hytte = LocalHytte.current
    return remember(language) { Submission(scope, hytte, language) }
}
