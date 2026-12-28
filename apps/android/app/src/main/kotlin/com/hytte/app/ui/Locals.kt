package com.hytte.app.ui

import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.staticCompositionLocalOf
import com.hytte.app.Copy
import com.hytte.app.client.Hytte

val LocalHytte = staticCompositionLocalOf<Hytte> { error("No Hytte") }
val LocalCopy = compositionLocalOf<Copy> { error("No Copy") }
val LocalNotices = staticCompositionLocalOf<Notices> { error("No Notices") }
