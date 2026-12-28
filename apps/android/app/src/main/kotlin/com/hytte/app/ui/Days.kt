package com.hytte.app.ui

import com.hytte.app.client.Tile
import java.time.DayOfWeek
import java.time.LocalDate
import java.time.temporal.ChronoUnit
import java.time.temporal.TemporalAdjusters

const val WEEK = 7

class DayTiles(val day: LocalDate, val tiles: List<Tile>)

fun startOfWeek(day: LocalDate): LocalDate = day.with(TemporalAdjusters.previousOrSame(DayOfWeek.MONDAY))

fun startOfMonth(day: LocalDate): LocalDate = day.withDayOfMonth(1)

fun daysFrom(first: LocalDate, count: Int) = List(count) { first.plusDays(it.toLong()) }

fun weeksOfMonth(day: LocalDate): Int {
    val first = startOfWeek(startOfMonth(day))
    val next = startOfMonth(day).plusMonths(1)
    return (ChronoUnit.DAYS.between(first, next).toInt() + WEEK - 1) / WEEK
}

fun isIn(tile: Tile, day: LocalDate) = day in tile.firstDay..tile.lastDay

fun groupByDay(tiles: List<Tile>, from: LocalDate) =
    tiles.groupBy { maxOf(it.firstDay, from) }.toSortedMap().map { (day, tiles) -> DayTiles(day, tiles) }
