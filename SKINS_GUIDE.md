> **Idioma:** **Español** | [English](SKINS_GUIDE.en.md)

# WenAmp — Guía de Creación de Skins y Skin Packs (Humanos e IA)

WenAmp admite **dos niveles de personalización** sin recompilar el programa y conservando intactas todas las funcionalidades:

1. **Skin CSS simple (1 archivo `skins/<id>.css`):** ideal para paletas de color, degradados metálicos, biseles y formas en CSS puro.
2. **Skin Pack en carpeta (`skins/<id>/skin.css` + `assets/` + `skin.json` opcional):** pensado para rediseños totales al estilo de los míticos skins de Winamp 2.x (*Zerg Amp*, *Garfield Amp*, *Alien Amp*), con **texturas, ilustraciones, sprites de botones, faders dibujados, siluetas irregulares con transparencia PNG y fuentes pixel locales** — con **0 peticiones a Internet**.

> **Pensada para IA:** Puedes adjuntar o pegar este archivo entero en ChatGPT, Claude, Gemini o cualquier otra IA junto al prompt del final para generar skins válidas al primer intento.

---

## 1. Dónde guardar tu skin

| Modo de uso | Carpeta `skins/` |
|---|---|
| **Instalado en Windows** | `%LOCALAPPDATA%\local.wenamp.player\skins\` *(sin permisos de administrador)* o `skins\` junto al ejecutable |
| **Linux (`.AppImage` / `.deb`)** | `~/.local/share/local.wenamp.player/skins/` |
| **macOS (`.dmg` / `.app`)** | `~/Library/Application Support/local.wenamp.player/skins/` |
| **Versión portátil** | `<carpeta de WenAmp>/skins/` *(junto al ejecutable)* |
| **Desarrollo** | `skins/` en la raíz del repositorio |

- **Detección en vivo:** al abrir el desplegable de skins (arriba a la izquierda en WenAmp), la app re-escanea `skins/` automáticamente. No hace falta reiniciar.
- **Nombre visible:**
  - En skins de 1 archivo: `synthwave-84.css` → **Synthwave 84**.
  - En Skin Packs en carpeta: si incluyes `skin.json` con `"name"`, se usa ese nombre exacto (hasta 48 caracteres); si no, se convierte el nombre de la carpeta automáticamente.

### Estructura de un Skin Pack en carpeta
```text
skins/
  zerg-amp/
    skin.css           # Obligatorio (hasta 256 KB)
    skin.json          # Opcional: metadatos visibles
    assets/            # Opcional: imágenes y fuentes locales (máx. 3 niveles)
      chassis.png
      play-btn.webp
      lcd-pixel.woff2
```

Ejemplo de `skin.json` (opcional, máx. `8 KB`):
```json
{
  "name": "Zerg Amp (1999)",
  "author": "TuAlias",
  "version": "1.0.0"
}
```

> **Recortes y siluetas irregulares:** la ventana de WenAmp es sin bordes y con transparencia real (`transparent: true`). Un Skin Pack puede poner `.player-shell { background: transparent; border: none; }` y usar un PNG transparente o `clip-path` para lograr siluetas orgánicas o asimétricas.

---

## 2. Reglas de seguridad (OBLIGATORIO para humanos e IAs)

Antes de aplicar cualquier skin, el backend Rust (`src-tauri/src/security.rs` y `proxy.rs`) valida el contenido. **Si se incumple cualquiera de estas reglas, la skin será rechazada:**

1. **Identificador válido (`<id>`):** únicamente caracteres ASCII `a-z`, `A-Z`, `0-9`, `-` y `_` (máx. 64 caracteres). Sin espacios ni tildes en el nombre del archivo o carpeta.
2. **Tokens estrictamente prohibidos en CSS** (tanto en skins simples como en Skin Packs):
   - `@import`, `javascript:`, `expression(`, `</style`, `behavior:`, `-moz-binding`
3. **Diferencia en `url(...)` y límites de tamaño:**
   - **Skin de 1 archivo (`skins/<id>.css`):** máximo `64 KB`. **`url(` está prohibido** (usa degradados CSS puros, sombras y bordes).
   - **Skin Pack en carpeta (`skins/<id>/skin.css`):** máximo `256 KB` de CSS. Se permite `url(...)` **únicamente para rutas locales relativas** dentro de la misma carpeta (ej. `url("./assets/chassis.png")`, `url("assets/lcd.woff2")`).
     - Quedan **estrictamente bloqueadas** URLs externas (`http://`, `https://`, `//`), `data:`, `file:`, rutas absolutas, `..` (path traversal), parámetros `?`/`#` y enlaces simbólicos (*symlinks*).
     - Solo se admiten extensiones estáticas seguras: **imágenes** (`png`, `webp`, `jpg`, `jpeg`, `gif`, `svg`) y **fuentes** (`woff2`, `woff`, `ttf`, `otf`), hasta **`4 MB`** por archivo.
     - Rust reescribe cada `url(...)` válido a nuestro proxy local autenticado por sesión en `127.0.0.1` con cabeceras `X-Content-Type-Options: nosniff` y CSP `sandbox`.
4. **Cero red externa:** WenAmp nunca carga fuentes ni imágenes desde Internet (ni Google Fonts ni CDNs).

> **Aviso de responsabilidad para la comunidad:** WenAmp aísla las skins (solo CSS e imágenes/fuentes locales estáticas) para que la aplicación no pueda ser usada como vector de ejecución de código ni rastreo. Aun así, como con cualquier archivo de terceros, **descarga skins únicamente de fuentes en las que confíes** y nunca ejecutes binarios ni scripts (`.exe`, `.bat`, `.sh`, `.ps1`) que puedan venir dentro de un ZIP ajeno.

---

## 3. Contrato completo de variables CSS (`:root`)

Todas las skins se inyectan en `<style id="skin-style">` **después** de `src/styles.css`. Sobrescribiendo `:root` ya transformas toda la aplicación, incluidos los `<canvas>` en tiempo real (espectrómetro, mini-EQ y partículas 8-bit).

### Chasis, superficies y tipografía
| Variable | Rol | Ejemplo (`classic`) |
|---|---|---|
| `--bg` | Fondo base de respaldo | `#171c2b` |
| `--chassis` | Fondo principal del chasis (admite degradado) | `linear-gradient(180deg, #2d354c 0%, #1f2538 55%, #191e2e 100%)` |
| `--chassis-hi` | Borde iluminado superior/izquierdo del bisel 3D | `#556387` |
| `--chassis-lo` | Borde sombreado inferior/derecho del bisel 3D | `#0c0f18` |
| `--surface` | Barras de título, menús desplegables, popovers y barra de estado | `#252c40` |
| `--surface-elev` | Superficies elevadas / hover | `#2f3850` |
| `--border` | Borde general exterior y separadores | `#404b69` |
| `--groove-color` | Líneas horizontales grabadas en las barras de título | `rgba(210, 224, 255, 0.28)` |
| `--text` | Texto principal de UI | `#e6ecf8` |
| `--text-muted` | Texto secundario / etiquetas tenues | `#98a4c2` |
| `--accent` | Color de acento principal (LEDs activos, foco, partículas) | `#2eff57` |
| `--accent-dim` | Halo/resplandor translúcido del acento | `rgba(46, 255, 87, 0.16)` |
| `--warn` | Estado de carga / aviso (spinner, partículas, actualización `yt-dlp`) | `#f5b935` |
| `--danger` | Errores / acciones destructivas / badge `FUENTE BORRADA` | `#f05454` |
| `--radius` | Radio base de esquinas (`0px`–`8px`) | `2px` |
| `--font-ui` | Fuente de interfaz | `"Segoe UI", system-ui, sans-serif` |
| `--font-mono` | Fuente monoespaciada (LCD, tiempos, EQ, badges) | `"Cascadia Mono", "Consolas", monospace` |

### Visor LCD y `<canvas>` en tiempo real
> El código JS lee `--vis-bar`, `--vis-bar-mid`, `--vis-bar-top`, `--vis-peak`, `--accent`, `--warn` y `--border` con `getComputedStyle` para pintar el espectrómetro, el mini-EQ del modo Walkman y las partículas 8-bit.

| Variable | Rol |
|---|---|
| `--lcd-bg` | Fondo de las pantallas LCD (reloj, marquesina, badges `kbps`/`kHz`) |
| `--lcd-text` | Color fosforescente del reloj, título y números LCD |
| `--vis-bar` | Base de las barras del espectrómetro y del mini-EQ Walkman |
| `--vis-bar-mid` | Zona media del espectrómetro |
| `--vis-bar-top` | Zona alta del espectrómetro |
| `--vis-peak` | Línea de pico descendente del espectrómetro y chispas 8-bit |

### Botonera general, transporte SVG y botones circulares de cierre (`.close-orb`)
| Variable | Rol |
|---|---|
| `--btn-bg` | Fondo de botones (admite degradado metálico) |
| `--btn-text` | Texto de botones (`PIN`, `EQ`, `PL`, `SHUFFLE`, `IMP`, `EXP`, `CLR`, `JMP`) |
| `--btn-hi` / `--btn-lo` | Bordes biselados claro/oscuro de botones |
| `--danger-btn-bg` / `--danger-btn-text` / `--danger-btn-hi` / `--danger-btn-lo` | Paleta roja suave para acciones destructivas (`CLR`, popups, `FUENTE BORRADA`) |
| `--ctrl-inset-hi` / `--ctrl-inset-lo` | Relieve interior de las teclas de transporte |
| `--ctrl-icon-fill` / `--ctrl-icon-stroke` / `--ctrl-icon-shine` | Relleno, contorno y brillo de los iconos SVG grabados (`Prev/Play/Pause/Stop/Next/Eject`) |
| `--ctrl-active-fill` / `--ctrl-active-stroke` | Icono SVG cuando `Play` o `Pause` está activo |
| `--close-well` | Hueco circular oscuro exterior del botón táctil de cierre (`.close-orb`) |
| `--close-cap-hi` / `--close-cap-lo` | Degradado radial de la tapa circular del botón de cierre |
| `--close-ring` / `--close-outer-hi` / `--close-inner-lo` | Biseles e iluminación interior/exterior del botón `.close-orb` |
| `--close-x` / `--close-glow` | Color rojo y resplandor de la `×` central en `.close-orb` |

### Sliders de Volumen y Balance
| Variable | Rol |
|---|---|
| `--vol-track` | Degradado de la pista de volumen |
| `--bal-track` | Degradado simétrico de la pista de balance L/R |

### Cápsula de búsqueda/URL, resultados, pestañas y modo `Descubrir`
| Variable | Rol |
|---|---|
| `--url-pill-bg` / `--url-pill-border` | Fondo y borde de la cápsula de búsqueda y URL |
| `--url-badge-bg` / `--url-badge-fg` | Círculo izquierdo y trazo del globo terráqueo SVG |
| `--url-submit-bg` / `--url-submit-fg` | Fondo e icono del botón de lupa (`🔍`) |
| `--search-glow-border` / `--search-glow-outer` / `--search-glow-inner` | Borde y halo luminoso del panel flotante de búsqueda y desplegables |
| `--search-shadow-drop` / `--search-scrim` | Sombra proyectada y velo de fondo del panel de resultados |
| `--tab-bg` / `--tab-active-bg` / `--tab-border` / `--tab-active-accent` | Pestaña-selector de playlists normales |
| `--discover-accent` | Acento naranja principal del botón `🔥`, pestaña `Descubrir`, modal y popover `♪+` |
| `--discover-dim` | Fondo/resplandor translúcido naranja de `Descubrir` |
| `--discover-border` | Borde naranja del botón `🔥`, popover y modal de `Descubrir` |
| `--discover-tab-accent` | Línea superior de `2px` cuando la pestaña `Descubrir` está activa |

### Lista de reproducción y Modo Mini Walkman (`272 × 52 px`)
| Variable | Rol |
|---|---|
| `--pl-bg` / `--pl-text` | Fondo y texto base de la lista de canciones |
| `--pl-active-bg` / `--pl-active-text` | Pista en reproducción (y hover del menú contextual) |
| `--mini-shell-bg` / `--mini-btn-bg` / `--mini-nav-color` | Carcasa, botones radiales y flechas del reproductor flotante Mini Walkman |

---

## 4. Mapa de selectores clave (para personalizar a fondo)

| Selector | Elemento |
|---|---|
| `.player-shell` | Marco exterior completo de la ventana (admite `background: transparent` para siluetas PNG) |
| `.titlebar`, `.brand-name` | Barra superior y título `WENAMP` (puedes renombrarlo en tu skin ocultando texto y usando `::after`) |
| `.main-module`, `.deck`, `.eq-module`, `.playlist-section` | Los 3 módulos principales (aplica `background: var(--chassis)` si `--chassis` es degradado o imagen) |
| `.lcd-left`, `.marquee-box`, `.spec-box` | Pantallas LCD de reloj, marquesina y `kbps`/`kHz` |
| `.seek-slider::-webkit-slider-runnable-track`, `.seek-slider::-webkit-slider-thumb` | Carril y deslizador de progreso |
| `.bal-track`, `.bal-thumb` | Pista y deslizador de balance L/R |
| `.transport-cluster`, `.ctrl-btn`, `.ctrl-icon` | Botones de reproducción e iconos SVG |
| `.led-btn`, `.btn-led` | Botones con LED (`EQ`, `PL`, `SHUFFLE`, `RPT`) |
| `.close-orb`, `.close-orb-sm`, `.close-orb-svg` | Botones circulares táctiles de cierre (EQ, búsqueda, filtro, modales) |
| `.eq-panel`, `.eq-vslider`, `.eq-vslider::-webkit-slider-thumb` | Ecualizador de 10 bandas y faders verticales |
| `.url-pill`, `.url-pill-badge`, `.url-pill-submit`, `.url-ghost-suffix` | Cápsula unificada de búsqueda/URL y autocompletado fantasma palabra a palabra |
| `.search-results-panel`, `.search-result-item`, `.search-badge-official`, `.search-add-btn`, `.search-backdrop` | Panel flotante de resultados de búsqueda y velo de fondo |
| `.pl-tab`, `.pl-tab-selector`, `.pl-tab.is-discover`, `.pl-tab-discover` | Barra de 2 huecos (selector de playlists + hueco reservado `Descubrir`) y botón `🔥` |
| `.pl-picker-menu`, `.pl-picker-item` | Menú desplegable vertical de playlists guardadas |
| `.track-list`, `.track-item`, `.track-item.active`, `.track-badge-dead`, `.track-add-pl`, `.track-rm` | Filas de pistas, etiqueta roja `FUENTE BORRADA`, botón `♪+` de `Descubrir` y botón `×` |
| `.track-pl-popover`, `.track-pl-popover-item` | Popover flotante para copiar canciones de `Descubrir` a playlists guardadas |
| `.pl-bottom-btn`, `.pl-bottom-btn-danger`, `.pl-filter-btn`, `.pl-footer-time` | Botonera inferior `IMP / EXP / CLR`, contador de tiempo y botón `JMP` |
| `.confirm-card`, `.discover-card`, `.shortcuts-card` | Modales de confirmación, selector de semilla `Descubrir` y atajos |
| `.ctx-menu`, `.ctx-item` | Menú contextual propio (clic derecho) |
| `.statusbar`, `.engine-badge` | Barra de estado inferior e indicador interactivo del motor `yt-dlp` |
| `.mini-pill`, `.mini-lcd`, `.mini-play-btn`, `.mini-nav-btn`, `.mini-expand-btn` | Reproductor flotante Mini Walkman (`272×52`) |

---

## 5. Plantilla base lista para editar

Guárdala como `skins/mi-skin.css` (o como `skins/mi-pack/skin.css` si vas a añadir imágenes/fuentes locales en `assets/`):

```css
/* WenAmp Skin: Mi Skin Personalizada */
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

## 6. Prompt maestro para generar skins con IA

Copia y pega este prompt junto con `SKINS_GUIDE.md` en tu IA favorita y cambia la línea del estilo:

```text
Actúa como diseñador UI experto en reproductores retro y CSS.
Crea una skin personalizada para WenAmp siguiendo ESTRICTAMENTE el contrato de variables y reglas de seguridad de SKINS_GUIDE.md.

Estilo deseado: [ESCRIBE AQUÍ TU IDEA, ej: "Game Boy Classic verde oliva", "Windows 98 gris clásico", "Frutiger Aero cristal azul", "Cyberpunk 2077 amarillo/negro", "Sony Walkman plata cepillado", "Evangelion NERV naranja/negro"].

Requisitos obligatorios:
1. Devuelve SOLO un bloque de código CSS listo para guardar como `skins/<nombre-en-kebab-case>.css` (solo a-z, 0-9, -, _).
2. PROHIBIDO usar `@import`, `url(`, `javascript:`, `expression(`, `</style`, `behavior:` o `-moz-binding` (en skin de 1 archivo ni en comentarios; si el usuario pide explícitamente un Skin Pack en carpeta, usa solo `url("./assets/...")` relativos locales y nunca URLs externas).
3. Tamaño máximo 64 KB (256 KB si es Skin Pack en carpeta). Cero recursos externos o CDNs.
4. Define TODAS las variables de `:root` listadas en SKINS_GUIDE.md (incluyendo `--discover-*`, `--close-*`, `--search-glow-*` y `--mini-*`) asegurando buen contraste en LCD, playlist, botones, EQ, búsqueda, desplegable de playlists, Descubrir, popovers, cierres `.close-orb` y modo Mini Walkman (`272x52`).
5. Incluye detalles extra de personalidad en selectores clave (`.seek-slider::-webkit-slider-thumb`, `.lcd-left`, `.ctrl-btn`, `.close-orb`, `.search-results-panel`, `.pl-picker-menu`, `.mini-pill`) sin romper el layout.
```
