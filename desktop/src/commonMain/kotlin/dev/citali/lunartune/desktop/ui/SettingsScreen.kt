/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.citali.lunartune.desktop.app.DesktopAppViewModel

@Composable
fun SettingsScreen(viewModel: DesktopAppViewModel) {
    val integrations by viewModel.integrations.collectAsState()
    val account by viewModel.account.collectAsState()
    var showSignIn by remember { mutableStateOf(false) }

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
        SectionTitle("Account")
        AccountSection(viewModel, account, showSignIn, { showSignIn = it })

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
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                OutlinedTextField(
                    value = integrations.lastfmApiKey,
                    onValueChange = { value ->
                        viewModel.updateIntegrations { it.copy(lastfmApiKey = value) }
                    },
                    label = { Text("API key") },
                    placeholder = { Text("LASTFM_API_KEY env fallback") },
                    singleLine = true,
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.weight(1f),
                )
                OutlinedTextField(
                    value = integrations.lastfmSecret,
                    onValueChange = { value ->
                        viewModel.updateIntegrations { it.copy(lastfmSecret = value) }
                    },
                    label = { Text("Shared secret") },
                    placeholder = { Text("LASTFM_SECRET env fallback") },
                    singleLine = true,
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.weight(1f),
                )
            }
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
        AboutRow(label = "Build", value = buildLabel())
        AboutRow(label = "Engine", value = "Compose Multiplatform · LavaPlayer")
        AboutRow(label = "Lyrics", value = "BetterLyrics · LrcLib · KuGou · and more")
        Spacer(Modifier.size(40.dp))
    }
}

@Composable
private fun AccountSection(
    viewModel: DesktopAppViewModel,
    account: dev.citali.lunartune.desktop.app.AccountState,
    showSignIn: Boolean,
    setShowSignIn: (Boolean) -> Unit,
) {
    val playlists by viewModel.ytmPlaylists.collectAsState()
    val liked by viewModel.ytmLiked.collectAsState()
    Column(Modifier.padding(horizontal = 28.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        if (account.loggedIn) {
            Surface(shape = RoundedCornerShape(16.dp), color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.35f)) {
                Column(Modifier.fillMaxWidth().padding(18.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        if (account.thumbnailUrl != null) {
                            coil3.compose.AsyncImage(
                                model = account.thumbnailUrl,
                                contentDescription = null,
                                modifier = Modifier.size(40.dp).clip(CircleShape),
                            )
                        } else {
                            Surface(shape = CircleShape, color = MaterialTheme.colorScheme.primaryContainer, modifier = Modifier.size(40.dp)) {
                                Box(contentAlignment = Alignment.Center) {
                                    Text(
                                        account.name.orEmpty().firstOrNull()?.uppercase() ?: "?",
                                        color = MaterialTheme.colorScheme.primary,
                                        style = MaterialTheme.typography.titleMedium,
                                    )
                                }
                            }
                        }
                        Column(Modifier.weight(1f)) {
                            Text(account.name.orEmpty(), style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
                            Text(
                                listOfNotNull(account.email, account.channelHandle).joinToString(" · ").ifBlank { "YouTube Music account" },
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                    HorizontalDivider()
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        Button(
                            onClick = viewModel::syncAccountLibrary,
                            enabled = !account.syncing,
                            shape = RoundedCornerShape(50),
                        ) {
                            if (account.syncing) {
                                CircularProgressIndicator(modifier = Modifier.size(14.dp), strokeWidth = 2.dp)
                                Spacer(Modifier.width(8.dp))
                            }
                            Text("Sync now")
                        }
                        TextButton(onClick = viewModel::signOut) { Text("Sign out") }
                        Spacer(Modifier.weight(1f))
                        Text(
                            "${playlists.size} playlists · ${liked.size} liked",
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    account.error?.let {
                        Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                    }
                }
            }
        } else {
            val component by viewModel.loginComponent.collectAsState()
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                if (viewModel.interactiveLoginAvailable) {
                    Button(
                        onClick = viewModel::requestInteractiveLogin,
                        enabled = !account.signingIn && component.phase != dev.citali.lunartune.desktop.app.LoginComponentState.Phase.DOWNLOADING,
                        shape = RoundedCornerShape(50),
                    ) {
                        if (component.phase == dev.citali.lunartune.desktop.app.LoginComponentState.Phase.DOWNLOADING) {
                            CircularProgressIndicator(modifier = Modifier.size(14.dp), strokeWidth = 2.dp)
                            Spacer(Modifier.width(8.dp))
                            Text("Preparing browser… ${component.percent}%")
                        } else if (account.signingIn) {
                            CircularProgressIndicator(modifier = Modifier.size(14.dp), strokeWidth = 2.dp)
                            Spacer(Modifier.width(8.dp))
                            Text("Waiting for sign-in…")
                        } else {
                            Text("Sign in with browser")
                        }
                    }
                    TextButton(onClick = { setShowSignIn(true) }) { Text("Paste a cookie instead") }
                } else {
                    OutlinedButton(onClick = { setShowSignIn(true) }, shape = RoundedCornerShape(50)) {
                        Text("Sign in to YouTube Music")
                    }
                }
            }
            if (component.phase == dev.citali.lunartune.desktop.app.LoginComponentState.Phase.DOWNLOADING) {
                androidx.compose.material3.LinearProgressIndicator(
                    progress = { component.percent.coerceIn(0, 100) / 100f },
                    modifier = Modifier.fillMaxWidth(),
                )
            }
            Text(
                when {
                    viewModel.interactiveLoginAvailable ->
                        "A browser window opens music.youtube.com — sign in with your Google account there and the session is captured automatically. " +
                            "The browser engine (~45 MB) is downloaded once on first use. The login cookie stays on this machine."
                    else ->
                        "Sign in to sync your YouTube Music playlists and liked songs. The login cookie stays on this machine."
                },
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            account.error?.let {
                Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
            }
        }
    }

    if (showSignIn) {
        SignInDialog(viewModel) { setShowSignIn(false) }
    }
}

@Composable
private fun SignInDialog(
    viewModel: DesktopAppViewModel,
    onDismiss: () -> Unit,
) {
    var cookie by remember { mutableStateOf("") }
    var visitorData by remember { mutableStateOf("") }
    var dataSyncId by remember { mutableStateOf("") }
    val account by viewModel.account.collectAsState()

    // Close as soon as the session is verified.
    androidx.compose.runtime.LaunchedEffect(account.loggedIn) {
        if (account.loggedIn) onDismiss()
    }

    androidx.compose.ui.window.Dialog(onDismissRequest = onDismiss) {
        Surface(
            shape = RoundedCornerShape(20.dp),
            color = MaterialTheme.colorScheme.surface,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(Modifier.fillMaxWidth().padding(24.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text("Sign in to YouTube Music", style = MaterialTheme.typography.headlineMedium, fontWeight = FontWeight.Bold)
                Text(
                    "1. Open music.youtube.com in your browser and sign in with your Google account.\n" +
                        "2. Open DevTools (F12) → Network, refresh, and click any request to music.youtube.com.\n" +
                        "3. Under Request Headers, copy the whole Cookie value and paste it below.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                OutlinedTextField(
                    value = cookie,
                    onValueChange = { cookie = it },
                    label = { Text("Cookie header") },
                    placeholder = { Text("SAPISID=…; __Secure-1PSID=…; …") },
                    minLines = 3,
                    maxLines = 6,
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.fillMaxWidth(),
                )
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    OutlinedTextField(
                        value = visitorData,
                        onValueChange = { visitorData = it },
                        label = { Text("Visitor data (optional)") },
                        singleLine = true,
                        shape = RoundedCornerShape(12.dp),
                        modifier = Modifier.weight(1f),
                    )
                    OutlinedTextField(
                        value = dataSyncId,
                        onValueChange = { dataSyncId = it },
                        label = { Text("Data sync id (optional)") },
                        singleLine = true,
                        shape = RoundedCornerShape(12.dp),
                        modifier = Modifier.weight(1f),
                    )
                }
                account.error?.let {
                    Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                }
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                    if (account.signingIn) {
                        CircularProgressIndicator(modifier = Modifier.size(16.dp), strokeWidth = 2.dp)
                        Text("Verifying the account…", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    Spacer(Modifier.weight(1f))
                    TextButton(onClick = onDismiss) { Text("Cancel") }
                    Button(
                        onClick = {
                            viewModel.loginWithCookie(cookie, visitorData.ifBlank { null }, dataSyncId.ifBlank { null })
                        },
                        enabled = cookie.isNotBlank() && !account.signingIn,
                        shape = RoundedCornerShape(50),
                    ) {
                        Text("Verify and sign in")
                    }
                }
            }
        }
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
