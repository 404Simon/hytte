package com.hytte.app.ui

import android.text.format.DateFormat
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.platform.LocalConfiguration
import java.time.format.DateTimeFormatter
import java.time.temporal.TemporalAccessor
import java.util.Locale

private val Time = DateTimeFormatter.ofPattern("HH:mm")

fun time(moment: TemporalAccessor): String = Time.format(moment)

class DayFormat(locale: Locale) {
    private val month = DateTimeFormatter.ofPattern("LLLL", locale)
    private val weekday = DateTimeFormatter.ofPattern("EEEE", locale)
    private val shortWeekday = DateTimeFormatter.ofPattern("EEE", locale)
    private val shortDay = DateTimeFormatter.ofPattern(DateFormat.getBestDateTimePattern(locale, "EEEdMMM"), locale)
    private val longDay = DateTimeFormatter.ofPattern(DateFormat.getBestDateTimePattern(locale, "EEEEdMMMM"), locale)
    private val date = DateTimeFormatter.ofPattern(DateFormat.getBestDateTimePattern(locale, "dMMMy"), locale)

    fun month(day: TemporalAccessor): String = month.format(day)
    fun weekday(day: TemporalAccessor): String = weekday.format(day)
    fun shortWeekday(day: TemporalAccessor): String = shortWeekday.format(day).removeSuffix(".")
    fun shortDay(day: TemporalAccessor): String = shortDay.format(day)
    fun longDay(day: TemporalAccessor): String = longDay.format(day)
    fun date(day: TemporalAccessor): String = date.format(day)
}

val LocalDayFormat = staticCompositionLocalOf<DayFormat> { error("No day format") }

@Composable
fun rememberDayFormat(): DayFormat {
    val locale = LocalConfiguration.current.locales[0]
    return remember(locale) { DayFormat(locale) }
}
