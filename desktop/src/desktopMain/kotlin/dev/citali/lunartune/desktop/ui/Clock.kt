/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.ui

import java.time.LocalDate
import java.time.LocalTime
import java.time.format.TextStyle
import java.time.temporal.WeekFields
import java.util.Locale

actual fun currentHourOfDay(): Int = LocalTime.now().hour

actual fun currentTimeMs(): Long = System.currentTimeMillis()

actual fun currentDateParts(): DateParts {
    val now = LocalDate.now()
    return DateParts(
        weekday = now.dayOfWeek.getDisplayName(TextStyle.FULL, Locale.getDefault()),
        dayOfMonth = now.dayOfMonth,
        month = now.month.getDisplayName(TextStyle.FULL, Locale.getDefault()),
        weekOfYear = now.get(WeekFields.ISO.weekOfWeekBasedYear()),
    )
}
