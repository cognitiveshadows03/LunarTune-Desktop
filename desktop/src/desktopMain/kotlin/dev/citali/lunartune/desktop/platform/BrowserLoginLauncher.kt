/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.platform

import dev.citali.lunartune.desktop.app.InteractiveLoginLauncher
import dev.citali.lunartune.desktop.app.LoginComponentState
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

/**
 * The desktop sign-in launcher: uses the JavaFX WebView when it is already on
 * the classpath (dev runs), otherwise downloads the engine once through
 * [JavaFxOnDemand] and opens the same window from there. Any failure surfaces
 * as a failed component state and the settings UI keeps the paste-cookie
 * dialog available.
 */
class BrowserLoginLauncher : InteractiveLoginLauncher {
    private val _componentState = MutableStateFlow(LoginComponentState())
    override val componentState: StateFlow<LoginComponentState> = _componentState.asStateFlow()

    /**
     * True when this machine can host the sign-in browser at all.
     *
     * The answer is worked out the first time it is asked for, not while the
     * app is starting: it needs a classpath probe, and the sign-in window is
     * only ever opened long after the app is up. The app used to ask during
     * startup, which put a JavaFX class load on the critical path of showing
     * the window for a feature most sessions never touch.
     */
    override val available: Boolean by lazy {
        WebLogin.isSupported || JavaFxOnDemand.detectClassifier() != null
    }

    override fun launch(
        onResult: (Result<String>) -> Unit,
        onClosed: () -> Unit,
    ) {
        val bridge =
            object : WebLoginBridge {
                override fun onCaptured(cookieHeader: String) {
                    _componentState.value = LoginComponentState()
                    onResult(Result.success(cookieHeader))
                }

                override fun onError(message: String) {
                    _componentState.value = LoginComponentState(LoginComponentState.Phase.FAILED, message = message)
                    onResult(Result.failure(IllegalStateException(message)))
                }

                override fun onWindowClosed() {
                    onClosed()
                }
            }

        try {
            if (WebLogin.isSupported) {
                WebLogin.open(bridge)
                return
            }

            val classifier = JavaFxOnDemand.detectClassifier()
            if (classifier == null) {
                bridge.onError("This platform has no supported embedded browser. Paste a cookie instead.")
                return
            }

            CoroutineScope(Dispatchers.IO).launch {
                try {
                    if (!JavaFxOnDemand.isInstalled(classifier)) {
                        _componentState.value = LoginComponentState(LoginComponentState.Phase.DOWNLOADING, percent = 0)
                        JavaFxOnDemand.download(classifier) { percent ->
                            _componentState.value = LoginComponentState(LoginComponentState.Phase.DOWNLOADING, percent = percent)
                        }
                    }
                    _componentState.value = LoginComponentState()
                    JavaFxOnDemand.open(classifier, bridge)
                } catch (failure: Throwable) {
                    _componentState.value =
                        LoginComponentState(
                            LoginComponentState.Phase.FAILED,
                            message = failure.message ?: "Could not prepare the sign-in browser",
                        )
                    onResult(Result.failure(failure))
                }
            }
        } catch (failure: Throwable) {
            _componentState.value =
                LoginComponentState(
                    LoginComponentState.Phase.FAILED,
                    message = failure.message ?: "Could not open the sign-in browser",
                )
            onResult(Result.failure(failure))
        }
    }
}
