package com.hytte.app

import android.app.Application
import android.content.Context
import com.hytte.app.client.Hytte
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

val Context.app get() = applicationContext as HytteApp

class Opened(val hytte: Hytte, val copy: StateFlow<Copy>)

class HytteApp : Application() {
    val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)

    val opened = scope.async(start = CoroutineStart.LAZY) { open() }

    override fun onCreate() {
        super.onCreate()
        opened.start()
        scope.launch {
            keepSyncing()
            val opened = opened.await()
            opened.copy.collect {
                remind(opened)
                updateWidgets(it)
            }
        }
    }

    private fun open(): Opened {
        Certificates.checkWithSystem(this)
        val hytte = Hytte.open(getDatabasePath("hytte.db").apply { parentFile?.mkdirs() }.path)
        val changes = hytte.changes()
        val copies = flow { while (changes.next()) emit(Copy(hytte)) }
        return Opened(hytte, copies.stateIn(scope, SharingStarted.Eagerly, Copy(hytte)))
    }
}
