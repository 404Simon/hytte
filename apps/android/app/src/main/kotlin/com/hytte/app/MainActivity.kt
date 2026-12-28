package com.hytte.app

import android.graphics.Color
import android.os.Bundle
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.appcompat.app.AppCompatActivity
import androidx.appcompat.app.AppCompatDelegate
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.platform.LocalConfiguration
import androidx.core.os.LocaleListCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.repeatOnLifecycle
import com.hytte.app.ui.HytteTheme
import com.hytte.app.ui.LocalCopy
import com.hytte.app.ui.LocalHytte
import com.hytte.app.ui.LocalNow
import com.hytte.app.ui.LoginScreen
import com.hytte.app.ui.Shell
import com.hytte.app.ui.isDark
import com.hytte.app.ui.rememberNow
import kotlinx.coroutines.launch

class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        lifecycleScope.launch {
            repeatOnLifecycle(Lifecycle.State.STARTED) { app.hytte.keepSynced() }
        }
        setContent {
            val copy by app.copy.collectAsStateWithLifecycle()
            val now by rememberNow()
            val user = copy.overview.user
            val dark = isDark(copy.overview.theme)
            LaunchedEffect(dark, LocalConfiguration.current) {
                val bars = SystemBarStyle.auto(Color.TRANSPARENT, Color.TRANSPARENT) { dark }
                enableEdgeToEdge(bars, bars)
            }
            LaunchedEffect(user?.language) {
                user?.run { AppCompatDelegate.setApplicationLocales(LocaleListCompat.forLanguageTags(language.name)) }
            }
            HytteTheme(dark) {
                CompositionLocalProvider(LocalNow provides now, LocalHytte provides app.hytte, LocalCopy provides copy) {
                    if (user == null) LoginScreen() else Shell()
                }
            }
        }
    }
}
