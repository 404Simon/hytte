package com.hytte.app

import android.app.Application
import android.content.Context
import com.hytte.app.client.Hytte
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.stateIn

val Context.app get() = applicationContext as HytteApp

class HytteApp : Application() {
    private val scope = MainScope()

    val hytte by lazy {
        Certificates.checkWithSystem(this)
        Hytte.open(getDatabasePath("hytte.db").apply { parentFile?.mkdirs() }.path)
    }

    val copy: StateFlow<Copy> by lazy {
        val changes = hytte.changes()
        flow { while (changes.next()) emit(Copy(hytte)) }
            .flowOn(Dispatchers.Default)
            .stateIn(scope, SharingStarted.Eagerly, Copy(hytte))
    }
}
