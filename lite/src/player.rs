// LunarTune Lite (2026)
// © cognitiveshadows03 — github.com/cognitiveshadows03
// GPL-3.0 License | Contributors: see git history
// Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5

//! Audio engine: rodio output over an in-memory buffer with in-place seek.
//! Without the `audio` feature (or on machines with no audio device), a
//! virtual clock keeps position advancing so the karaoke view still works.

use std::sync::Arc;

pub struct PlayerEngine {
    #[cfg(feature = "audio")]
    backend: Option<AudioBackend>,
    #[cfg(feature = "audio")]
    player: Option<rodio::Player>,
    volume: f32,
    pub duration_ms: u64,
    virtual_playing: bool,
    virtual_position_ms: f64,
    #[allow(dead_code)]
    pub has_device: bool,
    #[allow(dead_code)]
    pub error: Option<String>,
}

#[cfg(feature = "audio")]
struct AudioBackend {
    _device: rodio::MixerDeviceSink,
    mixer: rodio::mixer::Mixer,
}

pub struct PlayRequest {
    #[allow(dead_code)]
    pub audio: Arc<Vec<u8>>,
    pub duration_ms: u64,
    pub start_ms: u64,
}

impl PlayerEngine {
    pub fn new() -> Self {
        #[cfg(feature = "audio")]
        let backend = rodio::DeviceSinkBuilder::open_default_sink().ok().map(|device| {
            let mixer = device.mixer().clone();
            AudioBackend {
                _device: device,
                mixer,
            }
        });
        #[cfg(feature = "audio")]
        let has_device = backend.is_some();
        #[cfg(not(feature = "audio"))]
        let has_device = false;

        PlayerEngine {
            #[cfg(feature = "audio")]
            backend,
            #[cfg(feature = "audio")]
            player: None,
            volume: 0.9,
            duration_ms: 0,
            virtual_playing: false,
            virtual_position_ms: 0.0,
            has_device,
            error: None,
        }
    }

    pub fn play(&mut self, request: PlayRequest) {
        self.stop_internal();
        self.duration_ms = request.duration_ms;

        #[cfg(feature = "audio")]
        if let Some(backend) = &self.backend {
            let reader = SharedCursor::new(request.audio.clone());
            match rodio::play(&backend.mixer, reader) {
                Ok(player) => {
                    player.set_volume(self.volume);
                    player.play();
                    self.player = Some(player);
                    self.error = None;
                    if request.start_ms > 0 {
                        self.try_seek(request.start_ms);
                    }
                    return;
                }
                Err(error) => {
                    self.error = Some(format!("playback failed: {error}"));
                }
            }
        }

        // Virtual clock fallback (headless machines or disabled audio).
        self.virtual_playing = true;
        self.virtual_position_ms = request.start_ms as f64;
    }

    pub fn stop(&mut self) {
        self.stop_internal();
        self.virtual_position_ms = 0.0;
        self.duration_ms = 0;
    }

    fn stop_internal(&mut self) {
        #[cfg(feature = "audio")]
        {
            // Dropping the Player stops the source.
            self.player = None;
        }
        self.virtual_playing = false;
    }

    pub fn pause(&mut self) {
        #[cfg(feature = "audio")]
        if let Some(player) = &self.player {
            player.pause();
            return;
        }
        self.virtual_playing = false;
    }

    pub fn resume(&mut self) {
        #[cfg(feature = "audio")]
        if let Some(player) = &self.player {
            player.play();
            return;
        }
        self.virtual_playing = true;
    }

    pub fn is_paused(&self) -> bool {
        #[cfg(feature = "audio")]
        if let Some(player) = &self.player {
            return player.is_paused();
        }
        !self.virtual_playing
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume;
        #[cfg(feature = "audio")]
        if let Some(player) = &self.player {
            player.set_volume(volume);
        }
    }

    pub fn seek(&mut self, position_ms: u64) {
        #[cfg(feature = "audio")]
        if self.player.is_some() {
            if self.try_seek(position_ms).is_some() {
                return;
            }
        }
        self.virtual_position_ms = position_ms as f64;
    }

    #[cfg(feature = "audio")]
    fn try_seek(&mut self, position_ms: u64) -> Option<()> {
        let player = self.player.as_ref()?;
        match player.try_seek(std::time::Duration::from_millis(position_ms)) {
            Ok(()) => Some(()),
            Err(error) => {
                self.error = Some(format!("seek failed: {error}"));
                None
            }
        }
    }

    pub fn position_ms(&self) -> u64 {
        #[cfg(feature = "audio")]
        if let Some(player) = &self.player {
            return player.get_pos().as_millis() as u64;
        }
        self.virtual_position_ms.max(0.0) as u64
    }

    /// Advance the virtual clock when running without an audio device.
    pub fn tick_virtual(&mut self, delta: f64) {
        if self.virtual_playing {
            self.virtual_position_ms += delta * 1000.0;
        }
    }

    pub fn is_empty(&self) -> bool {
        #[cfg(feature = "audio")]
        if let Some(player) = &self.player {
            return player.empty();
        }
        !self.virtual_playing || self.virtual_position_ms >= self.duration_ms as f64
    }

    pub fn is_playing(&self) -> bool {
        #[cfg(feature = "audio")]
        if let Some(player) = &self.player {
            return !player.is_paused() && !player.empty();
        }
        self.virtual_playing
    }
}

// ---------------------------------------------------------------------------
// Rodio plumbing (only with the audio feature)

#[cfg(feature = "audio")]
mod rodio_impl {
    /// A seekable cursor over shared audio bytes (rodio needs Read + Seek).
    pub struct SharedCursor {
        audio: std::sync::Arc<Vec<u8>>,
        position: u64,
    }

    impl SharedCursor {
        pub fn new(audio: std::sync::Arc<Vec<u8>>) -> Self {
            SharedCursor { audio, position: 0 }
        }
    }

    impl std::io::Read for SharedCursor {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let position = self.position as usize;
            if position >= self.audio.len() {
                return Ok(0);
            }
            let remaining = &self.audio[position..];
            let count = remaining.len().min(buf.len());
            buf[..count].copy_from_slice(&remaining[..count]);
            self.position += count as u64;
            Ok(count)
        }
    }

    impl std::io::Seek for SharedCursor {
        fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
            let length = self.audio.len() as u64;
            let target = match pos {
                std::io::SeekFrom::Start(offset) => offset,
                std::io::SeekFrom::Current(offset) => {
                    (self.position as i64 + offset).max(0) as u64
                }
                std::io::SeekFrom::End(offset) => (length as i64 + offset).max(0) as u64,
            };
            self.position = target.min(length);
            Ok(self.position)
        }
    }
}

#[cfg(feature = "audio")]
use rodio_impl::SharedCursor;
