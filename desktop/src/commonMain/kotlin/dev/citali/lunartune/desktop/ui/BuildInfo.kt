/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.ui

/**
 * Which build is running: the commit it was cut from and when it was made.
 *
 * The jpackage launcher reports the same "Failed to launch JVM" for every
 * reason the JVM cannot be created, so two builds sitting in the same
 * Downloads folder are otherwise impossible to tell apart. The commit and the
 * build time are baked into the launcher arguments at packaging time and
 * surfaced here and in the --launch-check report.
 */
expect fun buildLabel(): String
