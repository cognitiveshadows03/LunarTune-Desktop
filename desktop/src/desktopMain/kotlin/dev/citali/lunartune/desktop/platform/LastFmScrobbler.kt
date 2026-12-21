/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.platform

import dev.citali.lunartune.desktop.app.ScrobbleConfig
import dev.citali.lunartune.desktop.app.Scrobbler
import dev.citali.lunartune.desktop.model.Track
import dev.citali.lunartune.lastfm.LastFM
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import java.util.concurrent.atomic.AtomicReference

/**
 * Last.fm scrobbler over the shared pure-JVM [LastFM] client — the same
 * dependency the Android app uses. API credentials resolve from the user's
 * settings first, then the LASTFM_API_KEY / LASTFM_SECRET environment
 * variables (the same pair CI injects into the Android build).
 *
 * Scrobble rule mirrors the official clients: only tracks longer than 30
 * seconds, submitted once the listener passes half the track or four minutes,
 * whichever comes first — and never for the same track twice.
 */
class LastFmScrobbler : Scrobbler {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val config = AtomicReference(ScrobbleConfig())

    /** The track currently credited for a scrobble; prevents double submits. */
    @Volatile
    private var activeTrack: Track? = null

    @Volatile
    private var trackStartedAtMs: Long = 0L

    @Volatile
    private var scrobbled = false

    override fun configure(config: ScrobbleConfig) {
        this.config.set(config)
        val key = config.sessionKey.trim().takeIf { it.isNotEmpty() }
        LastFM.sessionKey = key
        val apiKey = effectiveValue(config.apiKey, "LASTFM_API_KEY")
        val secret = effectiveValue(config.secret, "LASTFM_SECRET")
        if (apiKey.isNotEmpty() && secret.isNotEmpty()) {
            LastFM.initialize(apiKey, secret)
        }
    }

    override fun onTrackStarted(track: Track) {
        val current = config.get()
        activeTrack = track
        scrobbled = false
        trackStartedAtMs = System.currentTimeMillis()
        if (!current.enabled || !current.sendNowPlaying) return
        val sessionKey = current.sessionKey.trim()
        if (sessionKey.isEmpty() || !LastFM.isInitialized()) return
        scope.launch {
            LastFM
                .updateNowPlaying(
                    artist = track.artist,
                    track = track.title,
                    album = track.album,
                    duration = track.durationSeconds.takeIf { it > 0 },
                )
                .onFailure { failure ->
                    println("LunarTune Last.fm: now-playing failed — ${failure.message}")
                }
        }
    }

    override fun onTrackProgress(
        positionMs: Long,
        durationMs: Long,
    ) {
        val current = config.get()
        val track = activeTrack ?: return
        if (scrobbled || !current.enabled) return
        val sessionKey = current.sessionKey.trim()
        if (sessionKey.isEmpty() || !LastFM.isInitialized()) return

        val durationSeconds = track.durationSeconds.takeIf { it > 0 } ?: (durationMs / 1000L).toInt()
        if (durationSeconds < MIN_SCROBBLE_TRACK_SECONDS) return
        val positionSeconds = positionMs / 1000L
        val thresholdSeconds = minOf(durationSeconds / 2L, MAX_SCROBBLE_WAIT_SECONDS)
        if (positionSeconds < thresholdSeconds.coerceAtLeast(MIN_SCROBBLE_TRACK_SECONDS)) return

        scrobbled = true
        scope.launch {
            LastFM
                .scrobble(
                    artist = track.artist,
                    track = track.title,
                    timestamp = trackStartedAtMs / 1000L,
                    album = track.album,
                    duration = durationSeconds,
                )
                .onFailure { failure ->
                    scrobbled = false // allow a retry later in the same track
                    println("LunarTune Last.fm: scrobble failed — ${failure.message}")
                }
        }
    }

    private fun effectiveValue(
        configured: String,
        envKey: String,
    ): String {
        val trimmed = configured.trim()
        if (trimmed.isNotEmpty()) return trimmed
        return System.getenv(envKey)?.trim().orEmpty()
    }

    private companion object {
        const val MIN_SCROBBLE_TRACK_SECONDS = 30
        const val MAX_SCROBBLE_WAIT_SECONDS = 240
    }
}
