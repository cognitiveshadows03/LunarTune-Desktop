/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.platform

import app.cash.sqldelight.driver.jdbc.sqlite.JdbcSqliteDriver
import dev.citali.lunartune.desktop.app.LibraryStore
import dev.citali.lunartune.desktop.db.LibraryDatabase
import dev.citali.lunartune.desktop.model.Track

/**
 * SQLDelight-backed [LibraryStore] over a plain SQLite file (default
 * `~/.lunartune/library.db`). The schema is created on first run and versioned
 * from here on, so later batches (backup/restore) can migrate safely.
 *
 * Every method does blocking disk I/O — call from Dispatchers.Default.
 */
class SqlDelightLibraryStore(dbPath: String) : LibraryStore {
    private val database: LibraryDatabase

    init {
        val driver = JdbcSqliteDriver("jdbc:sqlite:$dbPath")
        LibraryDatabase.Schema.create(driver)
        database = LibraryDatabase(driver)
    }

    override fun loadLikedIds(): Set<String> =
        database.likedQueries
            .selectAllLiked()
            .executeAsList()
            .map { it.videoId }
            .toSet()

    override fun saveLikedIds(ids: Set<String>) {
        database.transaction {
            database.likedQueries.clearLiked()
            val base = System.currentTimeMillis()
            ids.forEachIndexed { index, id ->
                database.likedQueries.insertLiked(id, base + index)
            }
        }
    }

    override fun loadHistory(): List<Track> =
        database.historyQueries
            .selectRecentHistory()
            .executeAsList()
            .map { row ->
                Track(
                    id = row.videoId,
                    title = row.title,
                    artist = row.artist,
                    album = row.album,
                    durationSeconds = row.durationSeconds.toInt(),
                    thumbnailUrl = row.thumbnailUrl,
                )
            }

    override fun addHistory(track: Track) {
        database.transaction {
            database.historyQueries.deleteHistoryFor(track.id)
            database.historyQueries.insertHistory(
                videoId = track.id,
                title = track.title,
                artist = track.artist,
                album = track.album,
                durationSeconds = track.durationSeconds.toLong(),
                thumbnailUrl = track.thumbnailUrl,
                playedAt = System.currentTimeMillis(),
            )
            database.historyQueries.pruneHistory()
        }
    }

    override fun loadQueue(): List<Track> =
        database.queueQueries
            .selectQueue()
            .executeAsList()
            .map { row ->
                Track(
                    id = row.videoId,
                    title = row.title,
                    artist = row.artist,
                    album = row.album,
                    durationSeconds = row.durationSeconds.toInt(),
                    thumbnailUrl = row.thumbnailUrl,
                )
            }

    override fun saveQueue(tracks: List<Track>) {
        database.transaction {
            database.queueQueries.clearQueue()
            tracks.forEachIndexed { index, track ->
                database.queueQueries.insertQueuedTrack(
                    position = index.toLong(),
                    videoId = track.id,
                    title = track.title,
                    artist = track.artist,
                    album = track.album,
                    durationSeconds = track.durationSeconds.toLong(),
                    thumbnailUrl = track.thumbnailUrl,
                )
            }
        }
    }
}
