package com.hytte.app

import com.hytte.app.client.EventView
import com.hytte.app.client.Hytte
import com.hytte.app.client.Language
import com.hytte.app.client.Member
import com.hytte.app.client.OccurrenceId
import com.hytte.app.client.ProjectId
import java.time.LocalDate
import java.util.Locale
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class Copy(private val hytte: Hytte) {
    val overview = hytte.overview(deviceLanguage())

    suspend fun tiles(first: LocalDate, days: Int) =
        withContext(Dispatchers.Default) { hytte.tiles(first, days, overview.language) }

    suspend fun week(first: LocalDate, days: Int) =
        withContext(Dispatchers.Default) { hytte.week(first, days, overview.language) }

    suspend fun inbox(today: LocalDate) =
        withContext(Dispatchers.Default) { hytte.inbox(today, overview.language) }

    suspend fun search(members: Map<ProjectId, List<Member>>) =
        withContext(Dispatchers.Default) { hytte.search(members, overview.language) }

    suspend fun event(id: OccurrenceId, members: List<Member>): EventView? =
        withContext(Dispatchers.Default) { hytte.event(id, members, overview.language) }
}

private fun deviceLanguage() = if (Locale.getDefault().language == Locale.GERMAN.language) Language.DE else Language.EN
