/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.ui

import androidx.compose.ui.graphics.Color

/** Follow the system appearance, or force one side. */
enum class ThemeMode { SYSTEM, LIGHT, DARK }

/** Built-in palette presets, styled after the setup wizard's swatch row. */
data class PalettePreset(
    val id: String,
    val label: String,
    val seed: Color,
)

val PalettePresets =
    listOf(
        PalettePreset("ocean", "Ocean", Color(0xFF8FA6D9)),
        PalettePreset("forest", "Forest", Color(0xFF93BC8F)),
        PalettePreset("sunset", "Sunset", Color(0xFFE0996F)),
        PalettePreset("rose", "Rose", Color(0xFFDA93A4)),
        PalettePreset("lavender", "Lavender", Color(0xFFAB93D0)),
        PalettePreset("mint", "Mint", Color(0xFF86C7A8)),
    )

/**
 * The quiet fallback seed used when no preset is chosen and no accent colour
 * is available (Linux/macOS, or accent sync turned off).
 */
val NeutralSeed = Color(0xFF9AA3AE)

/** The user's look: appearance mode, palette source, and whether to sync. */
data class AppearanceState(
    val mode: ThemeMode = ThemeMode.SYSTEM,
    val accentSync: Boolean = true,
    val paletteId: String? = null,
)

/**
 * Tiny key-value store the desktop target implements with java.util.prefs.
 * commonMain only sees strings so the shared view model can persist the look,
 * the setup state and integrations without pulling in a serialization stack.
 */
interface AppPreferences {
    fun getString(key: String): String?

    fun putString(
        key: String,
        value: String,
    )

    fun remove(key: String)
}
