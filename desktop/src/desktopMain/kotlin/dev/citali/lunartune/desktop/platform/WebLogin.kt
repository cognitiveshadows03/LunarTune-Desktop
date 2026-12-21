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
 * Windows ARM64 has no official JavaFX build; [isSupported] is false there and
 * the UI falls back to the paste-cookie dialog.
 */
object WebLogin {
    /** True when the JavaFX WebView classes are on the classpath. */
    val isSupported: Boolean =
        runCatching {
            Class.forName("javafx.scene.web.WebView", false, WebLogin::class.java.classLoader)
        }.isSuccess

    private val setupLock = Any()
    private var fxStarted = false
    private var openStage: Stage? = null

    /**
     * Opens the login window. [onCaptured] fires exactly once with the full
     * Cookie header once the login cookies appear; [onWindowClosed] fires when
     * the user closes the window without signing in.
     */
    fun open(
        onCaptured: (Result<String>) -> Unit,
        onWindowClosed: () -> Unit,
    ) {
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
                        if (!captured) onWindowClosed()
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
                                    onCaptured(Result.success(header))
                                }
                            }
                        },
                        "lunartune-login-cookie-poll",
                    ).apply { isDaemon = true; start() }
                } catch (failure: Throwable) {
                    openStage = null
                    onCaptured(Result.failure(failure))
                }
            }
        } catch (failure: Throwable) {
            onCaptured(Result.failure(failure))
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
