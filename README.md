# LunarTune Desktop

Desktop edition of LunarTune, built with **Compose Multiplatform**. Windows first,
but the Gradle build also declares Linux/macOS distribution formats.

> Status: **foundational stage**. The app shell, shared models, word-synced
> lyrics, YouTube Music search, stream resolution and JVM playback are in place.
> Library, account, offline and settings screens are future increments.

## Two clients, one project

This repository ships **two parallel desktop clients**:

- **LunarTune Desktop** (this branch, `main`) — the full-featured Compose
  Multiplatform client. The real YouTube Music home feed, integrations (Discord
  Rich Presence, Last.fm), the library screens and settings live here and stay
  here.
- **LunarTune Lite** (`lite` branch) — a minimal Rust + egui rewrite for
  machines with as little as 1 GB of RAM: search, the real YouTube Music home
  feed, stream playback and the karaoke lyrics view. See `lite/README.md`
  on that branch.

The two are maintained **in parallel, not in lockstep**: Lite stays lean and its
extras (offline `--demo`, headless CI check) are not ported up, while full
functionality is not ported down. What *is* deliberately kept in sync is shared
behavior — the lyrics provider chain, parser semantics, the home feed browse,
InnerTube request shapes, stream resolution order and the prewarmed blurred
artwork backdrop behind the lyrics page — so both clients resolve the same
track and render the same lyrics.

## Layout

```
desktop/
 ├── src/commonMain/   shared Compose UI, models, LRC parser, state holder
 ├── src/commonTest/   shared parser/model tests
 ├── src/desktopMain/  JVM window, LavaPlayer engine, InnerTube catalog,
 │                    BetterLyrics client, TTML/QRC decoder
 └── src/desktopTest/  TTML word-timing + BetterLyrics envelope tests
core/                 InnerTube/YouTube Music client (same JVM library as Android)
morideobfuscator/     stream signature deobfuscator (core dependency)
lyrics/               multi-provider lyrics library (same JVM library as Android)
app/, lastfm/, …      Android app sources kept for reference only; they are not
                      part of the desktop Gradle build
```

`core`, `morideobfuscator` and `lyrics` are git submodules pinned to the same
commits as the Android app. Clone with `--recurse-submodules` (CI does this).

The desktop shell follows the classic music-desk layout: a playlist sidebar
(search box plus playlists and albums from the home feed) on the left, the
page content in the middle — including the lyrics room, a full page of
word-synced karaoke lyrics over the prewarmed blurred-artwork backdrop — the
up-next queue docked on the right, and a persistent player bar at the bottom.
Space toggles playback.

## Playback

- Search uses the shared InnerTube client (`YouTube.search`, song filter).
- `YouTubeStreamResolver` walks PoToken-free player clients, picks the best
  audio-only format and deobfuscates its URL through `NewPipeUtils` — the same
  libraries and approach the Android app uses. Web clients are excluded because
  a desktop app cannot mint a PoToken and their URLs are guaranteed to 403.
- `LavaplayerController` decodes the resolved URL with LavaPlayer and writes PCM
  frames to a Java Sound `SourceDataLine`. Its 100 ms position ticker drives the
  karaoke highlight.

## Lyrics and word sync

Lyrics come from the **same** provider library as the Android app, in this order:
BetterLyrics (TTML/QRC), LrcLib, KuGou, Unison, SimpMusic, Paxsenix, YouLyPlus.
TTML and QRC are parsed with the library's own `TTMLParser` / `QRCParser`, and
standard/enhanced LRC by a pure-Kotlin parser in `commonMain`. Both produce one
`LyricsDocument` with per-word `startMs`/`endMs`, which the shared Compose UI
colours word by word as playback advances. Clicking a line seeks.

### BetterLyrics status (checked against the live API)

`https://api.betterlyrics.org/getLyrics` is cache-first:

- cached query (`s=Shape of You&a=Ed Sheeran&d=234`) → **200** with a JSON
  envelope containing word-timed TTML (`itunes:timing="Word"`);
- uncached query → **401** `API key required` — an API key is needed for misses;
- the legacy `lyrics-api.boidu.dev` host answers the same way.

The desktop client therefore never sends `album` for the main endpoint (measured:
`Shape of You` returns 200 without `al` and 401 with it), always sends duration
when known, and applies its 401 backoff **per endpoint** so one uncached endpoint
cannot silence the QQ/Portato endpoint, which maintains its own cache (verified
200 with QRC word timings). The Android app used to apply that backoff to the
whole host for 10 minutes; see the fix in the Android repository.

### Can I get an API key?

**Not right now.** The official docs state "API keys are not being issued right
now" because each cache miss hits a paid upstream ([authentication docs](https://docs.betterlyrics.org/docs/authentication)).
The key carried by the official browser extension is exclusive to it — it is
"not handed out to other projects and it is not for sale" ([API README](https://github.com/better-lyrics/api#the-better-lyrics-key)).
The setting added to the Android app is ready for anyone who has a key from a
self-hosted instance; the backend is GPL-3.0 and open source, and its maintainer
asks people who want to run their own instance to [get in touch via Discord](http://discord.gg/UsHE3d5fWF).

Practical workarounds without a key:

1. Cached songs need no key — that is the majority of popular music.
2. The cache key includes album and duration, so for some entries adding `al`
   helps; for older entries it turns a hit into a miss. The client errs on the
   side of omitting it, which measured better.
3. Play an uncached song once with the [Better Lyrics extension](https://better-lyrics.boidu.dev/)
   installed: it fetches through the same upstream, so the response becomes
   cached and any client can then read it keylessly.
4. `/qq/getLyrics` and `/kugou/getLyrics` keep separate caches and do not
   require a key on the docs' main endpoint rules; the desktop client tries all
   three endpoints.
5. Contribute lyrics yourself at [unison.boidu.dev](https://unison.boidu.dev/).

## Windows downloads

CI publishes **six separate artifacts**: an EXE installer, an MSI installer and
a portable ZIP, each for x64 and arm64. A user downloads one file instead of a
354 MB bundle containing everything.

| Artifact | Contents |
| --- | --- |
| `lunartune-windows-x64-exe` | `LunarTune-5.2.0-x64.exe` |
| `lunartune-windows-x64-msi` | `LunarTune-5.2.0-x64.msi` |
| `lunartune-windows-x64-portable` | `LunarTune-5.2.0-x64-portable.zip` |
| `lunartune-windows-arm64-exe` | `LunarTune-5.2.0-arm64.exe` |
| `lunartune-windows-arm64-msi` | `LunarTune-5.2.0-arm64.msi` |
| `lunartune-windows-arm64-portable` | `LunarTune-5.2.0-arm64-portable.zip` |

The portable ZIP is the unpacked app image (`createDistributable`): unzip it
anywhere and run `LunarTune/LunarTune.exe`. It bundles the same runtime as the
installers, needs no Java installed and writes no registry entries.

x64 builds on `windows-latest`, arm64 builds natively on `windows-11-vs2026-arm`.
Each architecture has its own MSI upgrade code. `-PlunarTuneArch=x64|arm64`
selects it locally; without the flag the build uses the current CPU.

### Size

The first foundation build produced a 178 MB EXE plus a 178 MB MSI in one
353.9 MB artifact. After the changes below, each download is standalone:

| Installer | Size |
| --- | --- |
| `LunarTune-5.2.0-x64.exe` / `.msi` | 100.5 / 100.3 MB |
| `LunarTune-5.2.0-arm64.exe` / `.msi` | 98.0 / 97.8 MB |

That is ~44% smaller per installer and ~72% smaller per download. The runtime
classpath went from 154 MB to 76 MB, dominated before by three jars that were
pure waste on Windows:

- `skiko-awt-runtime-all` (42 MB) — natives for six platforms. `compose.desktop.currentOs`
  already supplies the exact OS/arch jar, so the all-platform jar is excluded.
- `material-icons-extended` (36 MB) — ~10k icons for the six glyphs the UI uses.
  Replaced with `material-icons-core` (0.8 MB) plus one hand-defined Pause vector.
- optional lavaplayer modules (`test-samples`, `ext-format-xm`, `stream-merger`,
  `ext-youtube-rotator`) — excluded.

Those measurements were taken with a five-module jlink runtime. That runtime was
too small: the packaged launcher failed with **Failed to launch JVM** because
Compose cannot infer the JDK modules an app needs, and a missing one only shows
up at runtime (Skiko needs `jdk.unsupported`, AWT on Windows can need
`jdk.accessibility`, the lyrics libraries reach for `java.sql`/`java.naming`,
and jdeps cannot see reflection). Packaging now uses `includeAllModules = true`.
The classpath exclusions above are kept, so this trades some of the earlier size
saving for a build that actually starts.

Every Windows job also runs the packaged `LunarTune.exe --launch-check=<file>`.
That path loads representative classes from the JDK modules the UI needs, writes
a marker and exits without opening a window, so a broken runtime fails CI instead
of shipping a green build that will not launch. CI prints each download's size in
the "Report installer sizes" step.

> Note: `lavaplayer-natives-fork` (26 MB) is kept as-is for safety. It has no
> `win-aarch64` native, so the arm64 build falls back to pure-Java decoding;
> AAC streams still play. Stripping it is a possible next step.

## Linux downloads

CI publishes **two artifacts** for Linux x64: a `.deb` installer and a portable
`.tar.xz` archive. Both bundle the JVM runtime — no Java needs to be installed.

| Artifact | Contents |
| --- | --- |
| `lunartune-linux-x64-deb` | `LunarTune-5.2.0-x64.deb` |
| `lunartune-linux-x64-portable` | `LunarTune-5.2.0-x64-portable.tar.xz` |

The portable archive is the unpacked app image: extract it anywhere and run
`LunarTune/bin/LunarTune`. The `.deb` installs system-wide via
`sudo dpkg -i LunarTune-5.2.0-x64.deb`.

### Old-distro compatibility (Ubuntu 17.10+)

The bundled binaries (Temurin JDK 21, lavaplayer, skiko) are all pre-built and
only require **glibc 2.17+**, so the portable archive runs on any Linux distro
with glibc 2.17 or newer — that covers Ubuntu 16.04, 17.10, 18.04, 20.04, 22.04,
24.04, Debian 9+, Fedora 24+, etc.

The `.deb`'s control file is post-processed in CI to strip the `t64` package
name suffix (Ubuntu 24.04's time64 transition renamed `libasound2` →
`libasound2t64`, `libpng16-16` → `libpng16-16t64`, etc.). The `t64` names don't
exist on Ubuntu 17.10-22.04; the non-`t64` names work on both old and new Ubuntu
(24.04 provides them as virtual packages). The `libc6` version constraint is
also lowered to `>= 2.17` where present. This makes the `.deb` installable on
the same range of distros as the portable archive.

CI also:
- Strips debug symbols from all `.so` files and UPX-compresses the large ones
  (`libjvm.so`, `libskiko-linux-x64.so`) for ~25% smaller artifacts.
- Filters `lavaplayer-natives` to Linux x64 only (the jar ships natives for
  every platform — 26 MB → ~8 MB).
- Recompresses the `.deb`'s `data.tar` from zstd to xz for ~15% smaller size.

macOS builds are on the roadmap; the `desktop-macos.yml` workflow exists but is
manual-only until code signing is wired up.

## Build

Requires JDK 21.

```bash
./gradlew :desktop:compileKotlinDesktop   # compile
./gradlew :desktop:desktopTest            # shared + desktop tests
./gradlew :desktop:run                    # run the app
./gradlew :desktop:packageMsi             # Windows installer (on Windows)
./gradlew :desktop:packageDeb             # Linux .deb (on Linux)
./gradlew :desktop:createDistributable    # portable app image
```

CI verifies the shared/desktop sources on Linux (`desktop-verify.yml`) and
builds the Windows (`desktop-windows.yml`) and Linux (`desktop-linux.yml`)
installers. Pre-release builds for Windows x64/arm64 and Linux x64 are
published on version tags via `release.yml`.
