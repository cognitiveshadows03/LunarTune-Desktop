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
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import dev.citali.lunartune.desktop.app.DesktopAppViewModel
import dev.citali.lunartune.desktop.model.Track

/**
 * Pick a YouTube Music playlist for a track: one of the synced playlists, or a
 * brand-new one created on the spot. Only offered while an account is signed
 * in; the writes go through the InnerTube playlist endpoints.
 */
@Composable
fun AddToPlaylistDialog(
    viewModel: DesktopAppViewModel,
    track: Track,
    onDismiss: () -> Unit,
) {
    val playlists by viewModel.ytmPlaylists.collectAsState()
    var busy by remember { mutableStateOf(false) }
    var newTitle by remember { mutableStateOf("") }
    var error by remember { mutableStateOf<String?>(null) }

    Dialog(onDismissRequest = { if (!busy) onDismiss() }) {
        Surface(shape = RoundedCornerShape(20.dp), color = MaterialTheme.colorScheme.surface) {
            Column(Modifier.fillMaxWidth().padding(20.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("Add to YouTube Music", style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold)
                Text(
                    track.title,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )

                if (playlists.isEmpty()) {
                    Text(
                        "Sign in and sync to see your playlists here.",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                } else {
                    LazyColumn(Modifier.fillMaxWidth().padding(vertical = 4.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        items(playlists, key = { it.browseId ?: it.title }) { card ->
                            val playlistId = card.browseId ?: return@items
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                modifier =
                                    Modifier
                                        .fillMaxWidth()
                                        .clickable(enabled = !busy) {
                                            busy = true
                                            viewModel.addToPlaylist(track, playlistId) { result ->
                                                busy = false
                                                result
                                                    .onSuccess { onDismiss() }
                                                    .onFailure { error = it.message ?: "Could not add to ${card.title}" }
                                            }
                                        }
                                        .padding(horizontal = 6.dp, vertical = 8.dp),
                            ) {
                                Artwork(
                                    title = card.title,
                                    thumbnailUrl = card.thumbnailUrl,
                                    size = 34.dp,
                                    cornerRadius = 8.dp,
                                )
                                Spacer(Modifier.width(10.dp))
                                Text(
                                    card.title,
                                    style = MaterialTheme.typography.bodyMedium,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier.weight(1f),
                                )
                            }
                        }
                    }
                }

                HorizontalDivider()

                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    OutlinedTextField(
                        value = newTitle,
                        onValueChange = { newTitle = it },
                        label = { Text("New playlist") },
                        singleLine = true,
                        shape = RoundedCornerShape(12.dp),
                        enabled = !busy,
                        modifier = Modifier.weight(1f),
                    )
                    Button(
                        onClick = {
                            busy = true
                            viewModel.createPlaylistAndAdd(track, newTitle) { result ->
                                busy = false
                                result
                                    .onSuccess { onDismiss() }
                                    .onFailure { error = it.message ?: "Could not create the playlist" }
                            }
                        },
                        enabled = !busy && newTitle.isNotBlank(),
                        shape = RoundedCornerShape(50),
                    ) {
                        Text("Create")
                    }
                }

                error?.let {
                    Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                }

                Row(horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.align(Alignment.End)) {
                    if (busy) CircularProgressIndicator(modifier = Modifier.size(16.dp), strokeWidth = 2.dp)
                    TextButton(onClick = onDismiss, enabled = !busy) { Text("Close") }
                }
            }
        }
    }
}
