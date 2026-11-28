/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.ui

import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.toComposeImageBitmap
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import java.awt.RenderingHints
import java.awt.image.BufferedImage
import java.io.ByteArrayInputStream
import java.net.HttpURLConnection
import java.net.URI
import javax.imageio.ImageIO
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.roundToInt

/**
 * JVM blur cache for the lyrics backdrop. Each cover is fetched once, decoded
 * down to [DecodeSize] px, blurred with the same stack-blur kernel as the
 * Android client, and kept in a small LRU keyed by URL. The blur runs on a
 * background dispatcher when playback starts or the track changes — never on
 * the UI thread, and never per frame.
 */
object DesktopBackdropBlurCache : BackdropBlurCache {
    private const val DecodeSize = 384
    private const val BlurRadius = 32
    private const val MaxEntries = 8

    private val bitmaps =
        object : LinkedHashMap<String, ImageBitmap>(MaxEntries, 0.75f, true) {
            override fun removeEldestEntry(eldest: MutableMap.MutableEntry<String, ImageBitmap>): Boolean = size > MaxEntries
        }
    private val inFlight = mutableSetOf<String>()
    private val revision = MutableStateFlow(0)
    override val updates: StateFlow<Int> = revision.asStateFlow()

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    override fun peek(url: String?): ImageBitmap? =
        if (url.isNullOrBlank()) {
            null
        } else {
            synchronized(bitmaps) { bitmaps[url] }
        }

    override fun prefetch(url: String?) {
        if (url.isNullOrBlank()) return
        synchronized(bitmaps) {
            if (bitmaps.containsKey(url) || !inFlight.add(url)) return
        }
        scope.launch {
            val rendered = runCatching { render(url) }.getOrNull()
            synchronized(bitmaps) {
                inFlight.remove(url)
                if (rendered != null) {
                    bitmaps[url] = rendered
                    revision.value = revision.value + 1
                }
            }
        }
    }

    private fun render(url: String): ImageBitmap? {
        val bytes = download(url) ?: return null
        val decoded = ImageIO.read(ByteArrayInputStream(bytes)) ?: return null
        val blurred = stackBlur(scaleDown(decoded), BlurRadius)
        return blurred.toComposeImageBitmap()
    }

    private fun download(url: String): ByteArray? {
        val connection = URI(url).toURL().openConnection() as HttpURLConnection
        return try {
            connection.connectTimeout = 10_000
            connection.readTimeout = 10_000
            connection.instanceFollowRedirects = true
            connection.inputStream.use { it.readBytes() }
        } finally {
            connection.disconnect()
        }
    }

    private fun scaleDown(source: BufferedImage): BufferedImage {
        val longest = max(source.width, source.height)
        if (longest <= DecodeSize) return source
        val scale = DecodeSize.toFloat() / longest
        val width = (source.width * scale).roundToInt().coerceAtLeast(1)
        val height = (source.height * scale).roundToInt().coerceAtLeast(1)
        val target = BufferedImage(width, height, BufferedImage.TYPE_INT_ARGB)
        val graphics = target.createGraphics()
        try {
            graphics.setRenderingHint(RenderingHints.KEY_INTERPOLATION, RenderingHints.VALUE_INTERPOLATION_BILINEAR)
            graphics.drawImage(source, 0, 0, width, height, null)
        } finally {
            graphics.dispose()
        }
        return target
    }
}

/**
 * Stack blur — a fast box-blur approximation of a gaussian that operates on the
 * packed pixel array directly. Ported from the Android client's ImageBlurUtils
 * so both frontends share the same blur character.
 */
private fun stackBlur(source: BufferedImage, radius: Int): BufferedImage {
    val safeRadius = radius.coerceAtLeast(1)
    val width = source.width
    val height = source.height
    val bitmap = BufferedImage(width, height, BufferedImage.TYPE_INT_ARGB)
    val pixels = IntArray(width * height)
    source.getRGB(0, 0, width, height, pixels, 0, width)
    bitmap.setRGB(0, 0, width, height, pixels, 0, width)

    val wm = width - 1
    val hm = height - 1
    val div = safeRadius + safeRadius + 1
    val red = IntArray(width * height)
    val green = IntArray(width * height)
    val blue = IntArray(width * height)
    val vMin = IntArray(max(width, height))
    val divSum = ((div + 1) shr 1).let { it * it }
    val divTable = IntArray(256 * divSum) { it / divSum }
    val stack = Array(div) { IntArray(3) }

    var yi = 0
    var yw = 0
    for (y in 0 until height) {
        var rinsum = 0
        var ginsum = 0
        var binsum = 0
        var routsum = 0
        var goutsum = 0
        var boutsum = 0
        var rsum = 0
        var gsum = 0
        var bsum = 0

        for (i in -safeRadius..safeRadius) {
            val p = pixels[yi + i.coerceIn(0, wm)]
            val sir = stack[i + safeRadius]
            sir[0] = p shr 16 and 0xFF
            sir[1] = p shr 8 and 0xFF
            sir[2] = p and 0xFF
            val rbs = safeRadius + 1 - abs(i)
            rsum += sir[0] * rbs
            gsum += sir[1] * rbs
            bsum += sir[2] * rbs
            if (i > 0) {
                rinsum += sir[0]
                ginsum += sir[1]
                binsum += sir[2]
            } else {
                routsum += sir[0]
                goutsum += sir[1]
                boutsum += sir[2]
            }
        }

        var stackPointer = safeRadius
        for (x in 0 until width) {
            red[yi] = divTable[rsum]
            green[yi] = divTable[gsum]
            blue[yi] = divTable[bsum]

            rsum -= routsum
            gsum -= goutsum
            bsum -= boutsum

            val stackStart = (stackPointer - safeRadius + div) % div
            val sir = stack[stackStart]

            routsum -= sir[0]
            goutsum -= sir[1]
            boutsum -= sir[2]

            if (y == 0) {
                vMin[x] = (x + safeRadius + 1).coerceAtMost(wm)
            }
            val p = pixels[yw + vMin[x]]
            sir[0] = p shr 16 and 0xFF
            sir[1] = p shr 8 and 0xFF
            sir[2] = p and 0xFF

            rinsum += sir[0]
            ginsum += sir[1]
            binsum += sir[2]

            rsum += rinsum
            gsum += ginsum
            bsum += binsum

            stackPointer = (stackPointer + 1) % div
            val nextSir = stack[stackPointer]

            routsum += nextSir[0]
            goutsum += nextSir[1]
            boutsum += nextSir[2]

            rinsum -= nextSir[0]
            ginsum -= nextSir[1]
            binsum -= nextSir[2]

            yi++
        }
        yw += width
    }

    for (x in 0 until width) {
        var rinsum = 0
        var ginsum = 0
        var binsum = 0
        var routsum = 0
        var goutsum = 0
        var boutsum = 0
        var rsum = 0
        var gsum = 0
        var bsum = 0
        var yp = -safeRadius * width

        for (i in -safeRadius..safeRadius) {
            val yiIndex = max(0, yp) + x
            val sir = stack[i + safeRadius]
            sir[0] = red[yiIndex]
            sir[1] = green[yiIndex]
            sir[2] = blue[yiIndex]
            val rbs = safeRadius + 1 - abs(i)
            rsum += red[yiIndex] * rbs
            gsum += green[yiIndex] * rbs
            bsum += blue[yiIndex] * rbs
            if (i > 0) {
                rinsum += sir[0]
                ginsum += sir[1]
                binsum += sir[2]
            } else {
                routsum += sir[0]
                goutsum += sir[1]
                boutsum += sir[2]
            }
            if (i < hm) yp += width
        }

        var yiIndex = x
        var stackPointer = safeRadius
        for (y in 0 until height) {
            pixels[yiIndex] =
                pixels[yiIndex] and -0x1000000 or
                    (divTable[rsum] shl 16) or
                    (divTable[gsum] shl 8) or
                    divTable[bsum]

            rsum -= routsum
            gsum -= goutsum
            bsum -= boutsum

            val stackStart = (stackPointer - safeRadius + div) % div
            val sir = stack[stackStart]

            routsum -= sir[0]
            goutsum -= sir[1]
            boutsum -= sir[2]

            if (x == 0) {
                vMin[y] = ((y + safeRadius + 1).coerceAtMost(hm)) * width
            }
            val p = x + vMin[y]
            sir[0] = red[p]
            sir[1] = green[p]
            sir[2] = blue[p]

            rinsum += sir[0]
            ginsum += sir[1]
            binsum += sir[2]

            rsum += rinsum
            gsum += ginsum
            bsum += binsum

            stackPointer = (stackPointer + 1) % div
            val nextSir = stack[stackPointer]

            routsum += nextSir[0]
            goutsum += nextSir[1]
            boutsum += nextSir[2]

            rinsum -= nextSir[0]
            ginsum -= nextSir[1]
            binsum -= nextSir[2]

            yiIndex += width
        }
    }

    bitmap.setRGB(0, 0, width, height, pixels, 0, width)
    return bitmap
}
