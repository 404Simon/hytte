package com.hytte.app

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.os.Build
import android.view.View
import android.widget.RemoteViews
import androidx.annotation.IdRes
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.core.net.toUri
import androidx.core.widget.RemoteViewsCompat
import com.hytte.app.client.Theme
import com.hytte.app.client.Tile
import com.hytte.app.client.eventLink
import com.hytte.app.ui.DayFormat
import com.hytte.app.ui.Palette
import com.hytte.app.ui.groupByDay
import com.hytte.app.ui.time
import com.hytte.app.ui.tones
import java.time.LocalDate
import java.util.Locale
import kotlinx.coroutines.launch

private const val DAYS = 14
private const val LAYOUTS = 2

class AgendaWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        val broadcast = goAsync()
        val app = context.app
        app.scope.launch {
            try {
                app.updateWidgets(app.opened.await().copy.value)
            } finally {
                broadcast.finish()
            }
        }
    }
}

suspend fun Context.updateWidgets(copy: Copy) {
    val widgets = AppWidgetManager.getInstance(this)
    val ids = widgets.getAppWidgetIds(ComponentName(this, AgendaWidget::class.java))
    if (ids.isEmpty()) return
    val today = LocalDate.now()
    val days = groupByDay(copy.tiles(today, DAYS), today)
    val paint = paintFor(copy.overview.theme)
    val language = copy.overview.language
    val format = DayFormat(Locale.forLanguageTag(language.name))
    val rows = days.flatMap { day ->
        val title = if (day.day == today) null else dayRow(format.longDay(day.day), paint)
        listOfNotNull(title) + day.tiles.map { eventRow(it, paint) }
    }
    val items = RemoteViewsCompat.RemoteCollectionItems.Builder().setViewTypeCount(LAYOUTS)
    rows.forEachIndexed { index, row -> items.addItem(index.toLong(), row) }
    val open = Intent(this, MainActivity::class.java)
    val openEvent = Intent(Intent.ACTION_VIEW, null, this, MainActivity::class.java)
    val views = RemoteViews(packageName, R.layout.widget).apply {
        paint.fill(this, R.id.panel) { panel }
        paint.write(this, R.id.title, format.longDay(today)) { ink }
        paint.write(this, R.id.empty, speaking(language).getString(R.string.calendar_nothing)) { soft }
        setViewVisibility(R.id.empty, if (days.isEmpty()) View.VISIBLE else View.GONE)
        setOnClickPendingIntent(R.id.title, PendingIntent.getActivity(this@updateWidgets, 0, open, PendingIntent.FLAG_IMMUTABLE))
        setPendingIntentTemplate(R.id.list, PendingIntent.getActivity(this@updateWidgets, 1, openEvent, PendingIntent.FLAG_MUTABLE))
    }
    ids.forEach { id ->
        RemoteViewsCompat.setRemoteAdapter(this, views, id, R.id.list, items.build())
        widgets.updateAppWidget(id, views)
    }
}

private fun Context.dayRow(day: String, paint: Paint) = RemoteViews(packageName, R.layout.widget_day).apply {
    paint.write(this, R.id.day, day) { soft }
}

private fun Context.eventRow(tile: Tile, paint: Paint) = RemoteViews(packageName, R.layout.widget_event).apply {
    paint.fill(this, R.id.slab) { tones(this, tile.color).slab }
    paint.write(this, R.id.name, tile.title) { tones(this, tile.color).ink }
    paint.write(this, R.id.place, tile.place) { tones(this, tile.color).soft }
    paint.write(this, R.id.time, if (tile.isRibbon) tile.times else time(tile.start)) { tones(this, tile.color).ink }
    setOnClickFillInIntent(R.id.event, Intent().setData(eventLink(tile.id).toUri()))
}

private fun Context.paintFor(theme: Theme) = when (theme) {
    Theme.LIGHT -> Paint(day = Palette(dark = false), night = Palette(dark = false), isNight = false)
    Theme.DARK -> Paint(day = Palette(dark = true), night = Palette(dark = true), isNight = true)
    Theme.SYSTEM -> Paint(day = Palette(dark = false), night = Palette(dark = true), isNight = isNight())
}

private fun Context.isNight() =
    resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES

private class Paint(private val day: Palette, private val night: Palette, private val isNight: Boolean) {
    fun fill(views: RemoteViews, @IdRes view: Int, color: Palette.() -> Color) =
        paint(views, view, "setColorFilter", color)

    fun write(views: RemoteViews, @IdRes view: Int, text: String, color: Palette.() -> Color) {
        views.setTextViewText(view, text)
        paint(views, view, "setTextColor", color)
    }

    private fun paint(views: RemoteViews, @IdRes view: Int, method: String, color: Palette.() -> Color) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            views.setColorInt(view, method, day.color().toArgb(), night.color().toArgb())
        } else {
            views.setInt(view, method, (if (isNight) night else day).color().toArgb())
        }
    }
}
