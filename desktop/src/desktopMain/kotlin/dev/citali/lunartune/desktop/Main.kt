/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop

import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Window
import androidx.compose.ui.window.application
import androidx.compose.ui.window.rememberWindowState
import coil3.ImageLoader
import coil3.PlatformContext
import coil3.compose.setSingletonImageLoaderFactory
import coil3.network.okhttp.OkHttpNetworkFetcherFactory
import dev.citali.lunartune.desktop.app.DesktopAppViewModel
import dev.citali.lunartune.desktop.catalog.InnerTubeCatalog
import dev.citali.lunartune.desktop.lyrics.DesktopLyricsRepository
import dev.citali.lunartune.desktop.player.LavaplayerController
import dev.citali.lunartune.desktop.player.YouTubeStreamResolver
import dev.citali.lunartune.desktop.platform.BrowserLoginLauncher
import dev.citali.lunartune.desktop.platform.DesktopAppPreferences
import dev.citali.lunartune.desktop.platform.LastFmScrobbler
import dev.citali.lunartune.desktop.platform.SqlDelightLibraryStore
import dev.citali.lunartune.desktop.platform.WindowsAccentColor
import dev.citali.lunartune.desktop.platform.YouTubeAccount
import dev.citali.lunartune.desktop.ui.CloseIcon
import dev.citali.lunartune.desktop.ui.DesktopBackdropBlurCache
import dev.citali.lunartune.desktop.ui.LunarTuneApp
import dev.citali.lunartune.desktop.ui.LunarTuneDesktopTheme
import dev.citali.lunartune.desktop.ui.MiniPlayerContent
import dev.citali.lunartune.desktop.ui.NeutralSeed
import dev.citali.lunartune.desktop.ui.Onboarding
import dev.citali.lunartune.desktop.ui.PalettePresets
import dev.citali.lunartune.desktop.ui.buildCommit
import dev.citali.lunartune.desktop.ui.buildTime
import java.awt.Point

fun main(args: Array<String>) {
    val launchCheck = args.firstOrNull { it.startsWith("--launch-check") }
    if (launchCheck != null) {
        runLaunchCheck(launchCheck.substringAfter('=', ""))
        return
    }

    // Before anything else: a failure after the JVM is up used to vanish with
    // no trace at all, leaving the user with nothing to report.
    installCrashHandler()

    val preferences = DesktopAppPreferences()

    application {
        val viewModel = remember { createViewModel(preferences) }
        val setupDone by viewModel.setupDone.collectAsState()
        val miniPlayerOpen by viewModel.miniPlayerOpen.collectAsState()
        val appearance by viewModel.appearance.collectAsState()

        // Coil3 needs an OkHttp-backed fetcher on JVM; configure it once for the
        // whole app so every AsyncImage shares a single image loader + cache.
        setSingletonImageLoaderFactory { platformContext ->
            buildImageLoader(platformContext)
        }

        // Live Windows accent colour; null on other platforms.
        androidx.compose.runtime.LaunchedEffect(Unit) { WindowsAccentColor.startWatching() }
        val accentColor by WindowsAccentColor.accentColor.collectAsState()

        // The seed the whole UI is themed from: a chosen preset wins, then the
        // Windows accent, then the calm neutral fallback.
        val seed =
            when {
                appearance.paletteId != null ->
                    PalettePresets.firstOrNull { it.id == appearance.paletteId }?.seed ?: NeutralSeed
                appearance.accentSync && accentColor != null -> accentColor!!
                else -> NeutralSeed
            }

        LunarTuneDesktopTheme(mode = appearance.mode, seed = seed) {
            if (miniPlayerOpen) {
                MiniPlayerWindow(viewModel)
            }

            Window(
                onCloseRequest = {
                    viewModel.dispose()
                    exitApplication()
                },
                title = "LunarTune",
                state = rememberWindowState(width = 1440.dp, height = 900.dp),
                onKeyEvent = { event ->
                    if (event.key == Key.Spacebar && event.type == KeyEventType.KeyDown) {
                        viewModel.togglePlayPause()
                        true
                    } else {
                        false
                    }
                },
            ) {
                if (!setupDone) {
                    Onboarding(viewModel)
                } else {
                    LunarTuneApp(viewModel)
                }
            }
        }
    }
}

/** The borderless always-on-top mini player; a slim top strip drags the window. */
@androidx.compose.runtime.Composable
private fun MiniPlayerWindow(viewModel: DesktopAppViewModel) {
    val playback by viewModel.playback.collectAsState()

    Window(
        onCloseRequest = viewModel::closeMiniPlayer,
        title = "LunarTune Mini",
        state = rememberWindowState(width = 430.dp, height = 120.dp),
        undecorated = true,
        resizable = false,
        alwaysOnTop = true,
    ) {
        Box(Modifier.fillMaxSize()) {
            MiniPlayerContent(
                state = playback,
                onTogglePlay = viewModel::togglePlayPause,
                onPrevious = viewModel::playPrevious,
                onNext = viewModel::playNext,
                onSeek = viewModel::seekTo,
                onOpenLyrics = viewModel::closeMiniPlayer,
                modifier = Modifier.fillMaxSize(),
            )

            // A slim strip across the top moves the borderless window; it sits
            // above the content but only covers the artwork's top edge, so the
            // controls and sliders below stay fully interactive.
            Box(
                Modifier
                    .fillMaxWidth()
                    .height(22.dp)
                    .align(Alignment.TopStart)
                    .pointerInput(Unit) {
                        detectDragGestures(
                            onDrag = { change, dragAmount ->
                                change.consume()
                                window.location =
                                    Point(
                                        window.location.x + dragAmount.x.toInt(),
                                        window.location.y + dragAmount.y.toInt(),
                                    )
                            },
                        )
                    },
            )

            IconButton(
                onClick = viewModel::closeMiniPlayer,
                modifier = Modifier.align(Alignment.TopEnd).padding(0.dp).size(22.dp),
            ) {
                Icon(
                    CloseIcon,
                    contentDescription = "Close the mini player",
                    tint = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.size(13.dp),
                )
            }
        }
    }
}

private fun buildImageLoader(platformContext: PlatformContext): ImageLoader =
    ImageLoader
        .Builder(platformContext)
        .components {
            add(OkHttpNetworkFetcherFactory())
        }
        .build()

/**
 * Non-visual smoke test for the packaged jlink runtime. CI runs the packaged
 * launcher with `--launch-check=<file>`: if a JDK module is missing, the JVM or
 * one of these classes fails to load and the check never reports success, instead
 * of the launcher's opaque "Failed to launch JVM" dialog on a user's machine.
 *
 * The report names the build as well as the JDK, so a user can say which build
 * is on their disk without guessing.
 */
private fun runLaunchCheck(markerPath: String) {
    val required =
        listOf(
            "sun.misc.Unsafe", // jdk.unsupported - Skiko native interop
            "java.awt.Window", // java.desktop
            "javax.xml.parsers.DocumentBuilderFactory", // java.xml - TTML/QRC parsing
            "java.sql.DriverManager", // java.sql
            "javax.naming.InitialContext", // java.naming
            "java.lang.management.ManagementFactory", // java.management
            "java.net.http.HttpClient", // java.net.http
            "java.util.prefs.Preferences", // java.prefs
            // The app's own classes: a runtime that starts but cannot load the
            // desktop jar is still a broken build, and the launcher would only
            // ever say "Failed to launch JVM".
            "dev.citali.lunartune.desktop.MainKt",
            "dev.citali.lunartune.desktop.ui.AppKt",
        )
    val missing =
        required.filter { name ->
            runCatching { Class.forName(name, false, ClassLoader.getSystemClassLoader()) }.isFailure
        }
    val javaVersion = System.getProperty("java.version")
    val suffix = if (missing.isEmpty()) "" else " missing=${missing.joinToString(",")}"
    val report =
        "LUNARTUNE_LAUNCH_CHECK_OK build=${buildCommit()} at=${buildTime()} " +
            "java=$javaVersion heap=${heapReport()}$suffix"
    println(report)
    if (markerPath.isNotBlank()) {
        runCatching { java.io.File(markerPath).writeText(report) }
    }
    if (missing.isNotEmpty()) {
        kotlin.system.exitProcess(1)
    }
}

/**
 * What the JVM decided for itself: the heap ceiling it picked, the collector it
 * chose and how many CPUs it sees. A launcher that will not start on a small
 * machine is almost always the heap or the collector, and this is the only
 * place that answer can be seen from outside.
 */
private fun heapReport(): String {
    val heapMb = Runtime.getRuntime().maxMemory() / (1024 * 1024)
    val cpus = Runtime.getRuntime().availableProcessors()
    val gc =
        runCatching {
            java.lang.management.ManagementFactory
                .getGarbageCollectorMXBeans()
                .joinToString("+") { it.name.replace(" ", "") }
        }.getOrDefault("unknown")
    return "heapMb=$heapMb gc=$gc cpus=$cpus"
}

/**
 * Anything that goes wrong once the JVM is up used to disappear: the process
 * died and the user was left with a window that never opened and no clue why.
 * The stack trace now lands in ~/.lunartune/startup.log and a dialog points at
 * it.
 */
private fun installCrashHandler() {
    val previous = Thread.getDefaultUncaughtExceptionHandler()
    Thread.setDefaultUncaughtExceptionHandler { thread, error ->
        runCatching { reportCrash(thread, error) }
        error.printStackTrace()
        previous?.uncaughtException(thread, error)
    }
}

/** Only the first crash gets a dialog: a failing recomposition would repeat it. */
private val crashReported = java.util.concurrent.atomic.AtomicBoolean(false)

private fun reportCrash(
    thread: Thread,
    error: Throwable,
) {
    val dir = java.nio.file.Path.of(System.getProperty("user.home"), ".lunartune")
    java.nio.file.Files.createDirectories(dir)
    val log = dir.resolve("startup.log")
    val text =
        buildString {
            append("LunarTune crashed at ").append(java.time.Instant.now()).append('\n')
            append("build ").append(buildCommit()).append(" (").append(buildTime()).append(")\n")
            append("thread ").append(thread.name).append('\n')
            append(error.stackTraceToString()).append('\n')
        }
    java.nio.file.Files.writeString(
        log,
        text,
        java.nio.file.StandardOpenOption.CREATE,
        java.nio.file.StandardOpenOption.APPEND,
    )
    if (!java.awt.GraphicsEnvironment.isHeadless() && crashReported.compareAndSet(false, true)) {
        runCatching {
            javax.swing.JOptionPane.showMessageDialog(
                null,
                "LunarTune hit an error and had to stop.\n\n" +
                    "${error.javaClass.simpleName}: ${error.message}\n\n" +
                    "The details were written to:\n$log",
                "LunarTune",
                javax.swing.JOptionPane.ERROR_MESSAGE,
            )
        }
    }
}

private fun createViewModel(preferences: DesktopAppPreferences): DesktopAppViewModel {
    val accountController = YouTubeAccount()
    val loginLauncher = BrowserLoginLauncher()
    val scrobbler = LastFmScrobbler()
    val libraryStore = SqlDelightLibraryStore(libraryDatabaseFile().toString())
    return DesktopAppViewModel(
        catalog = InnerTubeCatalog(),
        lyricsRepository = DesktopLyricsRepository(),
        player = LavaplayerController(YouTubeStreamResolver),
        accountController = accountController,
        // The sign-in browser window opens everywhere JavaFX can run; its
        // engine is downloaded once on first use rather than shipped inside
        // the installer. Windows ARM64 falls back to the paste-cookie dialog.
        loginLauncher = if (loginLauncher.available) loginLauncher else null,
        scrobbler = scrobbler,
        libraryStore = libraryStore,
        backdrop = DesktopBackdropBlurCache,
        preferences = preferences,
    )
}

/** Everything the listener builds — likes, history, queue — lands here. */
private fun libraryDatabaseFile(): java.nio.file.Path {
    val dir =
        java.nio.file.Path
            .of(System.getProperty("user.home"), ".lunartune")
            .also { java.nio.file.Files.createDirectories(it) }
    return dir.resolve("library.db")
}
