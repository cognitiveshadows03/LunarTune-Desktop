/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.platform

import dev.citali.lunartune.desktop.app.AccountController
import dev.citali.lunartune.desktop.app.AccountSession
import dev.citali.lunartune.desktop.catalog.HomeCard
import dev.citali.lunartune.desktop.model.Track
import kotlinx.coroutines.CancellationException
import moe.rukamori.archivetune.innertube.PlaybackAuthState
import moe.rukamori.archivetune.innertube.YouTube
import moe.rukamori.archivetune.innertube.models.PlaylistItem
import moe.rukamori.archivetune.innertube.models.SongItem
import moe.rukamori.archivetune.innertube.utils.hasYouTubeLoginCookie

/**
 * Cookie-based YouTube Music account on the desktop, mirroring the Android
 * app's [dev.citali.lunartune.auth.YouTubeLoginRepository]: the user captures
 * their music.youtube.com login cookie from a browser session, the app arms it
 * as the InnerTube auth state, verifies the account and resolves the data sync
 * id from the network. Once armed, library browse calls return the account's
 * playlists and liked songs for syncing.
 */
class YouTubeAccount : AccountController {
    override suspend fun login(
        cookie: String,
        visitorData: String?,
        dataSyncId: String?,
    ): Result<AccountSession> =
        completeLogin(cookie, visitorData, dataSyncId, requireDataSyncId = true)

    override suspend fun restore(
        cookie: String,
        visitorData: String?,
        dataSyncId: String?,
    ): Result<AccountSession> = completeLogin(cookie, visitorData, dataSyncId, requireDataSyncId = false)

    override fun logout() {
        YouTube.authState = PlaybackAuthState()
    }

    override suspend fun fetchPlaylists(): Result<List<HomeCard>> =
        runCatchingPreservingCancellation {
            // The "Playlists" library tab carries the account's saved playlists
            // (albums and artists arrive on the same shelves and are filtered out).
            YouTube
                .library(PLAYLISTS_BROWSE_ID, 0)
                .getOrElse { YouTube.library(LIBRARY_LANDING_BROWSE_ID, 1).getOrThrow() }
                .items
                .filterIsInstance<PlaylistItem>()
                .map { item ->
                    HomeCard(
                        title = item.title,
                        subtitle = item.songCountText,
                        thumbnailUrl = item.thumbnail,
                        browseId = item.id,
                        expandable = true,
                    )
                }
        }

    override suspend fun fetchLikedTracks(): Result<List<Track>> =
        runCatchingPreservingCancellation {
            // "LM" is YouTube Music's auto-generated Liked Music playlist.
            val page = YouTube.playlist(LIKED_MUSIC_PLAYLIST_ID).getOrThrow()
            page.songs.map { it.toTrack() }
        }

    override suspend fun likeVideo(
        videoId: String,
        like: Boolean,
    ): Result<Unit> =
        runCatchingPreservingCancellation {
            require(videoId.isNotBlank()) { "Nothing to like" }
            YouTube.likeVideo(videoId, like).getOrThrow()
            Unit
        }

    override suspend fun addToPlaylist(
        playlistId: String,
        videoId: String,
    ): Result<Unit> =
        runCatchingPreservingCancellation {
            require(playlistId.isNotBlank()) { "No playlist chosen" }
            YouTube.addToPlaylist(playlistId.removePrefix("VL"), videoId).getOrThrow()
            Unit
        }

    override suspend fun createPlaylist(
        title: String,
        videoId: String?,
    ): Result<String> =
        runCatchingPreservingCancellation {
            require(title.isNotBlank()) { "Playlist needs a title" }
            YouTube
                .createPlaylist(title, listOfNotNull(videoId))
                .getOrThrow()
        }

    private suspend fun completeLogin(
        rawCookie: String,
        visitorData: String?,
        dataSyncId: String?,
        requireDataSyncId: Boolean,
    ): Result<AccountSession> =
        runCatchingPreservingCancellation {
            val normalizedCookie = rawCookie.trim()
            check(hasYouTubeLoginCookie(normalizedCookie)) {
                "That cookie does not contain a YouTube login (SAPISID). Copy the whole Cookie header from music.youtube.com."
            }

            val authState =
                PlaybackAuthState(
                    cookie = normalizedCookie,
                    visitorData = visitorData?.trim()?.takeIf { it.isNotEmpty() },
                    dataSyncId = dataSyncId?.trim()?.takeIf { it.isNotEmpty() },
                ).normalized()
            YouTube.authState = authState

            val accountInfo = YouTube.accountInfo().getOrThrow()

            // Prefer the data sync id reported by the account switcher, falling
            // back to whatever the login flow captured — the Android app does
            // the same through resolveRequiredDataSyncId().
            val resolvedDataSyncId =
                YouTube
                    .accountDataSyncId()
                    .getOrNull()
                    ?.trim()
                    ?.takeIf { it.isNotEmpty() }
                    ?: authState.dataSyncId

            if (resolvedDataSyncId == null && requireDataSyncId) {
                YouTube.authState = PlaybackAuthState()
                throw IllegalStateException(
                    "Could not resolve the YouTube data sync id for this account; try again.",
                )
            }

            val resolved =
                authState.copy(dataSyncId = resolvedDataSyncId).normalized()
            YouTube.authState = resolved

            AccountSession(
                cookie = normalizedCookie,
                visitorData = resolved.visitorData,
                dataSyncId = resolved.dataSyncId,
                name = accountInfo.name,
                email = accountInfo.email,
                channelHandle = accountInfo.channelHandle,
                thumbnailUrl = accountInfo.thumbnailUrl,
            )
        }

    private fun SongItem.toTrack(): Track =
        Track(
            id = id,
            title = title,
            artist = artists.joinToString(", ") { it.name }.ifBlank { "Unknown artist" },
            album = album?.name,
            durationSeconds = duration ?: -1,
            thumbnailUrl = thumbnail,
        )

    private companion object {
        const val LIKED_MUSIC_PLAYLIST_ID = "LM"
        const val PLAYLISTS_BROWSE_ID = "FEmusic_liked_playlists"
        const val LIBRARY_LANDING_BROWSE_ID = "FEmusic_library_landing"
    }
}

private suspend inline fun <T> runCatchingPreservingCancellation(crossinline block: suspend () -> T): Result<T> =
    try {
        Result.success(block())
    } catch (throwable: Throwable) {
        if (throwable is CancellationException) throw throwable
        Result.failure(throwable)
    }
