/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.ui

/**
 * The greeting on the home screen depends on the wall-clock hour. java.time is
 * not available in commonMain, so the platform supplies the hour through this
 * expect; desktopMain implements it with java.time.LocalTime.
 */
expect fun currentHourOfDay(): Int

/** The pieces the home screen's date card shows. */
data class DateParts(
    val weekday: String,
    val dayOfMonth: Int,
    val month: String,
    val weekOfYear: Int,
)

expect fun currentDateParts(): DateParts

/** Wall-clock epoch milliseconds, for sync timestamps. */
expect fun currentTimeMs(): Long
