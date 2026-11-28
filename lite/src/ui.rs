// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! The egui interface: search, results, player bar and the word-synced
//! karaoke lyrics view.

use crate::innertube;
use crate::lyrics::repository;
use crate::model::{LyricsDocument, LyricsSync, Track};
use crate::player::{PlayRequest, PlayerEngine};
use egui::{Color32, Context, FontId, Pos2, Rect, Sense, Vec2};
use std::collections::VecDeque;
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const BG: Color32 = Color32::from_rgb(14, 14, 16);
const PANEL: Color32 = Color32::from_rgb(24, 24, 28);
const TEXT_DIM: Color32 = Color32::from_rgb(140, 140, 146);
const ACCENT: Color32 = Color32::from_rgb(250, 45, 71);
const UNSUNG: Color32 = Color32::from_rgb(120, 120, 126);
const SUNG: Color32 = Color32::from_rgb(255, 255, 255);

const ACTIVE_ROW_HEIGHT: f32 = 42.0;
const INACTIVE_ROW_HEIGHT: f32 = 26.0;
const ROW_GAP: f32 = 14.0;
const SPACE_WIDTH_ACTIVE: f32 = 10.0;
const SPACE_WIDTH_INACTIVE: f32 = 6.0;

const ACTIVE_FONT: FontId = FontId::proportional(30.0);
const INACTIVE_FONT: FontId = FontId::proportional(19.0);

pub struct AppState {
    pub results: Vec<Track>,
    pub queue: Vec<Track>,
    pub queue_index: usize,
    pub current: Option<Track>,
    pub buffering: Option<(u64, u64)>,
    pub status: Option<String>,
    pub lyrics: Option<Arc<LyricsDocument>>,
    pub lyrics_status: String,
    pub volume: f32,
    pub view: View,
    pub searching: bool,
    /// The real YouTube Music home feed (chips + shelves), when loaded.
    pub home: Option<Arc<innertube::HomeFeed>>,
    pub home_loading: bool,
    /// `params` of the selected home chip; `None` is the default feed.
    pub home_chip: Option<String>,
    pub playlist_loading: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Home,
    Results,
    NowPlaying,
}

impl AppState {
    fn new() -> Self {
        AppState {
            results: Vec::new(),
            queue: Vec::new(),
            queue_index: 0,
            current: None,
            buffering: None,
            status: None,
            lyrics: None,
            lyrics_status: String::new(),
            volume: 0.9,
            view: View::Home,
            searching: false,
            home: None,
            home_loading: false,
            home_chip: None,
            playlist_loading: None,
        }
    }
}

enum Msg {
    SearchDone(Vec<Track>),
    SearchFailed(String),
    AudioReady {
        video_id: String,
        bytes: Arc<Vec<u8>>,
        duration_ms: i64,
    },
    DownloadProgress {
        downloaded: u64,
        total: Option<u64>,
    },
    ResolveFailed(String),
    LyricsReady(Option<LyricsDocument>),
    ThumbnailReady {
        url: String,
        image: egui::ColorImage,
    },
    /// Blurred cover art for the lyrics backdrop; `None` when the art could not
    /// be fetched, which just clears the in-flight marker.
    BackdropReady {
        url: String,
        image: Option<egui::ColorImage>,
    },
    HomeReady(Box<innertube::HomeFeed>),
    HomeMore {
        sections: Vec<innertube::HomeSection>,
        continuation: Option<String>,
    },
    HomeFailed(String),
    PlaylistReady {
        title: String,
        tracks: Vec<Track>,
    },
    PlaylistFailed(String),
}

pub struct LiteApp {
    state: Arc<Mutex<AppState>>,
    engine: PlayerEngine,
    rx: std::sync::mpsc::Receiver<Msg>,
    tx: std::sync::mpsc::Sender<Msg>,
    thumbnails: HashMapLite,
    /// Thumbnail URLs with a download already in flight.
    thumb_pending: std::collections::HashSet<String>,
    lyrics_view: LyricsView,
    last_frame: Instant,
    playing_generation: u64,
    search_text: String,
    /// Pre-blurred cover art for the lyrics backdrop, keyed by artwork URL.
    backdrops: HashMapLite,
    /// Backdrop URLs with a blur job already in flight.
    backdrop_pending: std::collections::HashSet<String>,
    /// Insertion order of the backdrop cache, for LRU eviction.
    backdrop_order: VecDeque<String>,
}

// A tiny wrapper to keep `HashMap` imports local and avoid name noise.
struct HashMapLite {
    map: std::collections::HashMap<String, egui::TextureHandle>,
}

impl LiteApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        let (tx, rx) = std::sync::mpsc::channel();
        let mut app = LiteApp {
            state: Arc::new(Mutex::new(AppState::new())),
            engine: PlayerEngine::new(),
            rx,
            tx,
            thumbnails: HashMapLite {
                map: Default::default(),
            },
            thumb_pending: Default::default(),
            lyrics_view: LyricsView::new(),
            last_frame: Instant::now(),
            playing_generation: 0,
            search_text: String::new(),
            backdrops: HashMapLite {
                map: Default::default(),
            },
            backdrop_pending: Default::default(),
            backdrop_order: Default::default(),
        };
        if std::env::args().any(|arg| arg == "--demo") {
            app.start_demo();
        } else {
            // Load the real home feed on startup.
            app.state.lock().unwrap().home_loading = true;
            app.spawn_home(&cc.egui_ctx.clone(), None);
        }
        app
    }

    /// Offline demo: a built-in word-timed document driven by the virtual
    /// clock, so the karaoke view can be exercised without any network.
    fn start_demo(&mut self) {
        let demo_ttml = r#"<?xml version="1.0" encoding="UTF-8"?>
<tt xmlns="http://www.w3.org/ns/ttml" xmlns:ttm="http://www.w3.org/ns/ttml#metadata" xmlns:itunes="http://music.apple.com/TTML">
  <body>
    <div>
      <p begin="00:00.200" end="00:04.000" itunes:key="l1"><span begin="00:00.200" end="00:01.000">Never</span> <span begin="00:01.000" end="00:01.700">gonna</span> <span begin="00:01.700" end="00:02.400">give</span> <span begin="00:02.400" end="00:03.200">you</span> <span begin="00:03.200" end="00:04.000">up</span></p>
      <p begin="00:04.000" end="00:08.000" itunes:key="l2"><span begin="00:04.000" end="00:04.800">Never</span> <span begin="00:04.800" end="00:05.600">gonna</span> <span begin="00:05.600" end="00:06.400">let</span> <span begin="00:06.400" end="00:07.200">you</span> <span begin="00:07.200" end="00:08.000">down</span></p>
      <p begin="00:08.000" end="00:12.000" itunes:key="l3"><span begin="00:08.000" end="00:08.700">Never</span> <span begin="00:08.700" end="00:09.400">gonna</span> <span begin="00:09.400" end="00:10.200">run</span> <span begin="00:10.200" end="00:11.000">around</span> <span begin="00:11.000" end="00:12.000">and</span> <span begin="00:12.000" end="00:12.800">desert</span> <span begin="00:12.800" end="00:13.600">you</span></p>
      <p begin="00:12.000" end="00:16.000" itunes:key="l4"><span begin="00:12.000" end="00:13.000">Karaoke</span> <span begin="00:13.000" end="00:14.000">word</span> <span begin="00:14.000" end="00:15.000">fill</span> <span begin="00:15.000" end="00:16.000">demo</span></p>
      <p begin="00:16.000" end="00:20.000" itunes:key="l5"><span begin="00:16.000" end="00:17.200">Click</span> <span begin="00:17.200" end="00:18.400">a</span> <span begin="00:18.400" end="00:19.600">line</span> <span begin="00:19.600" end="00:20.000">to</span> <span begin="00:20.000" end="00:20.800">seek</span></p>
      <p begin="00:20.000" end="00:26.000" itunes:key="l6"><span begin="00:20.000" end="00:21.600">LunarTune</span> <span begin="00:21.600" end="00:23.200">Lite</span> <span begin="00:23.200" end="00:26.000">streams</span> <span begin="00:26.000" end="00:28.000">from</span> <span begin="00:28.000" end="00:30.000">YouTube</span></p>
      <p begin="00:26.000" end="00:32.000" itunes:key="l7"><span begin="00:26.000" end="00:28.000">Word-synced</span> <span begin="00:28.000" end="00:30.000">lyrics</span> <span begin="00:30.000" end="00:32.000">on</span> <span begin="00:32.000" end="00:34.000">one</span> <span begin="00:34.000" end="00:36.000">gigabyte</span> <span begin="00:36.000" end="00:38.000">of</span> <span begin="00:38.000" end="00:40.000">RAM</span></p>
    </div>
  </body>
</tt>"#;
        let document = crate::lyrics::word_timing::decode(demo_ttml, "Demo");
        let track = Track {
            id: "demo".to_string(),
            title: "Karaoke Demo (offline)".to_string(),
            artist: "LunarTune Lite".to_string(),
            album: None,
            duration_seconds: 42,
            thumbnail_url: None,
        };
        {
            let mut state = self.state.lock().unwrap();
            state.current = Some(track);
            state.view = View::NowPlaying;
            state.lyrics = document.map(Arc::new);
            state.lyrics_status = "Demo lyrics via built-in TTML".to_string();
            state.buffering = None;
        }
        self.engine.play(crate::player::PlayRequest {
            audio: std::sync::Arc::new(Vec::new()),
            duration_ms: 42_000,
            start_ms: 0,
        });
    }

    fn spawn_search(&mut self, ctx: &Context, query: String) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || match innertube::search(&query) {
            Ok(tracks) => {
                let _ = tx.send(Msg::SearchDone(tracks));
            }
            Err(error) => {
                let _ = tx.send(Msg::SearchFailed(error));
            }
        });
        ctx.request_repaint();
    }

    fn spawn_thumbnails(&mut self, ctx: &Context, urls: Vec<String>) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let client = crate::net::blocking_client();
            for url in urls.into_iter().take(24) {
                if let Ok(response) = client.get(&url).send() {
                    if let Ok(bytes) = response.bytes() {
                        if let Ok(image) = image::load_from_memory(&bytes) {
                            let rgba = image
                                .resize_exact(96, 96, image::imageops::FilterType::Triangle)
                                .to_rgba8();
                            let color_image =
                                egui::ColorImage::from_rgba_unmultiplied([96, 96], rgba.as_raw());
                            let _ = tx.send(Msg::ThumbnailReady {
                                url,
                                image: color_image,
                            });
                        }
                    }
                }
            }
            ctx.request_repaint();
        });
    }

    fn spawn_play(&mut self, ctx: &Context, track: Track, generation: u64) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let resolved = match innertube::resolve_stream(&track.id) {
                Ok(resolved) => resolved,
                Err(error) => {
                    let _ = tx.send(Msg::ResolveFailed(error));
                    ctx.request_repaint();
                    return;
                }
            };

            let duration_ms = if track.duration_seconds > 0 {
                track.duration_seconds * 1000
            } else {
                resolved.duration_ms
            };

            let client = crate::net::blocking_client();
            let mut response = match client
                .get(&resolved.url)
                .header("User-Agent", &resolved.user_agent)
                .send()
            {
                Ok(response) => response,
                Err(error) => {
                    let _ = tx.send(Msg::ResolveFailed(format!("download failed: {error}")));
                    ctx.request_repaint();
                    return;
                }
            };

            let total = response.content_length();
            let mut bytes: Vec<u8> = Vec::new();
            let mut buffer = [0u8; 64 * 1024];
            let mut last_report = 0u64;
            loop {
                match response.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => {
                        bytes.extend_from_slice(&buffer[..count]);
                        if bytes.len() as u64 - last_report > 256 * 1024 {
                            last_report = bytes.len() as u64;
                            let _ = tx.send(Msg::DownloadProgress {
                                downloaded: bytes.len() as u64,
                                total,
                            });
                        }
                    }
                    Err(error) => {
                        let _ = tx.send(Msg::ResolveFailed(format!("download failed: {error}")));
                        ctx.request_repaint();
                        return;
                    }
                }
            }

            if generation != crate::current_generation() {
                return;
            }
            let _ = tx.send(Msg::AudioReady {
                video_id: track.id.clone(),
                bytes: Arc::new(bytes),
                duration_ms,
            });
            ctx.request_repaint();
        });
    }

    fn spawn_lyrics(&mut self, ctx: &Context, track: Track) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let document = repository::load(&track);
            let _ = tx.send(Msg::LyricsReady(document));
            ctx.request_repaint();
        });
    }

    /// Prewarms the blurred backdrop for a track: fetch the cover, decode it
    /// down to 384 px, blur once on this thread and hand the pixels back. The
    /// lyrics page itself never blurs live; when the track changes it just
    /// swaps the artwork behind the blur layer.
    fn spawn_backdrop(&mut self, ctx: &Context, url: String) {
        if self.backdrops.map.contains_key(&url) || self.backdrop_pending.contains(&url) {
            return;
        }
        self.backdrop_pending.insert(url.clone());
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let blurred = (|| -> Option<egui::ColorImage> {
                let client = crate::net::blocking_client();
                let bytes = client
                    .get(&url)
                    .send()
                    .ok()
                    .and_then(|response| response.bytes().ok())?
                    .to_vec();
                let image = image::load_from_memory(&bytes).ok()?;
                let mut rgba = image.thumbnail(384, 384).to_rgba8();
                blur_rgba(&mut rgba, 32);
                Some(egui::ColorImage::from_rgba_unmultiplied(
                    [rgba.width() as usize, rgba.height() as usize],
                    rgba.as_raw(),
                ))
            })();
            let _ = tx.send(Msg::BackdropReady {
                url,
                image: blurred,
            });
            ctx.request_repaint();
        });
    }

    fn spawn_home(&mut self, ctx: &Context, params: Option<String>) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || match innertube::home(params.as_deref()) {
            Ok(feed) => {
                let _ = tx.send(Msg::HomeReady(Box::new(feed)));
            }
            Err(error) => {
                let _ = tx.send(Msg::HomeFailed(error));
            }
        });
        ctx.request_repaint();
    }

    fn spawn_home_more(&mut self, ctx: &Context, continuation: String) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            match innertube::home_continuation(&continuation) {
                Ok((sections, next)) => {
                    let _ = tx.send(Msg::HomeMore { sections, continuation: next });
                }
                Err(error) => {
                    let _ = tx.send(Msg::HomeFailed(error));
                }
            }
            ctx.request_repaint();
        });
    }

    fn spawn_playlist(&mut self, ctx: &Context, title: String, browse_id: String) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            match innertube::playlist_tracks(&browse_id) {
                Ok(tracks) => {
                    let _ = tx.send(Msg::PlaylistReady { title, tracks });
                }
                Err(error) => {
                    let _ = tx.send(Msg::PlaylistFailed(error));
                }
            }
            ctx.request_repaint();
        });
    }

    /// Kick off downloads for thumbnails that are neither cached nor in flight.
    fn spawn_missing_thumbnails(&mut self, ctx: &Context, urls: impl Iterator<Item = String>) {
        let urls: Vec<String> = urls
            .filter(|url| {
                !self.thumbnails.map.contains_key(url) && !self.thumb_pending.contains(url)
            })
            .take(24)
            .collect();
        if urls.is_empty() {
            return;
        }
        for url in &urls {
            self.thumb_pending.insert(url.clone());
        }
        self.spawn_thumbnails(ctx, urls);
    }

    fn play_track(&mut self, ctx: &Context, track: &Track, queue: Vec<Track>, index: usize) {
        self.engine.stop();
        self.playing_generation += 1;
        crate::set_generation(self.playing_generation);
        {
            let mut state = self.state.lock().unwrap();
            state.current = Some(track.clone());
            state.queue = queue;
            state.queue_index = index;
            state.view = View::NowPlaying;
            state.buffering = Some((0, 0));
            state.lyrics = None;
            state.lyrics_status = "Loading lyrics…".to_string();
            state.status = None;
        }
        self.lyrics_view.reset();
        self.spawn_play(ctx, track.clone(), self.playing_generation);
        self.spawn_lyrics(ctx, track.clone());
        if let Some(url) = track.thumbnail_url.clone() {
            self.spawn_backdrop(ctx, url);
        }
    }

    fn submit_search(&mut self, ctx: &Context) {
        let query = self.search_text.trim().to_string();
        if query.is_empty() {
            return;
        }
        {
            let mut state = self.state.lock().unwrap();
            state.searching = true;
            state.status = None;
            state.results.clear();
        }
        self.spawn_search(ctx, query);
    }

    fn handle_messages(&mut self, ctx: &Context) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                Msg::SearchDone(tracks) => {
                    let mut state = self.state.lock().unwrap();
                    state.searching = false;
                    state.results = tracks.into_iter().take(25).collect();
                    if !state.results.is_empty() {
                        state.view = View::Results;
                    }
                    if state.results.is_empty() {
                        state.status = Some("No results found.".to_string());
                    } else {
                        state.status = None;
                    }
                }
                Msg::SearchFailed(error) => {
                    let mut state = self.state.lock().unwrap();
                    state.searching = false;
                    state.status = Some(format!("Search failed: {error}"));
                }
                Msg::AudioReady {
                    video_id,
                    bytes,
                    duration_ms,
                } => {
                    let is_current = {
                        let state = self.state.lock().unwrap();
                        state
                            .current
                            .as_ref()
                            .map(|t| t.id == video_id)
                            .unwrap_or(false)
                    };
                    if is_current {
                        {
                            let mut state = self.state.lock().unwrap();
                            state.buffering = None;
                        }
                        let duration = if duration_ms > 0 {
                            duration_ms as u64
                        } else {
                            (bytes.len() as u64 / 16000).max(1) // rough AAC estimate
                        };
                        let volume = self.state.lock().unwrap().volume;
                        self.engine.play(PlayRequest {
                            audio: bytes,
                            duration_ms: duration,
                            start_ms: 0,
                        });
                        self.engine.set_volume(volume);
                    }
                }
                Msg::DownloadProgress { downloaded, total } => {
                    let mut state = self.state.lock().unwrap();
                    state.buffering = Some((downloaded, total.unwrap_or(0)));
                }
                Msg::ResolveFailed(error) => {
                    let mut state = self.state.lock().unwrap();
                    state.buffering = None;
                    state.status = Some(error);
                }
                Msg::LyricsReady(document) => {
                    let mut state = self.state.lock().unwrap();
                    match document {
                        Some(doc) => {
                            state.lyrics_status = format!("Lyrics via {}", doc.source);
                            state.lyrics = Some(Arc::new(doc));
                        }
                        None => {
                            state.lyrics = None;
                            state.lyrics_status = "No synced lyrics found.".to_string();
                        }
                    }
                }
                Msg::ThumbnailReady { url, image } => {
                    self.thumb_pending.remove(&url);
                    let texture = ctx.load_texture(
                        format!("thumb-{}", url.len()),
                        image,
                        egui::TextureOptions::LINEAR,
                    );
                    self.thumbnails.map.insert(url, texture);
                }
                Msg::BackdropReady { url, image } => {
                    self.backdrop_pending.remove(&url);
                    if let Some(image) = image {
                        let texture = ctx.load_texture(
                            format!("backdrop-{}", url.len()),
                            image,
                            egui::TextureOptions::LINEAR,
                        );
                        self.backdrops.map.insert(url.clone(), texture);
                        self.backdrop_order.push_back(url);
                        // Keep the cache tiny: oldest backdrops drop off the end.
                        while self.backdrop_order.len() > 8 {
                            if let Some(oldest) = self.backdrop_order.pop_front() {
                                self.backdrops.map.remove(&oldest);
                            }
                        }
                    }
                }
                Msg::HomeReady(feed) => {
                    let mut state = self.state.lock().unwrap();
                    state.home_loading = false;
                    state.home = Some(Arc::new(*feed));
                }
                Msg::HomeMore { sections, continuation } => {
                    let mut state = self.state.lock().unwrap();
                    state.home_loading = false;
                    if let Some(home) = &mut state.home {
                        let mut owned = (**home).clone();
                        owned.sections.extend(sections);
                        owned.continuation = continuation;
                        *home = Arc::new(owned);
                    }
                }
                Msg::HomeFailed(error) => {
                    let mut state = self.state.lock().unwrap();
                    state.home_loading = false;
                    state.status = Some(format!("Home feed failed: {error}"));
                }
                Msg::PlaylistReady { title, tracks } => {
                    let mut state = self.state.lock().unwrap();
                    state.playlist_loading = None;
                    state.searching = false;
                    state.results = tracks.into_iter().take(50).collect();
                    state.view = View::Results;
                    state.status = Some(format!("Loaded \"{title}\" - pick a song"));
                }
                Msg::PlaylistFailed(error) => {
                    let mut state = self.state.lock().unwrap();
                    state.playlist_loading = None;
                    state.status = Some(format!("Could not load list: {error}"));
                }
            }
        }
    }
}

impl eframe::App for LiteApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let delta = self.last_frame.elapsed().as_secs_f64();
        self.last_frame = Instant::now();
        self.engine.tick_virtual(delta);
        self.handle_messages(ctx);

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            let mut state = self.state.lock().unwrap();
            state.view = if state.results.is_empty() {
                View::Home
            } else {
                View::Results
            };
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Space)) {
            if self.engine.is_paused() {
                self.engine.resume();
            } else {
                self.engine.pause();
            }
        }

        self.draw(ctx);

        // Auto-advance when the current track finished.
        let next_track = {
            let state = self.state.lock().unwrap();
            if let Some(current) = &state.current {
                if state.buffering.is_none()
                    && self.engine.is_empty()
                    && !self.engine.is_paused()
                {
                    let position = self.engine.position_ms();
                    let duration = if current.duration_seconds > 0 {
                        (current.duration_seconds * 1000) as u64
                    } else {
                        self.engine.duration_ms
                    };
                    if duration > 0 && position + 1500 >= duration {
                        let next_index = state.queue_index + 1;
                        if next_index < state.queue.len() {
                            Some(state.queue[next_index].clone())
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            }
        };
        if let Some(next) = next_track {
            let (queue, index) = {
                let state = self.state.lock().unwrap();
                (state.queue.clone(), state.queue_index + 1)
            };
            self.play_track(ctx, &next, queue, index);
        }

        if self.engine.is_playing() {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
    }
}

impl LiteApp {
    fn draw(&mut self, ctx: &Context) {
        // A music desk: playlist sidebar, page content, the up-next queue and a
        // full player bar along the bottom.
        egui::TopBottomPanel::bottom("player_bar")
            .frame(egui::Frame::default().fill(PANEL).inner_margin(egui::Margin::symmetric(18, 10)))
            .show(ctx, |ui| self.draw_player_contents(ui));

        egui::SidePanel::left("navigation")
            .exact_width(224.0)
            .frame(egui::Frame::default().fill(Color32::from_rgb(20, 19, 23)).inner_margin(egui::Margin::symmetric(12, 12)))
            .show(ctx, |ui| self.draw_navigation(ui));

        if ctx.content_rect().width() >= 900.0 {
            egui::SidePanel::right("listening_room")
                .exact_width(250.0)
                .resizable(true)
                .frame(egui::Frame::default().fill(Color32::from_rgb(20, 19, 23)).inner_margin(egui::Margin::symmetric(12, 12)))
                .show(ctx, |ui| self.draw_listening_room(ui));
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(BG).inner_margin(egui::Margin::symmetric(18, 12)))
            .show(ctx, |ui| {
                self.draw_top_bar(ui);
                ui.add_space(8.0);
                let view = self.state.lock().unwrap().view;
                match view {
                    View::Home => self.draw_home(ui),
                    View::Results => self.draw_results(ui),
                    View::NowPlaying => self.draw_now_playing(ui),
                }
            });
    }

    fn draw_navigation(&mut self, ui: &mut egui::Ui) {
        // Brand + wordmark.
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("☾").color(ACCENT).size(24.0).strong());
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("LunarTune").color(Color32::WHITE).size(16.0).strong());
                ui.label(egui::RichText::new("L I T E   ·   IN ORBIT").color(TEXT_DIM).size(8.0));
            });
        });
        ui.add_space(14.0);

        // The search box lives in the sidebar, a hand's reach from the playlists.
        let search_response = ui.add(
            egui::TextEdit::singleline(&mut self.search_text)
                .hint_text("Search songs…")
                .desired_width(ui.available_width()),
        );
        if search_response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.submit_search(ui.ctx());
        }

        ui.add_space(14.0);
        ui.label(egui::RichText::new("YOUR SPACE").color(TEXT_DIM).size(10.0).strong());
        ui.add_space(6.0);
        let mut picked = None;
        let current_view = self.state.lock().unwrap().view;
        for (view, label, glyph) in [(View::Home, "Home feed", "⌂"), (View::Results, "Search & explore", "⌕"), (View::NowPlaying, "Lyrics room", "♫")] {
            let selected = current_view == view;
            let text = egui::RichText::new(format!("{glyph}   {label}"))
                .color(if selected { Color32::WHITE } else { TEXT_DIM }).size(13.0);
            if ui.add(egui::Button::new(text).fill(if selected { Color32::from_rgb(59, 35, 49) } else { Color32::TRANSPARENT }).corner_radius(10.0).min_size(Vec2::new(ui.available_width(), 34.0))).clicked() {
                picked = Some(view);
            }
        }
        if let Some(view) = picked { self.state.lock().unwrap().view = view; }

        // Playlist entries straight from the home feed, listed like a shelf of
        // mixtapes: small cover on the left, title next to it, click to open.
        ui.add_space(14.0);
        ui.label(egui::RichText::new("PLAYLISTS").color(TEXT_DIM).size(10.0).strong());
        ui.add_space(6.0);
        let feed = self.state.lock().unwrap().home.clone();
        let entries: Vec<(String, String, Option<String>)> = feed
            .iter()
            .flat_map(|feed| feed.sections.iter())
            .flat_map(|section| section.items.iter())
            .filter_map(|item| {
                item.browse_id
                    .as_ref()
                    .map(|id| (item.title.clone(), id.clone(), item.thumbnail_url.clone()))
            })
            .take(10)
            .collect();
        let mut entry_clicked: Option<(String, String)> = None;
        egui::ScrollArea::vertical()
            .id_salt("sidebar-playlists")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (title, browse_id, thumbnail) in &entries {
                    let shortened: String = if title.chars().count() > 22 {
                        let cut: String = title.chars().take(21).collect();
                        format!("{cut}…")
                    } else {
                        title.clone()
                    };
                    let row = egui::Frame::default()
                        .fill(Color32::TRANSPARENT)
                        .corner_radius(8.0)
                        .inner_margin(egui::Margin::symmetric(4, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (rect, _) =
                                    ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                                match thumbnail
                                    .as_ref()
                                    .and_then(|url| self.thumbnails.map.get(url))
                                {
                                    Some(texture) => {
                                        ui.painter().image(
                                            texture.id(),
                                            rect,
                                            egui::Rect::from_min_max(
                                                Pos2::ZERO,
                                                Pos2::new(1.0, 1.0),
                                            ),
                                            Color32::WHITE,
                                        );
                                    }
                                    None => {
                                        ui.painter().rect_filled(
                                            rect,
                                            4.0,
                                            Color32::from_rgb(56, 38, 53),
                                        );
                                    }
                                }
                                ui.label(
                                    egui::RichText::new(shortened)
                                        .color(Color32::from_rgb(220, 214, 224))
                                        .size(11.0),
                                );
                            });
                        })
                        .response
                        .interact(Sense::click());
                    if row.clicked() {
                        entry_clicked = Some((title.clone(), browse_id.clone()));
                    }
                    row.on_hover_cursor(egui::CursorIcon::PointingHand);
                }
                if entries.is_empty() {
                    ui.label(
                        egui::RichText::new("Playlists appear once the home feed loads.")
                            .color(TEXT_DIM)
                            .size(10.0),
                    );
                }
            });
        if let Some((title, browse_id)) = entry_clicked {
            self.state.lock().unwrap().playlist_loading = Some(title.clone());
            self.spawn_playlist(ui.ctx(), title, browse_id);
        }

        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.label(egui::RichText::new("✦  Lightweight, full of feeling").color(TEXT_DIM).size(9.0));
        });
    }

    fn draw_listening_room(&mut self, ui: &mut egui::Ui) {
        let (current, queue, queue_index, buffering) = {
            let state = self.state.lock().unwrap();
            (state.current.clone(), state.queue.clone(), state.queue_index, state.buffering.is_some())
        };
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Up next").color(Color32::WHITE).size(14.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new(format!("{} songs", queue.len())).color(TEXT_DIM).size(10.0));
            });
        });
        ui.add_space(10.0);
        if let Some(track) = current {
            let art_edge = (ui.available_width() - 8.0).min(140.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(art_edge), Sense::hover());
            let art = track
                .thumbnail_url
                .as_ref()
                .and_then(|url| self.thumbnails.map.get(url));
            if let Some(texture) = art {
                ui.painter().image(texture.id(), rect, egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            } else {
                ui.painter().rect_filled(rect, 12.0, Color32::from_rgb(56, 38, 53));
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "☾", FontId::proportional(34.0), ACCENT);
            }
            ui.add_space(10.0);
            ui.label(egui::RichText::new(&track.title).color(Color32::WHITE).size(14.0).strong());
            ui.label(egui::RichText::new(&track.artist).color(TEXT_DIM).size(11.0));
            ui.add_space(6.0);
            if buffering {
                ui.label(egui::RichText::new("◌  Finding your stream…").color(ACCENT).size(10.0));
            }
            ui.add_space(6.0);
            ui.separator();
        } else {
            ui.add_space(24.0);
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new("✦").color(ACCENT).size(28.0));
                ui.label(egui::RichText::new("Your next orbit starts here").color(Color32::WHITE).size(13.0).strong());
                ui.label(egui::RichText::new("Play a song to build your queue.").color(TEXT_DIM).size(10.0));
            });
            ui.add_space(20.0);
        }
        // The queue rows double as remote controls: click one to jump straight
        // to that song, with its cover riding along like a thumbnail list.
        let mut jump: Option<usize> = None;
        egui::ScrollArea::vertical()
            .id_salt("queue-list")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (index, track) in queue.iter().enumerate().skip(queue_index.saturating_add(1)) {
                    let next_up = index == queue_index + 1;
                    let row = egui::Frame::default()
                        .fill(if next_up { Color32::from_rgb(43, 30, 38) } else { Color32::TRANSPARENT })
                        .corner_radius(8.0)
                        .inner_margin(egui::Margin::symmetric(6, 7))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (rect, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                                if let Some(url) = &track.thumbnail_url {
                                    if let Some(texture) = self.thumbnails.map.get(url) {
                                        ui.painter().image(
                                            texture.id(),
                                            rect,
                                            egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                            Color32::WHITE,
                                        );
                                    } else {
                                        ui.painter().rect_filled(rect, 4.0, Color32::from_gray(40));
                                    }
                                } else {
                                    ui.painter().rect_filled(rect, 4.0, Color32::from_gray(40));
                                }
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(&track.title).color(Color32::from_rgb(235, 231, 236)).size(11.0).strong());
                                    ui.label(egui::RichText::new(&track.artist).color(TEXT_DIM).size(9.0));
                                });
                            });
                        })
                        .response
                        .interact(Sense::click());
                    if row.clicked() {
                        jump = Some(index);
                    }
                    row.on_hover_cursor(egui::CursorIcon::PointingHand);
                }
                if queue.is_empty() {
                    ui.label(egui::RichText::new("Search or choose a mix from Home.").color(TEXT_DIM).size(10.0));
                }
            });
        if let Some(index) = jump {
            if let Some(track) = queue.get(index).cloned() {
                self.play_track(ui.ctx(), &track, queue, index);
            }
        }
    }

    fn draw_top_bar(&mut self, ui: &mut egui::Ui) {
        let (view, status, searching, has_results) = {
            let state = self.state.lock().unwrap();
            (state.view, state.status.clone(), state.searching, !state.results.is_empty())
        };
        let title = match view {
            View::Home => "Home",
            View::Results if has_results => "Search results",
            View::Results => "Find a song",
            View::NowPlaying => "Now playing",
        };
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(title).color(Color32::WHITE).size(17.0).strong());
            ui.add_space(10.0);
            ui.label(egui::RichText::new("LunarTune Lite").color(TEXT_DIM).size(10.0));
            if searching {
                ui.spinner();
                ui.label(egui::RichText::new("Searching…").color(TEXT_DIM).size(11.0));
            }
        });
        if let Some(status) = status {
            ui.label(egui::RichText::new(status).color(Color32::LIGHT_RED).size(12.0));
        }
    }

    /// The real YouTube Music home feed: category chips and shelf rows
    /// browsed from FEmusic_home, like the Kotlin app's home screen.
    fn draw_home(&mut self, ui: &mut egui::Ui) {
        let (home, home_loading, home_chip, playlist_loading) = {
            let state = self.state.lock().unwrap();
            (
                state.home.clone(),
                state.home_loading,
                state.home_chip.clone(),
                state.playlist_loading.clone(),
            )
        };

        let feed = match home {
            Some(feed) => feed,
            None => {
                ui.vertical_centered(|ui| {
                    ui.add_space(ui.available_height() * 0.35);
                    if home_loading {
                        ui.spinner();
                        ui.label(
                            egui::RichText::new("Loading the YouTube Music home feed…")
                                .color(TEXT_DIM)
                                .size(14.0),
                        );
                    } else {
                        ui.label(
                            egui::RichText::new("Home feed unavailable.")
                                .color(TEXT_DIM)
                                .size(14.0),
                        );
                        if ui.button("Retry").clicked() {
                            self.state.lock().unwrap().home_loading = true;
                            self.spawn_home(ui.ctx(), None);
                        }
                    }
                });
                return;
            }
        };

        // (chip params) for the chip that was clicked this frame, if any.
        let mut chip_clicked: Option<Option<String>> = None;
        // (section index, item index) of the card clicked this frame.
        let mut card_clicked: Option<(usize, usize)> = None;
        let mut more_clicked = false;

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(6.0);

                // Category chips from the feed's chip cloud.
                ui.horizontal(|ui| {
                    for chip in &feed.chips {
                        let selected = chip.params == home_chip;
                        let text = egui::RichText::new(format!("{}  ", &chip.title))
                            .color(if selected {
                                Color32::WHITE
                            } else {
                                TEXT_DIM
                            })
                            .size(13.0);
                        let button = egui::Button::new(text)
                            .fill(if selected {
                                Color32::from_rgb(64, 20, 24)
                            } else {
                                PANEL
                            })
                            .corner_radius(10.0);
                        if ui.add(button).clicked() {
                            chip_clicked = Some(chip.params.clone());
                        }
                    }
                });
                ui.add_space(8.0);

                if home_loading {
                    ui.spinner();
                    ui.label(egui::RichText::new("Updating…").color(TEXT_DIM).size(12.0));
                }

                // Shelf rows: each section is a horizontal card carousel.
                for (section_index, section) in feed.sections.iter().enumerate() {
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new(&section.title)
                            .color(Color32::WHITE)
                            .strong()
                            .size(16.0),
                    );
                    if let Some(strapline) = &section.strapline {
                        ui.label(egui::RichText::new(strapline).color(TEXT_DIM).size(11.0));
                    }
                    ui.add_space(6.0);

                    egui::ScrollArea::horizontal()
                        .id_salt(format!("home-section-{section_index}"))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for (item_index, item) in section.items.iter().enumerate() {
                                    let card = egui::Frame::default()
                                        .fill(PANEL)
                                        .corner_radius(8.0)
                                        .inner_margin(egui::Margin::symmetric(8, 8))
                                        .outer_margin(2.0);
                                    let response = card
                                        .show(ui, |ui| {
                                            ui.set_min_width(140.0);
                                            ui.set_max_width(140.0);
                                            let (rect, _) = ui.allocate_exact_size(
                                                Vec2::new(116.0, 116.0),
                                                Sense::hover(),
                                            );
                                            if let Some(url) = &item.thumbnail_url {
                                                if let Some(texture) =
                                                    self.thumbnails.map.get(url)
                                                {
                                                    ui.painter().image(
                                                        texture.id(),
                                                        rect,
                                                        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
                                                        Color32::WHITE,
                                                    );
                                                } else {
                                                    ui.painter()
                                                        .rect_filled(rect, 8.0, Color32::from_gray(40));
                                                }
                                            } else {
                                                ui.painter()
                                                    .rect_filled(rect, 8.0, Color32::from_gray(40));
                                            }
                                            ui.add_space(6.0);
                                            ui.label(
                                                egui::RichText::new(&item.title)
                                                    .color(Color32::WHITE)
                                                    .size(12.0)
                                                    .strong(),
                                            );
                                            ui.label(
                                                egui::RichText::new(
                                                    format!("{}\n", &item.subtitle),
                                                )
                                                .color(TEXT_DIM)
                                                .size(10.0),
                                            );
                                            if item.browse_id.is_some() {
                                                ui.label(
                                                    egui::RichText::new("list \u{25b6}")
                                                        .color(ACCENT)
                                                        .size(10.0),
                                                );
                                            }
                                        })
                                        .response
                                        .interact(Sense::click());
                                    if response.clicked() {
                                        card_clicked = Some((section_index, item_index));
                                    }
                                    response.on_hover_cursor(egui::CursorIcon::PointingHand);
                                }
                            });
                        });
                }

                if feed.continuation.is_some() {
                    ui.add_space(12.0);
                    if ui.button("Load more").clicked() {
                        more_clicked = true;
                    }
                }
                if let Some(title) = playlist_loading {
                    ui.spinner();
                    ui.label(
                        egui::RichText::new(format!("Loading \"{title}\"…"))
                            .color(TEXT_DIM)
                            .size(12.0),
                    );
                }
                ui.add_space(12.0);
            });

        // Act on clicks after the layout is done.
        if let Some(params) = chip_clicked {
            {
                let mut state = self.state.lock().unwrap();
                state.home_chip = params.clone();
                state.home_loading = true;
            }
            self.spawn_home(ui.ctx(), params);
        }
        if more_clicked {
            if let Some(continuation) = feed.continuation.clone() {
                self.state.lock().unwrap().home_loading = true;
                self.spawn_home_more(ui.ctx(), continuation);
            }
        }
        if let Some((section_index, item_index)) = card_clicked {
            let item = &feed.sections[section_index].items[item_index];
            if let Some(track) = &item.track {
                // Queue every song in the shelf, starting from the card.
                let queue: Vec<Track> = feed.sections[section_index]
                    .items
                    .iter()
                    .filter_map(|it| it.track.clone())
                    .collect();
                let index = queue
                    .iter()
                    .position(|t| t.id == track.id)
                    .unwrap_or(0);
                self.play_track(ui.ctx(), track, queue, index);
            } else if let Some(browse_id) = &item.browse_id {
                self.state.lock().unwrap().playlist_loading = Some(item.title.clone());
                self.spawn_playlist(ui.ctx(), item.title.clone(), browse_id.clone());
            }
        }

        // Fetch missing card thumbnails.
        let urls = feed
            .sections
            .iter()
            .flat_map(|section| section.items.iter())
            .filter_map(|item| item.thumbnail_url.clone());
        self.spawn_missing_thumbnails(ui.ctx(), urls);
    }

    fn draw_results(&mut self, ui: &mut egui::Ui) {
        let results = self.state.lock().unwrap().results.clone();
        if results.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * 0.3);
                ui.label(egui::RichText::new("Search for a song to start").color(TEXT_DIM).size(18.0));
                ui.label(
                    egui::RichText::new(
                        "Word-synced karaoke lyrics from the full provider chain.\nBuilt to run comfortably on 1 GB RAM machines.",
                    )
                    .color(TEXT_DIM)
                    .size(13.0),
                );
            });
            return;
        }

        let current_id = self
            .state
            .lock()
            .unwrap()
            .current
            .as_ref()
            .map(|track| track.id.clone());
        let mut clicked: Option<usize> = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(
            ui,
            |ui| {
                for (index, track) in results.iter().enumerate() {
                    let is_current = current_id.as_deref() == Some(track.id.as_str());
                    // Chart-style rows: rank, cover, title, artist and duration;
                    // the whole row is one big click target.
                    let row = egui::Frame::default()
                        .fill(if is_current {
                            Color32::from_rgb(43, 30, 38)
                        } else {
                            Color32::TRANSPARENT
                        })
                        .corner_radius(8.0)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .outer_margin(1.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if is_current {
                                    ui.label(
                                        egui::RichText::new("  ▶")
                                            .color(ACCENT)
                                            .size(12.0)
                                            .strong(),
                                    );
                                } else {
                                    ui.label(
                                        egui::RichText::new(format!("{:>3}", index + 1))
                                            .color(TEXT_DIM)
                                            .size(12.0),
                                    );
                                }
                                ui.add_space(6.0);
                                let (rect, _) =
                                    ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                                if let Some(url) = &track.thumbnail_url {
                                    if let Some(texture) = self.thumbnails.map.get(url) {
                                        ui.painter().image(
                                            texture.id(),
                                            rect,
                                            egui::Rect::from_min_max(
                                                Pos2::ZERO,
                                                Pos2::new(1.0, 1.0),
                                            ),
                                            Color32::WHITE,
                                        );
                                    } else {
                                        ui.painter().rect_filled(rect, 6.0, Color32::from_gray(40));
                                    }
                                } else {
                                    ui.painter().rect_filled(rect, 6.0, Color32::from_gray(40));
                                }
                                ui.add_space(4.0);
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(&track.title)
                                            .color(Color32::WHITE)
                                            .strong()
                                            .size(14.0),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{}  •  {}",
                                            track.artist,
                                            format_clock((track.duration_seconds.max(0) * 1000) as u64)
                                        ))
                                        .color(TEXT_DIM)
                                        .size(11.0),
                                    );
                                });
                            });
                        })
                        .response
                        .interact(Sense::click());
                    if row.clicked() {
                        clicked = Some(index);
                    }
                    row.on_hover_cursor(egui::CursorIcon::PointingHand);
                }
            },
        );
        if let Some(index) = clicked {
            let queue = results.clone();
            self.play_track(ui.ctx(), &results[index], queue, index);
        }

        // Fetch missing thumbnails for the current result page.
        let urls = results.iter().filter_map(|t| t.thumbnail_url.clone());
        self.spawn_missing_thumbnails(ui.ctx(), urls);
    }

    fn draw_now_playing(&mut self, ui: &mut egui::Ui) {
        let (current, lyrics, lyrics_status, buffering) = {
            let state = self.state.lock().unwrap();
            (
                state.current.clone(),
                state.lyrics.clone(),
                state.lyrics_status.clone(),
                state.buffering,
            )
        };
        let track = match current {
            Some(track) => track,
            None => return,
        };

        // Pre-blurred album art behind a dark scrim: the lyrics page background.
        // The bitmap was blurred once on a worker thread when playback started,
        // so this only paints the cached texture — never a live blur. The fill is
        // the region between the top bar and the player bar (the panels were
        // already reserved out of `ui.available_rect()`, unlike max_rect).
        let backdrop = track
            .thumbnail_url
            .as_ref()
            .and_then(|url| self.backdrops.map.get(url).cloned());
        let page = ui.available_rect_before_wrap();
        if let Some(texture) = backdrop {
            let uv = crop_uv(page, texture.size_vec2());
            ui.painter()
                .image(texture.id(), page, uv, Color32::WHITE);
            ui.painter()
                .rect_filled(page, 0.0, Color32::from_black_alpha(133));
        }

        // Art + metadata column docked to the left.
        egui::SidePanel::left("now_playing_art")
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(8, 8)))
            .exact_width(240.0)
            .resizable(false)
            .show_inside(ui, |ui| {
                let art = track
                    .thumbnail_url
                    .as_ref()
                    .and_then(|url| self.thumbnails.map.get(url).cloned());
                if let Some(texture) = art {
                    ui.image(egui::load::SizedTexture::new(texture.id(), Vec2::new(216.0, 216.0)));
                } else {
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(216.0, 216.0), Sense::hover());
                    ui.painter().rect_filled(rect, 12.0, Color32::from_gray(32));
                }
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new(&track.title)
                        .color(Color32::WHITE)
                        .strong()
                        .size(18.0),
                );
                ui.label(egui::RichText::new(&track.artist).color(TEXT_DIM).size(13.0));
                ui.label(egui::RichText::new(lyrics_status).color(TEXT_DIM).size(11.0));
            });

        match buffering {
            Some((downloaded, total)) if total == 0 || downloaded < total => {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.spinner();
                    ui.label(
                        egui::RichText::new(format!(
                            "Buffering audio… {} MB",
                            downloaded / (1024 * 1024)
                        ))
                        .color(TEXT_DIM)
                        .size(12.0),
                    );
                });
            }
            _ => {
                let position = self.engine.position_ms();
                let duration = if track.duration_seconds > 0 {
                    (track.duration_seconds * 1000) as u64
                } else {
                    self.engine.duration_ms
                };
                if let Some(seek) = self.lyrics_view.show(ui, lyrics, position, duration) {
                    self.engine.seek(seek);
                }
            }
        }
    }

    fn draw_player_contents(&mut self, ui: &mut egui::Ui) {
        let (current, volume_state, queue_len) = {
            let state = self.state.lock().unwrap();
            (state.current.clone(), state.volume, state.queue.len())
        };
        let duration = match &current {
            Some(track) if track.duration_seconds > 0 => {
                (track.duration_seconds * 1000) as u64
            }
            _ => self.engine.duration_ms,
        };
        let position = self.engine.position_ms().min(duration.max(1));

        let mut toggle = false;
        let mut skip_forward = false;
        let mut skip_back = false;

        ui.horizontal(|ui| {
            // Cover + title block on the left, like the reference player bar.
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
            if let Some(track) = &current {
                let painted = track
                    .thumbnail_url
                    .as_ref()
                    .and_then(|url| self.thumbnails.map.get(url));
                if let Some(texture) = painted {
                    ui.painter().image(
                        texture.id(),
                        rect,
                        egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    ui.painter().rect_filled(rect, 8.0, Color32::from_gray(32));
                }
            } else {
                ui.painter().rect_filled(rect, 8.0, Color32::from_rgb(56, 38, 53));
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "☾",
                    FontId::proportional(18.0),
                    ACCENT,
                );
            }
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.set_min_width(150.0);
                match &current {
                    Some(track) => {
                        ui.label(
                            egui::RichText::new(&track.title)
                                .color(Color32::WHITE)
                                .size(13.0)
                                .strong(),
                        );
                        ui.label(
                            egui::RichText::new(&track.artist).color(TEXT_DIM).size(11.0),
                        );
                    }
                    None => {
                        ui.label(
                            egui::RichText::new("Nothing playing").color(TEXT_DIM).size(12.0),
                        );
                        ui.label(
                            egui::RichText::new("Pick a song from Home or Search")
                                .color(TEXT_DIM)
                                .size(10.0),
                        );
                    }
                }
            });
            ui.add_space(12.0);

            if ui.button("⏮").clicked() {
                skip_back = true;
            }
            if ui
                .button(if self.engine.is_paused() { "▶" } else { "⏸" })
                .clicked()
            {
                toggle = true;
            }
            if ui.button("⏭").clicked() {
                skip_forward = true;
            }

            ui.add_space(10.0);
            ui.label(egui::RichText::new(format_clock(position)).color(TEXT_DIM).size(11.0));
            let mut seek = position as f64;
            let seek_width = (ui.available_width() - 210.0).max(110.0);
            let response = ui.add_sized(
                [seek_width, 14.0],
                egui::Slider::new(&mut seek, 0.0..=duration.max(1) as f64).show_value(false),
            );
            if response.drag_stopped() || (response.changed() && !response.is_pointer_button_down_on()) {
                self.engine.seek(seek.max(0.0) as u64);
            }
            ui.label(egui::RichText::new(format_clock(duration)).color(TEXT_DIM).size(11.0));

            let mut volume = volume_state;
            ui.label(egui::RichText::new("♪").color(TEXT_DIM).size(12.0));
            let response = ui.add_sized(
                [64.0, 14.0],
                egui::Slider::new(&mut volume, 0.0..=1.0).show_value(false),
            );
            if response.changed() {
                self.engine.set_volume(volume);
                self.state.lock().unwrap().volume = volume;
            }
        });

        if toggle {
            if self.engine.is_paused() {
                self.engine.resume();
            } else {
                self.engine.pause();
            }
        }
        if skip_forward {
            self.play_queue_offset(ui.ctx(), 1);
        }
        if skip_back {
            if position > 3000 || queue_len == 0 {
                self.engine.seek(0);
            } else {
                self.play_queue_offset(ui.ctx(), -1);
            }
        }
    }

    /// Jump to an offset from the current queue position, clamped at the ends.
    fn play_queue_offset(&mut self, ctx: &Context, offset: i64) {
        let (queue, index) = {
            let state = self.state.lock().unwrap();
            (state.queue.clone(), state.queue_index)
        };
        if queue.is_empty() {
            return;
        }
        let target = (index as i64)
            .saturating_add(offset)
            .clamp(0, queue.len() as i64 - 1) as usize;
        if let Some(track) = queue.get(target).cloned() {
            self.play_track(ctx, &track, queue, target);
        }
    }
}

// ---------------------------------------------------------------------------
// Karaoke lyrics view

struct TokenLayout {
    galley: std::sync::Arc<egui::Galley>,
    #[allow(dead_code)]
    x: f32,
    width: f32,
}

struct RowLayout {
    tokens: Vec<TokenLayout>,
}

struct LineLayout {
    /// Laid out at the inactive (smaller) font.
    rows_inactive: Vec<RowLayout>,
    height_inactive: f32,
    /// Laid out at the active (large) font.
    rows_active: Vec<RowLayout>,
    height_active: f32,
    start_ms: i64,
    clickable: bool,
}

impl LineLayout {
    fn height(&self, active: bool) -> f32 {
        if active {
            self.height_active
        } else {
            self.height_inactive
        }
    }

    fn rows(&self, active: bool) -> &Vec<RowLayout> {
        if active {
            &self.rows_active
        } else {
            &self.rows_inactive
        }
    }
}

struct LyricsLayouts {
    lines: Vec<LineLayout>,
    total_height: f32,
    doc_id: usize,
    width: f32,
}

impl LyricsView {
    fn new() -> Self {
        LyricsView {
            scroll: 0.0,
            layouts: None,
            last_active: None,
        }
    }

    fn reset(&mut self) {
        self.scroll = 0.0;
        self.layouts = None;
        self.last_active = None;
    }

    /// Returns the requested seek position when a line was clicked.
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        doc: Option<Arc<LyricsDocument>>,
        position_ms: u64,
        duration_ms: u64,
    ) -> Option<u64> {
        let _ = duration_ms;
        let doc = match doc {
            Some(doc) if !doc.lines.is_empty() => doc,
            _ => {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.label(egui::RichText::new("No lyrics to display").color(TEXT_DIM).size(16.0));
                });
                return None;
            }
        };

        let width = ui.available_width().max(200.0) - 16.0;
        let doc_id = doc.lines.as_ptr() as usize;
        let needs_rebuild = match &self.layouts {
            Some(layouts) => layouts.doc_id != doc_id || (layouts.width - width).abs() > 2.0,
            None => true,
        };
        if needs_rebuild {
            let layouts = build_layouts(ui.painter(), &doc, width);
            self.layouts = Some(layouts);
            self.scroll = 0.0;
        }

        let layouts = self.layouts.as_ref().unwrap();
        let viewport_height = ui.available_height();
        if std::env::var("LITE_DEBUG").is_ok() {
            eprintln!(
                "lyrics viewport_height={} available_width={} lines={}",
                viewport_height,
                ui.available_width(),
                layouts.lines.len()
            );
        }
        let active_index = doc.active_line_at(position_ms as i64);

        // Smooth scroll toward the active line, kept at ~35% of the viewport.
        // When the whole block is shorter than the viewport, centre it instead.
        let min_scroll = if layouts.total_height < viewport_height {
            -((viewport_height - layouts.total_height) / 2.0)
        } else {
            0.0
        };
        let target = if layouts.total_height < viewport_height {
            // The whole block fits: centre it vertically.
            min_scroll
        } else {
            match active_index {
                Some(index) => {
                    let mut above = 0.0f32;
                    for line in layouts.lines.iter().take(index) {
                        above += line.height(false) + ROW_GAP;
                    }
                    above - viewport_height * 0.35
                }
                None => self.scroll,
            }
            .clamp(min_scroll, (layouts.total_height - viewport_height).max(0.0))
        };
        if (target - self.scroll).abs() > 0.5 {
            self.scroll += (target - self.scroll) * 0.20;
        }
        self.last_active = active_index;

        let response = ui.allocate_response(
            Vec2::new(ui.available_width(), viewport_height),
            Sense::click(),
        );
        let painter = ui.painter_at(response.rect);
        let origin_x = response.rect.left() + 8.0;
        let mut y = response.rect.top() - self.scroll;
        let mut seek_request: Option<u64> = None;

        for (index, line) in layouts.lines.iter().enumerate() {
            let is_active = Some(index) == active_index;
            let line_height = line.height(is_active);
            let line_bottom = y + line_height;
            let visible =
                line_bottom > response.rect.top() - 60.0 && y < response.rect.bottom() + 60.0;
            if visible {
                if is_active {
                    let sung = word_progress(&doc, index, position_ms);
                    let mut row_y = y;
                    let mut token_index = 0usize;
                    for row in line.rows(true) {
                        let mut x = origin_x + 8.0;
                        for token in &row.tokens {
                            let progress = sung.get(token_index).copied().unwrap_or(1.0);
                            let pos = Pos2::new(x, row_y);
                            painter.galley_with_override_text_color(
                                pos,
                                token.galley.clone(),
                                UNSUNG,
                            );
                            if progress > 0.0 {
                                let clip = Rect {
                                    min: pos,
                                    max: Pos2::new(
                                        pos.x + token.width * progress,
                                        pos.y + ACTIVE_ROW_HEIGHT,
                                    ),
                                };
                                let clipped = painter.with_clip_rect(clip);
                                clipped.galley_with_override_text_color(
                                    pos,
                                    token.galley.clone(),
                                    SUNG,
                                );
                            }
                            x += token.width + SPACE_WIDTH_ACTIVE;
                            token_index += 1;
                        }
                        row_y += ACTIVE_ROW_HEIGHT;
                    }
                } else {
                    let hovered = response
                        .interact_pointer_pos()
                        .map(|pointer| {
                            pointer.y >= y && pointer.y <= y + line_height
                        })
                        .unwrap_or(false);
                    let dim = if doc.sync == LyricsSync::Plain {
                        Color32::from_gray(105)
                    } else if hovered {
                        Color32::from_gray(170)
                    } else {
                        UNSUNG
                    };
                    let mut row_y = y;
                    for row in line.rows(false) {
                        let mut x = origin_x;
                        for token in &row.tokens {
                            painter.galley_with_override_text_color(
                                Pos2::new(x, row_y),
                                token.galley.clone(),
                                dim,
                            );
                            x += token.width + SPACE_WIDTH_INACTIVE;
                        }
                        row_y += INACTIVE_ROW_HEIGHT;
                    }
                }
            }
            y += line_height + ROW_GAP;
        }

        // Click-to-seek.
        if response.clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                let mut y = response.rect.top() - self.scroll;
                for (index, line) in layouts.lines.iter().enumerate() {
                    let height = line.height(Some(index) == active_index);
                    if pos.y >= y && pos.y <= y + height && line.clickable {
                        seek_request = Some(line.start_ms.max(0) as u64);
                        break;
                    }
                    y += height + ROW_GAP;
                }
            }
        }
        seek_request
    }
}

struct LyricsView {
    scroll: f32,
    layouts: Option<LyricsLayouts>,
    last_active: Option<usize>,
}

fn layout_token(
    painter: &egui::Painter,
    text: &str,
    font: &FontId,
    color: Color32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: font.clone(),
            color,
            ..Default::default()
        },
    );
    painter.layout_job(job)
}

fn build_layouts(painter: &egui::Painter, doc: &LyricsDocument, width: f32) -> LyricsLayouts {
    let mut lines: Vec<LineLayout> = Vec::new();
    let mut total_height = 0.0f32;

    for line in &doc.lines {
        let text = line.display_text();
        if text.trim().is_empty() {
            lines.push(LineLayout {
                rows_inactive: Vec::new(),
                height_inactive: 10.0,
                rows_active: Vec::new(),
                height_active: 10.0,
                start_ms: line.start_ms,
                clickable: false,
            });
            total_height += 10.0 + ROW_GAP;
            continue;
        }

        let tokens: Vec<String> = if line.words.is_empty() {
            text.split_whitespace().map(str::to_string).collect()
        } else {
            line.words.iter().map(|w| w.text.clone()).collect()
        };

        let (rows_active, height_active) = layout_rows(
            painter,
            &tokens,
            &ACTIVE_FONT,
            width,
            SPACE_WIDTH_ACTIVE,
            ACTIVE_ROW_HEIGHT,
        );
        let (rows_inactive, height_inactive) = layout_rows(
            painter,
            &tokens,
            &INACTIVE_FONT,
            width,
            SPACE_WIDTH_INACTIVE,
            INACTIVE_ROW_HEIGHT,
        );

        lines.push(LineLayout {
            rows_inactive,
            height_inactive,
            rows_active,
            height_active,
            start_ms: line.start_ms,
            clickable: doc.sync != LyricsSync::Plain,
        });
        total_height += height_active.max(height_inactive) + ROW_GAP;
    }

    LyricsLayouts {
        lines,
        total_height,
        doc_id: doc.lines.as_ptr() as usize,
        width,
    }
}

/// Per-token sung progress for the active line (0.0..1.0).
fn word_progress(doc: &LyricsDocument, line_index: usize, position_ms: u64) -> Vec<f32> {
    let line = match doc.lines.get(line_index) {
        Some(line) => line,
        None => return Vec::new(),
    };
    if doc.sync != LyricsSync::Word || line.words.is_empty() {
        let start = line.start_ms.max(0) as u64;
        let end = line.end_ms.map(|e| e.max(0) as u64).unwrap_or(start + 4000);
        let span = end.saturating_sub(start).max(1);
        let progress = position_ms.saturating_sub(start) as f32 / span as f32;
        return vec![progress.clamp(0.0, 1.0)];
    }
    line.words
        .iter()
        .map(|word| {
            let start = word.start_ms.max(0) as u64;
            let end = word.end_ms.max(0) as u64;
            let span = end.saturating_sub(start).max(1);
            (position_ms.saturating_sub(start) as f32 / span as f32).clamp(0.0, 1.0)
        })
        .collect()
}

/// Wrap tokens into rows at a given font; returns rows and total height.
fn layout_rows(
    painter: &egui::Painter,
    tokens: &[String],
    font: &FontId,
    max_width: f32,
    space_width: f32,
    row_height: f32,
) -> (Vec<RowLayout>, f32) {
    let mut rows: Vec<RowLayout> = Vec::new();
    let mut current: Vec<TokenLayout> = Vec::new();
    let mut x = 0.0f32;

    for token in tokens {
        let galley = layout_token(painter, token, font, UNSUNG);
        let width = galley.size().x;
        if x > 0.0 && x + width > max_width {
            rows.push(RowLayout {
                tokens: std::mem::take(&mut current),
            });
            x = 0.0;
        }
        current.push(TokenLayout {
            galley,
            x,
            width,
        });
        x += width + space_width;
    }
    if !current.is_empty() {
        rows.push(RowLayout {
            tokens: current,
        });
    }
    let height = rows.len() as f32 * row_height;
    (rows, height)
}

fn install_fonts(ctx: &Context) {
    let candidates = [
        "/usr/share/fonts/truetype/chinese/NotoSansSC-Regular.ttf",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\simhei.ttf",
        "C:\\Windows\\Fonts\\simsun.ttc",
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = egui::FontDefinitions::default();
            fonts
                .font_data
                .insert("cjk".to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
            if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                family.push("cjk".to_owned());
            }
            ctx.set_fonts(fonts);
            return;
        }
    }
}

fn format_clock(ms: u64) -> String {
    let total_seconds = ms / 1000;
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{}:{:02}", minutes, seconds)
}

/// Center-crop UV rectangle for painting an image of `size` into `rect` with
/// a slight overscan (the ~1.12x scale of the Compose/Android backdrop), so the
/// cover fills the lyrics page without stretching.
fn crop_uv(rect: Rect, size: Vec2) -> Rect {
    let image_aspect = size.x / size.y.max(1.0);
    let rect_aspect = rect.width() / rect.height().max(1.0);
    let (mut u, mut v) = if image_aspect > rect_aspect {
        (rect_aspect / image_aspect, 1.0)
    } else {
        (1.0, image_aspect / rect_aspect)
    };
    // ~1.12x overscan: show ~90% of the cropped area, centred.
    u *= 0.9;
    v *= 0.9;
    Rect::from_min_max(
        Pos2::new((1.0 - u) / 2.0, (1.0 - v) / 2.0),
        Pos2::new((1.0 + u) / 2.0, (1.0 + v) / 2.0),
    )
}

/// Separable box blur over RGBA pixels with edge replication — the same blur
/// character as the Android/Compose backdrop (stack-blurred 384 px art). Alpha
/// is opaque cover art, so only the RGB channels are averaged.
fn blur_rgba(image: &mut image::RgbaImage, radius: u32) {
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 || radius == 0 {
        return;
    }
    let w = width as usize;
    let h = height as usize;
    let r = radius as usize;
    let divisor = (2 * r + 1) as u32;
    let mut source = image.clone().into_raw();
    let mut target = vec![0u8; source.len()];

    // Horizontal pass: source -> target.
    for y in 0..h {
        let row = y * w;
        let (mut rs, mut gs, mut bs) = (0u32, 0u32, 0u32);
        for i in -(r as isize)..=(r as isize) {
            let idx = ((i as isize).clamp(0, w as isize - 1) as usize + row) * 4;
            rs += source[idx] as u32;
            gs += source[idx + 1] as u32;
            bs += source[idx + 2] as u32;
        }
        for x in 0..w {
            let p = (row + x) * 4;
            target[p] = (rs / divisor) as u8;
            target[p + 1] = (gs / divisor) as u8;
            target[p + 2] = (bs / divisor) as u8;
            target[p + 3] = source[p + 3];
            let add = ((x + r + 1) as isize).clamp(0, w as isize - 1) as usize + row;
            let sub = ((x as isize - r as isize).clamp(0, w as isize - 1) as usize) + row;
            rs = rs + source[add * 4] as u32 - source[sub * 4] as u32;
            gs = gs + source[add * 4 + 1] as u32 - source[sub * 4 + 1] as u32;
            bs = bs + source[add * 4 + 2] as u32 - source[sub * 4 + 2] as u32;
        }
    }

    // Vertical pass: target -> source.
    for x in 0..w {
        let (mut rs, mut gs, mut bs) = (0u32, 0u32, 0u32);
        for i in -(r as isize)..=(r as isize) {
            let idx = ((i as isize).clamp(0, h as isize - 1) as usize * w + x) * 4;
            rs += target[idx] as u32;
            gs += target[idx + 1] as u32;
            bs += target[idx + 2] as u32;
        }
        for y in 0..h {
            let p = (y * w + x) * 4;
            source[p] = (rs / divisor) as u8;
            source[p + 1] = (gs / divisor) as u8;
            source[p + 2] = (bs / divisor) as u8;
            let add = ((y + r + 1) as isize).clamp(0, h as isize - 1) as usize * w + x;
            let sub = ((y as isize - r as isize).clamp(0, h as isize - 1) as usize) * w + x;
            rs = rs + target[add * 4] as u32 - target[sub * 4] as u32;
            gs = gs + target[add * 4 + 1] as u32 - target[sub * 4 + 1] as u32;
            bs = bs + target[add * 4 + 2] as u32 - target[sub * 4 + 2] as u32;
        }
    }

    *image = image::RgbaImage::from_raw(width, height, source).unwrap_or_default();
}

#[cfg(test)]
mod backdrop_tests {
    use super::*;

    #[test]
    fn blur_smooths_a_two_tone_image() {
        let mut image = image::RgbaImage::new(64, 64);
        for x in 0..64 {
            for y in 0..64 {
                let v = if x < 32 { 255 } else { 0 };
                image.put_pixel(x, y, image::Rgba([v, v, v, 255]));
            }
        }
        blur_rgba(&mut image, 8);
        // The midpoint between the halves becomes an averaged gray, while the
        // extremes stay distinct.
        let mid = image.get_pixel(31, 32)[0];
        assert!(mid > 60 && mid < 200, "mid pixel not blurred: {mid}");
        let left = image.get_pixel(4, 32)[0];
        let right = image.get_pixel(60, 32)[0];
        assert!(left > right, "edges should stay distinct: {left} vs {right}");
    }

    #[test]
    fn crop_uv_fits_a_landscape_rect_from_square_art() {
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 200.0));
        let uv = crop_uv(rect, Vec2::new(300.0, 300.0));
        assert!(uv.width() > uv.height(), "square art in a wide rect samples a wide sub-region");
        assert!(uv.min.x >= 0.0 && uv.max.x <= 1.0);
        assert!(uv.width() / uv.height() > 1.95 && uv.width() / uv.height() < 2.05, "aspect matches the rect");
    }
}
