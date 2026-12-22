/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.app

import kotlinx.coroutines.flow.StateFlow

/** Where the sign-in browser component stands. */
data class LoginComponentState(
    val phase: Phase = Phase.READY,
    val percent: Int = -1,
    val message: String? = null,
) {
    enum class Phase { READY, DOWNLOADING, FAILED }
}

/**
 * Opens the interactive sign-in window, preparing whatever the platform needs
 * first (for example downloading the embedded browser engine once). Progress
 * flows through [componentState] for the settings UI.
 */
interface InteractiveLoginLauncher {
    val componentState: StateFlow<LoginComponentState>

    /**
     * Whether this machine can host the sign-in browser at all.
     *
     * Answering it can mean probing the classpath, so an implementation is
     * free to work it out lazily -- the app only asks when the user opens the
     * sign-in settings, not while it is starting.
     */
    val available: Boolean

    fun launch(
        onResult: (Result<String>) -> Unit,
        onClosed: () -> Unit,
    )
}
