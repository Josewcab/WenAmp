> **Idioma:** **Español** | [English](README.en.md) · **Web oficial:** [josewcab.github.io/WenVox](https://josewcab.github.io/WenVox/)

# WenVox

Reproductor de escritorio ligero y minimalista inspirado en los reproductores clásicos de los 2000, con filosofía **NewPipe**: reproduce playlists de YouTube, SoundCloud, Bandcamp y archivos locales **sin cortes, sin cuentas y sin telemetría**.

Construido con **Tauri v2 (Rust)** en el backend y **HTML / CSS / JavaScript puro** (sin frameworks ni CDNs) en el frontend.

---

## Características principales
* **Estética retro clásica + Skins CSS y Skin Packs comunitarios** (`skins/`): incluye *Classic*, *Minimal Dark*, *Retro Amber* y *Paper Light*. Soporta tanto skins ligeras de 1 archivo (`.css`) como **Skin Packs en carpeta** (`skins/<id>/skin.css` + `assets/` con texturas, sprites, siluetas transparentes PNG y fuentes pixel locales, 100% offline y sandboxed).
* **Búsqueda musical curada + autocompletado fantasma**: barra unificada de búsqueda/URL con motor nativo rápido en Rust (`SearchRanker`) que prioriza `OFFICIAL AUDIO`, ordena por moda de duración limpia y reproducciones, ofrece autocompletado palabra a palabra estilo terminal (`Tab` / `→` / `↑↓`) basado en tu historial local y auto-limpieza tras inactividad.
* **Descubrir (modo Estricto o Libre + audio limpio automático)**: pestaña naranja independiente (`DiscoverRanker`) que extrae tags de consenso por moda (con filtro anti-spam SEO en 11 idiomas), aplica enfriamiento por artista, evita videoclips con intros eternas resolviendo automáticamente a `- Topic` / `Official Audio` o `Lyrics` limpios en segundo plano, y guarda tus hallazgos en cualquier playlist con el botón rápido `♪+` y efecto de brasas 16-bit.
* **Teclas multimedia y auriculares nativos en los 3 sistemas**: control global desde teclado, auriculares Bluetooth y panel del sistema (**Windows SMTC**, **macOS Now Playing / AirPods** y **Linux MPRIS2** puro en Rust) sin abrir la ventana.
* **Visor técnico real + Mini-Barra Walkman (`272 × 52 px`)**: reloj LCD con 3 modos (*transcurrido* / *restante de pista* / *restante de playlist*, compatible con Shuffle), marquesina deslizante, `kbps`, `kHz`, `stereo`, espectrómetro/onda en Canvas, modo mini flotante siempre encima (`PIN` visible en todos los Spaces y apps a pantalla completa en macOS).
* **Ecualizador gráfico de 10 bandas (`70 Hz` – `16 kHz`)**: `PREAMP`, botón `ON` (bypass sin clics), `AUTO` (limitador suave anti-clipping), curva en vivo, balance L/R y 10 presets clásicos.
* **Organización real de playlists en disco**: selector desplegable vertical estilizado por skin + hueco reservado para `Descubrir`, guardado automático individual en `data/playlists/<Nombre>.wenvox.json` (con migración transparente de `.wenamp.json`), auto-scroll a la pista activa en Shuffle/Descubrir, exportación/importación, audio local (`⏏`), arrastre con partículas 8-bit, salto rápido (`JMP` / `J`) y detección de pistas eliminadas (`FUENTE BORRADA`).
* **Actualizador oficial integrado de `yt-dlp`**: comprobación silenciosa de nuevas versiones oficiales en `github.com/yt-dlp/yt-dlp` con verificación obligatoria SHA-256 (`SHA2-256SUMS`) e intercambio atómico con rollback desde la propia barra de estado.
* **Confinamiento y privacidad**: reglas estrictas definidas en [`.gemini/GEMINI.md`](.gemini/GEMINI.md) (sin cookies del navegador, sin telemetría, proxy exclusivo en `127.0.0.1` con token de sesión y protección anti-SSRF).

---

## Uso y compilación

### Requisitos en desarrollo (Windows, Linux y macOS)
* **Node.js** (v20+) y **Rust / Cargo**
* **Linux:** `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf` y plugins de GStreamer (`gstreamer1.0-plugins-good`, `gstreamer1.0-plugins-bad`, `gstreamer1.0-libav`)
* **macOS:** Xcode Command Line Tools (`xcode-select --install`)
* **`yt-dlp`:** coloca el binario oficial en `bin/yt-dlp/` (`yt-dlp.exe` en Windows, `yt-dlp` con `chmod +x` en Linux/macOS); si no existe, usa `yt-dlp` del `PATH` (o `/opt/homebrew/bin/yt-dlp` en macOS).

### Comandos
```bash
# Desarrollo con recarga automática (Windows / Linux / macOS)
npm run dev

# Compilar instalador nativo para tu sistema (NSIS en Windows, AppImage/.deb en Linux, .dmg en macOS)
npm run build

# Compilar versión portable autocontenida en Windows (dist/WenVox/WenVox.exe)
npm run build:portable

# Ejecutar tests de seguridad y ranking del backend Rust
cd src-tauri && cargo test
```

> El script `npm run build:portable` actualiza `dist/WenVox/WenVox.exe` y `dist/WenVox/skins/` **sin borrar** tus playlists (`dist/WenVox/data/`), archivos locales (`dist/WenVox/media/`) ni la carpeta `dist/WenVox/bin/yt-dlp/` ya escaneada por Windows Defender.

### Añadir o crear tu propia skin o Skin Pack (manualmente o con IA)
Coloca un archivo `.css` o una carpeta **Skin Pack** (`skins/<id>/skin.css` + `assets/` + `skin.json` opcional) dentro de `skins/` y aparecerá automáticamente al abrir el desplegable de skins **sin necesidad de reiniciar**.

Consulta la guía completa pensada tanto para humanos como para IAs en [`SKINS_GUIDE.md`](SKINS_GUIDE.md) (incluye Skin Packs con imágenes/fuentes locales, todas las variables CSS, selectores clave, reglas de seguridad, plantilla base y prompt maestro).

---

## Cómo actualizar la herramienta y las librerías

WenVox está diseñado para que el mantenimiento frente a cambios de YouTube sea rápido y **no obligue a recompilar el ejecutable**.

### 1. Actualizar `yt-dlp` (cuando YouTube cambie sus métodos)
Todo el acoplamiento con YouTube y otros portales vive fuera de `WenVox.exe`, en la carpeta `bin/yt-dlp/`. **No necesitas recompilar Rust ni tocar el proyecto.**

* **Opción recomendada (desde dentro de WenVox):** haz clic en el indicador `yt-dlp` en la esquina inferior derecha (o clic derecho → *Actualizar motor yt-dlp*). WenVox descarga exclusivamente desde `github.com/yt-dlp/yt-dlp`, verifica el hash **SHA-256** contra el manifiesto oficial `SHA2-256SUMS` y sustituye el binario en caliente sin reiniciar.
* **Opción CLI (`yt-dlp -U`):**
  ```powershell
  # En tu versión portable:
  .\dist\WenVox\bin\yt-dlp\yt-dlp.exe -U

  # En tu carpeta de desarrollo (si la usas):
  .\bin\yt-dlp\yt-dlp.exe -U
  ```
* **Opción manual:** descarga el binario oficial desde `https://github.com/yt-dlp/yt-dlp/releases` y reemplázalo en `bin/yt-dlp/`. Tus playlists en `data/playlists/*.wenvox.json` y ajustes en `data/settings.json` no se ven afectados.

### 2. Actualizar dependencias de Rust y Tauri (mantenimiento periódico)
Las librerías de Rust (`tauri`, `axum`, `reqwest`, `tokio`, `serde`, `url`) **no dependen de los cambios de YouTube**, pero conviene actualizarlas cada varios meses para recibir parches de seguridad:

```powershell
# 1. Actualizar crates respetando versiones compatibles en Cargo.lock
cd src-tauri
cargo update
cargo test

# 2. Volver a la raíz y revisar dependencias de desarrollo de npm
cd ..
npm update
npm audit

# 3. Recompilar el ejecutable portable
npm run build:portable
```

---

## Arquitectura de carga y reproducción (Referencia para cambiar de motor)

Si en el futuro hiciera falta sustituir `yt-dlp` por otra librería, extractor nativo o binario externo, la arquitectura está desacoplada en **4 etapas independientes**:

```text
[URL del usuario]
      │
      ▼
1. Búsqueda, Descubrir y Listado (lib.rs + youtube.rs + search_ranker.rs + discover_ranker.rs)
   ├─ Búsqueda musical curada ────────────────────────► youtube.rs (/youtubei/v1/search) + SearchRanker
   ├─ Descubrir (radio efímera por semilla) ──────────► youtube.rs (/youtubei/v1/next RD<id>) + DiscoverRanker
   ├─ Playlists públicas de YouTube (PL/OLAK/UU/FL) ──► youtube.rs (/youtubei/v1/browse, ~250 ms)
   └─ Resto / vídeos sueltos / fallback ──────────────► ytdlp.rs (--flat-playlist --dump-single-json)
      │
      ▼
2. Extracción de candidatos de audio (ytdlp.rs -> Vec<ResolvedAudio>)
   └─ Ejecuta yt-dlp sin shell usando perfiles modulares (`EXTRACTION_PROFILES`):
      • `fast_no_js` (primario): `--no-js-runtimes` (~1,7 s, 128–160 kbps AAC/Opus, sin Node/Deno).
      • `default_js_fallback` (respaldo automático): clientes y runtime por defecto de yt-dlp si el primario falla.
      │
      ▼
3. Validación anti-SSRF + Sondeo de principio y final (lib.rs + proxy.rs)
   ├─ Valida esquema https:// + DNS contra IPs privadas/loopback (security.rs).
   ├─ Sondea bytes=0-1 y bytes=(total-2)-(total-1) en cualquier stream > 64 B (probe_stream_full)
   │  y cortocircuita clientes con 403 para saltar de inmediato al perfil de respaldo.
   └─ Reintenta perfiles de extracción automáticamente y recupera en 1 paso si una URL en caché caduca.
      │
      ▼
4. Proxy local en 127.0.0.1 + Cadena Web Audio API (proxy.rs -> src/app.js)
   ├─ Proxy Axum solo en 127.0.0.1:<puerto> con token aleatorio por sesión:
   │  • GET /stream/<token>/<id> (remoto)
   │  • GET /local/<token>/<archivo> (confinado en media/)
   │  • GET /skin/<token>/<skin_id>/<asset> (assets estáticos locales de Skin Packs)
   ├─ Reenvía Range en bloques acotados de 1 MB para googlevideo.com (evita 403 y throttling)
   │  usando IPv4 forzado (coincide con yt-dlp --force-ipv4) y cabeceras CORS estrictas.
   └─ <audio crossorigin="anonymous"> entra a Web Audio API (32-bit float):
      Source -> Preamp (Gain) -> 10x EQ (BiquadFilter) -> Limiter (DynamicsCompressor)
      -> Balance (StereoPanner) -> Analyser (Visualizador) -> Salida
```

### Cómo cambiar `yt-dlp` por otro extractor en el futuro
El resto de la aplicación (`proxy.rs`, `security.rs`, `storage.rs` y todo `src/`) **no depende de `yt-dlp`**. Solo necesitas reemplazar o añadir un proveedor que devuelva la estructura `ResolvedAudio` definida en `src-tauri/src/ytdlp.rs`:

```rust
pub struct ResolvedAudio {
    pub format_id: String,            // Identificador del formato (ej. "140", "251")
    pub client_tag: String,           // Etiqueta del cliente/fuente para logs
    pub stream_url: Url,              // URL directa HTTPS del flujo de audio
    pub headers: Vec<(String, String)>, // Cabeceras seguras necesarias (User-Agent, etc.)
    pub content_type: String,         // MIME reproducible por WebView2 (audio/mp4, audio/webm, audio/mpeg...)
    pub bitrate: Option<u32>,         // Bitrate en kbps para el visor LCD
    pub title: String,
    pub artist: String,
    pub duration: Option<f64>,
}
```

### Puntos técnicos clave a conservar si se cambia de librería
1. **Misma pila IP (IPv4/IPv6)**: YouTube vincula cada URL de `googlevideo.com` a la IP desde la que se extrajo. El extractor y el proxy HTTP (`reqwest`) deben salir siempre por la misma familia IP (actualmente ambos fuerzan **IPv4**).
2. **Rangos acotados (`Range: bytes=N-M`)**: algunos nodos/clientes de YouTube rechazan rangos abiertos (`bytes=0-`) con `403` o aplican *throttling*; `proxy.rs` los acota automáticamente en bloques de 1 MB ajustados al `total_len` real.
3. **Verificación de inicio y cola (`probe_stream_full`)**: probar solo `bytes=0-1` no basta en YouTube, porque algunos clientes sirven el primer MB y devuelven `403` después. Sondear también los últimos 2 bytes garantiza que la canción entera es accesible.
4. **Resolución bajo demanda + caché temporal**: las URLs directas caducan al cabo de unas horas; `app.js` las cachea en memoria 20 minutos, precarga solo la pista siguiente tras 1,5 s de reproducción estable y borra la entrada si ocurre un error.
5. **Diagnóstico de rendimiento**: todas las fases (extracción, sondeo `start`/`tail`, TTFB del proxy y tiempos de UI) se registran en `data/perf.log` (rotado automáticamente a 512 KB).

### Estrategia de resiliencia frente a futuros cambios de YouTube (Zero-Telemetry)
YouTube modifica periódicamente sus requisitos anti-scraping (clientes, PO-tokens o retos JavaScript). WenVox está preparado para detectarlo y adaptarse con mínimo mantenimiento **sin enviar telemetría a ningún servidor**:

1. **Perfiles modulares (`EXTRACTION_PROFILES` en `src-tauri/src/ytdlp.rs`)**:
   - **Primario (`fast_no_js`)**: usa `--no-js-runtimes` para extraer en ~1,7 s a 128–160 kbps sin requerir Node.js ni Deno en el equipo del usuario.
   - **Respaldo automático (`default_js_fallback`)**: si el primario falla o devuelve `403`, escala automáticamente a los clientes por defecto de `yt-dlp`.
2. **Enchufe preparado para runtime JS local (`bin/js/`)**:
   - `storage.rs` detecta automáticamente `bin/js/deno.exe`, `bin/js/qjs.exe` (QuickJS) o `bin/js/node.exe` si existen dentro de la carpeta de la aplicación y se los pasa a `yt-dlp` únicamente en el perfil de respaldo (`--js-runtimes <tipo>:<ruta>`).
   - Hoy no se empaqueta ningún runtime JS para mantener el instalador ligero (~21 MB); si YouTube pasara a exigir JS obligatorio en todos los clientes, basta colocar `qjs.exe` o `deno.exe` en `bin/js/` y añadirlo a `bundle.resources` sin reescribir lógica.
3. **Alerta de cambio de política + diagnóstico anónimo de 1 clic**:
   - Si todos los perfiles fallan por `403`, falta de runtime JS o verificación de YouTube, el backend registra `[extract.policy_alert]` en `data/perf.log` y la interfaz muestra un aviso con un botón **"Copiar diagnóstico"** que genera una línea 100% anónima (versión de WenVox, versión de `yt-dlp`, estado de `js`, motivo y perfiles probados — sin URLs ni datos personales) lista para pegar en GitHub Issues o Releases.

---

## Licencia y aviso legal

* **Licencia:** publicado bajo licencia [MIT](LICENSE) (`Copyright (c) 2026 AmaruDev`).
* **Aviso legal (Disclaimer):** WenVox es un proyecto independiente de código abierto inspirado en la estética y ergonomía de los reproductores de escritorio clásicos de finales de los 90 y 2000. **No está afiliado, avalado ni asociado con Winamp / Llama Group, YouTube / Google ni Sony.** Todos los recursos visuales, iconos y código fuente son originales.
