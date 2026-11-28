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
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.citali.lunartune.desktop.model.LyricsDocument
import dev.citali.lunartune.desktop.model.Track

/**
 * The lyrics room: a full page of word-synced karaoke lyrics laid over the
 * prewarmed blurred-artwork backdrop. The header keeps a compact cover and
 * track info so the lyrics stay the hero of the page.
 */
@Composable
fun NowPlayingPanel(
    track: Track?,
    positionMs: Long,
    document: LyricsDocument?,
    status: String,
    onSeek: (Long) -> Unit,
    backdrop: BackdropBlurCache?,
    modifier: Modifier = Modifier,
) {
    // Over the blurred backdrop the text turns white; without one (no cache or
    // no track) the panel keeps its regular surface styling.
    val onBackdrop = backdrop != null && track?.thumbnailUrl != null

    Surface(
        shape = RoundedCornerShape(24.dp),
        color = if (onBackdrop) Color.Black else MaterialTheme.colorScheme.surface,
        modifier = modifier,
    ) {
        Box(Modifier.fillMaxSize()) {
            if (backdrop != null) {
                LyricsBackdrop(
                    thumbnailUrl = track?.thumbnailUrl,
                    cache = backdrop,
                    modifier = Modifier.fillMaxSize(),
                )
            }

            Column(
                modifier = Modifier.fillMaxSize().padding(horizontal = 30.dp, vertical = 24.dp),
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(16.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Artwork(
                        title = track?.title ?: "LunarTune",
                        thumbnailUrl = track?.thumbnailUrl,
                        size = 64.dp,
                        cornerRadius = 14.dp,
                    )
                    Column(Modifier.weight(1f)) {
                        Text(
                            text = "NOW PLAYING",
                            style = MaterialTheme.typography.labelMedium,
                            color =
                                if (onBackdrop) {
                                    Color.White.copy(alpha = 0.6f)
                                } else {
                                    MaterialTheme.colorScheme.onSurfaceVariant
                                },
                        )
                        Text(
                            text = track?.title ?: "Nothing playing",
                            style = MaterialTheme.typography.titleLarge,
                            fontWeight = FontWeight.SemiBold,
                            color = if (onBackdrop) Color.White else MaterialTheme.colorScheme.onSurface,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = track?.artist ?: "Search for a song to begin",
                            style = MaterialTheme.typography.bodyMedium,
                            color =
                                if (onBackdrop) {
                                    Color.White.copy(alpha = 0.7f)
                                } else {
                                    MaterialTheme.colorScheme.onSurfaceVariant
                                },
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    Surface(
                        color =
                            if (onBackdrop) {
                                Color.Black.copy(alpha = 0.35f)
                            } else {
                                MaterialTheme.colorScheme.primaryContainer
                            },
                        shape = RoundedCornerShape(50),
                    ) {
                        Text(
                            text = status,
                            style = MaterialTheme.typography.labelSmall,
                            color =
                                if (onBackdrop) {
                                    Color.White.copy(alpha = 0.85f)
                                } else {
                                    MaterialTheme.colorScheme.onPrimaryContainer
                                },
                            modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
                        )
                    }
                }

                Spacer(Modifier.height(16.dp))
                WordSyncedLyrics(
                    document = document,
                    positionMs = positionMs,
                    status = status,
                    onSeek = onSeek,
                    sung = if (onBackdrop) Color.White else null,
                    unsung =
                        if (onBackdrop) {
                            Color.White.copy(alpha = 0.55f)
                        } else {
                            null
                        },
                    modifier = Modifier.weight(1f).fillMaxWidth(),
                )
            }
        }
    }
}
