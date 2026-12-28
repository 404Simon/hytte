package com.hytte.app

import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.getSystemService
import androidx.core.graphics.toColorInt
import androidx.core.net.toUri
import com.hytte.app.client.Language
import com.hytte.app.client.ReminderView
import java.util.Locale
import kotlinx.coroutines.launch

private const val CHANNEL = "reminders"

class ReminderReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val broadcast = goAsync()
        val app = context.app
        app.scope.launch {
            try {
                app.remind(app.opened.await())
            } finally {
                broadcast.finish()
            }
        }
    }
}

fun Context.remind(opened: Opened) {
    val language = opened.copy.value.overview.language
    val (due, nextMillis) = opened.hytte.takeReminders(language)
    if (mayNotify()) due.forEach { show(it, language) }
    schedule(nextMillis)
}

fun Context.mayNotify() = NotificationManagerCompat.from(this).areNotificationsEnabled()

private fun Context.schedule(millis: Long?) {
    val alarms = getSystemService<AlarmManager>() ?: return
    val intent = Intent(this, ReminderReceiver::class.java)
    val alarm = PendingIntent.getBroadcast(this, 0, intent, PendingIntent.FLAG_IMMUTABLE)
    if (millis == null) alarms.cancel(alarm)
    else alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, millis, alarm)
}

fun Context.speaking(language: Language): Context {
    val configuration = Configuration(resources.configuration).apply { setLocale(Locale.forLanguageTag(language.name)) }
    return createConfigurationContext(configuration)
}

private fun Context.show(reminder: ReminderView, language: Language) {
    val name = speaking(language).getString(R.string.reminders_title)
    val channel = NotificationChannel(CHANNEL, name, NotificationManager.IMPORTANCE_HIGH)
    val open = Intent(Intent.ACTION_VIEW, reminder.link.toUri(), this, MainActivity::class.java)
    val notification = NotificationCompat.Builder(this, CHANNEL)
        .setSmallIcon(R.drawable.ic_reminder)
        .setColor(reminder.color.toColorInt())
        .setContentTitle(reminder.title)
        .setContentText(reminder.details)
        .setStyle(NotificationCompat.BigTextStyle().bigText(reminder.details))
        .setCategory(NotificationCompat.CATEGORY_EVENT)
        .setWhen(reminder.startMillis)
        .setContentIntent(PendingIntent.getActivity(this, 0, open, PendingIntent.FLAG_IMMUTABLE))
        .setAutoCancel(true)
        .build()
    getSystemService<NotificationManager>()?.run {
        createNotificationChannel(channel)
        notify(reminder.occurrence, 0, notification)
    }
}
