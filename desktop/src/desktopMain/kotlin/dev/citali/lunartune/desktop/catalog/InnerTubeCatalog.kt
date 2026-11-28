/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.catalog

import dev.citali.lunartune.desktop.model.Track
import dev.citali.lunartune.desktop.platform.YouTubeSession
import moe.rukamori.archivetune.innertube.YouTube
import moe.rukamori.archivetune.innertube.models.AlbumItem
import moe.rukamori.archivetune.innertube.models.ArtistItem
import moe.rukamori.archivetune.innertube.models.PlaylistItem
import moe.rukamori.archivetune.innertube.models.SongItem
import moe.rukamori.archivetune.innertube.pages.HomePage

/** Search and home-feed browsing through the shared InnerTube client (same API as the Android app). */
class InnerTubeCatalog : TrackCatalog {
    override suspend fun search(query: String): Result<List<Track>> =
        runCatching {
            YouTubeSession.ensure()
            val page =
                YouTube
                    .search(
                        query = query,
                        filter = YouTube.SearchFilter.FILTER_SONG,
                        useAccountContext = false,
                    ).getOrThrow()
            page.items.filterIsInstance<SongItem>().map { it.toTrack() }
        }

    override suspend fun home(params: String?): Result<HomeFeed> =
        runCatching {
            YouTubeSession.ensure()
            val page = YouTube.home(params = params).getOrThrow()
            HomeFeed(
                chips = page.chips.orEmpty().map { it.toHomeChip() },
                sections = page.sections.map { it.toHomeSection() },
                continuation = page.continuation,
            )
        }

    override suspend fun homeMore(continuation: String): Result<HomeFeed> =
        runCatching {
            YouTubeSession.ensure()
            val page = YouTube.home(continuation = continuation).getOrThrow()
            HomeFeed(
                chips = emptyList(),
                sections = page.sections.map { it.toHomeSection() },
                continuation = page.continuation,
            )
        }

    override suspend fun playlistTracks(browseId: String): Result<List<Track>> =
        runCatching {
            YouTubeSession.ensure()
            val songs =
                if (browseId.startsWith("MPREb")) {
                    YouTube.album(browseId).getOrThrow().songs
                } else {
                    YouTube.playlist(browseId.removePrefix("VL")).getOrThrow().songs
                }
            songs.map { it.toTrack() }
        }

    private fun HomePage.Chip.toHomeChip(): HomeChip = HomeChip(title = title, params = endpoint?.params)

    private fun HomePage.Section.toHomeSection(): HomeSection =
        HomeSection(
            title = title,
            subtitle = label.orEmpty(),
            tracks = items.filterIsInstance<SongItem>().map { it.toTrack() },
            cards =
                items.mapNotNull { item ->
                    when (item) {
                        is AlbumItem ->
                            HomeCard(
                                title = item.title,
                                subtitle = item.artists?.joinToString(", ") { it.name },
                                thumbnailUrl = item.thumbnail,
                                browseId = item.browseId,
                                expandable = true,
                            )
                        is PlaylistItem ->
                            HomeCard(
                                title = item.title,
                                subtitle = item.author?.name,
                                thumbnailUrl = item.thumbnail,
                                browseId = item.id,
                                expandable = true,
                            )
                        is ArtistItem ->
                            HomeCard(
                                title = item.title,
                                subtitle = null,
                                thumbnailUrl = item.thumbnail,
                                browseId = item.id,
                                expandable = false,
                            )
                        else -> null
                    }
                },
        )

    private fun SongItem.toTrack(): Track =
        Track(
            id = id,
            title = title,
            artist = artists.joinToString(", ") { it.name }.ifBlank { "Unknown artist" },
            album = album?.name,
            durationSeconds = duration ?: -1,
            thumbnailUrl = thumbnail,
        )
}
