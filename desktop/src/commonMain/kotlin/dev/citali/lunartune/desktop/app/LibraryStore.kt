/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.app

import dev.citali.lunartune.desktop.model.Track

/**
 * On-device library persistence: likes, play history and the queue survive
 * restarts. Implementations may block (SQLite on disk), so callers hop to a
 * background dispatcher and treat failures as non-fatal — the in-memory state
 * always stays usable even when the store is unavailable.
 */
interface LibraryStore {
    fun loadLikedIds(): Set<String>

    fun saveLikedIds(ids: Set<String>)

    /** Newest first, capped at the app's history length. */
    fun loadHistory(): List<Track>

    /** Prepends the track, drops older entries of the same track, prunes to 100. */
    fun addHistory(track: Track)

    fun loadQueue(): List<Track>

    /** Replaces the stored queue wholesale; order is preserved. */
    fun saveQueue(tracks: List<Track>)
}
