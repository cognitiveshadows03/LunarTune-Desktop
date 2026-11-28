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
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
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
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.citali.lunartune.desktop.app.DesktopAppViewModel
import dev.citali.lunartune.desktop.catalog.HomeCard

enum class Destination { HOME, SEARCH, LIBRARY, NOW_PLAYING, SETTINGS }

private val Destination.label: String
    get() =
        when (this) {
            Destination.HOME -> "Home"
            Destination.SEARCH -> "Search"
            Destination.LIBRARY -> "Library"
            Destination.NOW_PLAYING -> "Lyrics room"
            Destination.SETTINGS -> "Settings"
        }

/**
 * Desktop shell in the reference layout: a playlist sidebar on the left, the
 * page content in the middle, the up-next queue docked on the right and a full
 * player bar across the bottom - with the lyrics room as its own centre page.
 */
@Composable
fun LunarTuneApp(viewModel: DesktopAppViewModel, modifier: Modifier = Modifier) {
    val playback by viewModel.playback.collectAsState()
    val queue by viewModel.queue.collectAsState()
    val queueIndex by viewModel.queueIndex.collectAsState()
    val lyrics by viewModel.lyrics.collectAsState()
    val lyricsStatus by viewModel.lyricsStatus.collectAsState()
    var destination by rememberSaveable { mutableStateOf(Destination.HOME) }

    val pageTitle =
        when (destination) {
            Destination.NOW_PLAYING -> playback.track?.title ?: "Now playing"
            else -> destination.label
        }

    Surface(modifier = modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
        Column(Modifier.fillMaxSize().padding(10.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(Modifier.weight(1f).fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                SideRail(
                    destination = destination,
                    onSelect = { destination = it },
                    viewModel = viewModel,
                    modifier = Modifier.width(242.dp).fillMaxHeight(),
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
                            Text(pageTitle, style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Spacer(Modifier.width(8.dp))
                            Text("DESKTOP", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.primary)
                            Spacer(Modifier.weight(1f))
                            Text("A little more lunar.", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        when (destination) {
                            Destination.HOME -> HomeScreen(viewModel, onOpen = { destination = it })
                            Destination.SEARCH -> SearchScreen(viewModel)
                            Destination.LIBRARY -> LibraryScreen(viewModel)
                            Destination.NOW_PLAYING ->
                                NowPlayingPanel(
                                    track = playback.track,
                                    positionMs = playback.positionMs,
                                    document = lyrics,
                                    status = lyricsStatus,
                                    onSeek = viewModel::seekTo,
                                    backdrop = viewModel.backdrop,
                                    modifier = Modifier.fillMaxSize(),
                                )
                            Destination.SETTINGS -> SettingsScreen(viewModel)
                        }
                    }
                }
                QueuePanel(
                    queue = queue,
                    queueIndex = queueIndex,
                    onPlay = { index -> viewModel.playFromList(queue, index) },
                    modifier = Modifier.width(300.dp).fillMaxHeight(),
                )
            }
            PlayerBar(
                state = playback,
                onTogglePlay = viewModel::togglePlayPause,
                onSeek = viewModel::seekTo,
                onNext = viewModel::playNext,
                onPrevious = viewModel::playPrevious,
                onOpenLyrics = { destination = Destination.NOW_PLAYING },
                lyricsOpen = destination == Destination.NOW_PLAYING,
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
    viewModel: DesktopAppViewModel,
    modifier: Modifier = Modifier,
) {
    val query by viewModel.query.collectAsState()
    val isSearching by viewModel.isSearching.collectAsState()
    val homeSections by viewModel.homeSections.collectAsState()
    val playback by viewModel.playback.collectAsState()

    // Playlists and albums from the home feed shelves, listed like a shelf of
    // mixtapes: cover on the left, title next to it, click to load the list.
    val cards: List<HomeCard> =
        homeSections
            .asSequence()
            .flatMap { it.cards.asSequence() }
            .filter { it.browseId != null }
            .take(12)
            .toList()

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
            Spacer(Modifier.height(6.dp))

            // The search box lives in the sidebar, a hand's reach from the playlists.
            OutlinedTextField(
                value = query,
                onValueChange = viewModel::onQueryChange,
                placeholder = { Text("Search songs…") },
                singleLine = true,
                shape = RoundedCornerShape(14.dp),
                leadingIcon = { Icon(SearchIcon, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.size(18.dp)) },
                trailingIcon = {
                    if (isSearching) CircularProgressIndicator(strokeWidth = 2.dp, modifier = Modifier.size(16.dp))
                },
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions =
                    KeyboardActions(
                        onSearch = {
                            viewModel.search()
                            onSelect(Destination.SEARCH)
                        },
                    ),
                modifier = Modifier.fillMaxWidth(),
            )
            Spacer(Modifier.height(10.dp))

            Text("EXPLORE", Modifier.padding(start = 12.dp, bottom = 6.dp), style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            listOf(
                Triple(Destination.HOME, "Home", HomeIcon),
                Triple(Destination.SEARCH, "Search & discover", SearchIcon),
                Triple(Destination.LIBRARY, "Your library", LibraryIcon),
                Triple(Destination.NOW_PLAYING, "Lyrics room", QueueIcon),
                Triple(Destination.SETTINGS, "Settings", SettingsIcon),
            ).forEach { (target, label, icon) ->
                val selected = destination == target
                Row(
                    Modifier.fillMaxWidth().padding(vertical = 2.dp).clip(RoundedCornerShape(12.dp))
                        .background(if (selected) MaterialTheme.colorScheme.primaryContainer.copy(alpha = .55f) else Color.Transparent)
                        .clickable { onSelect(target) }.padding(horizontal = 12.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(icon, contentDescription = null, tint = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.size(19.dp))
                    Spacer(Modifier.width(12.dp))
                    Column {
                        Text(label, style = MaterialTheme.typography.bodyMedium, fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal, color = if (selected) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.onSurfaceVariant)
                        if (target == Destination.NOW_PLAYING && playback.track != null) {
                            Text(playback.track!!.title, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.primary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                    }
                }
            }

            Spacer(Modifier.height(10.dp))
            Text("PLAYLISTS", Modifier.padding(start = 12.dp, bottom = 6.dp), style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            LazyColumn(Modifier.weight(1f)) {
                items(cards) { card ->
                    PlaylistRow(card) { viewModel.openHomeCard(card) }
                }
                if (cards.isEmpty()) {
                    item {
                        Text(
                            "Playlists appear once the home feed loads.",
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.padding(start = 12.dp, top = 4.dp),
                        )
                    }
                }
            }
            Spacer(Modifier.height(8.dp))
            Text(
                "✦  Made for the night owls",
                Modifier.padding(horizontal = 12.dp),
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.primary,
            )
        }
    }
}

@Composable
private fun PlaylistRow(card: HomeCard, onClick: () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .padding(vertical = 2.dp)
            .clip(RoundedCornerShape(10.dp))
            .clickable(onClick = onClick)
            .padding(horizontal = 10.dp, vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Artwork(
            title = card.title,
            thumbnailUrl = card.thumbnailUrl,
            size = 26.dp,
            cornerRadius = 6.dp,
        )
        Spacer(Modifier.width(10.dp))
        Text(
            text = card.title,
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurface,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}
