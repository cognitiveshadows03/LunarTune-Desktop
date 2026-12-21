/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.platform

import javafx.application.Platform
import javafx.scene.Scene
import javafx.scene.web.WebView
import javafx.stage.Stage
import moe.rukamori.archivetune.innertube.utils.hasYouTubeLoginCookie
import java.net.CookieHandler
import java.net.CookieManager
import java.net.CookiePolicy
import java.net.URI

/**
 * Callbacks for the login window. A plain interface (not Kotlin closures over
 * [Result]) so it can cross a [java.net.URLClassLoader] boundary when the
 * JavaFX runtime is loaded on demand: the interface is loaded by the app
 * classloader, shared by both worlds.
 */
interface WebLoginBridge {
    /** The full music.youtube.com Cookie header, captured after sign-in. */
    fun onCaptured(cookieHeader: String)

    /** The window could not open or the engine failed. */
    fun onError(message: String)

    /** The user closed the window without signing in. */
    fun onWindowClosed()
}

/**
 * The Android-style interactive login: opens music.youtube.com in an embedded
 * browser window (JavaFX WebView), lets the user sign in with their Google
 * account right there, and captures the YouTube Music session cookies the
 * moment the login completes — no manual cookie copying.
 *
 * JavaFX WebView stores its cookies through the JVM's default
 * [CookieHandler], so the capture loop simply polls the cookie store for the
 * SAPISID login cookies, mirrors what the Android app's WebView flow does, and
 * hands the assembled Cookie header to the account layer.
 *
 * The engine is not shipped in the installer; [JavaFxOnDemand] fetches it on
 * first use and invokes [open] through its own classloader.
 */
object WebLogin {
    /** True when the JavaFX WebView classes are already on the classpath. */
    val isSupported: Boolean =
        runCatching {
            Class.forName("javafx.scene.web.WebView", false, WebLogin::class.java.classLoader)
        }.isSuccess

    private val setupLock = Any()
    private var fxStarted = false
    private var openStage: Stage? = null

    /**
     * Opens the login window. The bridge fires exactly once — either
     * [WebLoginBridge.onCaptured] when the login cookies appear or
     * [WebLoginBridge.onError] — plus [WebLoginBridge.onWindowClosed] when the
     * user closes the window without signing in.
     */
    fun open(bridge: WebLoginBridge) {
        check(isSupported) { "JavaFX WebView is not available in this build" }
        try {
            ensureJavaFx()

            Platform.runLater {
                if (openStage?.isShowing == true) return@runLater
                try {
                    val stage = Stage()
                    openStage = stage
                    stage.title = "Sign in to YouTube Music — LunarTune"

                    val webView = WebView()
                    // Google rejects sign-ins from toolbars that advertise
                    // themselves as embedded webviews; present a plain browser
                    // user agent so the login pages behave like a normal one.
                    webView.engine.userAgent = LOGIN_USER_AGENT
                    webView.engine.load("https://music.youtube.com/")

                    stage.scene = Scene(webView, 1_120.0, 800.0)

                    var captured = false
                    stage.setOnCloseRequest {
                        openStage = null
                        if (!captured) bridge.onWindowClosed()
                    }
                    stage.show()

                    // Poll the cookie store for the login cookies; the poller
                    // exits when the window closes or a session is captured.
                    Thread(
                        {
                            val manager = CookieHandler.getDefault() as? CookieManager ?: return@Thread
                            while (stage.isShowing && !captured) {
                                Thread.sleep(1_000L)
                                val header =
                                    runCatching {
                                        manager
                                            .get(URI.create("https://music.youtube.com/"), emptyMap())["Cookie"]
                                            ?.joinToString("; ")
                                    }.getOrNull()
                                if (header != null && hasYouTubeLoginCookie(header)) {
                                    captured = true
                                    Platform.runLater {
                                        openStage = null
                                        stage.close()
                                    }
                                    bridge.onCaptured(header)
                                }
                            }
                        },
                        "lunartune-login-cookie-poll",
                    ).apply { isDaemon = true; start() }
                } catch (failure: Throwable) {
                    openStage = null
                    bridge.onError(failure.message ?: "The sign-in window failed to open")
                }
            }
        } catch (failure: Throwable) {
            bridge.onError(failure.message ?: "The sign-in window failed to open")
        }
    }

    private fun ensureJavaFx() {
        synchronized(setupLock) {
            if (fxStarted) return
            // Route WebView cookies through a CookieManager we control, before
            // the toolkit (and its WebKit peer) initializes.
            CookieHandler.setDefault(CookieManager(null, CookiePolicy.ACCEPT_ORIGINAL_SERVER))
            Platform.setImplicitExit(false)
            Platform.startup { }
            fxStarted = true
        }
    }

    private const val LOGIN_USER_AGENT =
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"
}
