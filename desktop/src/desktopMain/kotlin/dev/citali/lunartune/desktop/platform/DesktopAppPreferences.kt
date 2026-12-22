/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.platform

import dev.citali.lunartune.desktop.ui.AppPreferences
import java.util.prefs.Preferences

/** The node the settings live in, under the JVM's per-user store. */
internal const val PREFERENCES_NODE = "lunartune-desktop"

/** Backs the shared settings with java.util.prefs, the JVM's per-user store. */
class DesktopAppPreferences(nodeName: String = PREFERENCES_NODE) : AppPreferences {
    private val prefs = Preferences.userRoot().node(nodeName)

    override fun getString(key: String): String? = prefs.get(key, null)

    override fun putString(
        key: String,
        value: String,
    ) {
        prefs.put(key, value)
        flush()
    }

    override fun remove(key: String) {
        prefs.remove(key)
        flush()
    }

    private fun flush() {
        runCatching { prefs.flush() }
    }
}
