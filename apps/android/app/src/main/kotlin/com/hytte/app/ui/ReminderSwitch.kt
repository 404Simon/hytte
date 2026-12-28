package com.hytte.app.ui

import android.Manifest
import android.content.Context
import android.content.Intent
import android.os.Build
import android.provider.Settings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.currentStateAsState
import com.hytte.app.R
import com.hytte.app.mayNotify
import kotlinx.coroutines.launch

@Composable
fun ReminderSwitch() = Section(stringResource(R.string.reminders_title)) {
    val context = LocalContext.current
    val submission = rememberSubmission()
    val lifecycle by LocalLifecycleOwner.current.lifecycle.currentStateAsState()
    val isAllowed = remember(lifecycle) { context.mayNotify() }
    val ask = rememberNotificationRequest { if (!it) context.openNotificationSettings() }
    val isOn = LocalCopy.current.overview.reminders && isAllowed
    Toggle(stringResource(R.string.reminders_onThisDevice), isOn) { shouldRemind ->
        submission.run(work = { chooseReminders(shouldRemind) })
        if (shouldRemind && !isAllowed) ask()
    }
    Problem(submission.problem)
    Soft(stringResource(R.string.reminders_where))
}

@Composable
fun rememberNotificationRequest(answered: (Boolean) -> Unit): () -> Unit {
    val request = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission(), answered)
    return {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) request.launch(Manifest.permission.POST_NOTIFICATIONS)
        else answered(false)
    }
}

private fun Context.openNotificationSettings() = startActivity(
    Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, packageName),
)
