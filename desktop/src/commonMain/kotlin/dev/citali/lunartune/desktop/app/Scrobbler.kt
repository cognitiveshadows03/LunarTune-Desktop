/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.app

import dev.citali.lunartune.desktop.model.Track

/** What the Last.fm integration should do right now. */
data class ScrobbleConfig(
    val enabled: Boolean = false,
    val sessionKey: String = "",
    val apiKey: String = "",
    val secret: String = "",
    val sendNowPlaying: Boolean = true,
)

/**
 * Last.fm boundary. The desktop target implements this over the shared pure-JVM
 * lastfm module; the view model feeds it track starts and playback progress and
 * the implementation applies the scrobble rules (>= 50% or 4 minutes, > 30 s).
 */
interface Scrobbler {
    fun configure(config: ScrobbleConfig)

    fun onTrackStarted(track: Track)

    fun onTrackProgress(positionMs: Long, durationMs: Long)
}
