/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import com.materialkolor.PaletteStyle
import com.materialkolor.dynamicColorScheme
import com.materialkolor.ktx.toHct

/**
 * Picks a Material palette style from the seed's chroma — the same rule the
 * Android app applies so both clients colour similarly from one seed: greys
 * stay monochrome, muted colours stay calm, vivid ones get the full tonal
 * treatment.
 */
fun paletteStyleFor(seedColor: Color): PaletteStyle {
    val chroma = seedColor.toHct().chroma
    return when {
        chroma < 4.0 -> PaletteStyle.Monochrome
        chroma < 12.0 -> PaletteStyle.Neutral
        else -> PaletteStyle.TonalSpot
    }
}

/**
 * Dynamic Material You theme: every scheme is generated from one seed colour
 * through materialkolor — the Windows accent when accent sync is on, a preset
 * from the palette row, or the calm neutral fallback.
 */
@Composable
fun LunarTuneDesktopTheme(
    mode: ThemeMode = ThemeMode.SYSTEM,
    seed: Color = NeutralSeed,
    content: @Composable () -> Unit,
) {
    val darkTheme =
        when (mode) {
            ThemeMode.SYSTEM -> isSystemInDarkTheme()
            ThemeMode.LIGHT -> false
            ThemeMode.DARK -> true
        }
    val scheme =
        remember(seed, darkTheme) {
            dynamicColorScheme(
                seedColor = seed,
                isDark = darkTheme,
                style = paletteStyleFor(seed),
            )
        }
    val typography =
        remember {
            Typography(
                headlineLarge = TextStyle(fontSize = 30.sp, fontWeight = FontWeight.Bold, lineHeight = 36.sp),
                headlineMedium = TextStyle(fontSize = 24.sp, fontWeight = FontWeight.SemiBold, lineHeight = 30.sp),
                titleLarge = TextStyle(fontSize = 18.sp, fontWeight = FontWeight.SemiBold, lineHeight = 24.sp),
                titleMedium = TextStyle(fontSize = 15.sp, fontWeight = FontWeight.Medium, lineHeight = 20.sp),
                bodyLarge = TextStyle(fontSize = 14.sp, lineHeight = 20.sp),
                bodyMedium = TextStyle(fontSize = 13.sp, lineHeight = 18.sp),
                bodySmall = TextStyle(fontSize = 12.sp, lineHeight = 16.sp),
                labelLarge = TextStyle(fontSize = 13.sp, fontWeight = FontWeight.Medium),
                labelMedium = TextStyle(fontSize = 11.sp, fontWeight = FontWeight.Medium),
                labelSmall = TextStyle(fontSize = 10.sp, fontWeight = FontWeight.Medium),
            )
        }
    MaterialTheme(colorScheme = scheme, typography = typography, content = content)
}
