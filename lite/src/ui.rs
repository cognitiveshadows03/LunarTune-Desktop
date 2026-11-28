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
        // Bottom panel first so it reserves its space before the content.
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(BG).inner_margin(egui::Margin::symmetric(14, 8)))
            .show(ctx, |ui| {
                self.draw_top_bar(ui);

                // Player bar docked to the bottom of the window.
                egui::TopBottomPanel::bottom("player_bar")
                    .frame(
                        egui::Frame::default()
                            .fill(PANEL)
                            .inner_margin(egui::Margin::symmetric(12, 8)),
                    )
                    .show_inside(ui, |ui| {
                        self.draw_player_contents(ui);
                    });

                let view = self.state.lock().unwrap().view;
                match view {
                    View::Home => self.draw_home(ui),
                    View::Results => self.draw_results(ui),
                    View::NowPlaying => self.draw_now_playing(ui),
                }
            });
    }

    fn draw_top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("LunarTune Lite")
                    .font(FontId::proportional(20.0))
                    .color(ACCENT)
                    .strong(),
            );
            ui.add_space(12.0);

            let response = egui::TextEdit::singleline(&mut self.search_text)
                .hint_text("Search songs…")
                .desired_width((ui.available_width() - 190.0).max(120.0))
                .show(ui)
                .response;
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.submit_search(ui.ctx());
            }
            if ui.button("Search").clicked() {
                self.submit_search(ui.ctx());
            }
            if self.state.lock().unwrap().searching {
                ui.spinner();
            }
            let (view, has_results) = {
                let state = self.state.lock().unwrap();
                (state.view, !state.results.is_empty())
            };
            if view != View::Home && ui.button("Home").clicked() {
                self.state.lock().unwrap().view = View::Home;
            }
            if view != View::Results && has_results && ui.button("Results").clicked() {
                self.state.lock().unwrap().view = View::Results;
            }
        });
        if let Some(status) = self.state.lock().unwrap().status.clone() {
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
                        .id_source(format!("home-section-{section_index}"))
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
                                            ui.set_min_width(120.0);
                                            ui.set_max_width(120.0);
                                            let (rect, _) = ui.allocate_exact_size(
                                                Vec2::new(104.0, 104.0),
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

        let mut clicked: Option<usize> = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(
            ui,
            |ui| {
                for (index, track) in results.iter().enumerate() {
                    egui::Frame::default()
                        .fill(PANEL)
                        .corner_radius(8.0)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .outer_margin(2.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if let Some(url) = &track.thumbnail_url {
                                    if let Some(texture) = self.thumbnails.map.get(url) {
                                        ui.image(egui::load::SizedTexture::new(texture.id(), Vec2::new(52.0, 52.0)));
                                    } else {
                                        let (rect, _) = ui.allocate_exact_size(
                                            Vec2::new(52.0, 52.0),
                                            Sense::hover(),
                                        );
                                        ui.painter()
                                            .rect_filled(rect, 6.0, Color32::from_gray(40));
                                    }
                                }
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(&track.title)
                                            .color(Color32::WHITE)
                                            .strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} • {}",
                                            track.artist,
                                            format_clock((track.duration_seconds.max(0) * 1000) as u64)
                                        ))
                                        .color(TEXT_DIM)
                                        .size(12.0),
                                    );
                                });
                                if ui.button("▶").clicked() {
                                    clicked = Some(index);
                                }
                            });
                        });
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
        ui.horizontal(|ui| {
            let (current, volume_state) = {
                let state = self.state.lock().unwrap();
                (state.current.clone(), state.volume)
            };
            let duration = match &current {
                Some(track) if track.duration_seconds > 0 => {
                    (track.duration_seconds * 1000) as u64
                }
                _ => self.engine.duration_ms,
            };
            let position = self.engine.position_ms().min(duration.max(1));

            if ui
                .button(if self.engine.is_paused() { "▶" } else { "⏸" })
                .clicked()
            {
                if self.engine.is_paused() {
                    self.engine.resume();
                } else {
                    self.engine.pause();
                }
            }

            let mut seek = position as f64;
            let seek_width = (ui.available_width() - 220.0).max(120.0);
            let response = ui.add_sized(
                [seek_width, 16.0],
                egui::Slider::new(&mut seek, 0.0..=duration.max(1) as f64).show_value(false),
            );
            if response.drag_stopped() || (response.changed() && !response.is_pointer_button_down_on()) {
                self.engine.seek(seek.max(0.0) as u64);
            }

            ui.label(
                egui::RichText::new(format!(
                    "{} / {}",
                    format_clock(position),
                    format_clock(duration)
                ))
                .color(TEXT_DIM)
                .size(11.0),
            );

            let mut volume = volume_state;
            ui.label("♪");
            let response = ui.add_sized(
                [70.0, 16.0],
                egui::Slider::new(&mut volume, 0.0..=1.0).show_value(false),
            );
            if response.changed() {
                self.engine.set_volume(volume);
                self.state.lock().unwrap().volume = volume;
            }
        });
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
