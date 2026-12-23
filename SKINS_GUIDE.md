> **Idioma:** **Español** | [English](SKINS_GUIDE.en.md)

# WenAmp — Guía de Creación de Skins (Humanos e IA)

WenAmp permite cambiar por completo su aspecto visual mediante **un único archivo `.css`** sin recompilar el programa. Puedes modificar solo los colores o rediseñar por completo chasis, botones, ecualizador, pestañas, lista y el modo Mini Walkman usando CSS puro.

> **Pensada para IA:** Puedes adjuntar o pegar este archivo entero en ChatGPT, Claude, Gemini o cualquier otra IA junto al prompt del final para generar skins válidas al primer intento.

---

## 1. Dónde guardar tu skin

Coloca tu archivo `.css` en la carpeta `skins/` de WenAmp:

| Modo de uso | Ruta de la carpeta `skins/` |
|---|---|
| **Instalado en Windows (`WenAmp_x64-setup.exe`)** | `%LOCALAPPDATA%\WenAmp\skins\` *(junto a `WenAmp.exe`)* |
| **Versión portátil** | `<carpeta de WenAmp>\skins\` *(junto a `WenAmp.exe`)* |
| **Desarrollo** | `skins\` en la raíz del repositorio |

- **Detección automática:** al abrir el desplegable de skins (arriba a la izquierda en WenAmp), la app re-escanea la carpeta `skins/` automáticamente. No hace falta reiniciar.
- **Nombre automático en el selector:** el nombre del archivo se convierte en el nombre visible (`synthwave-84.css` → **Synthwave 84**, `gameboy_pocket.css` → **Gameboy Pocket**).

---

## 2. Reglas estrictas de seguridad (OBLIGATORIO para humanos e IAs)

Antes de aplicar cualquier skin, el motor Rust (`src-tauri/src/security.rs`) valida el archivo. **Si se incumple cualquiera de estas reglas, la skin será rechazada:**

1. **Nombre de archivo válido:** únicamente caracteres ASCII `a-z`, `A-Z`, `0-9`, `-` y `_`, terminado en `.css`. Sin espacios, sin tildes, sin símbolos especiales.
2. **Tamaño máximo:** `64 KB` (`65536` bytes).
3. **Tokens estrictamente prohibidos** (ni siquiera dentro de comentarios):
   - `@import`
   - `url(`
   - `javascript:`
   - `expression(`
   - `</style`
   - `behavior:`
   - `-moz-binding`
4. **Cero recursos externos y cero imágenes:** no uses Google Fonts ni `url(...)` (ni siquiera `data:image/...`).
   - Para texturas, metal cepillado, fibra de carbono, rejillas CRT o patrones retro, usa **degradados CSS puros** (`linear-gradient`, `repeating-linear-gradient`, `radial-gradient`, `conic-gradient`), `box-shadow`, `text-shadow`, `border` y `@keyframes`.
5. **Solo fuentes locales del sistema** (por ejemplo `"Segoe UI"`, `"Tahoma"`, `"Verdana"`, `"Cascadia Mono"`, `"Consolas"`, `"Courier New"`, `monospace`, `sans-serif`).

---

## 3. Contrato completo de variables CSS (`:root`)

Todas las skins se cargan en `<style id="skin-style">` **después** de `src/styles.css`. Sobrescribiendo las variables de `:root` ya transformas toda la aplicación, incluidos los `<canvas>` (espectrómetro, mini-EQ y partículas 8-bit).

### Chasis, superficies y tipografía
| Variable | Rol | Ejemplo (`classic`) |
|---|---|---|
| `--bg` | Fondo base de respaldo | `#171c2b` |
| `--chassis` | Fondo principal del chasis (admite degradado) | `linear-gradient(180deg, #2d354c 0%, #1f2538 55%, #191e2e 100%)` |
| `--chassis-hi` | Borde iluminado superior/izquierdo del bisel 3D | `#556387` |
| `--chassis-lo` | Borde sombreado inferior/derecho del bisel 3D | `#0c0f18` |
| `--surface` | Barras de título, menús contextuales y barra de estado | `#252c40` |
| `--surface-elev` | Superficies elevadas / hover | `#2f3850` |
| `--border` | Borde general exterior y separadores | `#404b69` |
| `--groove-color` | Líneas horizontales grabadas en las barras de título | `rgba(210, 224, 255, 0.28)` |
| `--text` | Texto principal de UI | `#e6ecf8` |
| `--text-muted` | Texto secundario / etiquetas tenues | `#98a4c2` |
| `--accent` | Color de acento principal (LEDs activos, foco, partículas) | `#2eff57` |
| `--accent-dim` | Halo/resplandor translúcido del acento | `rgba(46, 255, 87, 0.16)` |
| `--warn` | Estado de carga / aviso (spinner, partículas) | `#f5b935` |
| `--danger` | Errores / acciones destructivas (borrar, silenciar) | `#f05454` |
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

### Botonera general y transporte SVG (`Prev / Play / Pause / Stop / Next / Eject`)
| Variable | Rol |
|---|---|
| `--btn-bg` | Fondo de botones (admite degradado metálico) |
| `--btn-text` | Texto de botones (`PIN`, `EQ`, `PL`, `SHUFFLE`, `IMP`, `EXP`, `CLR`) |
| `--btn-hi` | Borde biselado claro del botón |
| `--btn-lo` | Borde biselado oscuro del botón |
| `--danger-btn-bg` | Fondo rojo suave para acciones peligrosas (`CLR`, botón destructivo en popups) |
| `--danger-btn-text` | Texto del botón destructivo suave |
| `--danger-btn-hi` | Borde biselado claro del botón destructivo |
| `--danger-btn-lo` | Borde biselado oscuro del botón destructivo |
| `--ctrl-inset-hi` | Brillo interior superior-izquierdo de las teclas de transporte |
| `--ctrl-inset-lo` | Sombra interior inferior-derecha de las teclas de transporte |
| `--ctrl-icon-fill` | Relleno de los iconos SVG grabados (`Prev`, `Play`, `Pause`, `Stop`, `Next`, `Eject`) |
| `--ctrl-icon-stroke` | Contorno grabado de los iconos SVG de transporte |
| `--ctrl-icon-shine` | Brillo de relieve inferior-derecho del icono SVG |
| `--ctrl-active-fill` | Relleno del icono SVG cuando `Play` o `Pause` está activo |
| `--ctrl-active-stroke` | Contorno del icono SVG activo |

### Sliders de Volumen y Balance
| Variable | Rol |
|---|---|
| `--vol-track` | Degradado de la pista de volumen |
| `--bal-track` | Degradado simétrico de la pista de balance L/R |

### Cápsula de búsqueda/URL, panel de resultados y pestañas de Playlists
| Variable | Rol |
|---|---|
| `--url-pill-bg` | Fondo de la cápsula de búsqueda y URL |
| `--url-pill-border` | Borde de la cápsula de búsqueda y URL |
| `--url-badge-bg` | Círculo izquierdo que aloja el globo terráqueo SVG |
| `--url-badge-fg` | Color del trazo del globo terráqueo SVG |
| `--url-submit-bg` | Fondo del botón circular de lupa (`🔍`) dentro de la cápsula |
| `--url-submit-fg` | Color del icono de lupa (`🔍`) dentro de la cápsula |
| `--search-glow-border` | Borde luminoso del panel flotante de resultados de búsqueda |
| `--search-glow-outer` | Halo exterior suave del panel de resultados |
| `--search-glow-inner` | Resplandor interior del panel y filas de búsqueda |
| `--search-shadow-drop` | Sombra proyectada del panel de resultados |
| `--search-scrim` | Velo translúcido que ensombrece el fondo mientras el panel está abierto |
| `--tab-bg` | Fondo de pestañas de playlist inactivas |
| `--tab-active-bg` | Fondo de la pestaña de playlist activa |
| `--tab-border` | Borde de las pestañas |
| `--tab-active-accent` | Línea superior de `2px` en la pestaña activa |

### Lista de reproducción
| Variable | Rol |
|---|---|
| `--pl-bg` | Fondo de la caja de la lista de canciones |
| `--pl-text` | Color del texto de las pistas |
| `--pl-active-bg` | Fondo de la pista en reproducción (y hover del menú contextual) |
| `--pl-active-text` | Texto de la pista en reproducción |

### Modo Mini Walkman (`272 × 52 px`)
| Variable | Rol |
|---|---|
| `--mini-shell-bg` | Carcasa de la cápsula flotante mini |
| `--mini-btn-bg` | Fondo radial de los botones redondos (Play, Prev, Next) |
| `--mini-nav-color` | Color de las flechas `◀◀` / `▶▶` del modo mini |

---

## 4. Mapa de selectores clave (para personalizar a fondo)

Si quieres ir más allá de los colores y cambiar geometría, texturas, pulgares o animaciones, estos son los selectores principales:

| Selector | Elemento |
|---|---|
| `.player-shell` | Marco exterior completo de la ventana |
| `.titlebar`, `.brand` | Barra superior y título `WENAMP` |
| `.main-module`, `.deck`, `.eq-module`, `.playlist-section` | Los 3 módulos principales (aplica aquí `background: var(--chassis)` si `--chassis` es un degradado) |
| `.lcd-left`, `.marquee-box`, `.spec-box` | Pantallas LCD de reloj, título y `kbps`/`kHz` |
| `.seek-slider::-webkit-slider-runnable-track` | Carril de la barra de progreso |
| `.seek-slider::-webkit-slider-thumb` | Botón deslizante de progreso (ej. barra dorada estilo Winamp) |
| `.bal-track`, `.bal-thumb` | Pista y deslizador de balance L/R |
| `.transport-cluster`, `.ctrl-btn`, `.ctrl-icon` | Bloque de botones de reproducción e iconos SVG |
| `.led-btn`, `.btn-led` | Botones con LED (`EQ`, `PL`, `SHUFFLE`, `RPT`) |
| `.eq-panel`, `.eq-vslider`, `.eq-vslider::-webkit-slider-thumb` | Ecualizador de 10 bandas y faders verticales |
| `.url-pill`, `.url-pill-badge`, `.url-pill-submit` | Cápsula unificada de búsqueda/URL con globo y lupa (`🔍`) |
| `.search-results-panel`, `.search-result-item`, `.search-badge-official`, `.search-result-dur`, `.search-add-btn`, `.search-backdrop` | Panel flotante de resultados de búsqueda, badge `OFFICIAL AUDIO`, duración, botón `+` y velo de fondo |
| `.pl-tab`, `.pl-tab.active`, `.pl-tab-count` | Pestañas de playlists |
| `.track-list`, `.track-item`, `.track-item.active`, `.track-name`, `.track-sub`, `.track-dur` | Filas de la lista de reproducción |
| `.pl-bottom-btn`, `.pl-bottom-btn-danger`, `.pl-filter-btn`, `.pl-footer-time` | Botones inferiores `IMP / EXP / CLR`, contador de tiempo y botón de salto rápido `J` |
| `.confirm-card`, `.shortcuts-card` | Popups de confirmación, avisos y ventana de atajos |
| `.ctx-menu`, `.ctx-item` | Menú contextual propio (clic derecho) |
| `.statusbar` | Barra de estado inferior |
| `.mini-pill`, `.mini-lcd`, `.mini-play-btn`, `.mini-nav-btn`, `.mini-expand-btn` | Reproductor flotante Mini Walkman (`272×52`) |

> **Nota sobre degradados en `--chassis` y `--btn-bg`:** Si usas `linear-gradient(...)` en `--chassis`, asegúrate de añadir `.main-module, .deck, .eq-module, .playlist-section { background: var(--chassis); }` (igual que en `skins/classic.css`).

---

## 5. Plantilla base lista para editar

Guárdala como `skins/mi-skin.css`:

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

Copia y pega este prompt junto con el archivo `SKINS_GUIDE.md` en tu IA favorita y cambia únicamente la línea del estilo:

```text
Actúa como diseñador UI experto en reproductores retro y CSS puro.
Crea una skin personalizada para WenAmp siguiendo ESTRICTAMENTE las especificaciones y reglas de seguridad de SKINS_GUIDE.md.

Estilo deseado: [ESCRIBE AQUÍ TU IDEA, ej: "Game Boy Classic verde oliva", "Windows 98 gris clásico", "Frutiger Aero cristal azul", "Cyberpunk 2077 amarillo/negro", "Sony Walkman plata cepillado", "Evangelion NERV naranja/negro"].

Requisitos obligatorios:
1. Devuelve SOLO un bloque de código CSS listo para guardar como `skins/<nombre-en-kebab-case>.css` (solo a-z, 0-9, -, _).
2. PROHIBIDO usar `@import`, `url(`, `javascript:`, `expression(`, `</style`, `behavior:` o `-moz-binding` (ni en comentarios).
3. Tamaño máximo 64 KB. Cero imágenes externas o data-URI; usa degradados CSS, sombras y bordes para crear texturas y volumen.
4. Define TODAS las variables de `:root` listadas en SKINS_GUIDE.md asegurando buen contraste legible en: LCD, playlist (normal y activa), botones (incluidos destructivos suaves), EQ, cápsula y panel de búsqueda (con borde luminoso y velo), pestañas, popups, menú contextual y modo Mini Walkman (`272x52`).
5. Incluye detalles extra de personalidad en selectores clave (como `.seek-slider::-webkit-slider-thumb`, `.lcd-left`, `.ctrl-btn`, `.search-results-panel`, `.mini-pill` o `.track-item.active`) sin romper el layout ni las medidas de los contenedores.
```
