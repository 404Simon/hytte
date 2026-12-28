package com.hytte.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.hytte.app.R
import com.hytte.app.client.Failure
import com.hytte.app.client.Hytte
import com.hytte.app.client.Language
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

private val Shown = 6.seconds

class Notice(val text: String, val undo: (suspend Hytte.() -> Unit)? = null)

@Stable
class Notices(private val scope: CoroutineScope, private val hytte: Hytte, private val language: () -> Language) {
    var current by mutableStateOf<Notice?>(null)

    fun show(text: String, undo: (suspend Hytte.() -> Unit)? = null) {
        current = Notice(text, undo)
    }

    fun <T> attempt(work: suspend Hytte.() -> T, done: (T) -> Unit = {}) {
        scope.launch {
            try {
                done(withContext(Dispatchers.Default) { hytte.work() })
            } catch (failure: Failure) {
                show(failure.explain(language(), emptyMap()))
            }
        }
    }
}

@Composable
fun NoticeArea(modifier: Modifier) {
    val notices = LocalNotices.current
    val notice = notices.current
    LaunchedEffect(notice) {
        delay(Shown)
        notices.current = null
    }
    when {
        notice != null -> NoticePill(notice.text, modifier, notice.undo?.let { undo ->
            {
                notices.current = null
                notices.attempt(undo)
            }
        })
        !LocalCopy.current.overview.online -> NoticePill(stringResource(R.string.connection_offline), modifier)
    }
}

@Composable
private fun NoticePill(text: String, modifier: Modifier, undo: (() -> Unit)? = null) {
    val palette = LocalPalette.current
    Row(
        modifier.padding(horizontal = 16.dp).heightIn(min = 48.dp).background(palette.ink, CircleShape)
            .padding(start = 20.dp, end = if (undo == null) 20.dp else 8.dp)
            .semantics { liveRegion = LiveRegionMode.Polite },
        Arrangement.spacedBy(12.dp),
        Alignment.CenterVertically,
    ) {
        Text(text, Modifier.weight(1f, fill = false).padding(vertical = 8.dp), palette.panel, style = Strong)
        if (undo != null) {
            Text(
                stringResource(R.string.common_undo),
                Modifier.clip(CircleShape).background(palette.panel.copy(alpha = 0.2f))
                    .clickable(role = Role.Button, onClick = undo).padding(14.dp, 4.dp),
                palette.panel,
                style = Bold,
            )
        }
    }
}
