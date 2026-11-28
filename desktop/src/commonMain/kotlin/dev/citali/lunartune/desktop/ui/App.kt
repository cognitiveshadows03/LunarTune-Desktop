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
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.citali.lunartune.desktop.app.DesktopAppViewModel

enum class Destination { HOME, SEARCH, LIBRARY, SETTINGS }

/** Desktop shell: roomy navigation, central discovery, lyrics sidecar and a persistent player. */
@Composable
fun LunarTuneApp(viewModel: DesktopAppViewModel, modifier: Modifier = Modifier) {
    val playback by viewModel.playback.collectAsState()
    val lyrics by viewModel.lyrics.collectAsState()
    val lyricsStatus by viewModel.lyricsStatus.collectAsState()
    var destination by rememberSaveable { mutableStateOf(Destination.HOME) }
    var showLyrics by rememberSaveable { mutableStateOf(true) }

    Surface(modifier = modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
        Column(Modifier.fillMaxSize().padding(10.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(Modifier.weight(1f).fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                SideRail(
                    destination = destination,
                    onSelect = { destination = it },
                    trackTitle = playback.track?.title,
                    trackArtist = playback.track?.artist,
                    modifier = Modifier.width(218.dp).fillMaxHeight(),
                )
                Surface(
                    modifier = Modifier.weight(1f).fillMaxHeight(),
                    color = MaterialTheme.colorScheme.background,
                    shape = RoundedCornerShape(20.dp),
                ) {
                    Column(Modifier.fillMaxSize()) {
                        Row(
                            Modifier.fillMaxWidth().padding(horizontal = 26.dp, vertical = 14.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text("LunarTune", style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold)
                            Spacer(Modifier.width(8.dp))
                            Text("DESKTOP", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.primary)
                            Spacer(Modifier.weight(1f))
                            Text("A little more lunar.", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        when (destination) {
                            Destination.HOME -> HomeScreen(viewModel)
                            Destination.SEARCH -> SearchScreen(viewModel)
                            Destination.LIBRARY -> LibraryScreen(viewModel)
                            Destination.SETTINGS -> SettingsScreen(viewModel)
                        }
                    }
                }
                if (showLyrics) {
                    NowPlayingPanel(
                        track = playback.track,
                        positionMs = playback.positionMs,
                        document = lyrics,
                        status = lyricsStatus,
                        onSeek = viewModel::seekTo,
                        backdrop = viewModel.backdrop,
                        modifier = Modifier.width(330.dp).fillMaxHeight(),
                    )
                }
            }
            PlayerBar(
                state = playback,
                showLyrics = showLyrics,
                onTogglePlay = viewModel::togglePlayPause,
                onSeek = viewModel::seekTo,
                onNext = viewModel::playNext,
                onPrevious = viewModel::playPrevious,
                onToggleLyrics = { showLyrics = !showLyrics },
                onLike = { playback.track?.let { viewModel.toggleLike(it) } },
                isLiked = playback.track?.let { viewModel.isLiked(it) } ?: false,
            )
        }
    }
}

@Composable
private fun SideRail(
    destination: Destination,
    onSelect: (Destination) -> Unit,
    trackTitle: String?,
    trackArtist: String?,
    modifier: Modifier = Modifier,
) {
    Surface(modifier = modifier, color = MaterialTheme.colorScheme.surface, shape = RoundedCornerShape(20.dp)) {
        Column(Modifier.fillMaxSize().padding(12.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(horizontal = 8.dp, vertical = 12.dp)) {
                Box(
                    Modifier.size(34.dp).clip(RoundedCornerShape(12.dp)).background(MaterialTheme.colorScheme.primaryContainer),
                    contentAlignment = Alignment.Center,
                ) { Text("☾", color = MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.titleLarge) }
                Spacer(Modifier.width(10.dp))
                Column {
                    Text("LunarTune", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold)
                    Text("YOUR MUSIC, IN ORBIT", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
            Spacer(Modifier.height(12.dp))
            Text("EXPLORE", Modifier.padding(start = 12.dp, bottom = 6.dp), style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            listOf(
                Triple(Destination.HOME, "Home", HomeIcon),
                Triple(Destination.SEARCH, "Search & discover", SearchIcon),
                Triple(Destination.LIBRARY, "Your library", LibraryIcon),
                Triple(Destination.SETTINGS, "Settings", SettingsIcon),
            ).forEach { (target, label, icon) ->
                val selected = destination == target
                Row(
                    Modifier.fillMaxWidth().padding(vertical = 2.dp).clip(RoundedCornerShape(12.dp))
                        .background(if (selected) MaterialTheme.colorScheme.primaryContainer.copy(alpha = .55f) else Color.Transparent)
                        .clickable { onSelect(target) }.padding(horizontal = 12.dp, vertical = 11.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(icon, contentDescription = null, tint = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.size(19.dp))
                    Spacer(Modifier.width(12.dp))
                    Text(label, style = MaterialTheme.typography.bodyMedium, fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal, color = if (selected) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
            Spacer(Modifier.height(12.dp))
            Surface(color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = .55f), shape = RoundedCornerShape(16.dp), modifier = Modifier.fillMaxWidth().weight(1f)) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("IN ROTATION", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.primary, fontWeight = FontWeight.Bold)
                    Text("Let the next song find you.", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
                    Text("Explore the home feed for fresh mixes, familiar favourites, and new sounds.", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Spacer(Modifier.weight(1f))
                    Text("✦  Made for the night owls", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.primary)
                }
            }
            Spacer(Modifier.height(10.dp))
            Row(
                Modifier.fillMaxWidth().clip(RoundedCornerShape(14.dp)).clickable { onSelect(Destination.SETTINGS) }.padding(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(SettingsIcon, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
                Spacer(Modifier.width(10.dp))
                Column(Modifier.weight(1f)) {
                    Text(trackTitle ?: "LunarTune Desktop", maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.bodySmall, fontWeight = FontWeight.SemiBold)
                    Text(trackArtist ?: "Settings & preferences", maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                Text("⚙", color = MaterialTheme.colorScheme.primary)
            }
        }
    }
}
