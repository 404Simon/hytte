package com.hytte.app

import android.content.Intent
import android.graphics.Color
import android.os.Bundle
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.appcompat.app.AppCompatActivity
import androidx.appcompat.app.AppCompatDelegate
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalConfiguration
import androidx.core.os.LocaleListCompat
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.repeatOnLifecycle
import com.hytte.app.client.destinationOf
import com.hytte.app.ui.HytteTheme
import com.hytte.app.ui.Links
import com.hytte.app.ui.LocalCopy
import com.hytte.app.ui.LocalDayFormat
import com.hytte.app.ui.LocalHytte
import com.hytte.app.ui.LocalLinks
import com.hytte.app.ui.LocalNow
import com.hytte.app.ui.LoginScreen
import com.hytte.app.ui.Shell
import com.hytte.app.ui.isDark
import com.hytte.app.ui.rememberDayFormat
import com.hytte.app.ui.rememberNow
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

private val Intent.isFromRecents get() = flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0

class MainActivity : AppCompatActivity() {
    private val links = Links()

    override fun onCreate(savedInstanceState: Bundle?) {
        val splash = installSplashScreen()
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null && !intent.isFromRecents) follow(intent)
        var opened by mutableStateOf<Opened?>(null)
        splash.setKeepOnScreenCondition { opened == null }
        splash.setOnExitAnimationListener { it.remove() }
        lifecycleScope.launch { opened = app.opened.await() }
        lifecycleScope.launch {
            repeatOnLifecycle(Lifecycle.State.STARTED) {
                withContext(Dispatchers.Default) { app.opened.await().hytte.keepSynced() }
            }
        }
        setContent { opened?.let { Content(it) } }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        follow(intent)
    }

    private fun follow(intent: Intent) {
        lifecycleScope.launch {
            val import = importFrom(intent)
            val link = intent.dataString
            when {
                import != null -> links.imported = import
                link != null -> links.current = withContext(Dispatchers.Default) { destinationOf(link) }
            }
        }
    }

    @Composable
    private fun Content(opened: Opened) {
        val copy by opened.copy.collectAsStateWithLifecycle()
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
            CompositionLocalProvider(
                LocalNow provides now,
                LocalDayFormat provides rememberDayFormat(),
                LocalHytte provides opened.hytte,
                LocalCopy provides copy,
                LocalLinks provides links,
            ) {
                if (user == null) LoginScreen() else Shell()
            }
        }
    }
}
