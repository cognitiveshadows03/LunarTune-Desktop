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
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.citali.lunartune.desktop.app.DesktopAppViewModel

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
 * Desktop shell after the KittyTune reference layout: a narrow icon rail on the
 * left, a top bar with navigation arrows and the centered search field, the
 * page content in the middle with an optional docked up-next queue on the
 * right, and a full player bar across the bottom.
 */
@Composable
fun LunarTuneApp(viewModel: DesktopAppViewModel, modifier: Modifier = Modifier) {
    val playback by viewModel.playback.collectAsState()
    val queue by viewModel.queue.collectAsState()
    val queueIndex by viewModel.queueIndex.collectAsState()
    val lyrics by viewModel.lyrics.collectAsState()
    val lyricsStatus by viewModel.lyricsStatus.collectAsState()
    val queueOpen by viewModel.queueOpen.collectAsState()
    val miniOpen by viewModel.miniPlayerOpen.collectAsState()
    var destination by androidx.compose.runtime.saveable.rememberSaveable { mutableStateOf(Destination.HOME) }

    // Simple history navigation backing the top bar's arrows.
    val backStack = remember { mutableStateListOf<Destination>() }
    val forwardStack = remember { mutableStateListOf<Destination>() }

    fun goTo(target: Destination) {
        if (target == destination) return
        backStack.add(destination)
        if (backStack.size > 50) backStack.removeAt(0)
        forwardStack.clear()
        destination = target
    }

    fun goBack() {
        val previous = backStack.removeLastOrNull() ?: return
        forwardStack.add(destination)
        destination = previous
    }

    fun goForward() {
        val next = forwardStack.removeLastOrNull() ?: return
        backStack.add(destination)
        destination = next
    }

    val pageTitle =
        when (destination) {
            Destination.NOW_PLAYING -> playback.track?.title ?: "Now playing"
            else -> destination.label
        }

    Surface(modifier = modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
        Column(Modifier.fillMaxSize().padding(10.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(Modifier.weight(1f).fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                NavRail(
                    destination = destination,
                    // The lyrics room entry toggles: selecting it while already
                    // there goes back home instead of re-selecting the page.
                    onSelect = { target ->
                        if (target == Destination.NOW_PLAYING && destination == Destination.NOW_PLAYING) {
                            goTo(Destination.HOME)
                        } else {
                            goTo(target)
                        }
                    },
                    viewModel = viewModel,
                    miniPlayerOpen = miniOpen,
                    modifier = Modifier.width(64.dp).fillMaxHeight(),
                )
                Column(Modifier.weight(1f).fillMaxHeight(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    MainTopBar(
                        canGoBack = backStack.isNotEmpty(),
                        canGoForward = forwardStack.isNotEmpty(),
                        onBack = ::goBack,
                        onForward = ::goForward,
                        viewModel = viewModel,
                        onSearchSubmitted = ::goTo,
                    )
                    Surface(
                        modifier = Modifier.weight(1f).fillMaxWidth(),
                        color = MaterialTheme.colorScheme.background,
                        shape = RoundedCornerShape(20.dp),
                    ) {
                        Column(Modifier.fillMaxSize()) {
                            if (destination != Destination.HOME && destination != Destination.NOW_PLAYING) {
                                Text(
                                    pageTitle,
                                    style = MaterialTheme.typography.headlineMedium,
                                    fontWeight = FontWeight.Bold,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier.padding(horizontal = 28.dp, vertical = 14.dp),
                                )
                            }
                            when (destination) {
                                Destination.HOME -> HomeScreen(viewModel, onOpen = ::goTo)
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
                }
                if (queueOpen) {
                    QueuePanel(
                        queue = queue,
                        queueIndex = queueIndex,
                        onPlay = { index -> viewModel.playFromList(queue, index) },
                        onClose = viewModel::closeQueue,
                        modifier = Modifier.width(300.dp).fillMaxHeight(),
                    )
                }
            }
            PlayerBar(
                state = playback,
                onTogglePlay = viewModel::togglePlayPause,
                onSeek = viewModel::seekTo,
                onNext = viewModel::playNext,
                onPrevious = viewModel::playPrevious,
                // The lyrics button toggles the page, so a second click leaves it.
                onOpenLyrics = {
                    if (destination == Destination.NOW_PLAYING) {
                        goTo(Destination.HOME)
                    } else {
                        goTo(Destination.NOW_PLAYING)
                    }
                },
                lyricsOpen = destination == Destination.NOW_PLAYING,
                onLike = { playback.track?.let { viewModel.toggleLike(it) } },
                isLiked = playback.track?.let { viewModel.isLiked(it) } ?: false,
                onToggleQueue = viewModel::toggleQueue,
                queueOpen = queueOpen,
                shuffleEnabled = viewModel.shuffleEnabled.collectAsState().value,
                onToggleShuffle = viewModel::toggleShuffle,
                repeatEnabled = viewModel.repeatAllEnabled.collectAsState().value,
                onToggleRepeat = viewModel::toggleRepeatAll,
                volume = viewModel.volume.collectAsState().value,
                onVolumeChange = viewModel::setVolume,
            )
        }
    }
}

/** One rounded-square entry of the icon rail. */
@Composable
private fun RailButton(
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
) {
    val bg =
        if (selected) {
            MaterialTheme.colorScheme.secondaryContainer
        } else {
            Color.Transparent
        }
    Box(
        modifier =
            Modifier
                .size(44.dp)
                .clip(RoundedCornerShape(14.dp))
                .background(bg)
                .clickable(onClick = onClick)
                .semantics { contentDescription = label },
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            icon,
            contentDescription = null,
            tint =
                if (selected) {
                    MaterialTheme.colorScheme.onSecondaryContainer
                } else {
                    MaterialTheme.colorScheme.onSurfaceVariant
                },
            modifier = Modifier.size(22.dp),
        )
    }
}

/** The narrow left icon rail: logo on top, destinations, mini player at the bottom. */
@Composable
private fun NavRail(
    destination: Destination,
    onSelect: (Destination) -> Unit,
    viewModel: DesktopAppViewModel,
    miniPlayerOpen: Boolean,
    modifier: Modifier = Modifier,
) {
    Surface(modifier = modifier, color = MaterialTheme.colorScheme.surface, shape = RoundedCornerShape(20.dp)) {
        Column(
            Modifier.fillMaxSize().padding(vertical = 10.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            Box(
                Modifier.size(36.dp).clip(RoundedCornerShape(12.dp)).background(MaterialTheme.colorScheme.primaryContainer),
                contentAlignment = Alignment.Center,
            ) { Text("☾", color = MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.titleMedium) }
            Spacer(Modifier.height(8.dp))

            RailButton(HomeIcon, "Home", destination == Destination.HOME) { onSelect(Destination.HOME) }
            RailButton(SearchIcon, "Search", destination == Destination.SEARCH) { onSelect(Destination.SEARCH) }
            RailButton(LibraryIcon, "Your library", destination == Destination.LIBRARY) { onSelect(Destination.LIBRARY) }
            RailButton(LyricsIcon, "Lyrics room", destination == Destination.NOW_PLAYING) { onSelect(Destination.NOW_PLAYING) }
            RailButton(SettingsIcon, "Settings", destination == Destination.SETTINGS) { onSelect(Destination.SETTINGS) }

            Spacer(Modifier.weight(1f))

            RailButton(MiniPlayerIcon, "Floating mini player", miniPlayerOpen) { viewModel.toggleMiniPlayer() }
        }
    }
}

/** Round back/forward/mini-player style button in the top bar. */
@Composable
private fun CircleIconButton(
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    label: String,
    onClick: () -> Unit,
    enabled: Boolean = true,
    tinted: Boolean = false,
) {
    IconButton(onClick = onClick, enabled = enabled) {
        Icon(
            icon,
            contentDescription = label,
            tint =
                when {
                    !enabled -> MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.35f)
                    tinted -> MaterialTheme.colorScheme.primary
                    else -> MaterialTheme.colorScheme.onSurfaceVariant
                },
            modifier = Modifier.size(20.dp),
        )
    }
}

/** Top bar: navigation arrows, the centered search pill, the mini player toggle. */
@Composable
private fun MainTopBar(
    canGoBack: Boolean,
    canGoForward: Boolean,
    onBack: () -> Unit,
    onForward: () -> Unit,
    viewModel: DesktopAppViewModel,
    onSearchSubmitted: (Destination) -> Unit,
    modifier: Modifier = Modifier,
) {
    val query by viewModel.query.collectAsState()
    val isSearching by viewModel.isSearching.collectAsState()

    Row(
        modifier = modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        CircleIconButton(ArrowBackIcon, "Back", onBack, enabled = canGoBack)
        CircleIconButton(ArrowForwardIcon, "Forward", onForward, enabled = canGoForward)

        Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
            TextField(
                value = query,
                onValueChange = viewModel::onQueryChange,
                placeholder = { Text("Search songs, artists…", style = MaterialTheme.typography.bodyMedium) },
                singleLine = true,
                shape = RoundedCornerShape(24.dp),
                leadingIcon = {
                    Icon(SearchIcon, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.size(18.dp))
                },
                trailingIcon = {
                    when {
                        isSearching -> CircularProgressIndicator(strokeWidth = 2.dp, modifier = Modifier.size(16.dp))
                        query.isNotEmpty() -> {
                            IconButton(onClick = { viewModel.onQueryChange("") }, modifier = Modifier.size(24.dp)) {
                                Icon(CloseIcon, contentDescription = "Clear search", tint = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.size(16.dp))
                            }
                        }
                    }
                },
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions =
                    KeyboardActions(
                        onSearch = {
                            viewModel.search()
                            onSearchSubmitted(Destination.SEARCH)
                        },
                    ),
                colors =
                    TextFieldDefaults.colors(
                        focusedContainerColor = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.45f),
                        unfocusedContainerColor = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.45f),
                        disabledContainerColor = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.45f),
                        focusedIndicatorColor = Color.Transparent,
                        unfocusedIndicatorColor = Color.Transparent,
                    ),
                modifier = Modifier.widthIn(max = 560.dp).fillMaxWidth(),
            )
        }

        Box(Modifier.width(88.dp), contentAlignment = Alignment.CenterEnd) {
            CircleIconButton(MiniPlayerIcon, "Toggle mini player", viewModel::toggleMiniPlayer, tinted = true)
        }
    }
}
