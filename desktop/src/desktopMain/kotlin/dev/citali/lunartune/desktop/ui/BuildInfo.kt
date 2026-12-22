/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.ui

private const val COMMIT_PROPERTY = "lunartune.build.commit"
private const val TIME_PROPERTY = "lunartune.build.time"

/** The commit this build was cut from, or "unknown" outside a packaged build. */
fun buildCommit(): String = System.getProperty(COMMIT_PROPERTY) ?: "unknown"

/** When this build was made, or "unknown" outside a packaged build. */
fun buildTime(): String = System.getProperty(TIME_PROPERTY) ?: "unknown"

actual fun buildLabel(): String = "${buildCommit()} · ${buildTime()}"
