/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.player

import com.sedmelluq.discord.lavaplayer.format.StandardAudioDataFormats
import com.sedmelluq.discord.lavaplayer.player.AudioLoadResultHandler
import com.sedmelluq.discord.lavaplayer.player.AudioPlayerManager
import com.sedmelluq.discord.lavaplayer.player.DefaultAudioPlayerManager
import com.sedmelluq.discord.lavaplayer.source.AudioSourceManagers
import com.sedmelluq.discord.lavaplayer.source.http.HttpAudioSourceManager
import com.sedmelluq.discord.lavaplayer.tools.FriendlyException
import com.sedmelluq.discord.lavaplayer.track.AudioPlaylist
import com.sedmelluq.discord.lavaplayer.track.AudioTrack
import dev.citali.lunartune.desktop.model.PlaybackState
import dev.citali.lunartune.desktop.model.Track
import dev.citali.lunartune.desktop.platform.StartupLog
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import java.util.concurrent.TimeUnit
import java.util.concurrent.TimeoutException
import javax.sound.sampled.AudioFormat
import javax.sound.sampled.AudioSystem
import javax.sound.sampled.FloatControl
import javax.sound.sampled.SourceDataLine

private const val USER_AGENT =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36"

/**
 * JVM playback engine. LavaPlayer decodes the stream into PCM frames and a Java
 * Sound [SourceDataLine] plays them; the position ticker feeds the shared
 * [PlaybackState] that drives the word-synced lyrics view.
 */
class LavaplayerController(
    private val resolver: YouTubeStreamResolver,
) : PlayerController {
    private val _state = MutableStateFlow(PlaybackState())
    override val state: StateFlow<PlaybackState> = _state.asStateFlow()

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private var loadJob: Job? = null

    @Volatile
    private var running = true
    private var audioThread: Thread? = null
    private var line: SourceDataLine? = null

    /** The line's gain control, captured once the audio thread opens the device. */
    @Volatile
    private var gainControl: FloatControl? = null

    @Volatile
    private var gainDb: Float = 0f

    /**
     * The playback engine is built the first time something is actually played.
     *
     * Building it is the single most expensive thing the app does while it is
     * starting: the source managers, the HTTP stack they carry and the audio
     * device behind them all have to come up, and none of it is needed to
     * show a window -- let alone to browse the home screen. Leaving it until
     * the first press of play means the window appears straight away and the
     * engine is built in the background, while the user is still looking at
     * the feed.
     *
     * The state flow exists from the start either way, so the UI sees exactly
     * what it saw before.
     */
    private val engine: Lazy<Engine> = lazy { StartupLog.timed("playback engine") { Engine() } }

    /**
     * Builds the engine ahead of the first press of play.
     *
     * The app calls this once the window is on screen: the work happens on a
     * background dispatcher, so it never holds up the first frame, and by the
     * time the listener presses play the engine is already there.
     */
    fun warmUp() {
        scope.launch {
            runCatching { engine.value }
        }
    }

    /** The LavaPlayer source managers, the player and the audio thread. */
    private inner class Engine {
        val manager: AudioPlayerManager =
            DefaultAudioPlayerManager().apply {
                configuration.outputFormat = StandardAudioDataFormats.COMMON_PCM_S16_LE
                AudioSourceManagers.registerRemoteSources(this)
                // googlevideo URLs are tied to a User-Agent; set it on the HTTP source.
                runCatching {
                    source(HttpAudioSourceManager::class.java)?.configureBuilder { builder ->
                        builder.setUserAgent(USER_AGENT)
                        Unit
                    }
                }
            }

        val player = manager.createPlayer()

        init {
            startAudioThread(player)
            scope.launch {
                while (isActive) {
                    val track = player.playingTrack
                    _state.update { current ->
                        current.copy(
                            isPlaying = track != null && !player.isPaused,
                            positionMs = track?.position ?: current.positionMs,
                            durationMs = track?.duration?.takeIf { it > 0 } ?: current.durationMs,
                        )
                    }
                    delay(100L)
                }
            }
        }
    }

    override fun setVolume(value: Float) {
        // Perceptual (logarithmic) mapping: 0..1 slider -> decibels.
        val clamped = value.coerceIn(0f, 1f)
        val db =
            if (clamped <= 0.005f) {
                -60f
            } else {
                (20.0 * kotlin.math.log10(clamped.toDouble())).toFloat().coerceIn(-60f, 6f)
            }
        gainDb = db
        runCatching { gainControl?.setValue(db) }
    }

    override fun play(track: Track) {
        loadJob?.cancel()
        _state.update {
            it.copy(
                track = track,
                buffering = true,
                error = null,
                isPlaying = false,
                positionMs = 0L,
                durationMs = (track.durationSeconds.coerceAtLeast(0) * 1_000L),
            )
        }
        loadJob =
            scope.launch {
                // The engine is built here, on a background dispatcher, the
                // first time something is played.
                val playerEngine = engine.value
                val stream =
                    if (!track.streamUrl.isNullOrBlank()) {
                        YouTubeStreamResolver.Resolved(track.streamUrl, USER_AGENT, _state.value.durationMs)
                    } else {
                        resolver.resolve(track.id).getOrElse { failure ->
                            _state.update { it.copy(buffering = false, error = failure.message) }
                            return@launch
                        }
                    }
                stream.durationMs?.let { ms -> _state.update { it.copy(durationMs = ms) } }
                load(playerEngine, stream.url, track.title)
            }
    }

    private fun load(
        engine: Engine,
        url: String,
        title: String,
    ) {
        engine.manager.loadItem(
            url,
            object : AudioLoadResultHandler {
                override fun trackLoaded(track: AudioTrack) {
                    engine.player.playTrack(track)
                    _state.update {
                        it.copy(
                            isPlaying = true,
                            buffering = false,
                            error = null,
                            durationMs = track.duration.takeIf { d -> d > 0 } ?: it.durationMs,
                        )
                    }
                }

                override fun playlistLoaded(playlist: AudioPlaylist) {
                    val first = playlist.selectedTrack ?: playlist.tracks.firstOrNull()
                    if (first != null) trackLoaded(first) else fail("No playable track in playlist")
                }

                override fun noMatches() = fail("No playable stream at this URL")

                override fun loadFailed(exception: FriendlyException) = fail(exception.message ?: "Playback failed")
            },
        )
    }

    override fun togglePlayPause() {
        // Nothing is loaded yet: pressing play starts the track, which is what
        // builds the engine.
        if (!engine.isInitialized()) {
            _state.value.track?.let { play(it) }
            return
        }
        val player = engine.value.player
        if (player.playingTrack == null) {
            _state.value.track?.let { play(it) }
            return
        }
        player.isPaused = !player.isPaused
        _state.update { it.copy(isPlaying = !player.isPaused) }
    }

    override fun seekTo(positionMs: Long) {
        if (engine.isInitialized()) {
            engine.value.player.playingTrack?.position = positionMs.coerceAtLeast(0L)
        }
        _state.update { it.copy(positionMs = positionMs.coerceAtLeast(0L)) }
    }

    override fun stop() {
        loadJob?.cancel()
        if (engine.isInitialized()) engine.value.player.stopTrack()
        _state.update { it.copy(isPlaying = false, buffering = false) }
    }

    override fun release() {
        running = false
        loadJob?.cancel()
        if (engine.isInitialized()) {
            engine.value.player.stopTrack()
            engine.value.player.destroy()
        }
        audioThread?.interrupt()
        scope.cancel()
        if (engine.isInitialized()) runCatching { engine.value.manager.shutdown() }
    }

    private fun fail(message: String) {
        _state.update { it.copy(buffering = false, isPlaying = false, error = message) }
    }

    private fun startAudioThread(player: com.sedmelluq.discord.lavaplayer.player.AudioPlayer) {
        // COMMON_PCM_S16_LE: 44.1 kHz, 16-bit signed little endian, stereo.
        val audioFormat =
            AudioFormat(
                AudioFormat.Encoding.PCM_SIGNED,
                44_100f,
                16,
                2,
                4,
                44_100f,
                false,
            )
        val audioRunnable =
            Runnable {
                val output: SourceDataLine =
                    runCatching { AudioSystem.getSourceDataLine(audioFormat) }.getOrNull() ?: return@Runnable
                val opened = runCatching { output.open(audioFormat, 44_100 * 4 / 2) }.isSuccess
                if (!opened) return@Runnable
                output.start()
                line = output
                gainControl =
                    runCatching { output.getControl(FloatControl.Type.MASTER_GAIN) as FloatControl }.getOrNull()
                runCatching { gainControl?.setValue(gainDb) }
                try {
                    while (running) {
                        val frame =
                            try {
                                player.provide(200, TimeUnit.MILLISECONDS)
                            } catch (_: TimeoutException) {
                                continue
                            } catch (_: InterruptedException) {
                                break
                            } ?: continue
                        val bytes = frame.data
                        val length = frame.dataLength
                        if (bytes != null && length > 0) {
                            output.write(bytes, 0, length.coerceAtMost(bytes.size))
                        }
                    }
                } finally {
                    runCatching { output.drain() }
                    output.stop()
                    output.close()
                    line = null
                    gainControl = null
                }
            }
        audioThread =
            Thread(audioRunnable, "lunartune-audio").apply {
                isDaemon = true
                start()
            }
    }
}
