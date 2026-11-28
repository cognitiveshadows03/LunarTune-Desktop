/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.catalog

import dev.citali.lunartune.desktop.model.Track

/**
 * Search/browse boundary; implemented on the platform with the shared InnerTube
 * client. `home` pages the real YouTube Music feed (FEmusic_home browse) and
 * `playlistTracks` expands a shelf card into its track list.
 */
interface TrackCatalog {
    suspend fun search(query: String): Result<List<Track>>

    /** Browses the home feed; [params] selects a chip category. */
    suspend fun home(params: String? = null): Result<HomeFeed>

    /** Fetches the next batch of home shelves for a continuation token. */
    suspend fun homeMore(continuation: String): Result<HomeFeed>

    /** Songs of a playlist or album card (browseId: VL/PL… or MPREb…). */
    suspend fun playlistTracks(browseId: String): Result<List<Track>>
}
