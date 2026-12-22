/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.platform

/**
 * A running commentary on the startup, written to ~/.lunartune/startup.log.
 *
 * The jpackage launcher gives every failure the same one-line message, so the
 * only way to tell where a startup stopped is to write down what had already
 * happened. Each step is written once, in order, and a crash appends the stack
 * trace to the same file: one file answers "how far did it get, and what
 * broke".
 *
 * Every step carries the milliseconds since the app started, so the log is
 * also the startup timeline: on a slow machine it says which part of the start
 * is worth working on, instead of guessing.
 */
internal object StartupLog {
    private val seen = java.util.concurrent.ConcurrentHashMap.newKeySet<String>()
    private val durations = java.util.Collections.synchronizedMap(LinkedHashMap<String, Long>())

    @Volatile private var startedAt: Long = System.nanoTime()

    fun file(): java.nio.file.Path {
        val dir = java.nio.file.Path.of(System.getProperty("user.home"), ".lunartune")
        runCatching { java.nio.file.Files.createDirectories(dir) }
        return dir.resolve("startup.log")
    }

    /** Starts a fresh file and a fresh clock, so the log describes one run. */
    fun reset() {
        seen.clear()
        durations.clear()
        startedAt = System.nanoTime()
        runCatching { java.nio.file.Files.writeString(file(), "") }
    }

    /** Milliseconds since the app started. */
    fun elapsedMs(): Long = (System.nanoTime() - startedAt) / 1_000_000

    /** Records a startup step and how long after the start it happened. */
    fun mark(step: String) {
        if (!seen.add(step)) return
        append("[+" + elapsedMs() + "ms] " + step)
    }

    /**
     * Runs one startup step and writes down how long it took.
     *
     * The measurement is the point: a startup that feels slow on a small
     * machine is slow somewhere specific, and the only way to find that
     * without guessing is to time the steps. The label becomes a key in the
     * report, so the same numbers show up in the log file and in the
     * --startup-check output.
     */
    fun <T> timed(
        label: String,
        block: () -> T,
    ): T {
        val started = System.nanoTime()
        try {
            return block()
        } finally {
            val ms = (System.nanoTime() - started) / 1_000_000
            durations[label] = ms
            append("[+" + elapsedMs() + "ms] " + label + " took " + ms + "ms")
        }
    }

    /** The measured steps as `label=12ms` pairs, for the report. */
    fun timings(): String =
        synchronized(durations) { durations.entries.joinToString(" ") { "${it.key}=${it.value}ms" } }

    fun append(line: String) {
        runCatching {
            java.nio.file.Files.writeString(
                file(),
                line + "\n",
                java.nio.file.StandardOpenOption.CREATE,
                java.nio.file.StandardOpenOption.APPEND,
            )
        }
    }
}
