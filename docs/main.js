(() => {
  const REPO = "Josewcab/WenVox";
  const FALLBACK_RELEASE_URL = `https://github.com/${REPO}/releases/latest`;

  // ---- Bilingual Copy (ES / EN) ----
  const STRINGS = {
    es: {
      "nav.features": "Características",
      "nav.discover": "Descubrir",
      "nav.skins": "Skins",
      "nav.download": "Descargar",
      "nav.first_run": "Primera vez",
      "hero.eyebrow": "RUST + TAURI V2 · OPEN SOURCE · WINDOWS · MACOS · LINUX",
      "hero.title": 'Vuelve a escuchar música<br /><span class="accent-text">como antes.</span>',
      "hero.subtitle": "El reproductor de escritorio de los 2000, traído al presente: abre tus listas, ajusta el ecualizador y escucha tu música sin cortes, sin cuentas y sin depender del navegador.",
      "hero.src_local": "MP3 · FLAC · Local",
      "hero.dl_default": "Descargar WenVox",
      "hero.dl_win": "Descargar para Windows (.exe)",
      "hero.dl_mac": "Descargar para macOS (.dmg)",
      "hero.dl_lin": "Descargar para Linux (.AppImage)",
      "hero.all_platforms": "Todas las plataformas",
      "hero.dl_meta_default": "Windows (.exe / Portable) · macOS Universal (.dmg) · Linux (.AppImage / .deb)",
      "stat.size": "Binario nativo",
      "stat.ads": "Cortes ni registros",
      "stat.eq": "Bandas EQ + Limiter",
      "stat.langs": "Idiomas auto",
      "stage.hint": "Pruébalo aquí en vivo",
      "stage.to_mini": "Ver Mini-reproductor",
      "stage.to_full": "Volver al completo",
      "sec.showcase_kicker": "HECHO PARA ESCUCHAR SIN DISTRACCIONES",
      "sec.showcase_title": "Estética de los 2000. Motor inteligente de hoy.",
      "disc.title": "Radio inteligente: modo Estricto o Libre",
      "disc.body": "Elige una canción y WenVox genera una radio curada con enfriamiento por artista y precarga instantánea. En Estricto detecta los tags del estilo automáticamente; en Libre te deja viajar canción a canción. Guarda tus hallazgos con ♪+.",
      "disc.strict": "Estricto",
      "disc.free": "Libre",
      "disc.try_click": "Pulsa ♪+ en cualquier tema para ver el efecto 16-bit",
      "disc.saved_msg": "✓ Guardada en «mainlist»",
      "eq.title": "Ecualizador de 10 bandas + Limitador",
      "eq.body": "De 70 Hz a 16 kHz con Preamp, balance estéreo L/R, limitador suave anti-distorsión y 10 presets clásicos en tiempo real.",
      "sec.feat_kicker": "TODO LO QUE NECESITAS, NADA QUE SOBRE",
      "sec.feat_title": "Diseñado al detalle para el día a día",
      "f1.title": "Búsqueda curada + Autocompletado",
      "f1.body": "Prioriza audio oficial y letras limpias frente a videoclips con intros eternas. Incluye autocompletado fantasma estilo terminal desde tu historial local.",
      "f2.title": "Teclas multimedia y Bluetooth",
      "f2.body": "Control nativo desde teclado, auriculares y panel del sistema (Windows SMTC, macOS Now Playing / AirPods y Linux MPRIS2) sin abrir la ventana.",
      "f3.title": "Playlists reales en disco",
      "f3.body": "Cada lista se guarda automáticamente en un archivo .wenvox.json limpio. Importa, exporta, mezcla con Shuffle real, salta con JMP (J) y detecta fuentes borradas.",
      "f4.title": "Skins CSS y Skin Packs",
      "f4.body": "4 skins incluidas y soporte para carpetas Skin Pack con texturas, sprites y fuentes locales 100% offline y sandboxed. Crea las tuyas siguiendo nuestra guía.",
      "f4.link": "Ver guía de Skins →",
      "f5.title": "Motor yt-dlp actualizable en 1 clic",
      "f5.body": "Si YouTube cambia algo, actualiza el motor desde dentro de WenVox contra GitHub oficial con verificación obligatoria SHA-256, sin consola ni reinstalar.",
      "f6.title": "Privacidad real y multi-fuente",
      "f6.body": "Reproduce YouTube, SoundCloud, Bandcamp y archivos locales (MP3, FLAC, WAV, OGG, M4A, OPUS). Cero cuentas, cero cookies, proxy exclusivo en 127.0.0.1.",
      "anim.official": "AUDIO OFICIAL",
      "anim.update_btn": "Actualizar",
      "anim.sha_ok": "✓ SHA-256 OK",
      "anim.zero_track": "0 cuentas · 0 cookies",
      "deck.search_ph": "Buscar en YouTube o pegar enlace...",
      "deck.status_ready": "Reproduciendo · Audio oficial",
      "sec.dl_kicker": "DESCARGA GRATUITA · COMPILADO EN PÚBLICO",
      "sec.dl_title": "Elige tu sistema operativo",
      "sec.dl_sub": "Todos los instaladores se compilan automáticamente en GitHub Actions desde el código fuente abierto.",
      "dl.your_os": "Tu sistema",
      "dl.win_exe": "Instalador (.exe)",
      "dl.win_zip": "Versión Portable (.zip)",
      "dl.win_note": "La versión portable guarda tus playlists dentro de la misma carpeta (ideal para USB).",
      "dl.mac_dmg": "Universal (.dmg)",
      "dl.mac_note": "Arrastra WenVox a Aplicaciones. Ver paso de apertura abajo la primera vez.",
      "dl.lin_appimage": "Descargar .AppImage",
      "dl.lin_deb": "Paquete .deb",
      "dl.lin_note": "Incluye plugins de audio GStreamer y soporte nativo MPRIS2.",
      "dl.all_releases": "Ver historial de versiones y notas de lanzamiento en GitHub →",
      "sec.trust_kicker": "PRIMERA VEZ AL ABRIRLO",
      "sec.trust_title": "Sin sustos con los avisos del sistema",
      "sec.trust_sub": "WenVox es un proyecto independiente, gratuito y 100% open source sin certificado comercial de pago. Por eso Windows y macOS muestran un aviso la primera vez:",
      "trust.win1": "Al abrir el instalador o el ejecutable, haz clic en «Más información».",
      "trust.win2": "Pulsa «Ejecutar de todas formas». Solo te lo pedirá la primera vez.",
      "trust.mac1": "Abre el .dmg y arrastra WenVox a la carpeta Aplicaciones.",
      "trust.mac2": "Abre Terminal y ejecuta una sola vez este comando para quitar la cuarentena:",
      "trust.copy": "Copiar",
      "trust.copied": "¡Copiado!",
      "footer.releases": "Releases",
      "footer.skins": "Guía de Skins",
      "footer.issues": "Reportar fallo",
      "footer.disclaimer": "Proyecto independiente de código abierto inspirado en los reproductores clásicos de los 2000. No afiliado con Winamp, YouTube ni Google.",
    },
    en: {
      "nav.features": "Features",
      "nav.discover": "Discover",
      "nav.skins": "Skins",
      "nav.download": "Download",
      "nav.first_run": "First launch",
      "hero.eyebrow": "RUST + TAURI V2 · OPEN SOURCE · WINDOWS · MACOS · LINUX",
      "hero.title": 'Listen to music<br /><span class="accent-text">the way it used to feel.</span>',
      "hero.subtitle": "The 2000s desktop player, brought to today: open your playlists, dial in the EQ, and listen without interruptions, accounts, or a heavy browser.",
      "hero.src_local": "MP3 · FLAC · Local",
      "hero.dl_default": "Download WenVox",
      "hero.dl_win": "Download for Windows (.exe)",
      "hero.dl_mac": "Download for macOS (.dmg)",
      "hero.dl_lin": "Download for Linux (.AppImage)",
      "hero.all_platforms": "All platforms",
      "hero.dl_meta_default": "Windows (.exe / Portable) · macOS Universal (.dmg) · Linux (.AppImage / .deb)",
      "stat.size": "Native binary",
      "stat.ads": "Interruptions or logins",
      "stat.eq": "Band EQ + Limiter",
      "stat.langs": "Auto languages",
      "stage.hint": "Try it live right here",
      "stage.to_mini": "Preview Mini-Player",
      "stage.to_full": "Back to full deck",
      "sec.showcase_kicker": "BUILT TO LISTEN WITHOUT DISTRACTIONS",
      "sec.showcase_title": "2000s hardware soul. Modern music engine.",
      "disc.title": "Smart radio: Strict or Free mode",
      "disc.body": "Pick any song and WenVox builds a curated radio with artist cooldown and instant prefetch. Strict mode locks onto your song's style using consensus tags; Free mode drifts organically song to song. Save gems with ♪+.",
      "disc.strict": "Strict",
      "disc.free": "Free",
      "disc.try_click": "Click ♪+ on any track to trigger the 16-bit ember effect",
      "disc.saved_msg": "✓ Saved to «mainlist»",
      "eq.title": "10-band graphic EQ + Limiter",
      "eq.body": "70 Hz to 16 kHz with Preamp, L/R stereo balance, soft anti-clipping limiter, live curve, and 10 classic presets.",
      "sec.feat_kicker": "EVERYTHING YOU NEED, NOTHING IN THE WAY",
      "sec.feat_title": "Crafted for daily listening",
      "f1.title": "Curated search + Ghost autocomplete",
      "f1.body": "Prioritizes official audio and clean lyrics over 40-second MV intros. Includes terminal-style word autocomplete from your local search history.",
      "f2.title": "Global media keys & Bluetooth",
      "f2.body": "Native hardware controls from keyboards, headsets and OS flyouts (Windows SMTC, macOS Now Playing / AirPods, Linux MPRIS2) while minimized.",
      "f3.title": "Real playlists on disk",
      "f3.body": "Each playlist auto-saves to its own clean .wenvox.json file. Import, export, true Fisher-Yates Shuffle, JMP (J) quick-jump, and removed-source badges.",
      "f4.title": "CSS Skins & Folder Skin Packs",
      "f4.body": "4 built-in skins plus sandboxed community Skin Packs with local textures, sprites and pixel fonts — 100% offline. Build your own with our guide.",
      "f4.link": "Read the Skins Guide →",
      "f5.title": "1-click official yt-dlp updater",
      "f5.body": "Whenever YouTube changes, update the engine inside WenVox directly from official GitHub Releases with mandatory SHA-256 verification.",
      "f6.title": "True privacy & multi-source",
      "f6.body": "Plays YouTube, SoundCloud, Bandcamp and local audio (MP3, FLAC, WAV, OGG, M4A, OPUS). Zero accounts, zero cookies, localhost-only 127.0.0.1 proxy.",
      "anim.official": "OFFICIAL AUDIO",
      "anim.update_btn": "Update",
      "anim.sha_ok": "✓ SHA-256 OK",
      "anim.zero_track": "0 accounts · 0 cookies",
      "deck.search_ph": "Search YouTube or paste a link...",
      "deck.status_ready": "Playing · Official audio",
      "sec.dl_kicker": "FREE DOWNLOAD · PUBLIC CI BUILDS",
      "sec.dl_title": "Pick your operating system",
      "sec.dl_sub": "Every installer is built automatically in public on GitHub Actions straight from the open-source code.",
      "dl.your_os": "Your OS",
      "dl.win_exe": "Installer (.exe)",
      "dl.win_zip": "Portable ZIP (.zip)",
      "dl.win_note": "Portable edition stores playlists right inside its own folder (great for USB drives).",
      "dl.mac_dmg": "Universal (.dmg)",
      "dl.mac_note": "Drag WenVox into Applications. See the 1-time launch command below.",
      "dl.lin_appimage": "Download .AppImage",
      "dl.lin_deb": "Debian / Ubuntu (.deb)",
      "dl.lin_note": "Bundles GStreamer audio plugins and native MPRIS2 desktop integration.",
      "dl.all_releases": "Browse release history and changelogs on GitHub →",
      "sec.trust_kicker": "FIRST LAUNCH",
      "sec.trust_title": "No surprises with OS security prompts",
      "sec.trust_sub": "WenVox is an independent, free, 100% open-source app without paid commercial signing certificates, so Windows and macOS show a first-run prompt:",
      "trust.win1": "When opening the installer or executable, click «More info».",
      "trust.win2": "Click «Run anyway». Windows only asks the first time.",
      "trust.mac1": "Open the .dmg and drag WenVox into your Applications folder.",
      "trust.mac2": "Open Terminal and run this command once to clear the download quarantine:",
      "trust.copy": "Copy",
      "trust.copied": "Copied!",
      "footer.releases": "Releases",
      "footer.skins": "Skins Guide",
      "footer.issues": "Report issue",
      "footer.disclaimer": "Independent open-source project inspired by classic 2000s desktop audio players. Not affiliated with Winamp, YouTube or Google.",
    },
  };

  let currentLang = /^es\b/i.test(navigator.language || "es") ? "es" : "en";
  const t = (key) => (STRINGS[currentLang] && STRINGS[currentLang][key]) || STRINGS.es[key] || key;

  function applyI18n() {
    document.documentElement.lang = currentLang;
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const k = el.getAttribute("data-i18n");
      if (k) el.textContent = t(k);
    });
    document.querySelectorAll("[data-i18n-html]").forEach((el) => {
      const k = el.getAttribute("data-i18n-html");
      if (k) el.innerHTML = t(k);
    });
    const langBtn = document.getElementById("lang-toggle");
    if (langBtn) langBtn.textContent = currentLang === "es" ? "EN" : "ES";
    syncMiniToggleLabel();
    updateHeroDownloadLabel();
  }

  document.getElementById("lang-toggle")?.addEventListener("click", () => {
    currentLang = currentLang === "es" ? "en" : "es";
    applyI18n();
  });

  // ---- Live Multi-Skin Switcher (syncs whole page + interactive deck!) ----
  const elDemoSkinSelect = document.getElementById("demo-skin-select");
  function setSkin(skinId) {
    document.documentElement.setAttribute("data-skin", skinId);
    document.querySelectorAll("[data-skin-pick]").forEach((btn) => {
      btn.classList.toggle("is-active", btn.getAttribute("data-skin-pick") === skinId);
    });
    if (elDemoSkinSelect && elDemoSkinSelect.value !== skinId) {
      elDemoSkinSelect.value = skinId;
    }
    drawEqCurve();
  }

  document.querySelectorAll("[data-skin-pick]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const skin = btn.getAttribute("data-skin-pick");
      if (skin) setSkin(skin);
    });
  });

  elDemoSkinSelect?.addEventListener("change", () => {
    if (elDemoSkinSelect.value) setSkin(elDemoSkinSelect.value);
  });

  // ---- Interactive Live WenVox Deck ----
  const DEMO_TRACKS = [
    { title: "Tatsuro Yamashita - Ride on Time (1980)", artist: "Tatsuro Yamashita", dur: 257, kbps: 130 },
    { title: "Mariya Takeuchi - Plastic Love", artist: "Mariya Takeuchi", dur: 295, kbps: 134 },
    { title: "Daft Punk - Instant Crush (feat. Julian Casablancas)", artist: "Daft Punk", dur: 337, kbps: 142 },
    { title: "Soda Stereo - De Música Ligera", artist: "Soda Stereo", dur: 212, kbps: 129 },
  ];
  const DEMO_TOTAL_DUR = DEMO_TRACKS.reduce((acc, tr) => acc + tr.dur, 0);

  const demo = {
    idx: 0,
    playing: true,
    elapsed: 102,
    clockMode: 0, // 0 elapsed, 1 rem, 2 pl rem
    visMode: "bars", // bars | wave
    mini: false,
    shuffle: false,
    repeat: true,
  };

  const elDemoTracklist = document.getElementById("demo-tracklist");
  const elDemoClock = document.getElementById("demo-clock");
  const elDemoClockMode = document.getElementById("demo-clock-mode");
  const elDemoMarquee = document.getElementById("demo-marquee");
  const elDemoKbps = document.getElementById("demo-kbps");
  const elDemoSeekTrack = document.getElementById("demo-seek-track");
  const elDemoSeekFill = document.getElementById("demo-seek-fill");
  const elDemoSeekThumb = document.getElementById("demo-seek-thumb");
  const elDemoPlay = document.getElementById("demo-play");
  const elDemoPause = document.getElementById("demo-pause");
  const elDemoPlayTri = document.getElementById("demo-play-tri");
  const elDemoPlTotal = document.getElementById("demo-pl-total");
  const elDemoLed = document.getElementById("demo-led");
  const elDemoDeck = document.getElementById("demo-deck");
  const elDemoMiniPill = document.getElementById("demo-mini-pill");
  const elMiniPlay = document.getElementById("mini-demo-play");
  const elMiniTitle = document.getElementById("mini-demo-title");
  const elMiniTime = document.getElementById("mini-demo-time");

  function fmtTime(sec) {
    const s = Math.max(0, Math.floor(sec));
    const m = Math.floor(s / 60);
    const r = s % 60;
    return `${String(m).padStart(2, "0")}:${String(r).padStart(2, "0")}`;
  }

  function renderDemoTracks() {
    if (!elDemoTracklist) return;
    elDemoTracklist.textContent = "";
    DEMO_TRACKS.forEach((tr, i) => {
      const li = document.createElement("li");
      li.className = "demo-track" + (i === demo.idx ? " is-active" : "");
      const left = document.createElement("div");
      left.className = "demo-track-left";
      const num = document.createElement("span");
      num.className = "demo-track-num";
      num.textContent = `${i + 1}.`;
      const lines = document.createElement("div");
      lines.className = "demo-track-lines";
      const name = document.createElement("span");
      name.className = "demo-track-name";
      name.textContent = tr.title;
      const artist = document.createElement("span");
      artist.className = "demo-track-artist";
      artist.textContent = tr.artist;
      lines.append(name, artist);
      left.append(num, lines);
      const dur = document.createElement("span");
      dur.className = "demo-track-dur";
      dur.textContent = fmtTime(tr.dur);
      li.append(left, dur);
      li.addEventListener("click", () => selectDemoTrack(i));
      elDemoTracklist.appendChild(li);
    });
  }

  function syncDemoUI() {
    const tr = DEMO_TRACKS[demo.idx];
    if (elDemoMarquee) elDemoMarquee.textContent = tr.title.toUpperCase();
    if (elDemoKbps) elDemoKbps.textContent = String(tr.kbps);
    if (elMiniTitle) elMiniTitle.textContent = tr.title;

    if (elDemoPlay) elDemoPlay.classList.toggle("is-active", demo.playing);
    if (elDemoPause) elDemoPause.classList.toggle("is-active", !demo.playing);
    if (elDemoPlayTri) elDemoPlayTri.textContent = demo.playing ? "▶" : "❚❚";
    if (elMiniPlay) elMiniPlay.textContent = demo.playing ? "❚❚" : "▶";
    if (elDemoLed) elDemoLed.classList.toggle("playing", demo.playing);

    let clockStr = fmtTime(demo.elapsed);
    let modeStr = "";
    if (demo.clockMode === 1) {
      clockStr = `-${fmtTime(tr.dur - demo.elapsed)}`;
      modeStr = "REM";
    } else if (demo.clockMode === 2) {
      let plRem = tr.dur - demo.elapsed;
      for (let j = demo.idx + 1; j < DEMO_TRACKS.length; j++) plRem += DEMO_TRACKS[j].dur;
      clockStr = `-${fmtTime(plRem)}`;
      modeStr = "PL";
    }
    if (elDemoClock) elDemoClock.textContent = clockStr;
    if (elDemoClockMode) elDemoClockMode.textContent = modeStr;
    if (elMiniTime) elMiniTime.textContent = `${fmtTime(demo.elapsed)} / ${fmtTime(tr.dur)}`;
    if (elDemoPlTotal) elDemoPlTotal.textContent = `${fmtTime(demo.elapsed)} / ${fmtTime(DEMO_TOTAL_DUR)}`;

    const pct = Math.min(100, Math.max(0, (demo.elapsed / tr.dur) * 100));
    if (elDemoSeekFill) elDemoSeekFill.style.width = `${pct}%`;
    if (elDemoSeekThumb) elDemoSeekThumb.style.left = `${pct}%`;
  }

  function selectDemoTrack(i) {
    demo.idx = (i + DEMO_TRACKS.length) % DEMO_TRACKS.length;
    demo.elapsed = 12;
    demo.playing = true;
    renderDemoTracks();
    syncDemoUI();
  }

  function syncMiniToggleLabel() {
    const btn = document.getElementById("demo-mini-toggle");
    if (!btn) return;
    const span = btn.querySelector("span");
    if (span) span.textContent = demo.mini ? t("stage.to_full") : t("stage.to_mini");
  }

  function setDemoMini(flag) {
    demo.mini = Boolean(flag);
    elDemoDeck?.classList.toggle("hidden", demo.mini);
    elDemoMiniPill?.classList.toggle("hidden", !demo.mini);
    syncMiniToggleLabel();
  }

  document.getElementById("demo-play")?.addEventListener("click", () => {
    demo.playing = true;
    syncDemoUI();
  });
  document.getElementById("demo-pause")?.addEventListener("click", () => {
    demo.playing = !demo.playing;
    syncDemoUI();
  });
  document.getElementById("demo-stop")?.addEventListener("click", () => {
    demo.playing = false;
    demo.elapsed = 0;
    syncDemoUI();
  });
  elDemoSeekTrack?.addEventListener("click", (ev) => {
    const rect = elDemoSeekTrack.getBoundingClientRect();
    const ratio = Math.min(1, Math.max(0, (ev.clientX - rect.left) / rect.width));
    demo.elapsed = Math.round(ratio * DEMO_TRACKS[demo.idx].dur);
    syncDemoUI();
  });
  document.getElementById("mini-demo-play")?.addEventListener("click", () => {
    demo.playing = !demo.playing;
    syncDemoUI();
  });
  document.getElementById("demo-prev")?.addEventListener("click", () => selectDemoTrack(demo.idx - 1));
  document.getElementById("mini-demo-prev")?.addEventListener("click", () => selectDemoTrack(demo.idx - 1));
  document.getElementById("demo-next")?.addEventListener("click", () => selectDemoTrack(demo.idx + 1));
  document.getElementById("mini-demo-next")?.addEventListener("click", () => selectDemoTrack(demo.idx + 1));
  document.getElementById("demo-shuf")?.addEventListener("click", (ev) => {
    demo.shuffle = !demo.shuffle;
    ev.currentTarget.classList.toggle("is-on", demo.shuffle);
  });
  document.getElementById("demo-rep")?.addEventListener("click", (ev) => {
    demo.repeat = !demo.repeat;
    ev.currentTarget.classList.toggle("is-on", demo.repeat);
  });
  elDemoClock?.addEventListener("click", () => {
    demo.clockMode = (demo.clockMode + 1) % 3;
    syncDemoUI();
  });
  document.getElementById("demo-mini-toggle")?.addEventListener("click", () => setDemoMini(!demo.mini));
  document.getElementById("demo-btn-to-mini")?.addEventListener("click", () => setDemoMini(true));
  document.getElementById("mini-demo-expand")?.addEventListener("click", () => setDemoMini(false));

  setInterval(() => {
    if (!demo.playing) return;
    const tr = DEMO_TRACKS[demo.idx];
    demo.elapsed += 1;
    if (demo.elapsed >= tr.dur) {
      selectDemoTrack(demo.idx + 1);
    } else {
      syncDemoUI();
    }
  }, 1000);

  // ---- Procedural Retro Spectrum Canvas Visualizer (Full + Mini) ----
  const visCanvas = document.getElementById("demo-vis");
  const miniVisCanvas = document.getElementById("mini-demo-vis");
  const visCtx = visCanvas?.getContext("2d");
  const miniVisCtx = miniVisCanvas?.getContext("2d");
  const BAR_COUNT = 18;
  const barVals = new Float32Array(BAR_COUNT);
  const barPeaks = new Float32Array(BAR_COUNT);

  visCanvas?.addEventListener("click", () => {
    demo.visMode = demo.visMode === "bars" ? "wave" : "bars";
  });

  function readVar(name, fallback) {
    return getComputedStyle(document.documentElement).getPropertyValue(name).trim() || fallback;
  }

  function animateVis(now) {
    const tSec = now * 0.001;
    const cBar = readVar("--vis-bar", "#28e04e");
    const cMid = readVar("--vis-mid", "#f5cf35");
    const cTop = readVar("--vis-top", "#f04b3c");
    const cPeak = readVar("--vis-peak", "#e8ffe8");

    const beat = 0.55 + 0.45 * Math.pow(Math.abs(Math.sin(tSec * 3.15)), 1.6);
    for (let i = 0; i < BAR_COUNT; i++) {
      const f = i / BAR_COUNT;
      const target = demo.playing
        ? Math.max(
            0.08,
            Math.min(
              0.96,
              (1 - f * 0.55) * beat * (0.45 + 0.55 * Math.abs(Math.sin(tSec * (2.4 + i * 0.41) + i * 0.9)))
            )
          )
        : 0.04;
      barVals[i] += (target - barVals[i]) * 0.22;
      if (barVals[i] > barPeaks[i]) barPeaks[i] = barVals[i];
      else barPeaks[i] = Math.max(0, barPeaks[i] - 0.012);
    }

    if (visCtx && visCanvas && !demo.mini) {
      const w = visCanvas.width;
      const h = visCanvas.height;
      visCtx.clearRect(0, 0, w, h);

      if (demo.visMode === "bars") {
        const gap = 2;
        const bw = Math.max(3, Math.floor((w - gap * (BAR_COUNT - 1)) / BAR_COUNT));
        const grad = visCtx.createLinearGradient(0, h, 0, 0);
        grad.addColorStop(0, cBar);
        grad.addColorStop(0.65, cMid);
        grad.addColorStop(1, cTop);

        for (let i = 0; i < BAR_COUNT; i++) {
          const x = i * (bw + gap);
          const bh = Math.max(2, Math.round(barVals[i] * (h - 6)));
          visCtx.fillStyle = grad;
          // Segmented retro LED bars
          for (let y = h - 3; y > h - bh; y -= 4) {
            visCtx.fillRect(x, y, bw, 2.5);
          }
          const py = h - Math.max(4, Math.round(barPeaks[i] * (h - 6))) - 2;
          visCtx.fillStyle = cPeak;
          visCtx.fillRect(x, py, bw, 2);
        }
      } else {
        visCtx.strokeStyle = cBar;
        visCtx.lineWidth = 2;
        visCtx.beginPath();
        for (let x = 0; x < w; x += 3) {
          const nx = x / w;
          const amp = demo.playing ? (h * 0.34) * (0.5 + 0.5 * Math.sin(tSec * 2.7)) : 1.5;
          const y = h / 2 + Math.sin(nx * 18 + tSec * 7.2) * Math.cos(nx * 6 - tSec * 2.1) * amp;
          if (x === 0) visCtx.moveTo(x, y);
          else visCtx.lineTo(x, y);
        }
        visCtx.stroke();
      }
    }

    if (miniVisCtx && miniVisCanvas && demo.mini) {
      const w = miniVisCanvas.width;
      const h = miniVisCanvas.height;
      miniVisCtx.clearRect(0, 0, w, h);
      miniVisCtx.fillStyle = cBar;
      for (let i = 0; i < 6; i++) {
        const bh = Math.max(2, Math.round(barVals[i * 3] * (h - 2)));
        miniVisCtx.fillRect(i * 4 + 1, h - bh, 3, bh);
      }
    }

    requestAnimationFrame(animateVis);
  }

  // ---- Discover Mini-Demo + Real 16-bit Bayer 4x4 Ember Sweep ----
  const discBtnStrict = document.getElementById("disc-btn-strict");
  const discBtnFree = document.getElementById("disc-btn-free");
  const discTagsMock = document.getElementById("disc-tags-mock");
  const discToast = document.getElementById("disc-toast");
  const emberCanvas = document.getElementById("ember-canvas");
  const emberCtx = emberCanvas?.getContext("2d");

  discBtnStrict?.addEventListener("click", () => {
    discBtnStrict.classList.add("is-active");
    discBtnFree?.classList.remove("is-active");
    discTagsMock?.classList.remove("is-free");
  });
  discBtnFree?.addEventListener("click", () => {
    discBtnFree.classList.add("is-active");
    discBtnStrict?.classList.remove("is-active");
    discTagsMock?.classList.add("is-free");
  });

  document.querySelectorAll(".disc-chip-x").forEach((x) => {
    x.addEventListener("click", () => x.closest(".disc-chip")?.remove());
  });

  const BAYER4 = [
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
  ];

  function spawnEmberDemo(rowEl) {
    if (!emberCanvas || !emberCtx || !rowEl) return;
    const hostRect = emberCanvas.parentElement.getBoundingClientRect();
    const rowRect = rowEl.getBoundingClientRect();
    emberCanvas.width = Math.round(hostRect.width);
    emberCanvas.height = Math.round(hostRect.height);

    const rx = rowRect.left - hostRect.left;
    const ry = rowRect.top - hostRect.top;
    const rw = rowRect.width;
    const rh = rowRect.height;
    const emberColor = readVar("--discover-accent", "#ff9c42");
    const coreColor = "#fff2c2";

    const sparks = Array.from({ length: 18 }, () => ({
      x: rx + Math.random() * rw,
      y: ry + rh * (0.3 + Math.random() * 0.6),
      vx: (Math.random() - 0.5) * 0.9,
      vy: -(0.6 + Math.random() * 1.4),
      life: 0.4 + Math.random() * 0.55,
    }));

    const t0 = performance.now();
    const dur = 680;
    function frame(now) {
      const p = (now - t0) / dur;
      emberCtx.clearRect(0, 0, emberCanvas.width, emberCanvas.height);
      if (p >= 1) return;

      const waveX = rx + p * (rw + 70) - 35;
      const px = 3;
      for (let gx = Math.max(rx, waveX - 42); gx < Math.min(rx + rw, waveX + 36); gx += px) {
        const dist = Math.abs(gx - waveX) / 38;
        const intensity = Math.max(0, (1 - dist) * (1 - p * 0.55));
        for (let gy = ry; gy < ry + rh; gy += px) {
          const threshold = (BAYER4[(Math.floor(gy / px) & 3)][(Math.floor(gx / px) & 3)] + 0.5) / 16;
          if (intensity > threshold) {
            emberCtx.fillStyle = intensity > 0.72 ? coreColor : emberColor;
            emberCtx.globalAlpha = 0.85 * (1 - p * 0.35);
            emberCtx.fillRect(Math.round(gx), Math.round(gy), px, px);
          }
        }
      }

      emberCtx.globalAlpha = 1;
      for (const sp of sparks) {
        sp.x += sp.vx;
        sp.y += sp.vy;
        const a = Math.max(0, sp.life - p);
        if (a > 0) {
          emberCtx.fillStyle = a > 0.35 ? coreColor : emberColor;
          emberCtx.globalAlpha = Math.min(1, a * 1.8);
          emberCtx.fillRect(Math.round(sp.x), Math.round(sp.y), 2.5, 2.5);
        }
      }
      emberCtx.globalAlpha = 1;
      requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
  }

  document.querySelectorAll(".disc-save-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      const row = btn.closest(".disc-row");
      btn.textContent = "✓";
      spawnEmberDemo(row);
      if (discToast) discToast.textContent = t("disc.saved_msg");
      setTimeout(() => {
        btn.textContent = "♪+";
      }, 1400);
    });
  });

  // ---- Interactive 10-Band EQ Widget ----
  const EQ_LABELS = ["70", "180", "320", "600", "1K", "3K", "6K", "12K", "14K", "16K"];
  const EQ_PRESETS = {
    rock: [5, 3, -3, -5, -2, 2.5, 5.5, 7, 7, 7],
    electronic: [4.5, 3.5, 1, 0, -2, 2, 1, 1.5, 4, 5],
    bass: [7, 6, 4.5, 2, 0, 0, 0, 0, 0, 0],
    jazz: [3.5, 2.5, 1, 2, -1.5, -1.5, 0, 1.5, 3, 4],
    flat: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  };
  let activeEqPreset = "rock";

  const elEqBars = document.getElementById("eq-bars");
  const eqCanvas = document.getElementById("eq-curve-canvas");
  const eqCtx = eqCanvas?.getContext("2d");

  function buildEqBars() {
    if (!elEqBars) return;
    elEqBars.textContent = "";
    EQ_LABELS.forEach((lbl, i) => {
      const col = document.createElement("div");
      col.className = "eq-col";
      col.innerHTML = `<div class="eq-track"><div class="eq-fill" data-eq-idx="${i}"></div></div><span class="eq-lbl">${lbl}</span>`;
      elEqBars.appendChild(col);
    });
  }

  function drawEqCurve() {
    const bands = EQ_PRESETS[activeEqPreset] || EQ_PRESETS.flat;
    document.querySelectorAll("[data-eq-idx]").forEach((bar) => {
      const idx = Number(bar.getAttribute("data-eq-idx"));
      const db = bands[idx] || 0;
      const pct = Math.round(((db + 12) / 24) * 100);
      bar.style.height = `${pct}%`;
    });

    if (!eqCtx || !eqCanvas) return;
    const w = eqCanvas.width;
    const h = eqCanvas.height;
    eqCtx.clearRect(0, 0, w, h);

    // Subtle 0dB line
    eqCtx.strokeStyle = "rgba(255,255,255,0.14)";
    eqCtx.lineWidth = 1;
    eqCtx.beginPath();
    eqCtx.moveTo(0, h / 2);
    eqCtx.lineTo(w, h / 2);
    eqCtx.stroke();

    const pad = 10;
    const step = (w - pad * 2) / (bands.length - 1);
    const pts = bands.map((db, i) => ({
      x: pad + i * step,
      y: h / 2 - (db / 12) * (h / 2 - 8),
    }));

    const grad = eqCtx.createLinearGradient(0, h, 0, 0);
    grad.addColorStop(0, readVar("--accent", "#2eff57"));
    grad.addColorStop(1, readVar("--discover-accent", "#ff9c42"));

    eqCtx.strokeStyle = grad;
    eqCtx.lineWidth = 2.4;
    eqCtx.beginPath();
    pts.forEach((p, i) => {
      if (i === 0) eqCtx.moveTo(p.x, p.y);
      else {
        const prev = pts[i - 1];
        const cx = (prev.x + p.x) / 2;
        eqCtx.quadraticCurveTo(prev.x, prev.y, cx, (prev.y + p.y) / 2);
        if (i === pts.length - 1) eqCtx.lineTo(p.x, p.y);
      }
    });
    eqCtx.stroke();
  }

  document.querySelectorAll(".eq-pill").forEach((btn) => {
    btn.addEventListener("click", () => {
      activeEqPreset = btn.getAttribute("data-preset") || "flat";
      document.querySelectorAll(".eq-pill").forEach((b) => b.classList.toggle("is-active", b === btn));
      drawEqCurve();
    });
  });

  // ---- Smart OS Detection + Live GitHub Latest Release Resolver ----
  function detectOS() {
    const ua = (navigator.userAgentData?.platform || navigator.platform || navigator.userAgent || "").toLowerCase();
    if (ua.includes("mac")) return "macos";
    if (ua.includes("win")) return "windows";
    if (ua.includes("linux")) return "linux";
    return "unknown";
  }

  const userOS = detectOS();
  let releaseAssets = {
    tag: "v0.3.0",
    winExe: FALLBACK_RELEASE_URL,
    winZip: FALLBACK_RELEASE_URL,
    macDmg: FALLBACK_RELEASE_URL,
    linAppImage: FALLBACK_RELEASE_URL,
    linDeb: FALLBACK_RELEASE_URL,
  };

  function updateHeroDownloadLabel() {
    const btn = document.getElementById("hero-download-btn");
    const lbl = document.getElementById("hero-download-label");
    if (!btn || !lbl) return;
    if (userOS === "windows") {
      lbl.textContent = t("hero.dl_win");
      btn.href = releaseAssets.winExe;
    } else if (userOS === "macos") {
      lbl.textContent = t("hero.dl_mac");
      btn.href = releaseAssets.macDmg;
    } else if (userOS === "linux") {
      lbl.textContent = t("hero.dl_lin");
      btn.href = releaseAssets.linAppImage;
    } else {
      lbl.textContent = t("hero.dl_default");
      btn.href = "#download";
    }
  }

  function highlightDetectedOsCard() {
    if (userOS === "unknown") return;
    const card = document.querySelector(`[data-os-card="${userOS}"]`);
    if (card) card.classList.add("is-detected");
  }

  async function hydrateLatestRelease() {
    try {
      const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
        headers: { Accept: "application/vnd.github+json" },
      });
      if (!res.ok) return;
      const data = await res.json();
      if (data.tag_name) {
        releaseAssets.tag = data.tag_name;
        const pill = document.getElementById("nav-version-badge");
        if (pill) pill.textContent = data.tag_name;
      }
      const assets = Array.isArray(data.assets) ? data.assets : [];
      for (const a of assets) {
        const name = String(a.name || "").toLowerCase();
        const url = a.browser_download_url;
        if (!url) continue;
        if (name.endsWith("-setup.exe") || (name.endsWith(".exe") && !name.includes("portable"))) {
          releaseAssets.winExe = url;
        } else if (name.includes("portable") && name.endsWith(".zip")) {
          releaseAssets.winZip = url;
        } else if (name.endsWith(".dmg")) {
          releaseAssets.macDmg = url;
        } else if (name.endsWith(".appimage")) {
          releaseAssets.linAppImage = url;
        } else if (name.endsWith(".deb")) {
          releaseAssets.linDeb = url;
        }
      }
      const setHref = (id, url) => {
        const el = document.getElementById(id);
        if (el && url) el.href = url;
      };
      setHref("dl-win-exe", releaseAssets.winExe);
      setHref("dl-win-zip", releaseAssets.winZip);
      setHref("dl-mac-dmg", releaseAssets.macDmg);
      setHref("dl-lin-appimage", releaseAssets.linAppImage);
      setHref("dl-lin-deb", releaseAssets.linDeb);
      updateHeroDownloadLabel();
    } catch (_) {
      // Offline or rate-limited: fallback URLs already point cleanly to /releases/latest
    }
  }

  // ---- Copy macOS xattr Command ----
  document.getElementById("copy-mac-cmd")?.addEventListener("click", (ev) => {
    const btn = ev.currentTarget;
    const cmd = document.getElementById("mac-xattr-cmd")?.textContent || "xattr -cr /Applications/WenVox.app";
    navigator.clipboard?.writeText(cmd).then(() => {
      btn.textContent = t("trust.copied");
      setTimeout(() => {
        btn.textContent = t("trust.copy");
      }, 1800);
    });
  });

  // ---- Scroll Reveal Animations ----
  const io = new IntersectionObserver(
    (entries) => {
      entries.forEach((entry) => {
        if (entry.isIntersecting) {
          entry.target.classList.add("is-visible");
          io.unobserve(entry.target);
        }
      });
    },
    { threshold: 0.1 }
  );
  document.querySelectorAll(".reveal").forEach((node) => io.observe(node));

  // ---- Feature Card Mini-UI Animations ----
  function initFeatureCardAnimations() {
    const featuresSection = document.getElementById("features");
    if (!featuresSection) return;

    const reduceMotion = window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches;
    let inView = false;

    // 1. Curated Search + Ghost Autocomplete
    const fsTyped = document.getElementById("fs-typed");
    const fsGhost = document.getElementById("fs-ghost");
    const fsTab = document.getElementById("fs-tab");
    const fsResults = document.getElementById("fs-results");
    const searchFrames = [
      { typed: "ta", ghost: "tsuro yamashita", tab: false, res: false },
      { typed: "tats", ghost: "uro yamashita", tab: false, res: false },
      { typed: "tats", ghost: "uro yamashita", tab: true, res: false },
      { typed: "tatsuro yamashita", ghost: "", tab: false, res: true },
      { typed: "tatsuro yamashita", ghost: "", tab: false, res: true },
      { typed: "tatsuro yamashita", ghost: "", tab: false, res: true },
    ];
    let searchStep = 3;
    function applySearchFrame(step) {
      const f = searchFrames[step % searchFrames.length];
      if (fsTyped) fsTyped.textContent = f.typed;
      if (fsGhost) {
        fsGhost.textContent = f.ghost;
        fsGhost.classList.toggle("is-hidden", !f.ghost);
      }
      if (fsTab) fsTab.classList.toggle("is-hit", f.tab);
      if (fsResults) fsResults.classList.toggle("is-shown", f.res);
    }

    // 2. Global Media Keys & OS Flyout
    const fmOsd = document.getElementById("fm-osd");
    const fmTrack = document.getElementById("fm-track");
    const fmKeys = Array.from(document.querySelectorAll("[data-fm-key]"));
    const fmTracks = [
      "Ride on Time — Tatsuro Yamashita",
      "Plastic Love — Mariya Takeuchi",
      "Instant Crush — Daft Punk",
    ];
    let fmIdx = 0;
    let fmPaused = false;
    let fmStep = 0;

    function pulseFmKey(action) {
      const btn = fmKeys.find((b) => b.dataset.fmKey === action);
      if (!btn) return;
      btn.classList.add("is-pressed");
      setTimeout(() => btn.classList.remove("is-pressed"), 240);
    }

    function triggerFmAction(action) {
      pulseFmKey(action);
      if (action === "play") {
        fmPaused = !fmPaused;
      } else if (action === "next") {
        fmIdx = (fmIdx + 1) % fmTracks.length;
        fmPaused = false;
      } else if (action === "prev") {
        fmIdx = (fmIdx - 1 + fmTracks.length) % fmTracks.length;
        fmPaused = false;
      }
      if (fmOsd) fmOsd.classList.toggle("is-paused", fmPaused);
      if (fmTrack) fmTrack.textContent = fmTracks[fmIdx];
    }

    fmKeys.forEach((btn) => {
      btn.addEventListener("click", () => triggerFmAction(btn.dataset.fmKey));
    });

    // 3. Playlists on Disk + Shuffle + JMP
    const fpShf = document.getElementById("fp-shf");
    const fpJmp = document.getElementById("fp-jmp");
    const fpRows = Array.from(document.querySelectorAll("#fp-list .fp-row"));
    const fpOrders = [
      [0, 1, 2],
      [2, 0, 1],
      [1, 2, 0],
    ];
    let fpPhase = 0;

    function applyPlaylistOrder(order, { shf = false, jmpId = -1 } = {}) {
      if (fpShf) fpShf.classList.toggle("is-on", shf);
      if (fpJmp) fpJmp.classList.toggle("is-on", jmpId >= 0);
      order.forEach((rowId, slotIdx) => {
        const row = fpRows[rowId];
        if (!row) return;
        row.style.transform = `translateY(${slotIdx * 26}px)`;
        const num = row.querySelector("span");
        if (num) num.textContent = `${slotIdx + 1}.`;
        row.classList.toggle("is-jmp", rowId === jmpId);
      });
    }

    // 4. Skins Auto-Preview (clickable to apply live skin to the entire page!)
    const fskStage = document.getElementById("anim-skins");
    const fskLabel = document.getElementById("fsk-label");
    const fskDots = Array.from(document.querySelectorAll("#fsk-dots i"));
    const skinCycle = [
      { id: "classic", name: "Classic" },
      { id: "minimal-dark", name: "Minimal Dark" },
      { id: "retro-amber", name: "Retro Amber" },
      { id: "paper-light", name: "Paper Light" },
    ];
    let skinStep = 0;

    function applySkinPreview(idx) {
      const s = skinCycle[idx % skinCycle.length];
      if (fskStage) fskStage.dataset.previewSkin = s.id;
      if (fskLabel) fskLabel.textContent = s.name;
      fskDots.forEach((d, i) => d.classList.toggle("is-active", i === idx % skinCycle.length));
    }

    fskStage?.addEventListener("click", () => {
      const activePreview = fskStage.dataset.previewSkin || "classic";
      setSkin(activePreview);
      skinStep = (skinStep + 1) % skinCycle.length;
      applySkinPreview(skinStep);
    });

    // 5. 1-Click yt-dlp Updater + SHA-256
    const fuBtn = document.getElementById("fu-btn");
    const fuBar = document.getElementById("fu-bar");
    const fuStatus = document.getElementById("fu-status");
    const fuBadge = document.getElementById("fu-badge");
    const updaterSteps = [
      { click: false, pct: 0, text: "github.com/yt-dlp · ready", ok: false },
      { click: true, pct: 28, text: "yt-dlp.exe · 28%", ok: false },
      { click: false, pct: 76, text: "yt-dlp.exe · 76%", ok: false },
      { click: false, pct: 100, text: "sha256:9f2a…c81e", ok: true },
      { click: false, pct: 100, text: "sha256:9f2a…c81e", ok: true },
    ];
    let fuStep = 3;

    function applyUpdaterFrame(step) {
      const f = updaterSteps[step % updaterSteps.length];
      if (fuBtn) fuBtn.classList.toggle("is-clicking", f.click);
      if (fuBar) fuBar.style.width = `${f.pct}%`;
      if (fuStatus) fuStatus.textContent = f.text;
      if (fuBadge) fuBadge.classList.toggle("is-verified", f.ok);
    }

    // Initial photogenic resting frame (also what reduced-motion users see)
    applySearchFrame(3);
    applyPlaylistOrder(fpOrders[0], { shf: false, jmpId: 1 });
    applySkinPreview(0);
    applyUpdaterFrame(3);

    if (reduceMotion) return;

    const featIo = new IntersectionObserver(
      (entries) => {
        entries.forEach((e) => {
          inView = e.isIntersecting;
        });
      },
      { threshold: 0.08 }
    );
    featIo.observe(featuresSection);

    // Master paced tick every 900ms — staggered per card so the grid feels alive, never chaotic
    let tick = 0;
    setInterval(() => {
      if (!inView || document.hidden) return;
      tick++;

      // Search: advances every 900ms
      searchStep = (searchStep + 1) % searchFrames.length;
      applySearchFrame(searchStep);

      // Updater: advances every 900ms (offset by 2)
      fuStep = (fuStep + 1) % updaterSteps.length;
      applyUpdaterFrame(fuStep);

      // Playlist Shuffle / JMP: every 1.8s
      if (tick % 2 === 0) {
        fpPhase = (fpPhase + 1) % 4;
        if (fpPhase === 0) applyPlaylistOrder(fpOrders[0], { shf: false, jmpId: -1 });
        else if (fpPhase === 1) applyPlaylistOrder(fpOrders[1], { shf: true, jmpId: -1 });
        else if (fpPhase === 2) applyPlaylistOrder(fpOrders[2], { shf: true, jmpId: -1 });
        else applyPlaylistOrder(fpOrders[2], { shf: false, jmpId: 1 });
      }

      // Media Keys: every 1.8s (offset by 1)
      if (tick % 2 === 1) {
        const seq = ["play", "play", "next", "next"];
        triggerFmAction(seq[fmStep % seq.length]);
        fmStep++;
      }

      // Skins Preview: every 2.7s
      if (tick % 3 === 0) {
        skinStep = (skinStep + 1) % skinCycle.length;
        applySkinPreview(skinStep);
      }
    }, 900);
  }

  // ---- Navbar Section Spotlight on Click ----
  function initNavSpotlight() {
    const navLinks = Array.from(document.querySelectorAll('.nav-links a[href^="#"]'));
    if (!navLinks.length) return;

    let spotlightTimer = null;
    let activeSection = null;
    let activeRing = null;
    let activeLink = null;
    let ignoreScrollUntil = 0;

    function clearSpotlight() {
      if (spotlightTimer) {
        clearTimeout(spotlightTimer);
        spotlightTimer = null;
      }
      document.body.classList.remove("is-spotlighting");
      delete document.body.dataset.spotlightSub;
      if (activeSection) {
        activeSection.classList.remove("is-spotlight-section");
        activeSection = null;
      }
      if (activeRing) {
        activeRing.classList.remove("is-spotlight-ring");
        activeRing = null;
      }
      if (activeLink) {
        activeLink.classList.remove("is-nav-active");
        activeLink = null;
      }
    }

    function triggerSpotlight(link, hash) {
      const target = document.querySelector(hash);
      if (!target) return;
      clearSpotlight();

      const section = target.tagName === "SECTION" ? target : target.closest("section");
      if (!section) return;

      // Ensure reveal blocks inside the target section are immediately visible
      section.querySelectorAll(".reveal").forEach((el) => el.classList.add("is-visible"));

      // Pick the exact sub-element ring when jumping to Skins or Discover
      let ringEl = null;
      if (hash === "#skins") {
        document.body.dataset.spotlightSub = "skins";
        ringEl = target;
      } else if (hash === "#discover-demo") {
        document.body.dataset.spotlightSub = "discover";
        ringEl = section.querySelector(".card-discover") || null;
      }

      activeLink = link;
      activeSection = section;
      activeRing = ringEl;

      link.classList.add("is-nav-active");
      document.body.classList.add("is-spotlighting");
      section.classList.add("is-spotlight-section");
      if (ringEl) ringEl.classList.add("is-spotlight-ring");

      ignoreScrollUntil = Date.now() + 900;
      const scrollTarget = hash === "#skins" ? section : target;
      scrollTarget.scrollIntoView({
        behavior: "smooth",
        block: hash === "#skins" ? "center" : "start",
      });

      spotlightTimer = setTimeout(clearSpotlight, 2100);
    }

    navLinks.forEach((link) => {
      link.addEventListener("click", (ev) => {
        const hash = link.getAttribute("href");
        if (!hash || !hash.startsWith("#")) return;
        const target = document.querySelector(hash);
        if (!target) return;
        ev.preventDefault();
        if (history.replaceState) {
          history.replaceState(null, "", hash);
        }
        triggerSpotlight(link, hash);
      });
    });

    // Release spotlight early if the user manually scrolls or clicks elsewhere
    const cancelOnUserAction = () => {
      if (Date.now() < ignoreScrollUntil) return;
      if (document.body.classList.contains("is-spotlighting")) {
        clearSpotlight();
      }
    };
    window.addEventListener("wheel", cancelOnUserAction, { passive: true });
    window.addEventListener("touchstart", cancelOnUserAction, { passive: true });
    document.addEventListener("pointerdown", (ev) => {
      if (!ev.target.closest(".nav-links")) {
        clearSpotlight();
      }
    });
  }

  // ---- Init ----
  renderDemoTracks();
  syncDemoUI();
  buildEqBars();
  drawEqCurve();
  highlightDetectedOsCard();
  applyI18n();
  initFeatureCardAnimations();
  initNavSpotlight();
  hydrateLatestRelease();
  requestAnimationFrame(animateVis);
})();
