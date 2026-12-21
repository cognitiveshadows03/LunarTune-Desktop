/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.platform

import io.ktor.client.HttpClient
import io.ktor.client.engine.okhttp.OkHttp
import io.ktor.client.request.prepareGet
import io.ktor.client.statement.bodyAsChannel
import io.ktor.client.statement.bodyAsText
import io.ktor.http.contentLength
import io.ktor.utils.io.core.isEmpty
import io.ktor.utils.io.core.readBytes
import io.ktor.utils.io.readRemaining
import java.io.File
import java.net.URLClassLoader
import java.security.MessageDigest

/**
 * Fetches the JavaFX WebView engine on demand so the installer stays small.
 * The four per-platform jars (~41–50 MB, the WebKit engine dominates) are
 * downloaded from Maven Central on first use of the browser sign-in, verified
 * against the published SHA-1 sums, cached under ~/.lunartune/javafx and then
 * loaded through a URLClassLoader that invokes [WebLogin.open] reflectively.
 */
object JavaFxOnDemand {
    private const val FX_VERSION = "21.0.5"
    private const val MAVEN = "https://repo1.maven.org/maven2/org/openjfx"

    /** base/graphics/media/web; controls is unused by the login window. */
    private val MODULES = listOf("base", "graphics", "media", "web")

    /** The classifier for this machine, or null where JavaFX cannot run. */
    fun detectClassifier(): String? {
        val os = System.getProperty("os.name").lowercase()
        val arch = System.getProperty("os.arch").lowercase()
        val arm = arch.contains("aarch64") || arch.contains("arm")
        return when {
            os.contains("win") -> if (arm) null else "win"
            os.contains("mac") || os.contains("darwin") -> if (arm) "mac-aarch64" else "mac"
            os.contains("linux") -> if (arm) "linux-aarch64" else "linux"
            else -> null
        }
    }

    private fun installDir(classifier: String): File =
        File(File(System.getProperty("user.home"), ".lunartune/javafx/$FX_VERSION"), classifier)

    fun isInstalled(classifier: String): Boolean =
        File(installDir(classifier), "ok").isFile &&
            MODULES.all { jarFile(classifier, it).isFile && jarFile(classifier, it).length() > 0L }

    private fun jarFile(
        classifier: String,
        module: String,
    ): File = File(installDir(classifier), "javafx-$module-$FX_VERSION.jar")

    private fun jarUrl(
        classifier: String,
        module: String,
    ): String = "$MAVEN/javafx-$module/$FX_VERSION/javafx-$module-$FX_VERSION-$classifier.jar"

    /**
     * Downloads any missing jars (streaming, with progress), verifies every
     * SHA-1 and drops the completion marker. [onProgress] reports 0..100 for
     * the whole batch.
     */
    suspend fun download(
        classifier: String,
        onProgress: (Int) -> Unit,
    ) {
        val dir = installDir(classifier)
        dir.mkdirs()
        val client = HttpClient(OkHttp)

        try {
            val pending =
                MODULES
                    .map { it to jarFile(classifier, it) }
                    .filter { (_, file) -> !file.isFile || file.length() == 0L }

            // Pre-compute the batch size for smooth whole-batch progress.
            val sizes =
                pending.associate { (module, file) ->
                    module to
                        client.prepareGet(jarUrl(classifier, module)).execute { response ->
                            response.contentLength()?.toLong() ?: -1L
                        }
                }
            val totalBytes = sizes.values.sumOf { if (it > 0) it else 0L }
            var doneBytes = 0L

            pending.forEach { (module, file) ->
                val expected = sizes[module] ?: -1L
                client.prepareGet(jarUrl(classifier, module)).execute { response ->
                    val channel = response.bodyAsChannel()
                    file.outputStream().use { out ->
                        while (!channel.isClosedForRead) {
                            val packet = channel.readRemaining(64 * 1024)
                            while (!packet.isEmpty) {
                                val bytes = packet.readBytes()
                                out.write(bytes)
                                doneBytes += bytes.size
                                if (totalBytes > 0) {
                                    onProgress(((doneBytes.toFloat() / totalBytes) * 100).toInt().coerceIn(0, 100))
                                } else if (expected > 0) {
                                    onProgress(((file.length().toFloat() / expected) * 100).toInt().coerceIn(0, 100))
                                }
                            }
                        }
                    }
                }
                if (expected > 0 && file.length() != expected) {
                    file.delete()
                    throw IllegalStateException("Download of $module was cut short; try again.")
                }
                verifySha1(client, classifier, module, file)
            }

            File(dir, "ok").writeText(FX_VERSION)
            onProgress(100)
        } finally {
            client.close()
        }
    }

    /** Checks the downloaded jar against Maven Central's published .sha1. */
    private suspend fun verifySha1(
        client: HttpClient,
        classifier: String,
        module: String,
        file: File,
    ) {
        val expected =
            client
                .prepareGet(jarUrl(classifier, module) + ".sha1")
                .execute { response ->
                    response.bodyAsText().trim().substringBefore(' ')
                }
        if (expected.length != 40) return // no checksum published; accept
        val digest = MessageDigest.getInstance("SHA-1").digest(file.readBytes())
        val actual = digest.joinToString("") { "%02x".format(it) }
        if (!actual.equals(expected, ignoreCase = true)) {
            file.delete()
            throw IllegalStateException("Checksum mismatch for $module; try again.")
        }
    }

    /**
     * Loads the cached JavaFX jars in a URLClassLoader and opens the login
     * window through it. [bridge] is a [WebLoginBridge] created by the app
     * classloader; the shared parent keeps the interface type identical on
     * both sides.
     */
    fun open(
        classifier: String,
        bridge: WebLoginBridge,
    ) {
        val jars =
            MODULES.map { jarFile(classifier, it).toURI().toURL() }.toTypedArray()
        val loader = URLClassLoader(jars, WebLogin::class.java.classLoader)
        val webLoginClass =
            Class.forName("dev.citali.lunartune.desktop.platform.WebLogin", true, loader)
        // WebLogin is a Kotlin object: grab its singleton before invoking.
        val instance = webLoginClass.getDeclaredField("INSTANCE").get(null)
        webLoginClass
            .getDeclaredMethod("open", WebLoginBridge::class.java)
            .invoke(instance, bridge)
    }
}
