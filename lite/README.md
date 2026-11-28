# LunarTune Lite

A low-memory desktop client from the LunarTune project, rewritten in Rust so
it runs comfortably on machines with as little as 1 GB of RAM — including the
word-synced karaoke lyrics view the main app is known for.

## Why a rewrite?

The Compose Desktop app needs a JVM plus Skiko/Skia at runtime — several
hundred megabytes of RAM before a single note plays. LunarTune Lite is a
single native binary: Rust + egui for the UI, rodio/Symphonia for audio, and
the same InnerTube request shapes as the Kotlin client. It idles in tens of
megabytes.

## Scope: a parallel, minimal client

LunarTune Lite and the Compose Desktop app are maintained **in parallel, not in
lockstep**:

- **Lite stays minimal.** Its feature set is search, the real YouTube Music
  home feed, stream playback, queue with auto-advance, and the word-synced
  karaoke lyrics view. Features live here only when they serve that mission
  at negligible resource cost — nothing is added just for parity with the
  desktop app.
- **Full functionality belongs to the Compose app** (`main` branch): Discord
  Rich Presence, Last.fm scrobbling, library screens, settings persistence
  and richer theming stay there and are not ported down.
- **Shared behavior is kept in sync on purpose**: the lyrics provider chain and
  parser semantics, the InnerTube request/client shapes, and the stream
  resolution order, so both clients resolve the same track and render the same
  lyrics.
- Lite-only extras (the `--demo` offline karaoke mode, `--headless-check`) stay
  in Lite; they are not ported up to the JVM app.

## What it keeps from the desktop app

- **Word-synced karaoke lyrics** — Apple Music-style: the active line renders
  large and bright, filling word by word as the song sings, while inactive
  lines stay dimmed; click any line to seek. The lyrics page sits on the
  album art behind a blurred layer with a flat dark scrim, like the Android
  client: each cover is fetched once, blurred on a worker thread (384 px, the
  same stack-blur character) and cached in a tiny LRU. Playback start and
  track changes prewarm the next bitmap, so switching tracks only swaps the
  artwork behind the blur — the UI thread never blurs live.
- **The real YouTube Music home feed** — the same `FEmusic_home` browse as the
  Kotlin client: category chips (Energize, Focus, Podcasts…), shelf rows of
  cards with real artwork, songs playable straight from a shelf, playlists and
  albums expandable into the queue, and a Load-more continuation.
- **The full lyrics provider chain** — BetterLyrics, LRCLIB, KuGou, Unison,
  SimpMusic, Paxsenix and YouLyPlus, tried in the same order as the desktop
  repository until one returns a parseable document.
- **Parsers** — plain text, standard and enhanced (word-timed) LRC, TTML and
  QRC, ported from the shared lyrics library, plus the word-timing alignment
  that re-attaches separators to word timings.
- **Streaming playback** — the same InnerTube playback clients (visionOS,
  Android VR, iOS) resolved in the same order, with the `n`-parameter
  throttle transform and signature deciphering extracted from the YouTube
  player script and executed in an embedded JS engine.

## Building

```bash
cargo build --release
```

On Linux the `audio` feature needs ALSA headers (`libasound2-dev`). To build
without audio output (the player then runs on a virtual clock — useful on
headless machines):

```bash
cargo build --release --no-default-features
```

## Running

- On start the app loads the real YouTube Music home feed; a chip filters it,
  "Load more" pages in further shelves.
- Click a song card to play it (the whole shelf becomes the queue); click a
  playlist or album card to load its songs into the results list.
- The sidebar lists playlists from the home feed; clicking one loads its songs.
- Type a query into the sidebar search box and press Enter.
- Click a row in the **Up next** panel to jump to that song.
- Space toggles play/pause; the player bar's transport skips forward and back
  through the queue; the seek slider seeks; clicking a lyric line seeks to
  that line; auto-advance moves to the next result.

`--demo` starts an offline karaoke demo with a built-in word-timed document —
no network needed. `--home-check` fetches the live home feed and expands one
playlist, for quick manual verification.

## License

GPL-3.0, like the rest of the project. © contributors — see git history.
