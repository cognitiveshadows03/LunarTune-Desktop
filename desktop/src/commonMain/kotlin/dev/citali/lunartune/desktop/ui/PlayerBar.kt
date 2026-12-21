/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.citali.lunartune.desktop.model.PlaybackState

/**
 * The player bar, after the reference layout: track info on the left, the
 * transport cluster centered on a wide pill play button with the seek row
 * beneath it, and the utility cluster (lyrics, queue, volume) on the right.
 */
@Composable
fun PlayerBar(
    state: PlaybackState,
    onTogglePlay: () -> Unit,
    onSeek: (Long) -> Unit,
    onNext: () -> Unit,
    onPrevious: () -> Unit,
    onOpenLyrics: () -> Unit,
    lyricsOpen: Boolean,
    onLike: () -> Unit,
    isLiked: Boolean,
    onToggleQueue: () -> Unit,
    queueOpen: Boolean,
    shuffleEnabled: Boolean,
    onToggleShuffle: () -> Unit,
    repeatEnabled: Boolean,
    onToggleRepeat: () -> Unit,
    volume: Float,
    onVolumeChange: (Float) -> Unit,
    modifier: Modifier = Modifier,
) {
    val duration = state.durationMs.coerceAtLeast(1L)
    var dragPosition by remember { mutableFloatStateOf(state.positionMs.toFloat()) }
    val displayedPosition =
        if (dragPosition > 0f && dragPosition != state.positionMs.toFloat()) {
            dragPosition
        } else {
            state.positionMs.toFloat()
        }

    Surface(
        color = MaterialTheme.colorScheme.surface,
        shape = RoundedCornerShape(20.dp),
        modifier = modifier.fillMaxWidth(),
    ) {
        Column(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 8.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                // Track identity; clicking it opens the lyrics room.
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    modifier = Modifier.weight(0.3f).clickable(onClick = onOpenLyrics),
                ) {
                    Artwork(
                        title = state.track?.title ?: "LunarTune",
                        thumbnailUrl = state.track?.thumbnailUrl,
                        size = 44.dp,
                        cornerRadius = 8.dp,
                    )
                    Spacer(Modifier.width(10.dp))
                    Column {
                        Text(
                            text = state.track?.title ?: "Nothing playing",
                            style = MaterialTheme.typography.bodyMedium,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = state.track?.artist ?: state.error ?: "LunarTune Desktop",
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }

                // Transport + seek, centered.
                Column(
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(0.dp),
                    modifier = Modifier.weight(0.4f),
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(2.dp)) {
                        IconButton(onClick = onToggleShuffle, modifier = Modifier.size(32.dp)) {
                            Icon(
                                ShuffleIcon,
                                contentDescription = if (shuffleEnabled) "Shuffle on" else "Shuffle off",
                                tint = if (shuffleEnabled) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.size(18.dp),
                            )
                        }
                        IconButton(onClick = onPrevious, modifier = Modifier.size(36.dp)) {
                            Icon(SkipPreviousIcon, contentDescription = "Previous", tint = MaterialTheme.colorScheme.onSurface, modifier = Modifier.size(22.dp))
                        }
                        FilledIconButton(
                            onClick = onTogglePlay,
                            enabled = state.track != null,
                            shape = RoundedCornerShape(50),
                            colors = IconButtonDefaults.filledIconButtonColors(containerColor = MaterialTheme.colorScheme.primary),
                            modifier = Modifier.size(width = 132.dp, height = 38.dp),
                        ) {
                            Icon(
                                imageVector = if (state.isPlaying) PauseIcon else PlayArrowIcon,
                                contentDescription = if (state.isPlaying) "Pause" else "Play",
                                tint = MaterialTheme.colorScheme.onPrimary,
                                modifier = Modifier.size(20.dp),
                            )
                        }
                        IconButton(onClick = onNext, modifier = Modifier.size(36.dp)) {
                            Icon(SkipNextIcon, contentDescription = "Next", tint = MaterialTheme.colorScheme.onSurface, modifier = Modifier.size(22.dp))
                        }
                        IconButton(onClick = onToggleRepeat, modifier = Modifier.size(32.dp)) {
                            Icon(
                                RepeatIcon,
                                contentDescription = if (repeatEnabled) "Repeat queue on" else "Repeat queue off",
                                tint = if (repeatEnabled) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.size(18.dp),
                            )
                        }
                    }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(formatTime(displayedPosition.toLong()), style = MaterialTheme.typography.labelSmall)
                        Slider(
                            value = displayedPosition.coerceIn(0f, duration.toFloat()),
                            onValueChange = { dragPosition = it },
                            onValueChangeFinished = {
                                onSeek(dragPosition.toLong())
                                dragPosition = 0f
                            },
                            valueRange = 0f..duration.toFloat(),
                            colors = SliderDefaults.colors(activeTrackColor = MaterialTheme.colorScheme.primary),
                            modifier = Modifier.weight(1f).padding(horizontal = 10.dp).height(22.dp),
                        )
                        Text(formatTime(duration), style = MaterialTheme.typography.labelSmall)
                    }
                }

                // Utilities: like, lyrics, queue, volume.
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(0.dp),
                    modifier = Modifier.weight(0.3f),
                ) {
                    Spacer(Modifier.weight(1f))
                    IconButton(onClick = onLike, modifier = Modifier.size(34.dp)) {
                        Icon(
                            imageVector = if (isLiked) FavoriteIcon else FavoriteBorderIcon,
                            contentDescription = if (isLiked) "Unlike" else "Like",
                            tint = if (isLiked) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                    IconButton(onClick = onOpenLyrics, modifier = Modifier.size(34.dp)) {
                        Icon(
                            LyricsIcon,
                            contentDescription = if (lyricsOpen) "Lyrics room open" else "Open the lyrics room",
                            tint = if (lyricsOpen) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                    IconButton(onClick = onToggleQueue, modifier = Modifier.size(34.dp)) {
                        Icon(
                            QueueIcon,
                            contentDescription = if (queueOpen) "Hide the queue" else "Show the queue",
                            tint = if (queueOpen) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                    Icon(
                        if (volume <= 0.01f) VolumeMuteIcon else VolumeHighIcon,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.size(18.dp),
                    )
                    Slider(
                        value = volume,
                        onValueChange = onVolumeChange,
                        colors = SliderDefaults.colors(activeTrackColor = MaterialTheme.colorScheme.primary),
                        modifier = Modifier.width(90.dp).padding(start = 4.dp).height(22.dp),
                    )
                }
            }
        }
    }
}
