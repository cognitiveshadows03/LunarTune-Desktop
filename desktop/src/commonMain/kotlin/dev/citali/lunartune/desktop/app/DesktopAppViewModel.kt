/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.app

import dev.citali.lunartune.desktop.catalog.HomeCard
import dev.citali.lunartune.desktop.catalog.HomeChip
import dev.citali.lunartune.desktop.catalog.HomeFeed
import dev.citali.lunartune.desktop.catalog.HomeSection
import dev.citali.lunartune.desktop.catalog.TrackCatalog
import dev.citali.lunartune.desktop.lyrics.LyricsRepository
import dev.citali.lunartune.desktop.model.LyricsDocument
import dev.citali.lunartune.desktop.model.PlaybackState
import dev.citali.lunartune.desktop.model.Track
import dev.citali.lunartune.desktop.player.PlayerController
import dev.citali.lunartune.desktop.ui.AppPreferences
import dev.citali.lunartune.desktop.ui.AppearanceState
import dev.citali.lunartune.desktop.ui.BackdropBlurCache
import dev.citali.lunartune.desktop.ui.ThemeMode
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlin.random.Random

/** Integration toggles; persisted through [AppPreferences] when one is supplied. */
data class IntegrationsState(
    val discordEnabled: Boolean = false,
    val discordApplicationId: String = "",
    val lastfmEnabled: Boolean = false,
    val lastfmSessionKey: String = "",
    val lastfmApiKey: String = "",
    val lastfmSecret: String = "",
    val lastfmSendNowPlaying: Boolean = true,
)

/** The signed-in YouTube Music account and its sync status. */
data class AccountState(
    val name: String? = null,
    val email: String? = null,
    val channelHandle: String? = null,
    val thumbnailUrl: String? = null,
    val loggedIn: Boolean = false,
    val signingIn: Boolean = false,
    val syncing: Boolean = false,
    val lastSyncedMs: Long? = null,
    val error: String? = null,
)

/**
 * Shared state holder. Everything in here is common code: the platform supplies a
 * catalog, a lyrics repository, a player, an account controller and a preferences
 * store, and the UI is the same on every target.
 */
class DesktopAppViewModel(
    private val catalog: TrackCatalog,
    private val lyricsRepository: LyricsRepository,
    private val player: PlayerController,
    private val accountController: AccountController? = null,
    /** Platform hook that opens the interactive sign-in window, if available. */
    private val loginLauncher: InteractiveLoginLauncher? = null,
    /** Last.fm boundary; the desktop target implements it over the lastfm module. */
    private val scrobbler: Scrobbler? = null,
    /** On-device persistence for likes/history/queue; SQLite on the desktop. */
    private val libraryStore: LibraryStore? = null,
    val backdrop: BackdropBlurCache? = null,
    private val preferences: AppPreferences? = null,
    private val scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Main),
) {
    private val _query = MutableStateFlow("")
    val query: StateFlow<String> = _query.asStateFlow()

    private val _results = MutableStateFlow<List<Track>>(emptyList())
    val results: StateFlow<List<Track>> = _results.asStateFlow()

    private val _isSearching = MutableStateFlow(false)
    val isSearching: StateFlow<Boolean> = _isSearching.asStateFlow()

    private val _catalogError = MutableStateFlow<String?>(null)
    val catalogError: StateFlow<String?> = _catalogError.asStateFlow()

    private val _lyrics = MutableStateFlow<LyricsDocument?>(null)
    val lyrics: StateFlow<LyricsDocument?> = _lyrics.asStateFlow()

    private val _lyricsStatus = MutableStateFlow("Start a song to see lyrics")
    val lyricsStatus: StateFlow<String> = _lyricsStatus.asStateFlow()

    val playback: StateFlow<PlaybackState> = player.state

    private val _queue = MutableStateFlow<List<Track>>(emptyList())
    val queue: StateFlow<List<Track>> = _queue.asStateFlow()

    private val _queueIndex = MutableStateFlow(-1)
    val queueIndex: StateFlow<Int> = _queueIndex.asStateFlow()

    private val _liked = MutableStateFlow<Set<String>>(emptySet())
    val liked: StateFlow<Set<String>> = _liked.asStateFlow()

    private val _history = MutableStateFlow<List<Track>>(emptyList())
    val history: StateFlow<List<Track>> = _history.asStateFlow()

    private val _homeSections = MutableStateFlow<List<HomeSection>>(emptyList())
    val homeSections: StateFlow<List<HomeSection>> = _homeSections.asStateFlow()

    private val _homeLoading = MutableStateFlow(false)
    val homeLoading: StateFlow<Boolean> = _homeLoading.asStateFlow()

    private val _homeChips = MutableStateFlow<List<HomeChip>>(emptyList())
    val homeChips: StateFlow<List<HomeChip>> = _homeChips.asStateFlow()

    /** Params of the selected chip; `null` is the default feed. */
    private val _homeChipParams = MutableStateFlow<String?>(null)
    val homeChipParams: StateFlow<String?> = _homeChipParams.asStateFlow()

    private val _homeContinuation = MutableStateFlow<String?>(null)
    val homeContinuation: StateFlow<String?> = _homeContinuation.asStateFlow()

    private val _homeMoreLoading = MutableStateFlow(false)
    val homeMoreLoading: StateFlow<Boolean> = _homeMoreLoading.asStateFlow()

    /** True when the preset-search layout is shown because the feed is unavailable. */
    private val _homeFallback = MutableStateFlow(false)
    val homeFallback: StateFlow<Boolean> = _homeFallback.asStateFlow()

    private val _integrations = MutableStateFlow(loadIntegrations())
    val integrations: StateFlow<IntegrationsState> = _integrations.asStateFlow()

    private val _account = MutableStateFlow(AccountState())
    val account: StateFlow<AccountState> = _account.asStateFlow()

    private val _ytmPlaylists = MutableStateFlow<List<HomeCard>>(emptyList())
    val ytmPlaylists: StateFlow<List<HomeCard>> = _ytmPlaylists.asStateFlow()

    private val _ytmLiked = MutableStateFlow<List<Track>>(emptyList())
    val ytmLiked: StateFlow<List<Track>> = _ytmLiked.asStateFlow()

    private val _appearance = MutableStateFlow(loadAppearance())
    val appearance: StateFlow<AppearanceState> = _appearance.asStateFlow()

    private val _setupDone = MutableStateFlow(preferences?.getString(SetupDoneKey) != "0")
    val setupDone: StateFlow<Boolean> = _setupDone.asStateFlow()

    private val _miniPlayerOpen = MutableStateFlow(false)
    val miniPlayerOpen: StateFlow<Boolean> = _miniPlayerOpen.asStateFlow()

    private val _queueOpen = MutableStateFlow(false)
    val queueOpen: StateFlow<Boolean> = _queueOpen.asStateFlow()

    private val _shuffle = MutableStateFlow(false)
    val shuffleEnabled: StateFlow<Boolean> = _shuffle.asStateFlow()

    private val _repeatAll = MutableStateFlow(false)
    val repeatAllEnabled: StateFlow<Boolean> = _repeatAll.asStateFlow()

    private val _volume = MutableStateFlow(1f)
    val volume: StateFlow<Float> = _volume.asStateFlow()

    private var searchJob: kotlinx.coroutines.Job? = null
    private var homeJob: kotlinx.coroutines.Job? = null
    private var wasPlaying = false

    init {
        // Re-arm a stored YouTube Music cookie (if any) and sync the library.
        restoreAccountSession()

        // Point the scrobbler at the loaded Last.fm settings.
        applyScrobbleConfig()

        // Bring back likes, history and the queue from the previous session.
        restorePersistedLibrary()

        // Load (and cache) lyrics whenever the playing track changes.
        scope.launch {
            player.state
                .map { it.track }
                .distinctUntilChanged { old, new -> old?.id == new?.id }
                .collect { track ->
                    // Prewarm the blurred backdrop while the track starts playing
                    // so the lyrics page never blurs live.
                    backdrop?.prefetch(track?.thumbnailUrl)
                    if (track == null) {
                        _lyrics.value = null
                        _lyricsStatus.value = "Start a song to see lyrics"
                        return@collect
                    }
                    _lyrics.value = null
                    _lyricsStatus.value = "Loading lyrics…"
                    val document =
                        withContext(Dispatchers.Default) {
                            runCatching { lyricsRepository.load(track) }.getOrNull()
                        }
                    _lyrics.value = document
                    _lyricsStatus.value =
                        when {
                            document == null -> "No lyrics found"
                            document.sync == dev.citali.lunartune.desktop.model.LyricsSync.WORD ->
                                "Word-synced · ${document.source}"
                            document.sync == dev.citali.lunartune.desktop.model.LyricsSync.LINE ->
                                "Line-synced · ${document.source}"
                            else -> "Plain lyrics · ${document.source}"
                        }
                }
        }

        // Auto-advance the queue when the current track finishes. Lavaplayer does
        // not expose an end-of-track callback through the shared interface, so we
        // watch the playback state for the playing -> stopped edge with the
        // position parked at the end of the track. The same ticker feeds the
        // Last.fm scrobbler.
        scope.launch {
            var scrobbleTrackId: String? = null
            player.state.collect { state ->
                val trackId = state.track?.id
                if (trackId != scrobbleTrackId) {
                    scrobbleTrackId = trackId
                    state.track?.let { scrobbler?.onTrackStarted(it) }
                }
                scrobbler?.onTrackProgress(state.positionMs, state.durationMs)
                val ended =
                    wasPlaying &&
                        !state.isPlaying &&
                        state.track != null &&
                        state.durationMs > 1_000L &&
                        state.positionMs >= (state.durationMs - 400L).coerceAtLeast(0L) &&
                        state.error == null
                wasPlaying = state.isPlaying
                if (ended) playNext()
            }
        }

        loadHome()
    }

    fun onQueryChange(value: String) {
        _query.value = value
    }

    fun search() {
        val value = _query.value.trim()
        if (value.isBlank()) return
        searchJob?.cancel()
        searchJob =
            scope.launch {
                _isSearching.value = true
                _catalogError.value = null
                val outcome: Result<List<Track>> =
                    withContext(Dispatchers.Default) {
                        try {
                            catalog.search(value)
                        } catch (failure: Throwable) {
                            Result.failure(failure)
                        }
                    }
                outcome
                    .onSuccess {
                        _results.value = it
                        if (it.isNotEmpty()) playFromList(it, 0, autoplay = false)
                    }
                    .onFailure { _catalogError.value = it.message ?: "Search failed" }
                _isSearching.value = false
            }
    }

    /** Play a track as part of a list, setting the queue so Next/Previous work. */
    fun playFromList(list: List<Track>, index: Int, autoplay: Boolean = true) {
        if (index !in list.indices) return
        _queue.value = list
        _queueIndex.value = index
        if (autoplay) play(list[index])
    }

    fun play(track: Track) {
        val current = _queue.value
        val idx = current.indexOfFirst { it.id == track.id }
        if (idx >= 0) {
            _queueIndex.value = idx
        } else if (current.isEmpty()) {
            _queue.value = listOf(track)
            _queueIndex.value = 0
        }
        player.play(track)
        recordHistory(track)
    }

    fun playNext() {
        val list = _queue.value
        if (list.isEmpty()) return
        val idx =
            when {
                _shuffle.value && list.size > 1 -> {
                    var candidate = _queueIndex.value
                    while (candidate == _queueIndex.value) candidate = Random.nextInt(list.size)
                    candidate
                }
                _queueIndex.value + 1 in list.indices -> _queueIndex.value + 1
                _repeatAll.value -> 0
                else -> return
            }
        _queueIndex.value = idx
        player.play(list[idx])
        recordHistory(list[idx])
    }

    fun playPrevious() {
        val list = _queue.value
        if (list.isEmpty()) return
        val idx =
            when {
                _shuffle.value && list.size > 1 -> {
                    var candidate = _queueIndex.value
                    while (candidate == _queueIndex.value) candidate = Random.nextInt(list.size)
                    candidate
                }
                _queueIndex.value - 1 in list.indices -> _queueIndex.value - 1
                _repeatAll.value -> list.size - 1
                else -> return
            }
        _queueIndex.value = idx
        player.play(list[idx])
        recordHistory(list[idx])
    }

    fun togglePlayPause() = player.togglePlayPause()

    fun seekTo(positionMs: Long) = player.seekTo(positionMs)

    fun toggleLike(track: Track) {
        val nowLiked = track.id !in _liked.value
        _liked.value =
            if (nowLiked) {
                _liked.value + track.id
            } else {
                _liked.value - track.id
            }
        persistLiked()
        // Mirror the like into the signed-in YouTube Music account; roll the
        // local state back if the write fails.
        val controller = accountController ?: return
        if (!_account.value.loggedIn) return
        scope.launch {
            val outcome =
                withContext(Dispatchers.Default) { controller.likeVideo(track.id, nowLiked) }
            if (outcome.isFailure) {
                _liked.value =
                    if (nowLiked) _liked.value - track.id else _liked.value + track.id
                persistLiked()
                _account.value =
                    _account.value.copy(
                        error = outcome.exceptionOrNull()?.message ?: "Could not update the like on YouTube Music",
                    )
            }
        }
    }

    /** Adds a track to one of the account's YouTube Music playlists. */
    fun addToPlaylist(
        track: Track,
        playlistId: String,
        onResult: (Result<Unit>) -> Unit,
    ) {
        val controller = accountController
        if (controller == null || !_account.value.loggedIn) {
            onResult(Result.failure(IllegalStateException("Sign in to YouTube Music first")))
            return
        }
        scope.launch {
            val outcome =
                withContext(Dispatchers.Default) { controller.addToPlaylist(playlistId, track.id) }
            onResult(outcome)
        }
    }

    /** Creates a new YouTube Music playlist seeded with the track. */
    fun createPlaylistAndAdd(
        track: Track,
        title: String,
        onResult: (Result<Unit>) -> Unit,
    ) {
        val controller = accountController
        if (controller == null || !_account.value.loggedIn) {
            onResult(Result.failure(IllegalStateException("Sign in to YouTube Music first")))
            return
        }
        scope.launch {
            val outcome =
                withContext(Dispatchers.Default) {
                    controller
                        .createPlaylist(title.trim(), track.id)
                        .mapCatching { require(it.isNotBlank()) { "YouTube Music did not confirm the new playlist" } }
                        .map { }
                }
            if (outcome.isSuccess) syncAccountLibrary()
            onResult(outcome)
        }
    }

    fun isLiked(track: Track): Boolean = track.id in _liked.value

    fun updateIntegrations(transform: (IntegrationsState) -> IntegrationsState) {
        val next = transform(_integrations.value)
        _integrations.value = next
        preferences?.let { prefs ->
            prefs.putString("integrations.discord.enabled", next.discordEnabled.toString())
            prefs.putString("integrations.discord.appId", next.discordApplicationId)
            prefs.putString("integrations.lastfm.enabled", next.lastfmEnabled.toString())
            prefs.putString("integrations.lastfm.key", next.lastfmSessionKey)
            prefs.putString("integrations.lastfm.apiKey", next.lastfmApiKey)
            prefs.putString("integrations.lastfm.secret", next.lastfmSecret)
            prefs.putString("integrations.lastfm.nowPlaying", next.lastfmSendNowPlaying.toString())
        }
        applyScrobbleConfig()
    }

    private fun applyScrobbleConfig() {
        scrobbler?.configure(
            ScrobbleConfig(
                enabled = _integrations.value.lastfmEnabled,
                sessionKey = _integrations.value.lastfmSessionKey,
                apiKey = _integrations.value.lastfmApiKey,
                secret = _integrations.value.lastfmSecret,
                sendNowPlaying = _integrations.value.lastfmSendNowPlaying,
            ),
        )
    }

    // ── appearance / setup ───────────────────────────────────────────

    fun setThemeMode(mode: ThemeMode) {
        _appearance.value = _appearance.value.copy(mode = mode)
        preferences?.putString(ThemeModeKey, mode.name)
    }

    fun setAccentSync(enabled: Boolean) {
        _appearance.value = _appearance.value.copy(accentSync = enabled)
        preferences?.putString(AccentSyncKey, enabled.toString())
    }

    /** Chooses a palette preset; `null` goes back to automatic (accent or neutral). */
    fun setPalette(id: String?) {
        _appearance.value = _appearance.value.copy(paletteId = id)
        preferences?.putString(PaletteKey, id.orEmpty())
    }

    fun toggleMiniPlayer() {
        _miniPlayerOpen.value = !_miniPlayerOpen.value
    }

    fun closeMiniPlayer() {
        _miniPlayerOpen.value = false
    }

    fun toggleQueue() {
        _queueOpen.value = !_queueOpen.value
    }

    fun closeQueue() {
        _queueOpen.value = false
    }

    fun toggleShuffle() {
        _shuffle.value = !_shuffle.value
    }

    fun toggleRepeatAll() {
        _repeatAll.value = !_repeatAll.value
    }

    fun setVolume(value: Float) {
        val clamped = value.coerceIn(0f, 1f)
        _volume.value = clamped
        player.setVolume(clamped)
    }

    fun completeOnboarding() {
        _setupDone.value = true
        preferences?.putString(SetupDoneKey, "1")
    }

    fun runSetupAgain() {
        _setupDone.value = false
        preferences?.putString(SetupDoneKey, "0")
    }

    // ── YouTube Music account (browser login + library sync) ─────────

    /** Whether this build can open the interactive browser sign-in window. */
    val interactiveLoginAvailable: Boolean
        get() = loginLauncher?.available == true

    /** Progress of the sign-in browser component (downloaded on first use). */
    val loginComponent: StateFlow<LoginComponentState> =
        loginLauncher?.componentState ?: MutableStateFlow(LoginComponentState()).asStateFlow()

    /**
     * Opens the browser sign-in window (the Android-app flow): the user logs
     * into Google right there and the session is captured automatically. The
     * first run may download the embedded browser component; falls back to an
     * error message when impossible — the paste-cookie dialog stays available.
     */
    fun requestInteractiveLogin() {
        val launcher = loginLauncher
        if (launcher == null || !launcher.available) {
            _account.value =
                _account.value.copy(
                    error = "This build cannot open a sign-in browser. Sign in by pasting a cookie instead.",
                )
            return
        }
        _account.value = _account.value.copy(error = null, signingIn = true)
        launcher.launch(
            onResult = ::handleInteractiveLoginCookie,
            onClosed = ::interactiveLoginCancelled,
        )
    }

    /** Called by the platform when the login window captured a session (or failed). */
    fun handleInteractiveLoginCookie(result: Result<String>) {
        if (accountController == null) {
            _account.value = _account.value.copy(signingIn = false, error = "Account support is unavailable in this build.")
            return
        }
        result
            .onSuccess { cookie -> loginWithCookie(cookie) }
            .onFailure { failure ->
                _account.value =
                    _account.value.copy(signingIn = false, error = failure.message ?: "The sign-in window failed to open.")
            }
    }

    /** Called by the platform when the user closed the login window without signing in. */
    fun interactiveLoginCancelled() {
        if (_account.value.signingIn) {
            _account.value = _account.value.copy(signingIn = false)
        }
    }

    /**
     * Signs in with a YouTube Music login cookie captured from a browser
     * session (mirrors the Android app's Google sign-in, which captures the
     * same cookie inside a WebView). On success the session is stored and the
     * library sync kicks off.
     */
    fun loginWithCookie(
        cookie: String,
        visitorData: String? = null,
        dataSyncId: String? = null,
    ) {
        val controller = accountController ?: run {
            _account.value = AccountState(error = "Account support is unavailable in this build.")
            return
        }
        _account.value = _account.value.copy(error = null, signingIn = true)

        scope.launch {
            val outcome =
                withContext(Dispatchers.Default) {
                    controller.login(cookie, visitorData, dataSyncId)
                }
            outcome
                .onSuccess { session ->
                    persistAccountSession(session)
                    _account.value =
                        AccountState(
                            name = session.name,
                            email = session.email,
                            channelHandle = session.channelHandle,
                            thumbnailUrl = session.thumbnailUrl,
                            loggedIn = true,
                        )
                    syncAccountLibrary()
                }
                .onFailure { failure ->
                    _account.value =
                        _account.value.copy(signingIn = false, error = failure.message ?: "Sign-in failed")
                }
        }
    }

    fun signOut() {
        accountController?.logout()
        preferences?.let { prefs ->
            prefs.remove(AccountCookieKey)
            prefs.remove(AccountVisitorKey)
            prefs.remove(AccountDataSyncKey)
            prefs.remove(AccountNameKey)
            prefs.remove(AccountEmailKey)
            prefs.remove(AccountHandleKey)
            prefs.remove(AccountThumbKey)
            prefs.remove(AccountLastSyncKey)
        }
        _account.value = AccountState()
        _ytmPlaylists.value = emptyList()
        _ytmLiked.value = emptyList()
    }

    fun syncAccountLibrary() {
        val controller = accountController ?: return
        if (!_account.value.loggedIn || _account.value.syncing) return
        _account.value = _account.value.copy(syncing = true, error = null)
        scope.launch {
            val playlists: List<HomeCard> =
                withContext(Dispatchers.Default) { controller.fetchPlaylists().getOrNull() } ?: emptyList()
            val liked: List<Track> =
                withContext(Dispatchers.Default) { controller.fetchLikedTracks().getOrNull() } ?: emptyList()

            _ytmPlaylists.value = playlists
            _ytmLiked.value = liked
            val now = dev.citali.lunartune.desktop.ui.currentTimeMs()
            preferences?.putString(AccountLastSyncKey, now.toString())
            _account.value =
                _account.value.copy(
                    syncing = false,
                    signingIn = false,
                    lastSyncedMs = now,
                    error = if (playlists.isEmpty() && liked.isEmpty()) "Nothing synced — the account library was empty or unreachable." else null,
                )
        }
    }

    /** Re-arms a persisted cookie on startup; silent when absent or stale. */
    private fun restoreAccountSession() {
        val controller = accountController ?: return
        val prefs = preferences ?: return
        val cookie = prefs.getString(AccountCookieKey) ?: return
        scope.launch {
            val outcome =
                withContext(Dispatchers.Default) {
                    controller.restore(
                        cookie,
                        prefs.getString(AccountVisitorKey),
                        prefs.getString(AccountDataSyncKey),
                    )
                }
            outcome
                .onSuccess { session ->
                    _account.value =
                        AccountState(
                            name = session.name,
                            email = session.email,
                            channelHandle = session.channelHandle,
                            thumbnailUrl = session.thumbnailUrl,
                            loggedIn = true,
                            lastSyncedMs = prefs.getString(AccountLastSyncKey)?.toLongOrNull(),
                        )
                    syncAccountLibrary()
                }
                .onFailure {
                    // Cookie expired or revoked: drop it quietly.
                    prefs.remove(AccountCookieKey)
                    prefs.remove(AccountVisitorKey)
                    prefs.remove(AccountDataSyncKey)
                }
        }
    }

    private fun persistAccountSession(session: AccountSession) {
        val prefs = preferences ?: return
        prefs.putString(AccountCookieKey, session.cookie)
        session.visitorData?.let { prefs.putString(AccountVisitorKey, it) }
        session.dataSyncId?.let { prefs.putString(AccountDataSyncKey, it) }
        prefs.putString(AccountNameKey, session.name)
        session.email?.let { prefs.putString(AccountEmailKey, it) }
        session.channelHandle?.let { prefs.putString(AccountHandleKey, it) }
        session.thumbnailUrl?.let { prefs.putString(AccountThumbKey, it) }
    }

    private fun loadAppearance(): AppearanceState {
        val prefs = preferences ?: return AppearanceState()
        val mode = prefs.getString(ThemeModeKey)?.let { value -> runCatching { ThemeMode.valueOf(value) }.getOrNull() }
        val accentSync = prefs.getString(AccentSyncKey)?.toBooleanStrictOrNull() ?: true
        val paletteId = prefs.getString(PaletteKey)?.takeIf { it.isNotBlank() }
        return AppearanceState(
            mode = mode ?: ThemeMode.SYSTEM,
            accentSync = accentSync,
            paletteId = paletteId,
        )
    }

    private fun loadIntegrations(): IntegrationsState {
        val prefs = preferences ?: return IntegrationsState()
        fun value(key: String): String? = prefs.getString(key)
        fun flag(key: String): Boolean? = value(key)?.toBooleanStrictOrNull()
        return IntegrationsState(
            discordEnabled = flag("integrations.discord.enabled") ?: false,
            discordApplicationId = value("integrations.discord.appId") ?: "",
            lastfmEnabled = flag("integrations.lastfm.enabled") ?: false,
            lastfmSessionKey = value("integrations.lastfm.key") ?: "",
            lastfmApiKey = value("integrations.lastfm.apiKey") ?: "",
            lastfmSecret = value("integrations.lastfm.secret") ?: "",
            lastfmSendNowPlaying = flag("integrations.lastfm.nowPlaying") ?: true,
        )
    }

    /**
     * Restores everything the listener built before — liked ids, play history,
     * and the queue (without touching playback state) — then keeps the queue
     * table in step with the live queue for the rest of the session. Failures
     * are swallowed: the in-memory state stays usable even if the store is
     * unavailable.
     */
    private fun restorePersistedLibrary() {
        val store = libraryStore ?: return
        scope.launch {
            val liked =
                runCatching { withContext(Dispatchers.Default) { store.loadLikedIds() } }
                    .getOrDefault(emptySet())
            if (liked.isNotEmpty()) _liked.value = liked

            val history =
                runCatching { withContext(Dispatchers.Default) { store.loadHistory() } }
                    .getOrDefault(emptyList())
            if (history.isNotEmpty()) _history.value = history

            val queue =
                runCatching { withContext(Dispatchers.Default) { store.loadQueue() } }
                    .getOrDefault(emptyList())
            if (queue.isNotEmpty()) _queue.value = queue

            _queue.collect { list ->
                runCatching { withContext(Dispatchers.Default) { store.saveQueue(list) } }
            }
        }
    }

    private fun persistLiked() {
        val store = libraryStore ?: return
        val ids = _liked.value
        scope.launch {
            runCatching { withContext(Dispatchers.Default) { store.saveLikedIds(ids) } }
        }
    }

    private fun recordHistory(track: Track) {
        _history.value = (listOf(track) + _history.value.filter { it.id != track.id }).take(100)
        val store = libraryStore ?: return
        scope.launch {
            runCatching { withContext(Dispatchers.Default) { store.addHistory(track) } }
        }
    }

    /**
     * Browses the real YouTube Music home feed (FEmusic_home): chip categories
     * reload through their params, and shelf songs play straight away. When the
     * feed is unreachable, the preset-search layout from before stays on screen.
     */
    fun loadHome(params: String? = null) {
        homeJob?.cancel()
        _homeChipParams.value = params
        homeJob =
            scope.launch {
                _homeLoading.value = true
                val feed: HomeFeed? =
                    withContext(Dispatchers.Default) {
                        catalog.home(params).getOrNull()
                    }
                val sections =
                    feed?.sections.orEmpty().filter { it.tracks.isNotEmpty() || it.cards.isNotEmpty() }
                if (feed != null && sections.isNotEmpty()) {
                    _homeChips.value = feed.chips
                    _homeContinuation.value = feed.continuation
                    _homeFallback.value = false
                    _homeSections.value = sections
                } else {
                    // Feed unavailable: fall back to the preset searches so the home
                    // screen never goes empty when the network is down.
                    _homeChips.value = emptyList()
                    _homeContinuation.value = null
                    _homeFallback.value = true
                    _homeSections.value = presetHomeSections()
                }
                _homeLoading.value = false
            }
    }

    /** Pages in the next batch of home shelves. */
    fun loadMoreHome() {
        val token = _homeContinuation.value ?: return
        if (_homeMoreLoading.value) return
        scope.launch {
            _homeMoreLoading.value = true
            val more: HomeFeed? =
                withContext(Dispatchers.Default) {
                    catalog.homeMore(token).getOrNull()
                }
            if (more != null && more.sections.isNotEmpty()) {
                _homeSections.value = _homeSections.value + more.sections
                _homeContinuation.value = more.continuation
            } else {
                _homeContinuation.value = null
            }
            _homeMoreLoading.value = false
        }
    }

    /** Opens a shelf card (playlist or album) as the playing queue. */
    fun openHomeCard(card: HomeCard) {
        val browseId = card.browseId ?: return
        scope.launch {
            val tracks =
                withContext(Dispatchers.Default) {
                    catalog.playlistTracks(browseId).getOrNull()
                }
            if (tracks.isNullOrEmpty()) {
                _catalogError.value = "Could not load ${card.title}"
            } else {
                playFromList(tracks, 0)
            }
        }
    }

    fun dispose() {
        searchJob?.cancel()
        homeJob?.cancel()
        scope.cancel()
        player.release()
    }

    private suspend fun presetHomeSections(): List<HomeSection> =
        withContext(Dispatchers.Default) {
            HOME_QUERIES.map { (title, subtitle, query) ->
                val tracks =
                    runCatching { catalog.search(query) }.getOrNull()?.getOrElse { emptyList() } ?: emptyList()
                HomeSection(title = title, subtitle = subtitle, tracks = tracks.take(12), cards = emptyList())
            }.filter { it.tracks.isNotEmpty() }
        }

    private companion object {
        const val ThemeModeKey = "theme.mode"
        const val AccentSyncKey = "theme.accentSync"
        const val PaletteKey = "theme.palette"
        const val SetupDoneKey = "setup.done"
        const val AccountCookieKey = "account.cookie"
        const val AccountVisitorKey = "account.visitorData"
        const val AccountDataSyncKey = "account.dataSyncId"
        const val AccountNameKey = "account.name"
        const val AccountEmailKey = "account.email"
        const val AccountHandleKey = "account.channelHandle"
        const val AccountThumbKey = "account.thumbnail"
        const val AccountLastSyncKey = "account.lastSyncedMs"

        val HOME_QUERIES =
            listOf(
                Triple("Quick picks", "Jump back in where you left off", "top hits"),
                Triple("New releases", "Fresh out this season", "new songs 2025"),
                Triple("Made for you", "Shapes from your listening", "anime openings"),
                Triple("From your library", "Playlists you might like", "lofi hip hop beats"),
                Triple("Listen together", "Crowd favourites right now", "workout mix"),
            )
    }
}
