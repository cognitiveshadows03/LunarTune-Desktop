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
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.citali.lunartune.desktop.app.DesktopAppViewModel
import dev.citali.lunartune.desktop.catalog.HomeCard
import dev.citali.lunartune.desktop.catalog.HomeChip
import dev.citali.lunartune.desktop.catalog.HomeSection
import dev.citali.lunartune.desktop.model.Track

@Composable
fun HomeScreen(
    viewModel: DesktopAppViewModel,
    onOpen: (Destination) -> Unit,
) {
    val sections by viewModel.homeSections.collectAsState()
    val loading by viewModel.homeLoading.collectAsState()
    val moreLoading by viewModel.homeMoreLoading.collectAsState()
    val chips by viewModel.homeChips.collectAsState()
    val selectedParams by viewModel.homeChipParams.collectAsState()
    val continuation by viewModel.homeContinuation.collectAsState()
    val playback by viewModel.playback.collectAsState()
    val catalogError by viewModel.catalogError.collectAsState()
    val history by viewModel.history.collectAsState()
    val liked by viewModel.liked.collectAsState()
    val queue by viewModel.queue.collectAsState()

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(horizontal = 28.dp, vertical = 24.dp),
        verticalArrangement = Arrangement.spacedBy(28.dp),
    ) {
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(14.dp), modifier = Modifier.fillMaxWidth()) {
                Surface(
                    shape = RoundedCornerShape(20.dp),
                    color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.35f),
                    modifier = Modifier.weight(1f),
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(14.dp),
                        modifier = Modifier.padding(20.dp),
                    ) {
                        Box(
                            Modifier.size(52.dp).clip(RoundedCornerShape(50)).background(MaterialTheme.colorScheme.primaryContainer),
                            contentAlignment = Alignment.Center,
                        ) { Text("☾", color = MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.headlineMedium) }
                        Column {
                            Text(
                                text = greeting(),
                                style = MaterialTheme.typography.headlineMedium,
                                fontWeight = FontWeight.Bold,
                            )
                            Text(
                                text = "${liked.size} liked · ${history.size} played",
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                }
                DateCard(Modifier.width(170.dp))
            }
        }

        item {
            DeskCards(
                likedCount = liked.size,
                historyCount = history.size,
                queueCount = queue.size,
                onOpenLibrary = { onOpen(Destination.LIBRARY) },
                onOpenLyrics = { onOpen(Destination.NOW_PLAYING) },
            )
        }

        item {
            RecentlyPlayed(
                history = history,
                currentId = playback.track?.id,
                onPlay = { idx -> viewModel.playFromList(history, idx) },
            )
        }

        // Real category chips from the feed's chip cloud; each reloads the feed
        // through its own browse params.
        if (chips.isNotEmpty()) {
            item {
                HomeChipRow(
                    chips = chips,
                    selectedParams = selectedParams,
                    onSelect = { params -> viewModel.loadHome(params) },
                )
            }
        }

        if (loading && sections.isEmpty()) {
            item {
                Box(Modifier.fillMaxWidth().height(160.dp), contentAlignment = Alignment.Center) {
                    CircularProgressIndicator(modifier = Modifier.size(22.dp))
                }
            }
        }

        catalogError?.let {
            item {
                Text(
                    text = it,
                    color = MaterialTheme.colorScheme.error,
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
        }

        // First song-heavy section gets a hero row: one large card plus three side cards.
        val heroIndex = sections.indexOfFirst { it.tracks.size >= 4 }
        sections.getOrNull(heroIndex)?.let { section ->
            item {
                SectionHeader(section.title, section.subtitle)
                Spacer(Modifier.height(14.dp))
                QuickPicksRow(
                    section = section,
                    currentId = playback.track?.id,
                    onPlay = { idx -> viewModel.playFromList(section.tracks, idx) },
                )
            }
        }

        // Remaining sections as standard artwork rows: songs first, then shelf cards.
        sections.forEachIndexed { index, section ->
            if (index == heroIndex) return@forEachIndexed
            item {
                SectionHeader(section.title, section.subtitle)
                Spacer(Modifier.height(14.dp))
                if (section.tracks.isNotEmpty()) {
                    TrackCardRow(
                        section = section,
                        currentId = playback.track?.id,
                        onPlay = { idx -> viewModel.playFromList(section.tracks, idx) },
                    )
                }
                if (section.cards.isNotEmpty()) {
                    if (section.tracks.isNotEmpty()) Spacer(Modifier.height(14.dp))
                    ShelfCardRow(
                        cards = section.cards,
                        onOpen = viewModel::openHomeCard,
                    )
                }
            }
        }

        if (continuation != null) {
            item {
                Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
                    OutlinedButton(
                        onClick = viewModel::loadMoreHome,
                        enabled = !moreLoading,
                    ) {
                        if (moreLoading) {
                            CircularProgressIndicator(modifier = Modifier.size(16.dp), strokeWidth = 2.dp)
                            Spacer(Modifier.width(8.dp))
                        }
                        Text("Load more")
                    }
                }
            }
        }
    }
}

/** The reference layout's calendar card: weekday, big day number, month chip. */
@Composable
private fun DateCard(modifier: Modifier = Modifier) {
    val date = currentDateParts()
    Surface(shape = RoundedCornerShape(20.dp), color = MaterialTheme.colorScheme.primaryContainer, modifier = modifier) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 12.dp),
        ) {
            Text(
                text = date.weekday,
                style = MaterialTheme.typography.labelMedium,
                color = MaterialTheme.colorScheme.onPrimaryContainer,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = date.dayOfMonth.toString(),
                style = MaterialTheme.typography.displaySmall,
                fontWeight = FontWeight.Bold,
                color = MaterialTheme.colorScheme.onPrimaryContainer,
            )
            Surface(shape = RoundedCornerShape(50), color = MaterialTheme.colorScheme.secondaryContainer) {
                Text(
                    text = date.month,
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSecondaryContainer,
                    maxLines = 1,
                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 3.dp),
                )
            }
        }
    }
}

@Composable
private fun HomeChipRow(
    chips: List<HomeChip>,
    selectedParams: String?,
    onSelect: (String?) -> Unit,
) {
    LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        items(chips, key = { it.title }) { chip ->
            FilterChip(
                selected = chip.params == selectedParams,
                onClick = { onSelect(chip.params) },
                label = { Text(chip.title) },
                colors =
                    FilterChipDefaults.filterChipColors(
                        containerColor = MaterialTheme.colorScheme.surfaceVariant,
                        labelColor = MaterialTheme.colorScheme.onSurfaceVariant,
                    ),
            )
        }
    }
}

@Composable
private fun SectionHeader(title: String, subtitle: String) {
    Column {
        Text(
            text = title,
            style = MaterialTheme.typography.headlineMedium,
            fontWeight = FontWeight.SemiBold,
        )
        if (subtitle.isNotBlank()) {
            Text(
                text = subtitle,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun QuickPicksRow(
    section: HomeSection,
    currentId: String?,
    onPlay: (Int) -> Unit,
) {
    val tracks = section.tracks
    if (tracks.isEmpty()) return
    Row(
        horizontalArrangement = Arrangement.spacedBy(14.dp),
        modifier = Modifier.fillMaxWidth(),
    ) {
        // Hero card spans two rows.
        Column(
            verticalArrangement = Arrangement.spacedBy(14.dp),
            modifier = Modifier.weight(1.1f),
        ) {
            LargeTrackCard(
                track = tracks.first(),
                playing = tracks.first().id == currentId,
                onClick = { onPlay(0) },
                modifier = Modifier.fillMaxWidth(),
            )
            if (tracks.size >= 3) {
                Row(horizontalArrangement = Arrangement.spacedBy(14.dp), modifier = Modifier.fillMaxWidth()) {
                    CompactTrackCard(tracks[1], tracks[1].id == currentId, { onPlay(1) }, Modifier.weight(1f))
                    CompactTrackCard(tracks[2], tracks[2].id == currentId, { onPlay(2) }, Modifier.weight(1f))
                }
            }
        }
        Column(
            verticalArrangement = Arrangement.spacedBy(10.dp),
            modifier = Modifier.weight(1f),
        ) {
            tracks.drop(3).take(4).forEachIndexed { index, track ->
                SidePickRow(
                    track = track,
                    playing = track.id == currentId,
                    onClick = { onPlay(index + 3) },
                )
            }
        }
    }
}

@Composable
private fun LargeTrackCard(
    track: Track,
    playing: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Surface(
        shape = RoundedCornerShape(16.dp),
        color = MaterialTheme.colorScheme.surface,
        modifier = modifier.aspectRatio(16f / 9f).clickable(onClick = onClick),
    ) {
        Box(modifier = Modifier.fillMaxSize()) {
            Artwork(
                title = track.title,
                thumbnailUrl = track.thumbnailUrl,
                size = 0.dp,
                cornerRadius = 16.dp,
                fill = true,
                modifier = Modifier.fillMaxSize(),
            )
            Box(
                Modifier
                    .fillMaxSize()
                    .background(
                        Brush.verticalGradient(
                            0.4f to Color.Transparent,
                            1f to Color.Black.copy(alpha = 0.65f),
                        ),
                    ),
            )
            Column(
                modifier = Modifier.align(Alignment.BottomStart).padding(16.dp),
            ) {
                Text(
                    text = track.title,
                    style = MaterialTheme.typography.titleLarge,
                    color = Color.White,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    fontWeight = FontWeight.Bold,
                )
                Text(
                    text = track.artist,
                    style = MaterialTheme.typography.bodyMedium,
                    color = Color.White.copy(alpha = 0.8f),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (playing) {
                    Spacer(Modifier.height(6.dp))
                    Text(
                        text = "Now playing",
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.primary,
                        fontWeight = FontWeight.SemiBold,
                    )
                }
            }
        }
    }
}

@Composable
private fun CompactTrackCard(
    track: Track,
    playing: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Surface(
        shape = RoundedCornerShape(12.dp),
        color = MaterialTheme.colorScheme.surface,
        modifier = modifier.aspectRatio(1f).clickable(onClick = onClick),
    ) {
        Box(Modifier.fillMaxSize()) {
            Artwork(
                title = track.title,
                thumbnailUrl = track.thumbnailUrl,
                size = 0.dp,
                cornerRadius = 12.dp,
                fill = true,
                modifier = Modifier.fillMaxSize(),
            )
            Text(
                text = track.title,
                style = MaterialTheme.typography.labelSmall,
                color = Color.White,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                fontWeight = if (playing) FontWeight.Bold else FontWeight.Medium,
                modifier =
                    Modifier
                        .align(Alignment.BottomStart)
                        .fillMaxWidth()
                        .background(Color.Black.copy(alpha = 0.5f))
                        .padding(horizontal = 8.dp, vertical = 4.dp),
            )
        }
    }
}

@Composable
private fun SidePickRow(
    track: Track,
    playing: Boolean,
    onClick: () -> Unit,
) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        modifier =
            Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(10.dp))
                .clickable(onClick = onClick)
                .padding(vertical = 4.dp),
    ) {
        Artwork(
            title = track.title,
            thumbnailUrl = track.thumbnailUrl,
            size = 44.dp,
            cornerRadius = 8.dp,
        )
        Spacer(Modifier.width(10.dp))
        Column(Modifier.weight(1f)) {
            Text(
                text = track.title,
                style = MaterialTheme.typography.bodyMedium,
                fontWeight = if (playing) FontWeight.Bold else FontWeight.Normal,
                color = if (playing) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = track.artist,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
private fun TrackCardRow(
    section: HomeSection,
    currentId: String?,
    onPlay: (Int) -> Unit,
) {
    LazyRow(horizontalArrangement = Arrangement.spacedBy(14.dp)) {
        items(section.tracks) { track ->
            val index = section.tracks.indexOf(track)
            SquareTrackCard(
                track = track,
                playing = track.id == currentId,
                onClick = { onPlay(index) },
            )
        }
    }
}

@Composable
private fun SquareTrackCard(
    track: Track,
    playing: Boolean,
    onClick: () -> Unit,
) {
    Column(
        modifier = Modifier.width(150.dp).clickable(onClick = onClick),
    ) {
        Artwork(
            title = track.title,
            thumbnailUrl = track.thumbnailUrl,
            size = 150.dp,
            cornerRadius = 12.dp,
        )
        Spacer(Modifier.height(8.dp))
        Text(
            text = track.title,
            style = MaterialTheme.typography.bodyMedium,
            fontWeight = if (playing) FontWeight.Bold else FontWeight.Normal,
            color = if (playing) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        Text(
            text = track.artist,
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

/** Playlist / album / artist cards; playlists and albums open as a playing queue. */
@Composable
private fun ShelfCardRow(
    cards: List<HomeCard>,
    onOpen: (HomeCard) -> Unit,
) {
    LazyRow(horizontalArrangement = Arrangement.spacedBy(14.dp)) {
        items(cards, key = { "${it.browseId}-${it.title}" }) { card ->
            Column(
                modifier =
                    Modifier
                        .width(150.dp)
                        .let { if (card.expandable) it.clickable { onOpen(card) } else it },
            ) {
                Artwork(
                    title = card.title,
                    thumbnailUrl = card.thumbnailUrl,
                    size = 150.dp,
                    cornerRadius = 12.dp,
                )
                Spacer(Modifier.height(8.dp))
                Text(
                    text = card.title,
                    style = MaterialTheme.typography.bodyMedium,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                card.subtitle?.let {
                    Text(
                        text = it,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }
    }
}

/** Compact feature cards under the greeting, like a desk of shortcuts. */
@Composable
private fun DeskCards(
    likedCount: Int,
    historyCount: Int,
    queueCount: Int,
    onOpenLibrary: () -> Unit,
    onOpenLyrics: () -> Unit,
) {
    Row(horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.fillMaxWidth()) {
        DeskCard(LibraryIcon, "Library", "$likedCount saved", Modifier.weight(1f), onOpenLibrary)
        DeskCard(HistoryIcon, "History", "$historyCount plays", Modifier.weight(1f), onOpenLibrary)
        DeskCard(QueueIcon, "Queue", "$queueCount songs", Modifier.weight(1f), onOpenLyrics)
    }
}

@Composable
private fun DeskCard(
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    title: String,
    value: String,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    Surface(
        shape = RoundedCornerShape(16.dp),
        color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = .5f),
        modifier = modifier.clickable(onClick = onClick),
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            modifier = Modifier.padding(14.dp),
        ) {
            Icon(icon, contentDescription = null, tint = MaterialTheme.colorScheme.primary, modifier = Modifier.size(22.dp))
            Column {
                Text(title, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
                Text(value, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}

@Composable
private fun RecentlyPlayed(
    history: List<Track>,
    currentId: String?,
    onPlay: (Int) -> Unit,
) {
    if (history.isEmpty()) return
    Column {
        SectionHeader("Recently played", "Pick up where you left off")
        Spacer(Modifier.height(14.dp))
        LazyRow(horizontalArrangement = Arrangement.spacedBy(14.dp)) {
            itemsIndexed(history.take(12)) { index, track ->
                SquareTrackCard(
                    track = track,
                    playing = track.id == currentId,
                    onClick = { onPlay(index) },
                )
            }
        }
    }
}

private fun greeting(): String {
    val hour = currentHourOfDay()
    return when (hour) {
        in 5..11 -> "Good morning"
        in 12..17 -> "Good afternoon"
        in 18..22 -> "Good evening"
        else -> "Good night"
    }
}
