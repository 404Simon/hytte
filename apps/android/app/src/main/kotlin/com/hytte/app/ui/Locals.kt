package com.hytte.app.ui

import androidx.compose.runtime.Stable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import com.hytte.app.Copy
import com.hytte.app.client.Destination
import com.hytte.app.client.Hytte
import com.hytte.app.client.Import

val LocalHytte = staticCompositionLocalOf<Hytte> { error("No Hytte") }
val LocalCopy = compositionLocalOf<Copy> { error("No Copy") }
val LocalPages = staticCompositionLocalOf<Pages> { error("No Pages") }
val LocalNotices = staticCompositionLocalOf<Notices> { error("No Notices") }

@Stable
class Links {
    var current by mutableStateOf<Destination?>(null)
    var imported by mutableStateOf<Import?>(null)
}

val LocalLinks = staticCompositionLocalOf<Links> { error("There are no links") }
