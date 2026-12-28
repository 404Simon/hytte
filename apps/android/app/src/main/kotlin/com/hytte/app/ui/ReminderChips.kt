package com.hytte.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import com.hytte.app.R
import com.hytte.app.client.offeredReminders
import com.hytte.app.client.reminderText

@Composable
fun ReminderChips(
    label: String,
    before: List<Int>,
    isAllDay: Boolean,
    picked: Set<Int>,
    pick: (Set<Int>) -> Unit,
) = Labelled(label) {
    val language = LocalCopy.current.overview.language
    val offered = remember { (offeredReminders(isAllDay) + before).toSortedSet() }
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        offered.forEach { minutes ->
            val isPicked = minutes in picked
            val toggle = Modifier.toggleable(isPicked, role = Role.Checkbox) {
                pick(if (it) picked + minutes else picked - minutes)
            }
            Chip(reminderText(minutes, isAllDay, language), isPicked, toggle)
        }
    }
}

@Composable
fun DeviceHint(close: () -> Unit) {
    if (LocalCopy.current.overview.reminders) return
    val pages = LocalPages.current
    FlowRow(itemVerticalAlignment = Alignment.CenterVertically) {
        Text(stringResource(R.string.reminders_deviceOff), color = LocalPalette.current.soft, style = Small)
        TextLink(stringResource(R.string.reminders_openSettings)) {
            close()
            pages.show(Route.Settings)
        }
    }
}
