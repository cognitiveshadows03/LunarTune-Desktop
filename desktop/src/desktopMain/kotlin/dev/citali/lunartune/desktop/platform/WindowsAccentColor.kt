/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.platform

import androidx.compose.ui.graphics.Color
import com.sun.jna.platform.win32.Advapi32Util
import com.sun.jna.platform.win32.WinReg
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

/**
 * Detects and live-syncs with the Windows OS accent colour by reading it out of
 * the registry. Technique adapted from KittyTune (GPL-3.0),
 * github.com/alan7383/KittyTuneDesktop. Non-Windows platforms stay `null`, which
 * the theme layer maps to the neutral fallback seed.
 */
object WindowsAccentColor {
    private val isWindows = System.getProperty("os.name").lowercase().contains("win")

    private val _accentColor = MutableStateFlow<Color?>(null)
    val accentColor: StateFlow<Color?> = _accentColor.asStateFlow()

    private var pollingJob: Job? = null

    /**
     * Loads the accent once and keeps polling while the app runs.
     *
     * The first read is the expensive one: it loads the native library behind
     * the registry access. That happens on a background dispatcher, so it
     * never holds the UI thread while the window is still appearing.
     */
    fun startWatching() {
        if (!isWindows || pollingJob != null) return

        pollingJob =
            CoroutineScope(Dispatchers.IO).launch {
                reload()
                while (isActive) {
                    delay(2_000L)
                    reload()
                }
            }
    }

    fun stopWatching() {
        pollingJob?.cancel()
        pollingJob = null
    }

    private fun reload() {
        if (!isWindows) return
        val color =
            runCatching { readAccentPalette() }.getOrNull()
                ?: runCatching { readColorizationColor() }.getOrNull()
        if (color != null && _accentColor.value != color) _accentColor.value = color
    }

    /** The accent palette the shell publishes; present on Windows 10 and later. */
    private fun readAccentPalette(): Color {
        val palette =
            Advapi32Util.registryGetBinaryValue(
                WinReg.HKEY_CURRENT_USER,
                "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent",
                "AccentPalette",
            )
        return Color(palette[0].toInt() and 0xFF, palette[1].toInt() and 0xFF, palette[2].toInt() and 0xFF)
    }

    /** The older, single-colour variant of the same setting. */
    private fun readColorizationColor(): Color {
        val colorInt =
            Advapi32Util.registryGetIntValue(
                WinReg.HKEY_CURRENT_USER,
                "Software\\Microsoft\\Windows\\DWM",
                "ColorizationColor",
            )
        return Color(
            (colorInt shr 16) and 0xFF,
            (colorInt shr 8) and 0xFF,
            colorInt and 0xFF,
        )
    }

    /**
     * Reads the accent once and reports what happened, without starting the
     * watcher. The launch check calls this: JNA reaching the registry is the
     * one startup step that fails on its own, and without it the failure only
     * ever shows as the launcher's "Failed to launch JVM".
     */
    fun probe(): String {
        if (!isWindows) return "skipped"
        val error =
            runCatching { readAccentPalette() }.exceptionOrNull()
                ?: runCatching { readColorizationColor() }.exceptionOrNull()
        return if (error == null) "ok" else "error:" + (error.message ?: error.javaClass.simpleName)
    }
}
