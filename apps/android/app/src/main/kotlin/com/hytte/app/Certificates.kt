package com.hytte.app

import android.content.Context

object Certificates {
    init {
        System.loadLibrary("hytte_android")
    }

    external fun checkWithSystem(context: Context)
}
