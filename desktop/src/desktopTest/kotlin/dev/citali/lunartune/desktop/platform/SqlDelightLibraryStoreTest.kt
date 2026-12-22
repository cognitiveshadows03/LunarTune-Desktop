/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.platform

import dev.citali.lunartune.desktop.model.Track
import java.io.File
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse

/**
 * The library database is created on every launch, so opening the same file a
 * second time has to work.
 *
 * It did not: the schema was created with a plain CREATE TABLE, so the second
 * launch failed with "table playHistory already exists". The exception left
 * main and the jpackage launcher reported it as "Failed to launch JVM" -- the
 * app could never be started a second time on the same machine.
 */
class SqlDelightLibraryStoreTest {
    @Test
    fun openingTheSameDatabaseTwiceKeepsTheLibrary() {
        val file = File.createTempFile("lunartune-library", ".db")
        file.delete()
        try {
            SqlDelightLibraryStore(file.absolutePath).saveLikedIds(setOf("one", "two"))

            val reopened = SqlDelightLibraryStore(file.absolutePath)
            assertEquals(setOf("one", "two"), reopened.loadLikedIds())
        } finally {
            file.delete()
        }
    }

    @Test
    fun theQueueSurvivesASecondLaunch() {
        val file = File.createTempFile("lunartune-library", ".db")
        file.delete()
        try {
            SqlDelightLibraryStore(file.absolutePath).saveQueue(listOf(sampleTrack()))

            val reopened = SqlDelightLibraryStore(file.absolutePath)
            assertEquals(listOf("track-1"), reopened.loadQueue().map { it.id })
        } finally {
            file.delete()
        }
    }

    @Test
    fun aDatabaseThatCannotBeUsedFallsBackToMemoryInsteadOfFailing() {
        val directory = File(System.getProperty("java.io.tmpdir"), "lunartune-library-test")
        directory.deleteRecursively()
        directory.mkdirs()
        val file = File(directory, "library.db")
        file.writeText("this is not a database")
        try {
            // The library is a convenience, not the app: an unusable database
            // must not stop LunarTune from starting.
            val store = SqlDelightLibraryStore(file.absolutePath)
            store.saveLikedIds(setOf("still working"))
            assertEquals(setOf("still working"), store.loadLikedIds())
        } finally {
            directory.deleteRecursively()
        }
    }

    @Test
    fun buildingTheStoreDoesNotTouchTheDisk() {
        val file = File.createTempFile("lunartune-library", ".db")
        file.delete()
        try {
            // The app builds the store while the window is still waiting to
            // appear, so building it must not do any disk work: opening the
            // database belongs to the first read, which happens on a
            // background thread.
            SqlDelightLibraryStore(file.absolutePath)
            assertFalse(file.exists(), "the database was opened while the store was being built")
        } finally {
            file.delete()
        }
    }

    private fun sampleTrack() =
        Track(
            id = "track-1",
            title = "A song",
            artist = "An artist",
            album = "An album",
            durationSeconds = 120,
            thumbnailUrl = null,
        )
}
