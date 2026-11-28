/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.ui

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.ContentScale
import kotlinx.coroutines.flow.StateFlow

/**
 * Prewarmed blur layer for the lyrics background: the album art is blurred once
 * per track on a background thread and cached; the lyrics page never blurs live.
 * The view model prefetches on playback start and every track change, so by the
 * time the lyrics page shows a track the blurred bitmap is usually already here —
 * and swapping tracks only replaces the artwork behind the blur.
 */
interface BackdropBlurCache {
    /** Bumped whenever a new blurred bitmap lands, so readers re-peek. */
    val updates: StateFlow<Int>

    fun peek(url: String?): ImageBitmap?

    fun prefetch(url: String?)
}

/** The blurred album art, scaled up slightly and cropped, under a flat black scrim. */
@Composable
fun LyricsBackdrop(
    thumbnailUrl: String?,
    cache: BackdropBlurCache,
    modifier: Modifier = Modifier,
) {
    val revision by cache.updates.collectAsState()
    val blurred = remember(thumbnailUrl, revision) { cache.peek(thumbnailUrl) }

    // Safety net: the view model already prefetches on track changes; this only
    // kicks in when the lyrics page is opened before that job has finished.
    LaunchedEffect(thumbnailUrl) { cache.prefetch(thumbnailUrl) }

    Box(
        modifier =
            modifier
                .fillMaxSize()
                .background(Color.Black),
    ) {
        ArtworkFade(
            artwork = blurred,
            modifier =
                Modifier
                    .fillMaxSize()
                    .graphicsLayer {
                        scaleX = BackdropScale
                        scaleY = BackdropScale
                    },
        ) { art ->
            Image(
                bitmap = art,
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
            )
        }
        Box(Modifier.fillMaxSize().background(Color.Black.copy(alpha = BackdropScrimAlpha)))
    }
}

/**
 * Fade the incoming artwork in over the outgoing one instead of cross-fading:
 * the previous bitmap stays fully visible underneath until the new one has
 * faded in, so the backdrop never dips darker mid-swap and never shows a hole.
 * Keyed on the bitmap, not the URL.
 */
@Composable
private fun <T : Any> ArtworkFade(
    artwork: T?,
    modifier: Modifier = Modifier,
    content: @Composable (T) -> Unit,
) {
    var current by remember { mutableStateOf(artwork) }
    var previous by remember { mutableStateOf<T?>(null) }
    var alpha by remember { mutableStateOf(1f) }

    LaunchedEffect(artwork) {
        val incoming = artwork ?: return@LaunchedEffect
        if (incoming == current) return@LaunchedEffect
        if (alpha >= 1f) previous = current
        current = incoming
        alpha = 0f
        val started = withFrameNanos { it }
        while (true) {
            val frame = withFrameNanos { it }
            val progress = ((frame - started).coerceAtLeast(0L)).toFloat() / BackdropFadeNanos
            if (progress >= 1f) break
            alpha = easeOutCubic(progress)
        }
        alpha = 1f
        previous = null
    }

    Box(modifier) {
        previous?.let { outgoing ->
            key(outgoing) {
                Box(Modifier.fillMaxSize()) { content(outgoing) }
            }
        }
        current?.let { incoming ->
            key(incoming) {
                Box(
                    Modifier
                        .fillMaxSize()
                        .graphicsLayer { this.alpha = alpha },
                ) { content(incoming) }
            }
        }
    }
}

private fun easeOutCubic(t: Float): Float {
    val inv = 1f - t
    return 1f - inv * inv * inv
}

/** Slight upscale so the crop never shows the bitmap's edge. */
private const val BackdropScale = 1.12f

/** Flat black scrim over the blurred artwork, matching the Android client. */
private const val BackdropScrimAlpha = 0.52f

private const val BackdropFadeMs = 700L
private val BackdropFadeNanos = BackdropFadeMs * 1_000_000
