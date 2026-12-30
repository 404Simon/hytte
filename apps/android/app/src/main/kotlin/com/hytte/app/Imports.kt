package com.hytte.app

import android.content.ContentResolver
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.CalendarContract
import android.provider.CalendarContract.Events
import androidx.core.content.IntentCompat
import com.hytte.app.client.EventRequest
import com.hytte.app.client.Import
import java.io.IOException
import java.time.LocalDateTime
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

private val FileSchemes = setOf(ContentResolver.SCHEME_CONTENT, ContentResolver.SCHEME_FILE)

val CalendarFileTypes = arrayOf("text/calendar", "application/ics", "text/x-vcalendar", "application/octet-stream")

suspend fun Context.importFrom(intent: Intent): Import? =
    when (intent.action) {
        Intent.ACTION_INSERT, Intent.ACTION_EDIT -> Import.fromRequest(requestIn(intent), LocalDateTime.now())
        Intent.ACTION_VIEW -> intent.data?.takeIf { it.scheme in FileSchemes }?.let { importFiles(listOf(it)) }
        Intent.ACTION_SEND ->
            importFiles(listOfNotNull(IntentCompat.getParcelableExtra(intent, Intent.EXTRA_STREAM, Uri::class.java)))
        Intent.ACTION_SEND_MULTIPLE ->
            importFiles(
                IntentCompat.getParcelableArrayListExtra(intent, Intent.EXTRA_STREAM, Uri::class.java).orEmpty(),
            )
        else -> null
    }

suspend fun Context.importFiles(files: List<Uri>) = withContext(Dispatchers.IO) {
    Import.fromFiles(files.map { read(it).orEmpty() })
}

private fun Context.read(file: Uri): String? = try {
    contentResolver.openInputStream(file)?.use { it.reader().readText() }
} catch (_: IOException) {
    null
} catch (_: SecurityException) {
    null
}

private fun requestIn(intent: Intent): EventRequest {
    fun text(name: String) = intent.getCharSequenceExtra(name)?.toString()
    fun millis(name: String) = intent.getLongExtra(name, -1).takeIf { it >= 0 }
    return EventRequest(
        title = text(Events.TITLE).orEmpty(),
        location = text(Events.EVENT_LOCATION).orEmpty(),
        description = text(Events.DESCRIPTION).orEmpty(),
        allDay = intent.getBooleanExtra(CalendarContract.EXTRA_EVENT_ALL_DAY, false),
        startMillis = millis(CalendarContract.EXTRA_EVENT_BEGIN_TIME),
        endMillis = millis(CalendarContract.EXTRA_EVENT_END_TIME),
        rule = text(Events.RRULE),
    )
}
