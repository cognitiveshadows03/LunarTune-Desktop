/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.citali.lunartune.desktop.app.DesktopAppViewModel

/**
 * The look controls: appearance mode, palette swatches (Windows accent first),
 * and the accent-sync toggle. Shared by the settings screen and the setup
 * wizard's "Your look" step.
 */
@Composable
internal fun AppearanceControls(viewModel: DesktopAppViewModel) {
    val appearance by viewModel.appearance.collectAsState()

    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        listOf(
            Triple(ThemeMode.SYSTEM, "System", SystemModeIcon),
            Triple(ThemeMode.LIGHT, "Light", LightModeIcon),
            Triple(ThemeMode.DARK, "Dark", DarkModeIcon),
        ).forEach { (mode, label, icon) ->
            FilterChip(
                selected = appearance.mode == mode,
                onClick = { viewModel.setThemeMode(mode) },
                label = { Text(label) },
                leadingIcon = {
                    Icon(icon, contentDescription = null, modifier = Modifier.size(15.dp))
                },
            )
        }
    }

    Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxWidth()) {
        AccentSwatch(
            label = "Accent",
            color = if (appearance.paletteId == null && appearance.accentSync) MaterialTheme.colorScheme.primary else null,
            selected = appearance.paletteId == null && appearance.accentSync,
            onSelect = { viewModel.setPalette(null); viewModel.setAccentSync(true) },
        )
        AccentSwatch(
            label = "Neutral",
            color = NeutralSeed,
            selected = appearance.paletteId == null && !appearance.accentSync,
            onSelect = { viewModel.setPalette(null); viewModel.setAccentSync(false) },
        )
        PalettePresets.forEach { preset ->
            AccentSwatch(
                label = preset.label,
                color = preset.seed,
                selected = appearance.paletteId == preset.id,
                onSelect = { viewModel.setPalette(preset.id) },
            )
        }
    }

    Surface(shape = RoundedCornerShape(16.dp), color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.35f)) {
        Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp)) {
            SwitchRow(
                label = "Windows accent colours",
                description = "Follow the Windows accent colour as it changes. Falls back to the neutral palette elsewhere.",
                checked = appearance.accentSync,
                onCheckedChange = viewModel::setAccentSync,
            )
        }
    }
}

/** A round palette swatch with a check mark when selected; `null` colour = accent. */
@Composable
internal fun AccentSwatch(
    label: String,
    color: Color?,
    selected: Boolean,
    onSelect: () -> Unit,
) {
    Column(horizontalAlignment = Alignment.CenterHorizontally, modifier = Modifier.width(64.dp).clickable(onClick = onSelect)) {
        Box(
            Modifier.size(40.dp).clip(CircleShape).background(color ?: MaterialTheme.colorScheme.surfaceVariant),
            contentAlignment = Alignment.Center,
        ) {
            if (selected) {
                Box(
                    Modifier.size(18.dp).clip(CircleShape).background(MaterialTheme.colorScheme.primary),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(CheckIcon, contentDescription = null, tint = MaterialTheme.colorScheme.onPrimary, modifier = Modifier.size(12.dp))
                }
            }
        }
        Text(
            label,
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}
