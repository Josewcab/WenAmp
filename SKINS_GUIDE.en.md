> **Language:** [Español](SKINS_GUIDE.md) | **English**

# WenVox — Skin & Skin Pack Authoring Guide (Humans & AI)

WenVox supports **two customization tiers** with zero rebuilding and 100% preserved playback functionality:

1. **Single-file CSS Skin (`skins/<id>.css`):** lightweight pure-CSS themes (color palettes, metallic bevels, gradients, custom shapes).
2. **Folder Skin Pack (`skins/<id>/skin.css` + `assets/` + optional `skin.json`):** classic Winamp 2.x total-conversion skins (*Zerg Amp*, *Garfield Amp*, *Alien Amp*) with **local textures, custom artwork, drawn buttons/faders, transparent PNG silhouettes, and local retro pixel fonts** — with **zero internet access**.

> **AI-ready spec:** Attach or paste this file into ChatGPT, Claude, Gemini, or any AI assistant together with the prompt at the bottom to generate valid skins on the first try.

---

## 1. Where to Place Your Skin

| Installation mode | `skins/` folder path |
|---|---|
| **Windows Installer** | `%LOCALAPPDATA%\local.wenvox.player\skins\` *(user-writable, no admin needed)* or `skins\` next to the executable |
| **Linux (`.AppImage` / `.deb`)** | `~/.local/share/local.wenvox.player/skins/` |
| **macOS (`.dmg` / `.app`)** | `~/Library/Application Support/local.wenvox.player/skins/` |
| **Portable build** | `<WenVox folder>/skins/` *(next to the executable)* |
| **Development** | `skins/` in the repository root |

- **Live detection:** opening the skin dropdown (top-left of WenVox) automatically re-scans `skins/`. No restart needed.
- **Display label:**
  - Single-file skins: `synthwave-84.css` → **Synthwave 84**.
  - Folder Skin Packs: uses `"name"` from optional `skin.json` (up to 48 chars), or title-cases the folder name automatically.

### Folder Skin Pack Layout
```text
skins/
  zerg-amp/
    skin.css           # Required (up to 256 KB)
    skin.json          # Optional display metadata
    assets/            # Optional local images & fonts (max depth 3)
      chassis.png
      play-btn.webp
      lcd-pixel.woff2
```

Example `skin.json` (optional, max `8 KB`):
```json
{
  "name": "Zerg Amp (1999)",
  "author": "YourHandle",
  "version": "1.0.0"
}
```

> **Non-rectangular silhouettes:** WenVox's window is frameless with real alpha transparency (`transparent: true`). A Skin Pack can set `.player-shell { background: transparent; border: none; }` and use transparent PNG artwork or `clip-path` for organic/asymmetric shapes.

---

## 2. Strict Security Rules (MANDATORY for Humans & AI)

Before loading any skin, the Rust backend (`src-tauri/src/security.rs` & `proxy.rs`) validates every file. **Violating any rule causes the skin to be rejected:**

1. **Valid ID (`<id>`):** ASCII `a-z`, `A-Z`, `0-9`, `-`, `_` only (max 64 chars). No spaces or accented characters in the filename/folder name.
2. **Strictly forbidden CSS tokens** (both single-file and Skin Packs):
   - `@import`, `javascript:`, `expression(`, `</style`, `behavior:`, `-moz-binding`
3. **`url(...)` & size limits:**
   - **Single-file skin (`skins/<id>.css`):** max `64 KB`. **`url(` is forbidden** (craft textures with pure CSS gradients, shadows, and borders).
   - **Folder Skin Pack (`skins/<id>/skin.css`):** max `256 KB` CSS. `url(...)` is allowed **only for local relative paths** inside that skin's folder (e.g. `url("./assets/chassis.png")`, `url("assets/lcd.woff2")`).
     - **Strictly rejected:** remote URLs (`http://`, `https://`, `//`), `data:`, `file:`, absolute paths, `..` traversal, `?`/`#`, and symlinks.
     - Allowed static asset extensions only: **images** (`png`, `webp`, `jpg`, `jpeg`, `gif`, `svg`) and **fonts** (`woff2`, `woff`, `ttf`, `otf`), up to **`4 MB`** per file.
     - Rust rewrites every safe `url(...)` to WenVox's per-session tokenized loopback proxy (`127.0.0.1`) with `X-Content-Type-Options: nosniff` and `sandbox` CSP headers.
4. **Zero external network access:** WenVox never loads remote fonts or images (no Google Fonts, no CDNs).

> **Community security disclaimer:** WenVox sandboxes skins (static CSS + local images/fonts only) so the app itself cannot be abused as an infection, script-execution, or tracking vector. Still, as with any third-party download, **only install skins from community sources you trust** and never run executables or scripts (`.exe`, `.bat`, `.sh`, `.ps1`) bundled inside an unfamiliar ZIP.

---

## 3. Complete CSS Variable Contract (`:root`)

Skins are injected into `<style id="skin-style">` **after** `src/styles.css`. Overriding `:root` skins the entire UI, including the real-time `<canvas>` elements (spectrum analyzer, Walkman mini-EQ, and 8-bit drop dust).

### Chassis, Surfaces & Typography
| Variable | Role | Example (`classic`) |
|---|---|---|
| `--bg` | Fallback base background | `#171c2b` |
| `--chassis` | Main chassis fill (supports gradients) | `linear-gradient(180deg, #2d354c 0%, #1f2538 55%, #191e2e 100%)` |
| `--chassis-hi` / `--chassis-lo` | Light/dark 3D bevel edges | `#556387` / `#0c0f18` |
| `--surface` | Titlebars, dropdowns, popovers, context menu, statusbar | `#252c40` |
| `--surface-elev` | Elevated / hover surfaces | `#2f3850` |
| `--border` | Outer border and separators | `#404b69` |
| `--groove-color` | Engraved horizontal titlebar grooves | `rgba(210, 224, 255, 0.28)` |
| `--text` / `--text-muted` | Primary and secondary UI text | `#e6ecf8` / `#98a4c2` |
| `--accent` / `--accent-dim` | Primary accent & translucent halo | `#2eff57` / `rgba(46, 255, 87, 0.16)` |
| `--warn` | Loading / warning / `yt-dlp` update amber | `#f5b935` |
| `--danger` | Errors / destructive actions / `SOURCE REMOVED` badge | `#f05454` |
| `--radius` | Base corner radius (`0px`–`8px`) | `2px` |
| `--font-ui` / `--font-mono` | UI and monospace font stacks | `"Segoe UI", system-ui` / `"Cascadia Mono", monospace` |

### LCD & Real-Time `<canvas>` Renderers
| Variable | Role |
|---|---|
| `--lcd-bg` / `--lcd-text` | LCD background & phosphor digits/title |
| `--vis-bar` / `--vis-bar-mid` / `--vis-bar-top` / `--vis-peak` | Spectrum analyzer gradient stops, Walkman mini-EQ, and falling peak caps |

### Buttons, Engraved SVG Transport Keys & Recessed Close Orbs (`.close-orb`)
| Variable | Role |
|---|---|
| `--btn-bg` / `--btn-text` / `--btn-hi` / `--btn-lo` | Standard button surface, text, and 3D bevel (`PIN`, `EQ`, `PL`, `SHUFFLE`, `IMP`, `EXP`, `CLR`, `JMP`) |
| `--danger-btn-bg` / `--danger-btn-text` / `--danger-btn-hi` / `--danger-btn-lo` | Soft destructive button palette (`CLR`, delete confirmations, `SOURCE REMOVED`) |
| `--ctrl-inset-hi` / `--ctrl-inset-lo` | Inner specular bevel on transport keys |
| `--ctrl-icon-fill` / `--ctrl-icon-stroke` / `--ctrl-icon-shine` | Engraved transport SVG glyphs (`Prev/Play/Pause/Stop/Next/Eject`) |
| `--ctrl-active-fill` / `--ctrl-active-stroke` | Active `Play` / `Pause` SVG glyph colors |
| `--close-well` | Recessed circular socket ring for internal `.close-orb` buttons |
| `--close-cap-hi` / `--close-cap-lo` | Tactile radial dome cap gradient |
| `--close-ring` / `--close-outer-hi` / `--close-inner-lo` | Specular rim & inner bevel shadows of `.close-orb` |
| `--close-x` / `--close-glow` | Glowing red `×` color and drop-shadow halo |

### Volume, Balance, Search, Playlists & Discover
| Variable | Role |
|---|---|
| `--vol-track` / `--bal-track` | Volume and symmetric L/R balance slider tracks |
| `--url-pill-bg` / `--url-pill-border` / `--url-badge-bg` / `--url-badge-fg` / `--url-submit-bg` / `--url-submit-fg` | Unified search/URL globe capsule & magnifying glass (`🔍`) button |
| `--search-glow-border` / `--search-glow-outer` / `--search-glow-inner` / `--search-shadow-drop` / `--search-scrim` | Floating search results panel & dropdown glow/scrim |
| `--tab-bg` / `--tab-active-bg` / `--tab-border` / `--tab-active-accent` | Normal playlist selector tab |
| `--discover-accent` / `--discover-dim` / `--discover-border` / `--discover-tab-accent` | Orange Discover (`🔥`) button, reserved Discover tab, modal & `♪+` quick-add popover |
| `--pl-bg` / `--pl-text` / `--pl-active-bg` / `--pl-active-text` | Track list container, text, and playing row highlight |
| `--mini-shell-bg` / `--mini-btn-bg` / `--mini-nav-color` | Walkman Mini-Bar (`272 × 52 px`) shell, round buttons & arrows |

---

## 4. Key DOM Selectors (Deep Customization)

| Selector | Target |
|---|---|
| `.player-shell` | Outer window frame (supports `background: transparent` for PNG cutouts) |
| `.titlebar`, `.brand-name` | Top bar and `WENVOX` title |
| `.main-module`, `.deck`, `.eq-module`, `.playlist-section` | Main modules (set `background: var(--chassis)` here when `--chassis` uses a gradient/image) |
| `.lcd-left`, `.marquee-box`, `.spec-box` | Clock, title marquee, and `kbps`/`kHz` LCDs |
| `.seek-slider::-webkit-slider-runnable-track`, `.seek-slider::-webkit-slider-thumb` | Seekbar track & sculpted thumb |
| `.bal-track`, `.bal-thumb` | Pixel-centered L/R balance track & thumb |
| `.transport-cluster`, `.ctrl-btn`, `.ctrl-icon` | Transport key housing, keys, and SVG icons |
| `.led-btn`, `.btn-led` | LED toggle buttons (`EQ`, `PL`, `SHUFFLE`, `RPT`) |
| `.close-orb`, `.close-orb-sm`, `.close-orb-svg` | Tactile circular close buttons (EQ, search panel, filter bar, modals) |
| `.eq-panel`, `.eq-vslider`, `.eq-vslider::-webkit-slider-thumb` | 10-band EQ and vertical faders |
| `.url-pill`, `.url-pill-badge`, `.url-pill-submit`, `.url-ghost-suffix` | Unified search/URL capsule and word-by-word ghost autocomplete |
| `.search-results-panel`, `.search-result-item`, `.search-badge-official`, `.search-add-btn`, `.search-backdrop` | Floating search results panel & dim scrim |
| `.pl-tab`, `.pl-tab-selector`, `.pl-tab.is-discover`, `.pl-tab-discover` | 2-slot shared bar (normal playlist selector + reserved Discover tab) & `🔥` button |
| `.pl-picker-menu`, `.pl-picker-item` | Vertical saved-playlists dropdown menu |
| `.track-list`, `.track-item`, `.track-item.active`, `.track-badge-dead`, `.track-add-pl`, `.track-rm` | Track rows, `SOURCE REMOVED` badge, Discover `♪+` button, and `×` remove button |
| `.track-pl-popover`, `.track-pl-popover-item` | Scrollable popover for copying Discover tracks to saved playlists |
| `.pl-bottom-btn`, `.pl-bottom-btn-danger`, `.pl-filter-btn`, `.pl-footer-time` | Footer `IMP / EXP / CLR` buttons, time readout & `JMP` Jump-to-File button |
| `.confirm-card`, `.discover-card`, `.shortcuts-card` | Confirmation, Discover seed picker & keyboard shortcuts modals |
| `.ctx-menu`, `.ctx-item` | Custom right-click context menu |
| `.statusbar`, `.engine-badge` | Bottom status bar & clickable `yt-dlp` updater badge |
| `.mini-pill`, `.mini-lcd`, `.mini-play-btn`, `.mini-nav-btn`, `.mini-expand-btn` | Floating Walkman Mini-Bar (`272×52`) |

---

## 5. Starter Template

Save as `skins/my-custom-skin.css` (or `skins/my-pack/skin.css` if adding local `assets/`):

```css
/* WenVox Skin: My Custom Skin */
:root {
  --bg: #12101a;
  --chassis: linear-gradient(180deg, #241d36 0%, #171224 100%);
  --chassis-hi: #4b3d70;
  --chassis-lo: #09070f;
  --surface: #1d172c;
  --surface-elev: #2a2240;
  --lcd-bg: #080510;
  --pl-bg: #0a0714;
  --border: #3d315c;
  --text: #f3ecff;
  --text-muted: #9b8cb8;
  --lcd-text: #ff4fd8;
  --pl-text: #e2d4ff;
  --pl-active-bg: rgba(255, 79, 216, 0.22);
  --pl-active-text: #ffffff;
  --accent: #3ef2ff;
  --accent-dim: rgba(62, 242, 255, 0.18);
  --danger: #ff5577;
  --warn: #ffd166;
  --vis-bar: #3ef2ff;
  --vis-bar-mid: #b366ff;
  --vis-bar-top: #ff4fd8;
  --vis-peak: #ffffff;
  --btn-bg: linear-gradient(180deg, #352b52 0%, #231c38 100%);
  --btn-text: #f3ecff;
  --btn-hi: #554680;
  --btn-lo: #100c1c;
  --danger-btn-bg: rgba(255, 85, 119, 0.16);
  --danger-btn-text: #ff9eb2;
  --danger-btn-hi: rgba(255, 85, 119, 0.36);
  --danger-btn-lo: rgba(94, 20, 38, 0.72);
  --vol-track: linear-gradient(90deg, #3ef2ff 0%, #b366ff 60%, #ff4fd8 100%);
  --bal-track: linear-gradient(90deg, #3ef2ff 0%, #3d315c 50%, #3ef2ff 100%);
  --groove-color: rgba(255, 79, 216, 0.25);
  --mini-shell-bg: linear-gradient(180deg, #2b2242 0%, #161124 100%);
  --mini-btn-bg: radial-gradient(circle at 32% 28%, #3c305c, #110d1c);
  --mini-nav-color: #3ef2ff;
  --url-pill-bg: linear-gradient(180deg, #140f21 0%, #1f1733 100%);
  --url-pill-border: #4a3c70;
  --url-badge-bg: linear-gradient(180deg, #3ef2ff 0%, #25a7c9 100%);
  --url-badge-fg: #0b0814;
  --url-submit-bg: #352b52;
  --url-submit-fg: #3ef2ff;
  --tab-bg: #151024;
  --tab-active-bg: #292040;
  --tab-border: #3d315c;
  --tab-active-accent: rgba(62, 242, 255, 0.7);
  --discover-accent: #ff8a3d;
  --discover-dim: rgba(255, 138, 61, 0.18);
  --discover-border: rgba(255, 138, 61, 0.56);
  --discover-tab-accent: rgba(255, 138, 61, 0.85);
  --close-well: #090612;
  --close-cap-hi: #3a2f59;
  --close-cap-lo: #1b152b;
  --close-ring: rgba(210, 190, 255, 0.22);
  --close-outer-hi: rgba(255, 255, 255, 0.08);
  --close-inner-lo: rgba(4, 2, 10, 0.78);
  --close-x: #ff5577;
  --close-glow: rgba(255, 85, 119, 0.65);
  --search-glow-border: rgba(62, 242, 255, 0.55);
  --search-glow-outer: rgba(62, 242, 255, 0.24);
  --search-glow-inner: rgba(62, 242, 255, 0.12);
  --search-shadow-drop: rgba(0, 0, 0, 0.7);
  --search-scrim: rgba(8, 5, 16, 0.5);
  --ctrl-inset-hi: rgba(255, 255, 255, 0.14);
  --ctrl-inset-lo: rgba(0, 0, 0, 0.55);
  --ctrl-icon-fill: #d8ccff;
  --ctrl-icon-stroke: #110b21;
  --ctrl-icon-shine: rgba(62, 242, 255, 0.18);
  --ctrl-active-fill: #ff4fd8;
  --ctrl-active-stroke: #3d0933;
  --radius: 4px;
}

.main-module,
.deck,
.eq-module,
.playlist-section {
  background: var(--chassis);
}
```

---

## 6. Master AI Prompt for Generating Skins

Paste this prompt along with `SKINS_GUIDE.en.md` into your preferred AI and replace the theme line:

```text
Act as a senior UI designer specializing in retro desktop audio players and CSS.
Create a custom WenVox skin strictly following the variable contract and security rules in SKINS_GUIDE.en.md.

Desired theme: [YOUR IDEA HERE, e.g. "Game Boy Classic olive green", "Windows 98 classic gray", "Frutiger Aero glossy blue", "Cyberpunk 2077 yellow/black", "Brushed silver Sony Walkman", "Evangelion NERV orange/black"].

Mandatory requirements:
1. Return ONLY a single CSS code block ready to save as `skins/<kebab-case-name>.css` (ASCII a-z, 0-9, -, _ only).
2. FORBIDDEN tokens: `@import`, `url(`, `javascript:`, `expression(`, `</style`, `behavior:`, `-moz-binding` (for single-file skins; if the user explicitly asks for a folder Skin Pack, use only local relative `url("./assets/...")` paths and never remote URLs).
3. Max 64 KB (256 KB for folder Skin Packs). Zero external assets or CDNs.
4. Define ALL `:root` variables listed in SKINS_GUIDE.en.md (including `--discover-*`, `--close-*`, `--search-glow-*`, and `--mini-*`) with strong contrast across the LCD, playlist, buttons, EQ, search panel, playlist dropdown, Discover tab/popover, `.close-orb` buttons, and Walkman Mini-Bar (`272x52`).
5. Add signature styling overrides on key selectors (`.seek-slider::-webkit-slider-thumb`, `.lcd-left`, `.ctrl-btn`, `.close-orb`, `.search-results-panel`, `.pl-picker-menu`, `.mini-pill`) without breaking layout sizing.
```
