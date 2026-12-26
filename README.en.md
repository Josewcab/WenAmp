> **Language:** [Español](README.md) | **English** · **Website:** [josewcab.github.io/WenVox](https://josewcab.github.io/WenVox/)

# WenVox

A lightweight, minimalist desktop audio player inspired by classic 2000s players with a **NewPipe** philosophy: play YouTube, SoundCloud, Bandcamp playlists and local audio files **without interruptions, accounts, or telemetry**.

Built with **Tauri v2 (Rust)** on the backend and **pure HTML / CSS / JavaScript** (zero frontend frameworks, zero CDNs) on the frontend.

---

## Key Features
* **Classic retro aesthetics + CSS Skins & Community Skin Packs** (`skins/`): includes *Classic*, *Minimal Dark*, *Retro Amber*, and *Paper Light*. Supports both single-file `.css` skins and **folder Skin Packs** (`skins/<id>/skin.css` + local `assets/` for textures, sprites, transparent PNG cutouts, and local pixel fonts — 100% offline & sandboxed). Drop them into `skins/` and they appear live without restarting.
* **Curated YouTube music search + terminal ghost autocomplete**: unified search/URL bar powered by a fast native Rust InnerTube engine (`SearchRanker`) prioritizing `OFFICIAL AUDIO`, ranking by clean modal duration & view counts, word-by-word ghost text autocomplete (`Tab` / `→` / `↑↓`) from local history, and idle auto-clear.
* **Discover (Strict or Free radio + automatic clean-audio upgrade)**: dedicated orange tab (`DiscoverRanker`) that extracts statistical consensus tags (with an 11-language SEO spam filter), enforces artist cooldown, automatically upgrades Music Video recommendations to clean `- Topic` / `Official Audio` or modal-ranked lyrics in the background, and saves gems via `♪+` with a 16-bit ember animation.
* **Native OS media keys & Bluetooth controls**: hardware keyboard/headset integration across **Windows SMTC**, **macOS Now Playing / AirPods**, and pure-Rust **Linux MPRIS2** while minimized.
* **Walkman-inspired Mini-Bar mode (`272 × 52 px`)**: compact always-on-top capsule (`PIN` follows all macOS Spaces & fullscreen apps), inherits the active skin, remembers window position, and includes Play/Pause, Prev/Next, animated mini-EQ, and scrolling LCD.
* **Real technical display**: 3-mode clickable LCD clock (*elapsed* / *track remaining* / *playlist remaining*, Shuffle-aware), scrolling marquee, `kbps`, `kHz`, `stereo`, and Canvas spectrum/waveform visualizer.
* **10-band graphic equalizer (`70 Hz` – `16 kHz`)**: `PREAMP`, click-free `ON` bypass, `AUTO` soft anti-clipping limiter, live response curve, pixel-centered L/R balance, and 10 classic presets.
* **Per-playlist file persistence & modern queue workflow**: 2-slot shared bar (skin-adaptive vertical playlist selector dropdown + reserved Discover slot), automatic individual file saving in `data/playlists/<Name>.wenvox.json` (with transparent migration from legacy `.wenamp.json`), active-track auto-scroll, `Ctrl+V` URL auto-load, local audio picker (`⏏`), Pointer drag-and-drop with 8-bit pixel dust, quick Jump-to-File (`JMP` / `J`), and removed-video badges (`SOURCE REMOVED`) with auto-skip.
* **Built-in Official `yt-dlp` Updater**: silent startup check + 1-click update from the statusbar strictly pinned to `github.com/yt-dlp/yt-dlp` with mandatory SHA-256 verification (`SHA2-256SUMS`) and atomic rollback.
* **Automatic multi-language UI**: detects OS language automatically (`es`, `en`, `pt`, `fr`, `de`, `it`) with manual override via right-click menu.
* **Strict privacy & confinement**: governed by [`.gemini/GEMINI.md`](.gemini/GEMINI.md) (no browser cookies, no telemetry, loopback-only `127.0.0.1` proxy with per-session token and anti-SSRF DNS checks).

---

## Usage & Building

### Development Prerequisites (Windows, Linux & macOS)
* **Node.js** (v20+) and **Rust / Cargo**
* **Linux:** `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`, and GStreamer plugins (`gstreamer1.0-plugins-good`, `gstreamer1.0-plugins-bad`, `gstreamer1.0-libav`)
* **macOS:** Xcode Command Line Tools (`xcode-select --install`)
* **`yt-dlp`:** place the official binary in `bin/yt-dlp/` (`yt-dlp.exe` on Windows, executable `yt-dlp` on Linux/macOS); otherwise falls back to `yt-dlp` on `PATH` (or Homebrew's `/opt/homebrew/bin/yt-dlp` on macOS).

### Commands
```bash
# Development with hot reload (Windows / Linux / macOS)
npm run dev

# Build native bundle for your OS (NSIS on Windows, AppImage/.deb on Linux, .dmg on macOS)
npm run build

# Build self-contained portable package on Windows (dist/WenVox/WenVox.exe)
npm run build:portable

# Run Rust backend security & ranking tests
cd src-tauri && cargo test
```

> `npm run build:portable` updates `dist/WenVox/WenVox.exe` and `dist/WenVox/skins/` **without deleting** your playlists (`dist/WenVox/data/`), local audio (`dist/WenVox/media/`), or the already Windows-Defender-scanned `dist/WenVox/bin/yt-dlp/`.

### Creating or Adding Custom Skins & Skin Packs (Human or AI)
Drop a single `.css` file or a **Skin Pack folder** (`skins/<id>/skin.css` + local `assets/` + optional `skin.json`) into `skins/` and open the skin selector — it appears live with **no restart required**.

See the complete human + AI specification in [`SKINS_GUIDE.en.md`](SKINS_GUIDE.en.md) (Spanish: [`SKINS_GUIDE.md`](SKINS_GUIDE.md)), including Skin Packs with local images/fonts, all CSS variables, DOM selectors, strict security rules, starter template, and ready-to-use AI prompt.

---

## Updating WenVox and Its Libraries

WenVox is decoupled so you can keep up with YouTube changes **without recompiling the executable**.

### 1. Updating `yt-dlp` (whenever YouTube changes extraction)
All YouTube / portal extraction logic lives outside `WenVox.exe`, inside `bin/yt-dlp/`. **No Rust rebuild is needed.**

* **Recommended (built-in official updater):** click the `yt-dlp` badge in the bottom-right statusbar (or right-click → *Update yt-dlp engine*). WenVox downloads strictly from `github.com/yt-dlp/yt-dlp`, verifies the **SHA-256** digest against official `SHA2-256SUMS`, and hot-swaps the binary atomically without restarting.
* **CLI self-update (`yt-dlp -U`):**
  ```powershell
  # Portable build:
  .\dist\WenVox\bin\yt-dlp\yt-dlp.exe -U

  # Development folder:
  .\bin\yt-dlp\yt-dlp.exe -U
  ```
* **Manual replacement:** download the official binary from `https://github.com/yt-dlp/yt-dlp/releases` and replace it inside `bin/yt-dlp/`. Your playlists in `data/playlists/*.wenvox.json` and settings in `data/settings.json` stay untouched.

### 2. Updating Rust & Tauri Dependencies (periodic maintenance)
Rust crates (`tauri`, `axum`, `reqwest`, `tokio`, `serde`, `url`) are independent of YouTube changes; update them periodically for security patches:

```powershell
cd src-tauri
cargo update
cargo test
cd ..
npm update
npm audit
npm run build:portable
```

---

## Audio Loading & Playback Architecture (Reference for Future Extractors)

If `yt-dlp` ever needs to be swapped for another extractor or native library, the pipeline is decoupled into **4 independent stages**:

```text
[User URL]
      │
      ▼
1. Search, Discover & Playlist listing (lib.rs + youtube.rs + search_ranker.rs + discover_ranker.rs)
   ├─ Curated YouTube music search ──────────────────► youtube.rs (/youtubei/v1/search) + SearchRanker
   ├─ Discover ephemeral radio ──────────────────────► youtube.rs (/youtubei/v1/next RD<id>) + DiscoverRanker
   ├─ Public YouTube playlists (PL/OLAK/UU/FL) ──────► youtube.rs (/youtubei/v1/browse, ~250 ms)
   └─ Other URLs / single videos / fallback ─────────► ytdlp.rs (--flat-playlist --dump-single-json)
      │
      ▼
2. Audio candidate extraction (ytdlp.rs -> Vec<ResolvedAudio>)
   └─ Runs yt-dlp without a shell using modular profiles (`EXTRACTION_PROFILES`):
      • `fast_no_js` (primary): `--no-js-runtimes` (~1.7 s, 128–160 kbps AAC/Opus, zero Node/Deno needed).
      • `default_js_fallback` (automatic fallback): yt-dlp's default clients/runtime if the primary profile fails.
      │
      ▼
3. Anti-SSRF validation + Start/Tail probing (lib.rs + proxy.rs)
   ├─ Validates https:// scheme + DNS against private/loopback IPs (security.rs).
   ├─ Probes bytes=0-1 and bytes=(total-2)-(total-1) on every stream > 64 B (probe_stream_full)
   │  and short-circuits 403 clients to escalate to fallback profiles immediately.
   └─ Retries across profiles automatically and performs a 1-step cache-busting retry if playback fails.
      │
      ▼
4. Loopback 127.0.0.1 Proxy + Web Audio API Graph (proxy.rs -> src/app.js)
   ├─ Axum proxy bound strictly to 127.0.0.1:<port> with random per-session token:
   │  • GET /stream/<token>/<id> (remote)
   │  • GET /local/<token>/<file> (confined to media/)
   │  • GET /skin/<token>/<skin_id>/<asset> (sandboxed local Skin Pack images & fonts)
   ├─ Bounds Range requests to 1 MB chunks for googlevideo.com (prevents 403 & throttling)
   │  over forced IPv4 (matching yt-dlp --force-ipv4) with strict CORS headers.
   └─ <audio crossorigin="anonymous"> feeds Web Audio API (32-bit float):
      Source -> Preamp (Gain) -> 10x EQ (BiquadFilter) -> Limiter (DynamicsCompressor)
      -> Balance (StereoPanner) -> Analyser (Visualizer) -> Output
```

### Swapping `yt-dlp` for Another Extractor
`proxy.rs`, `security.rs`, `storage.rs`, and the entire frontend (`src/`) **do not depend on `yt-dlp`**. Any new provider only needs to return `ResolvedAudio` from `src-tauri/src/ytdlp.rs`:

```rust
pub struct ResolvedAudio {
    pub format_id: String,              // Format ID (e.g. "140", "251")
    pub client_tag: String,             // Client/source label for perf logs
    pub stream_url: Url,                // Direct HTTPS audio stream URL
    pub headers: Vec<(String, String)>, // Safe required headers (User-Agent, etc.)
    pub content_type: String,           // WebView2-playable MIME (audio/mp4, audio/webm, audio/mpeg...)
    pub bitrate: Option<u32>,           // Bitrate in kbps for the LCD display
    pub title: String,
    pub artist: String,
    pub duration: Option<f64>,
}
```

### Critical Technical Invariants to Preserve
1. **Matching IP stack (IPv4/IPv6)**: YouTube binds `googlevideo.com` stream URLs to the IP address used during extraction. Extractor and proxy (`reqwest`) must always use the same IP family (currently both force **IPv4**).
2. **Bounded `Range` chunks (`Range: bytes=N-M`)**: open-ended ranges (`bytes=0-`) trigger `403` or throttling on some nodes; `proxy.rs` bounds them to 1 MB chunks clamped to `total_len`.
3. **Start & tail probing (`probe_stream_full`)**: checking only `bytes=0-1` is not enough because some YouTube clients serve the first 1 MB and fail with `403` afterward. Probing the last 2 bytes ensures full-length playback.
4. **On-demand resolution + short cache**: direct URLs expire after a few hours; `app.js` caches them for 20 minutes, prefetches only the next track after 1.5 s of stable playback, and evicts entries on error.
5. **Performance diagnostics**: extraction, `start`/`tail` probes, proxy TTFB, and UI timings are logged to `data/perf.log` (auto-rotated at 512 KB).

### Future-Proof YouTube Resilience & Zero-Telemetry Diagnostic Strategy
YouTube periodically tightens anti-scraping policies (clients, PO tokens, or JS challenges). WenVox is architected to detect and adapt quickly **without ever phoning home or collecting telemetry**:

1. **Modular extraction profiles (`EXTRACTION_PROFILES` in `src-tauri/src/ytdlp.rs`)**:
   - **Primary (`fast_no_js`)**: runs `--no-js-runtimes` (~1.7 s, 128–160 kbps AAC/Opus, zero Node/Deno needed on user machines).
   - **Automatic fallback (`default_js_fallback`)**: automatically escalates to `yt-dlp`'s default clients/runtime if the primary profile fails or hits `403`.
2. **Drop-in local JS runtime hook (`bin/js/`)**:
   - `storage.rs` automatically detects `bin/js/deno.exe`, `bin/js/qjs.exe` (QuickJS), or `bin/js/node.exe` inside WenVox's confined folder and passes `--js-runtimes <kind>:<path>` to `yt-dlp` during fallback.
   - No JS runtime is bundled today to keep the installer lean (~21 MB); if YouTube ever requires JS across all clients, simply drop `qjs.exe` or `deno.exe` into `bin/js/` and include it in `bundle.resources` without rewriting Rust code.
3. **Policy-change alert + 1-click anonymous diagnostic**:
   - When all profiles fail due to `403`, missing JS runtime, or YouTube verification, the backend logs `[extract.policy_alert]` to `data/perf.log` and the UI displays a localized alert with a **"Copy diagnostic"** button that copies a 100% anonymous 1-line summary (WenVox version, `yt-dlp` version, `js` status, reason, and tried profiles — zero URLs or personal data) ready to share on GitHub Issues or Releases.

---

## License & Disclaimer

* **License:** released under the [MIT License](LICENSE) (`Copyright (c) 2026 AmaruDev`).
* **Disclaimer:** WenVox is an independent open-source project inspired by classic late-1990s/2000s desktop audio players. **It is not affiliated with, endorsed by, or associated with Winamp / Llama Group, YouTube / Google, or Sony.** All visual assets, icons, and source code are original.
