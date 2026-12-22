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
 */
internal object StartupLog {
    private val seen = java.util.concurrent.ConcurrentHashMap.newKeySet<String>()

    fun file(): java.nio.file.Path {
        val dir = java.nio.file.Path.of(System.getProperty("user.home"), ".lunartune")
        runCatching { java.nio.file.Files.createDirectories(dir) }
        return dir.resolve("startup.log")
    }

    /** Starts a fresh file, so the log always describes the last run only. */
    fun reset() {
        seen.clear()
        runCatching { java.nio.file.Files.writeString(file(), "") }
    }

    /** Records a startup step. The same step is only written once per run. */
    fun mark(step: String) {
        if (!seen.add(step)) return
        append("[" + java.time.LocalTime.now() + "] " + step)
    }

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
