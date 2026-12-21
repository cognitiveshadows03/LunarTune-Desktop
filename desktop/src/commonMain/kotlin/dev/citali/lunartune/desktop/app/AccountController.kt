/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.app

import dev.citali.lunartune.desktop.catalog.HomeCard
import dev.citali.lunartune.desktop.model.Track

/** A signed-in YouTube Music session, as verified by the InnerTube client. */
data class AccountSession(
    val cookie: String,
    val visitorData: String?,
    val dataSyncId: String?,
    val name: String,
    val email: String?,
    val channelHandle: String?,
    val thumbnailUrl: String?,
)

/**
 * The account boundary: sign in with a YouTube Music login cookie, restore a
 * stored session, sign out, and pull the account's library for syncing. The
 * shared view model talks to this like it talks to [TrackCatalog] and
 * [PlayerController]; the desktop target implements it over the InnerTube
 * client, mirroring the Android app's YouTubeLoginRepository.
 */
interface AccountController {
    /**
     * Completes a login with the given YouTube Music cookie (which must contain
     * one of the SAPISID login cookies), verifies the account through
     * [moe.rukamori.archivetune.innertube.YouTube.accountInfo] and resolves the
     * data sync id from the network when possible.
     */
    suspend fun login(
        cookie: String,
        visitorData: String?,
        dataSyncId: String?,
    ): Result<AccountSession>

    /** Re-arms a stored cookie as the active session and re-verifies it. */
    suspend fun restore(
        cookie: String,
        visitorData: String?,
        dataSyncId: String?,
    ): Result<AccountSession>

    /** Clears the active session from the InnerTube client. */
    fun logout()

    /** The account's saved playlists, as library cards keyed by browse id. */
    suspend fun fetchPlaylists(): Result<List<HomeCard>>

    /** The account's liked songs, newest first. */
    suspend fun fetchLikedTracks(): Result<List<Track>>

    /** Likes or unlikes a video with the signed-in account. */
    suspend fun likeVideo(
        videoId: String,
        like: Boolean,
    ): Result<Unit>

    /** Adds a video to one of the account's playlists. */
    suspend fun addToPlaylist(
        playlistId: String,
        videoId: String,
    ): Result<Unit>

    /** Creates a playlist (optionally seeding it with one video) and returns its id. */
    suspend fun createPlaylist(
        title: String,
        videoId: String?,
    ): Result<String>
}
