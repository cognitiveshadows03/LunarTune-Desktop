/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.catalog

import dev.citali.lunartune.desktop.model.Track

/**
 * The YouTube Music home feed: category chips, shelves of songs and shelf cards,
 * and the continuation token for paging in more shelves. Mirrors the models the
 * Android app's home screen consumes; the desktop platform implementation maps
 * the shared InnerTube page into these common types.
 */
data class HomeFeed(
    val chips: List<HomeChip>,
    val sections: List<HomeSection>,
    val continuation: String?,
)

/**
 * One category chip from the feed's chip cloud. [params] is the browse params
 * the feed reloads through; the default feed has none.
 */
data class HomeChip(
    val title: String,
    val params: String?,
)

/** A titled shelf from the home feed. */
data class HomeSection(
    val title: String,
    val subtitle: String,
    val tracks: List<Track>,
    /** Playlist / album / artist cards that expand into track lists. */
    val cards: List<HomeCard>,
)

/**
 * A non-song shelf item. Playlists and albums open through [browseId] and play
 * as a queue; artist cards are display-only.
 */
data class HomeCard(
    val title: String,
    val subtitle: String?,
    val thumbnailUrl: String?,
    val browseId: String?,
    val expandable: Boolean,
)
