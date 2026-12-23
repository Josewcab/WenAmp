> **Language:** [Español](SKINS_GUIDE.md) | **English**

# WenAmp — Skin Authoring Guide (Humans & AI)

WenAmp supports full visual customization through **a single `.css` file** — no rebuilding required. You can tweak just the color palette or completely restyle the chassis, buttons, 10-band equalizer, URL capsule, playlist tabs, context menu, and Walkman Mini-Bar mode using pure CSS.

> **AI-ready spec:** Attach or paste this file into ChatGPT, Claude, Gemini, or any AI assistant together with the prompt at the bottom to generate valid skins on the first try.

---

## 1. Where to Place Your Skin

Save your `.css` file inside WenAmp's `skins/` folder:

| Installation mode | `skins/` folder path |
|---|---|
| **Windows Installer (`WenAmp_x64-setup.exe`)** | `%LOCALAPPDATA%\WenAmp\skins\` *(next to `WenAmp.exe`)* |
| **Portable build** | `<WenAmp folder>\skins\` *(next to `WenAmp.exe`)* |
| **Development** | `skins\` in the repository root |

- **Live detection:** opening the skin dropdown (top-left of WenAmp) automatically re-scans `skins/`. No restart needed.
- **Automatic display name:** the filename becomes the label (`synthwave-84.css` → **Synthwave 84**, `gameboy_pocket.css` → **Gameboy Pocket**).

---

## 2. Strict Security Rules (MANDATORY for Humans & AI)

Before loading any skin, the Rust backend (`src-tauri/src/security.rs`) validates the file. **Violating any rule causes the skin to be rejected:**

1. **Valid filename:** ASCII characters `a-z`, `A-Z`, `0-9`, `-`, `_` only, ending in `.css`. No spaces or accented characters.
2. **Maximum size:** `64 KB` (`65536` bytes).
3. **Strictly forbidden tokens** (even inside CSS comments):
   - `@import`
   - `url(`
   - `javascript:`
   - `expression(`
   - `</style`
   - `behavior:`
   - `-moz-binding`
4. **Zero external resources & zero images:** do not use Google Fonts or `url(...)` (not even `data:image/...`).
   - For textures, brushed metal, carbon fiber, CRT scanlines, or retro patterns, use **pure CSS gradients** (`linear-gradient`, `repeating-linear-gradient`, `radial-gradient`, `conic-gradient`), `box-shadow`, `text-shadow`, `border`, and `@keyframes`.
5. **Local system fonts only** (e.g. `"Segoe UI"`, `"Tahoma"`, `"Verdana"`, `"Cascadia Mono"`, `"Consolas"`, `"Courier New"`, `monospace`, `sans-serif`).

---

## 3. Complete CSS Variable Contract (`:root`)

Skins are injected into `<style id="skin-style">` **after** `src/styles.css`. Overriding `:root` variables skins the entire app, including the real-time `<canvas>` elements (spectrum visualizer, Walkman mini-EQ, and 8-bit drop particles).

### Chassis, Surfaces & Typography
| Variable | Role | Example (`classic`) |
|---|---|---|
| `--bg` | Fallback base background | `#171c2b` |
| `--chassis` | Main chassis fill (supports gradients) | `linear-gradient(180deg, #2d354c 0%, #1f2538 55%, #191e2e 100%)` |
| `--chassis-hi` | Light top/left 3D bevel edge | `#556387` |
| `--chassis-lo` | Dark bottom/right 3D bevel edge | `#0c0f18` |
| `--surface` | Titlebars, context menus, statusbar | `#252c40` |
| `--surface-elev` | Elevated / hover surfaces | `#2f3850` |
| `--border` | Outer border and separators | `#404b69` |
| `--groove-color` | Engraved horizontal titlebar grooves | `rgba(210, 224, 255, 0.28)` |
| `--text` | Primary UI text | `#e6ecf8` |
| `--text-muted` | Secondary / muted labels | `#98a4c2` |
| `--accent` | Primary accent (active LEDs, focus, particles) | `#2eff57` |
| `--accent-dim` | Translucent accent glow | `rgba(46, 255, 87, 0.16)` |
| `--warn` | Loading / warning state (spinner, particles) | `#f5b935` |
| `--danger` | Errors / destructive actions | `#f05454` |
| `--radius` | Base corner radius (`0px`–`8px`) | `2px` |
| `--font-ui` | UI font stack | `"Segoe UI", system-ui, sans-serif` |
| `--font-mono` | Monospace stack (LCD, timers, EQ, badges) | `"Cascadia Mono", "Consolas", monospace` |

### LCD & Real-Time `<canvas>` Renderers
> JS reads `--vis-bar`, `--vis-bar-mid`, `--vis-bar-top`, `--vis-peak`, `--accent`, `--warn`, and `--border` via `getComputedStyle` to draw the spectrum analyzer, Walkman mini-EQ, and 8-bit drop dust.

| Variable | Role |
|---|---|
| `--lcd-bg` | LCD display background (clock, marquee, `kbps`/`kHz` badges) |
| `--lcd-text` | Phosphor clock, title, and LCD digits |
| `--vis-bar` | Bottom spectrum bar color & Walkman mini-EQ bars |
| `--vis-bar-mid` | Mid spectrum bar gradient stop |
| `--vis-bar-top` | Top spectrum bar gradient stop |
| `--vis-peak` | Falling peak caps & 8-bit highlight sparks |

### Buttons & Engraved SVG Transport Keys (`Prev / Play / Pause / Stop / Next / Eject`)
| Variable | Role |
|---|---|
| `--btn-bg` | Button surface (supports metallic gradients) |
| `--btn-text` | Button label color (`PIN`, `EQ`, `PL`, `SHUFFLE`, `IMP`, `EXP`, `CLR`) |
| `--btn-hi` | Light button bevel border |
| `--btn-lo` | Dark button bevel border |
| `--danger-btn-bg` | Soft red fill for destructive actions (`CLR`, delete confirmation buttons) |
| `--danger-btn-text` | Soft destructive button label color |
| `--danger-btn-hi` | Light bevel border for destructive buttons |
| `--danger-btn-lo` | Dark bevel border for destructive buttons |
| `--ctrl-inset-hi` | Inner top-left specular bevel on transport keys |
| `--ctrl-inset-lo` | Inner bottom-right bevel shadow on transport keys |
| `--ctrl-icon-fill` | Fill color of engraved transport SVG glyphs |
| `--ctrl-icon-stroke` | Engraved dark outline of transport SVG glyphs |
| `--ctrl-icon-shine` | Bottom-right embossed highlight on SVG glyphs |
| `--ctrl-active-fill` | Fill color when `Play` or `Pause` is active |
| `--ctrl-active-stroke` | Outline color when `Play` or `Pause` is active |

### Volume & Balance Sliders
| Variable | Role |
|---|---|
| `--vol-track` | Volume slider gradient track |
| `--bal-track` | Symmetric L/R balance slider track |

### Search / URL Capsule, Results Panel & Playlist Tabs
| Variable | Role |
|---|---|
| `--url-pill-bg` | Search / URL capsule background |
| `--url-pill-border` | Search / URL capsule border |
| `--url-badge-bg` | Left circular medallion holding the globe SVG |
| `--url-badge-fg` | Stroke color of the globe SVG |
| `--url-submit-bg` | Circular search (`🔍`) button background inside the capsule |
| `--url-submit-fg` | Search (`🔍`) icon color inside the capsule |
| `--search-glow-border` | Luminous border color for the floating search results panel |
| `--search-glow-outer` | Soft outer halo glow for the search results panel |
| `--search-glow-inner` | Subtle inner rim shimmer for the search panel & rows |
| `--search-shadow-drop` | Drop shadow color behind the search results panel |
| `--search-scrim` | Translucent background dim scrim while results are open |
| `--tab-bg` | Inactive playlist tab background |
| `--tab-active-bg` | Active playlist tab background |
| `--tab-border` | Playlist tab border |
| `--tab-active-accent` | `2px` top accent line on the active tab |

### Track List
| Variable | Role |
|---|---|
| `--pl-bg` | Track list container background |
| `--pl-text` | Default track text color |
| `--pl-active-bg` | Playing track highlight (and context menu hover) |
| `--pl-active-text` | Playing track text color |

### Walkman Mini-Bar Mode (`272 × 52 px`)
| Variable | Role |
|---|---|
| `--mini-shell-bg` | Floating mini capsule shell background |
| `--mini-btn-bg` | Radial fill for round mini buttons (Play, Prev, Next) |
| `--mini-nav-color` | Arrow icon color (`◀◀` / `▶▶`) in mini mode |

---

## 4. Key DOM Selectors (Deep Customization)

| Selector | Target |
|---|---|
| `.player-shell` | Outer window frame |
| `.titlebar`, `.brand-name` | Top bar and `WENAMP` title |
| `.main-module`, `.deck`, `.eq-module`, `.playlist-section` | Main modules (set `background: var(--chassis)` here when `--chassis` uses a gradient) |
| `.lcd-left`, `.marquee-box`, `.spec-box` | Clock, title marquee, and `kbps`/`kHz` LCDs |
| `.seek-slider::-webkit-slider-runnable-track` | Seekbar track |
| `.seek-slider::-webkit-slider-thumb` | Seekbar thumb (e.g. sculpted golden Winamp bar) |
| `.bal-track`, `.bal-thumb` | Pixel-centered L/R balance track & thumb |
| `.transport-cluster`, `.ctrl-btn`, `.ctrl-icon` | Transport key housing, keys, and SVG icons |
| `.led-btn`, `.btn-led` | LED toggle buttons (`EQ`, `PL`, `SHUFFLE`, `RPT`) |
| `.eq-panel`, `.eq-vslider`, `.eq-vslider::-webkit-slider-thumb` | 10-band EQ and vertical faders |
| `.url-pill`, `.url-pill-badge`, `.url-pill-submit` | Unified search/URL globe capsule and magnifying glass (`🔍`) button |
| `.search-results-panel`, `.search-result-item`, `.search-badge-official`, `.search-result-dur`, `.search-add-btn`, `.search-backdrop` | Floating search results panel, `OFFICIAL AUDIO` badge, duration readout, `+` button & background dim scrim |
| `.pl-tab`, `.pl-tab.active`, `.pl-tab-count` | Playlist cassette tabs |
| `.track-list`, `.track-item`, `.track-item.active`, `.track-name`, `.track-sub`, `.track-dur` | Playlist rows |
| `.pl-bottom-btn`, `.pl-bottom-btn-danger`, `.pl-filter-btn`, `.pl-footer-time` | Footer `IMP / EXP / CLR` buttons, time readout & `J` Jump-to-File button |
| `.confirm-card`, `.shortcuts-card` | Confirmation / info modals and keyboard shortcuts dialog |
| `.ctx-menu`, `.ctx-item` | Custom right-click context menu |
| `.statusbar` | Bottom status bar |
| `.mini-pill`, `.mini-lcd`, `.mini-play-btn`, `.mini-nav-btn`, `.mini-expand-btn` | Floating Walkman Mini-Bar (`272×52`) |

---

## 5. Starter Template

Save as `skins/my-custom-skin.css`:

```css
/* WenAmp Skin: My Custom Skin */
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
Act as a senior UI designer specializing in retro desktop audio players and pure CSS.
Create a custom WenAmp skin strictly following the variable contract and security rules in SKINS_GUIDE.en.md.

Desired theme: [YOUR IDEA HERE, e.g. "Game Boy Classic olive green", "Windows 98 classic gray", "Frutiger Aero glossy blue", "Cyberpunk 2077 yellow/black", "Brushed silver Sony Walkman", "Evangelion NERV orange/black"].

Mandatory requirements:
1. Return ONLY a single CSS code block ready to save as `skins/<kebab-case-name>.css` (ASCII a-z, 0-9, -, _ only).
2. FORBIDDEN tokens: `@import`, `url(`, `javascript:`, `expression(`, `</style`, `behavior:`, `-moz-binding` (do not even write them inside comments).
3. Max 64 KB. No external assets or data URIs; craft textures and depth using CSS gradients, shadows, and borders.
4. Define ALL `:root` variables listed in SKINS_GUIDE.en.md with strong, readable contrast across the LCD, playlist (idle & active), buttons (including soft destructive buttons), 10-band EQ, search capsule & floating results panel (glow border & scrim), tabs, modals, context menu, and Walkman Mini-Bar (`272x52`).
5. Add signature styling overrides on key selectors (`.seek-slider::-webkit-slider-thumb`, `.lcd-left`, `.ctrl-btn`, `.search-results-panel`, `.mini-pill`, `.track-item.active`) without breaking layout sizing.
```
