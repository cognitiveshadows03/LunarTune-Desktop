/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop

import app.cash.sqldelight.driver.jdbc.sqlite.JdbcSqliteDriver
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
import androidx.compose.runtime.withFrameNanos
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
import coil3.memory.MemoryCache
import coil3.network.okhttp.OkHttpNetworkFetcherFactory
import dev.citali.lunartune.desktop.app.DesktopAppViewModel
import dev.citali.lunartune.desktop.catalog.InnerTubeCatalog
import dev.citali.lunartune.desktop.db.LibraryDatabase
import dev.citali.lunartune.desktop.lyrics.DesktopLyricsRepository
import dev.citali.lunartune.desktop.player.LavaplayerController
import dev.citali.lunartune.desktop.player.YouTubeStreamResolver
import dev.citali.lunartune.desktop.platform.BrowserLoginLauncher
import dev.citali.lunartune.desktop.platform.DesktopAppPreferences
import dev.citali.lunartune.desktop.platform.LastFmScrobbler
import dev.citali.lunartune.desktop.platform.PREFERENCES_NODE
import dev.citali.lunartune.desktop.platform.SqlDelightLibraryStore
import dev.citali.lunartune.desktop.platform.StartupLog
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
import kotlin.concurrent.thread

fun main(args: Array<String>) {
    val launchCheck = args.firstOrNull { it.startsWith("--launch-check") }
    if (launchCheck != null) {
        runLaunchCheck(launchCheck.substringAfter('=', ""))
        return
    }
    val startupCheck = args.firstOrNull { it.startsWith("--startup-check") }
    if (startupCheck != null) {
        runStartupCheck(startupCheck.substringAfter('=', ""))
        return
    }

    // Before anything else: a failure after the JVM is up used to vanish with
    // no trace at all, leaving the user with nothing to report.
    installCrashHandler()
    StartupLog.reset()
    StartupLog.mark("jvm up build=${buildCommit()} java=${System.getProperty("java.version")}")

    // Before the toolkit is created: AWT loads the assistive technology named
    // in the user's accessibility properties, and throws when that class is
    // not part of the runtime.
    val assistiveTechnology = guardAgainstMissingAssistiveTechnology()
    StartupLog.mark("assistive technology: $assistiveTechnology")

    // The Windows accent colour is read out of the registry, and the first
    // read loads the native library behind it. Starting the watcher here
    // means that happens on a background thread, in parallel with the rest of
    // the start-up, instead of holding the UI thread while the window is
    // still appearing.
    WindowsAccentColor.startWatching()

    // The settings store and the UI dispatcher are both brought up by their
    // first use, and both are needed before the window can appear. Warming
    // them up on a background thread takes that work off the first frame.
    warmUpTheFirstFrame()

    try {
        startApplication()
    } catch (error: Throwable) {
        // jpackage's launcher reports every uncaught exception from main with
        // the same opaque "Failed to launch JVM" dialog, so the app says what
        // actually went wrong instead of letting the launcher swallow it.
        reportCrash(Thread.currentThread(), error)
        kotlin.system.exitProcess(1)
    }
}

private fun startApplication() {
    StartupLog.mark("reading preferences")
    val preferences = StartupLog.timed("preferences") { DesktopAppPreferences() }
    StartupLog.mark("preferences ready")

    application {
        StartupLog.mark("compose application scope entered")
        // The player is kept here so the engine can be built in the background
        // once the window is up, without holding up the first frame.
        val player = remember { StartupLog.timed("player") { LavaplayerController(YouTubeStreamResolver) } }
        val viewModel =
            remember {
                StartupLog.mark("creating the view model")
                createViewModel(preferences, player).also { StartupLog.mark("view model ready") }
            }
        val setupDone by viewModel.setupDone.collectAsState()
        val miniPlayerOpen by viewModel.miniPlayerOpen.collectAsState()
        val appearance by viewModel.appearance.collectAsState()

        // Coil3 needs an OkHttp-backed fetcher on JVM; configure it once for the
        // whole app so every AsyncImage shares a single image loader + cache.
        setSingletonImageLoaderFactory { platformContext ->
            buildImageLoader(platformContext)
        }
        StartupLog.mark("image loader configured")

        // Live Windows accent colour; null on other platforms.
        androidx.compose.runtime.LaunchedEffect(Unit) { WindowsAccentColor.startWatching() }
        val accentColor by WindowsAccentColor.accentColor.collectAsState()
        StartupLog.mark("accent colour read")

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
                androidx.compose.runtime.LaunchedEffect(Unit) {
                    StartupLog.mark("window composed")
                    // The first frame the window actually draws: the moment the
                    // user can see the app. Everything above it is invisible
                    // work, and this is the number a faster start is measured
                    // against.
                    withFrameNanos { }
                    StartupLog.mark("first frame drawn")
                    // The window is up, so the playback engine can be built in
                    // the background: the first press of play then finds it
                    // ready instead of waiting for it.
                    player.warmUp()
                }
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

/**
 * How much memory the decoded artwork may hold.
 *
 * Coil's own default is a share of the available memory -- a fifth of it --
 * which on a machine with 2 GB of RAM and a small heap is well over a
 * hundred megabytes of nothing but album covers. A fixed budget keeps the
 * app's memory use the same everywhere and leaves the rest of the heap for
 * the things that actually need it: the player, the lyrics and the window.
 */
private const val ARTWORK_CACHE_BYTES = 64L * 1024 * 1024

private fun buildImageLoader(platformContext: PlatformContext): ImageLoader =
    ImageLoader
        .Builder(platformContext)
        .components {
            add(OkHttpNetworkFetcherFactory())
        }
        .memoryCache {
            MemoryCache
                .Builder()
                .maxSizeBytes(ARTWORK_CACHE_BYTES)
                .build()
        }
        .build()

/**
 * Non-visual smoke test for the packaged jlink runtime. CI runs the packaged
 * launcher with `--launch-check=<file>`: if a JDK module is missing, the JVM or
 * one of these classes fails to load and the check never reports success, instead
 * of the launcher's opaque "Failed to launch JVM" dialog on a user's machine.
 *
 * The report names the build as well as the JDK, so a user can say which build
 * is on their disk without guessing. It also probes the two startup steps that
 * reach outside the JVM -- the Windows registry and the preferences store --
 * because those fail on a machine without saying why.
 */
private fun runLaunchCheck(markerPath: String) {
    StartupLog.reset()
    StartupLog.mark("launch check build=${buildCommit()}")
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
            // AWT loads the assistive technology named in the user's
            // accessibility properties, and the bridge's own classes live in
            // jdk.accessibility. Without the module the toolkit throws and the
            // launcher says only "Failed to launch JVM".
            "com.sun.java.accessibility.util.Translator", // jdk.accessibility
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
    val prefs = StartupLog.timed("preferences") { probe { DesktopAppPreferences() } }
    val accent = WindowsAccentColor.probe()
    val assistiveTechnology = guardAgainstMissingAssistiveTechnology()
    val suffix = if (missing.isEmpty()) "" else " missing=${missing.joinToString(",")}"
    val report =
        "LUNARTUNE_LAUNCH_CHECK_OK build=${buildCommit()} at=${buildTime()} " +
            "java=$javaVersion ${heapReport()} prefs=$prefs accent=$accent " +
            "at=$assistiveTechnology$suffix timings=[${StartupLog.timings()}]"
    println(report)
    StartupLog.append(report)
    if (markerPath.isNotBlank()) {
        runCatching { java.io.File(markerPath).writeText(report) }
    }
    if (missing.isNotEmpty()) {
        kotlin.system.exitProcess(1)
    }
}

/** Runs a startup step and reports how it went, instead of letting it throw. */
private fun probe(step: () -> Unit): String =
    runCatching { step() }
        .fold(onSuccess = { "ok" }, onFailure = { "error:" + (it.message ?: it.javaClass.simpleName) })

/**
 * Runs the startup the app really does -- the preferences, the library
 * database and the whole view model -- without opening a window, and reports
 * what happened.
 *
 * The launch check proves the runtime is sound; this proves the app can
 * start. Nothing else covers that: the library database once refused to open
 * a second time, the exception left main, and the launcher reported it as
 * "Failed to launch JVM" -- a build that CI was perfectly happy with.
 */
private fun runStartupCheck(markerPath: String) {
    installCrashHandler()
    StartupLog.reset()
    StartupLog.mark("startup check build=${buildCommit()}")

    val assistiveTechnology = guardAgainstMissingAssistiveTechnology()
    val prefs = StartupLog.timed("preferences") { probe { DesktopAppPreferences() } }
    val library = StartupLog.timed("library") { probeLibrary() }
    val accent = WindowsAccentColor.probe()
    val viewModel =
        StartupLog.timed("view model total") {
            probe {
                createViewModel(DesktopAppPreferences(), LavaplayerController(YouTubeStreamResolver))
            }
        }

    val report =
        "LUNARTUNE_STARTUP_CHECK_OK build=${buildCommit()} at=${buildTime()} " +
            "java=${System.getProperty("java.version")} ${heapReport()} prefs=$prefs " +
            "library=$library accent=$accent at=$assistiveTechnology viewModel=$viewModel " +
            "total=${StartupLog.elapsedMs()}ms timings=[${StartupLog.timings()}]"
    println(report)
    StartupLog.append(report)
    if (markerPath.isNotBlank()) {
        runCatching { java.io.File(markerPath).writeText(report) }
    }
    // The view model leaves the Swing event loop running, and that thread is
    // not a daemon: the check has to end the process itself.
    val failed = library.startsWith("error:") || viewModel.startsWith("error:")
    kotlin.system.exitProcess(if (failed) 1 else 0)
}

/**
 * Opens the library database twice, the way two launches do.
 *
 * The schema is created with IF NOT EXISTS, so the second open is a no-op.
 * It used to fail with "table playHistory already exists", and that exception
 * is what stopped the app from starting at all.
 *
 * The real store is opened afterwards and read from, because that is the code
 * path the app itself takes -- the store opens its database on first use
 * rather than when it is built, and this is where that first use happens.
 */
private fun probeLibrary(): String =
    try {
        val path = libraryDatabaseFile().toString()
        repeat(2) {
            val driver = JdbcSqliteDriver("jdbc:sqlite:$path")
            LibraryDatabase.Schema.create(driver)
        }
        val store = SqlDelightLibraryStore(path)
        store.loadLikedIds()
        store.loadHistory()
        store.loadQueue()
        "ok"
    } catch (error: Throwable) {
        "error:" + (error.message ?: error.javaClass.simpleName)
    }

/**
 * The property AWT reads the assistive technology names from.
 *
 * AWT loads the assistive technology named in the user's accessibility
 * properties when the toolkit is created. Where a screen reader or a magnifier
 * has switched the Java Access Bridge on, that file names
 * com.sun.java.accessibility.AccessBridge -- a class that is not part of the
 * OpenJDK runtime this app ships. AWT then throws "Assistive Technology not
 * found", the exception leaves main, and the jpackage launcher reports it as
 * "Failed to launch JVM".
 *
 * So the app looks at the name before the toolkit exists. If the class is
 * missing the bridge is switched off -- it could never have worked -- and the
 * app carries on. Where the class is present nothing is touched, so
 * accessibility keeps working as it did.
 */
private const val ASSISTIVE_TECHNOLOGIES = "javax.accessibility.assistive_technologies"

/** Returns what was done with the assistive technology, for the log and the report. */
private fun guardAgainstMissingAssistiveTechnology(): String {
    val configured =
        System.getProperty(ASSISTIVE_TECHNOLOGIES) ?: assistiveTechnologiesFromFiles() ?: return "none"
    if (configured.isBlank()) return "none"
    val names = configured.split(',').map { it.trim() }.filter { it.isNotEmpty() }
    val unusable = names.filterNot { isUsableAssistiveTechnology(it) }
    if (unusable.isEmpty()) return "ok"
    // An empty property tells AWT there is no assistive technology to load.
    System.setProperty(ASSISTIVE_TECHNOLOGIES, "")
    return "off:" + unusable.joinToString(",")
}

/** The assistive technology named in the user's or the JDK's properties file. */
private fun assistiveTechnologiesFromFiles(): String? {
    val files =
        listOfNotNull(
            System.getProperty("user.home")?.let { java.nio.file.Path.of(it, ".accessibility.properties") },
            System.getProperty("java.home")?.let { java.nio.file.Path.of(it, "conf", "accessibility.properties") },
        )
    for (file in files) {
        val named =
            runCatching {
                if (!java.nio.file.Files.isRegularFile(file)) return@runCatching null
                java.nio.file.Files
                    .readAllLines(file)
                    .firstOrNull { it.trim().startsWith("assistive_technologies") }
                    ?.substringAfter('=', "")
                    ?.trim()
                    ?.takeIf { it.isNotEmpty() }
            }.getOrNull()
        if (!named.isNullOrEmpty()) return named
    }
    return null
}

/**
 * Whether AWT could load this assistive technology: the class has to be there
 * and it has to have the public no-argument constructor AWT calls.
 */
private fun isUsableAssistiveTechnology(name: String): Boolean =
    runCatching {
        val type = Class.forName(name, false, ClassLoader.getSystemClassLoader())
        type.getConstructor()
        true
    }.getOrDefault(false)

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
    val log = StartupLog.file()
    val text =
        buildString {
            append("LunarTune crashed at ").append(java.time.Instant.now()).append('\n')
            append("build ").append(buildCommit()).append(" (").append(buildTime()).append(")\n")
            append("thread ").append(thread.name).append('\n')
            append(error.stackTraceToString()).append('\n')
        }
    runCatching {
        java.nio.file.Files.writeString(
            log,
            text,
            java.nio.file.StandardOpenOption.CREATE,
            java.nio.file.StandardOpenOption.APPEND,
        )
    }
    runCatching {
        if (!java.awt.GraphicsEnvironment.isHeadless() && crashReported.compareAndSet(false, true)) {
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

/**
 * Brings up the two things the first frame needs but that do not have to be
 * built on the UI thread.
 *
 * The settings store and the UI dispatcher are both created by their first
 * use, and the window cannot appear before either of them is ready. Doing it
 * here, on a background thread, means the work overlaps with the rest of the
 * start-up instead of holding up the first frame.
 */
private fun warmUpTheFirstFrame() {
    thread(start = true, isDaemon = true, name = "lunartune-warmup") {
        // The settings are read before the first frame, and the first read
        // brings up the store and reads the settings file from disk. Doing
        // that here means the file is read while the rest of the start-up is
        // still going on.
        runCatching {
            java.util.prefs.Preferences
                .userRoot()
                .node(PREFERENCES_NODE)
                .get("setup.done", null)
        }
        // The view model talks to the UI through Dispatchers.Main, and the
        // first use of it brings up the dispatcher.
        runCatching { kotlinx.coroutines.Dispatchers.Main }
    }
}

/**
 * Builds everything the app needs and hands it to the shared view model.
 *
 * Every step is timed: this runs while the window is still waiting to
 * appear, so the log says exactly which part of it is worth working on.
 */
private fun createViewModel(
    preferences: DesktopAppPreferences,
    player: LavaplayerController,
): DesktopAppViewModel {
    val accountController = StartupLog.timed("account controller") { YouTubeAccount() }
    val loginLauncher = StartupLog.timed("login launcher") { BrowserLoginLauncher() }
    val scrobbler = StartupLog.timed("scrobbler") { LastFmScrobbler() }
    val libraryStore =
        StartupLog.timed("library store") {
            SqlDelightLibraryStore(libraryDatabaseFile().toString())
        }
    val catalog = StartupLog.timed("catalog") { InnerTubeCatalog() }
    val lyricsRepository = StartupLog.timed("lyrics repository") { DesktopLyricsRepository() }
    return StartupLog.timed("view model") {
        DesktopAppViewModel(
            catalog = catalog,
            lyricsRepository = lyricsRepository,
            player = player,
            accountController = accountController,
            // The sign-in browser window opens everywhere JavaFX can run; its
            // engine is downloaded once on first use rather than shipped inside
            // the installer. Windows ARM64 falls back to the paste-cookie
            // dialog. Whether this machine can host it is worked out when the
            // sign-in settings are opened, not while the app is starting.
            loginLauncher = loginLauncher,
            scrobbler = scrobbler,
            libraryStore = libraryStore,
            backdrop = DesktopBackdropBlurCache,
            preferences = preferences,
        )
    }
}

/** Everything the listener builds — likes, history, queue — lands here. */
private fun libraryDatabaseFile(): java.nio.file.Path {
    val dir =
        java.nio.file.Path
            .of(System.getProperty("user.home"), ".lunartune")
            .also { java.nio.file.Files.createDirectories(it) }
    return dir.resolve("library.db")
}
