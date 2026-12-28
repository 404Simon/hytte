package com.hytte.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import com.hytte.app.R
import com.hytte.app.client.Answer
import com.hytte.app.client.EventId
import java.time.LocalDate

@Composable
fun Answers(event: EventId, date: LocalDate?, given: Answer?, tones: Tones) {
    val submission = rememberSubmission()
    val palette = LocalPalette.current
    Column(Modifier.padding(top = 24.dp), Arrangement.spacedBy(8.dp)) {
        Row(Modifier.selectableGroup(), Arrangement.spacedBy(8.dp)) {
            Answer.entries.forEach { answer ->
                val isGiven = answer == given
                val fill = if (isGiven) tones.ink else palette.panel.copy(alpha = 0.55f)
                Box(
                    Modifier.weight(1f).height(48.dp).clip(CircleShape).background(fill)
                        .selectable(isGiven, !submission.isBusy, Role.RadioButton) {
                            submission.run(work = { answer(event, date, answer) })
                        },
                    Alignment.Center,
                ) { Text(stringResource(textOf(answer)), color = if (isGiven) tones.slab else palette.ink, style = Bold) }
            }
        }
        Problem(submission.problem)
    }
}

private fun textOf(answer: Answer) = when (answer) {
    Answer.YES -> R.string.event_answers_yes
    Answer.MAYBE -> R.string.event_answers_maybe
    Answer.NO -> R.string.event_answers_no
}
