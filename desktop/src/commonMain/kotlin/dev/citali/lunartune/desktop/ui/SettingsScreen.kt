/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.citali.lunartune.desktop.app.DesktopAppViewModel

@Composable
fun SettingsScreen(viewModel: DesktopAppViewModel) {
    val integrations by viewModel.integrations.collectAsState()

    Column(
        modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()),
    ) {
        Column(modifier = Modifier.padding(horizontal = 28.dp, vertical = 24.dp)) {
            Text("Settings", style = MaterialTheme.typography.headlineLarge)
            Spacer(Modifier.size(4.dp))
            Text(
                "Manage the look, integrations and the desktop client.",
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }

        SectionTitle("Appearance")
        Column(Modifier.padding(horizontal = 28.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
            AppearanceControls(viewModel)
        }

        Spacer(Modifier.size(24.dp))
        SectionTitle("Integrations")

        IntegrationCard(
            icon = { Icon(DiscordIcon, contentDescription = null, modifier = Modifier.size(22.dp)) },
            title = "Discord Rich Presence",
            description = "Show the current track as your Discord activity.",
            checked = integrations.discordEnabled,
            onCheckedChange = { value ->
                viewModel.updateIntegrations { it.copy(discordEnabled = value) }
            },
        ) {
            OutlinedTextField(
                value = integrations.discordApplicationId,
                onValueChange = { value ->
                    viewModel.updateIntegrations { it.copy(discordApplicationId = value) }
                },
                label = { Text("Discord application ID") },
                placeholder = { Text("Create an app at discord.com/developers") },
                singleLine = true,
                shape = RoundedCornerShape(12.dp),
                modifier = Modifier.fillMaxWidth(),
            )
        }

        IntegrationCard(
            icon = { Icon(LastFmIcon, contentDescription = null, modifier = Modifier.size(22.dp)) },
            title = "Last.fm",
            description = "Scrobble the tracks you listen to.",
            checked = integrations.lastfmEnabled,
            onCheckedChange = { value ->
                viewModel.updateIntegrations { it.copy(lastfmEnabled = value) }
            },
        ) {
            OutlinedTextField(
                value = integrations.lastfmSessionKey,
                onValueChange = { value ->
                    viewModel.updateIntegrations { it.copy(lastfmSessionKey = value) }
                },
                label = { Text("Session key") },
                placeholder = { Text("Paste your Last.fm session key") },
                singleLine = true,
                shape = RoundedCornerShape(12.dp),
                modifier = Modifier.fillMaxWidth(),
            )
            Spacer(Modifier.size(12.dp))
            SwitchRow(
                label = "Send Now Playing",
                description = "Report the currently playing track to Last.fm.",
                checked = integrations.lastfmSendNowPlaying,
                onCheckedChange = { value ->
                    viewModel.updateIntegrations { it.copy(lastfmSendNowPlaying = value) }
                },
            )
        }

        Spacer(Modifier.size(24.dp))
        SectionTitle("Setup")
        Row(Modifier.padding(horizontal = 28.dp)) {
            OutlinedButton(onClick = viewModel::runSetupAgain, shape = RoundedCornerShape(50)) {
                Text("Run the setup wizard again")
            }
        }

        Spacer(Modifier.size(24.dp))
        SectionTitle("About")
        AboutRow(label = "Application", value = "LunarTune Desktop")
        AboutRow(label = "Version", value = "5.2.0-alpha")
        AboutRow(label = "Engine", value = "Compose Multiplatform · LavaPlayer")
        AboutRow(label = "Lyrics", value = "BetterLyrics · LrcLib · KuGou · and more")
        Spacer(Modifier.size(40.dp))
    }
}

@Composable
private fun SectionTitle(text: String) {
    Text(
        text = text,
        style = MaterialTheme.typography.titleMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.padding(start = 28.dp, bottom = 10.dp),
    )
}

@Composable
private fun AboutRow(label: String, value: String) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 28.dp, vertical = 8.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Text(label, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
        Text(value, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurface)
    }
}
