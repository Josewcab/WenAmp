(() => {
  "use strict";

  const tauriCore = window.__TAURI__?.core;
  const tauriWindow = window.__TAURI__?.window;
  const invoke = tauriCore ? tauriCore.invoke : null;
  const currentWindow = tauriWindow ? tauriWindow.getCurrentWindow() : null;
  const i18n = window.WenVoxI18n;
  const t = (key, vars = null) => (i18n ? i18n.t(key, vars) : key);

  // DOM Elements
  const el = {
    app: document.getElementById("app"),
    mainModule: document.querySelector(".main-module"),
    deck: document.querySelector(".deck"),
    statusbar: document.querySelector(".statusbar"),
    led: document.getElementById("status-led"),
    skinSelect: document.getElementById("skin-select"),
    skinStyle: document.getElementById("skin-style"),
    btnPin: document.getElementById("btn-pin"),
    btnMini: document.getElementById("btn-mini"),
    btnMin: document.getElementById("btn-min"),
    btnClose: document.getElementById("btn-close"),
    miniPlayer: document.getElementById("mini-player"),
    miniBtnPlay: document.getElementById("mini-btn-play"),
    miniPlayIcon: document.getElementById("mini-play-icon"),
    miniLcd: document.getElementById("mini-lcd"),
    miniCanvas: document.getElementById("mini-visualizer"),
    miniTitleWrap: document.getElementById("mini-title-wrap"),
    miniTrackTitle: document.getElementById("mini-track-title"),
    miniTime: document.getElementById("mini-time"),
    miniBtnPrev: document.getElementById("mini-btn-prev"),
    miniBtnNext: document.getElementById("mini-btn-next"),
    miniBtnExpand: document.getElementById("mini-btn-expand"),
    playGlyph: document.getElementById("play-glyph"),
    timeModeTag: document.getElementById("time-mode-tag"),
    timeElapsed: document.getElementById("time-elapsed"),
    canvas: document.getElementById("visualizer"),
    marqueeBox: document.getElementById("marquee-box"),
    trackTitle: document.getElementById("track-title"),
    specKbps: document.getElementById("spec-kbps"),
    specKhz: document.getElementById("spec-khz"),
    chMono: document.getElementById("ch-mono"),
    chStereo: document.getElementById("ch-stereo"),
    btnMute: document.getElementById("btn-mute"),
    volSlider: document.getElementById("vol-slider"),
    balGroup: document.getElementById("bal-group"),
    balSlider: document.getElementById("bal-slider"),
    btnEq: document.getElementById("btn-eq"),
    btnPl: document.getElementById("btn-pl"),
    seekSlider: document.getElementById("seek-slider"),
    btnPrev: document.getElementById("btn-prev"),
    btnPlay: document.getElementById("btn-play"),
    btnPause: document.getElementById("btn-pause"),
    btnStop: document.getElementById("btn-stop"),
    btnNext: document.getElementById("btn-next"),
    btnLoadLocal: document.getElementById("btn-load-local"),
    btnShuffle: document.getElementById("btn-shuffle"),
    btnRepeat: document.getElementById("btn-repeat"),
    repeatLabel: document.getElementById("repeat-label"),
    btnBrandHelp: document.getElementById("btn-brand-help"),
    eqPanel: document.getElementById("eq-panel"),
    btnEqClose: document.getElementById("btn-eq-close"),
    btnEqOn: document.getElementById("btn-eq-on"),
    btnEqAuto: document.getElementById("btn-eq-auto"),
    eqCurve: document.getElementById("eq-curve"),
    eqPresetSelect: document.getElementById("eq-preset-select"),
    eqPreampSlider: document.getElementById("eq-preamp-slider"),
    eqBands: document.getElementById("eq-bands"),
    btnEqReset: document.getElementById("btn-eq-reset"),
    playlistSection: document.getElementById("playlist-section"),
    urlForm: document.getElementById("url-form"),
    urlPill: document.getElementById("url-pill"),
    urlGhost: document.getElementById("url-ghost"),
    urlGhostTyped: document.getElementById("url-ghost-typed"),
    urlGhostSuffix: document.getElementById("url-ghost-suffix"),
    urlInput: document.getElementById("url-input"),
    btnAddUrl: document.getElementById("btn-add-url"),
    searchBackdrop: document.getElementById("search-backdrop"),
    searchPanel: document.getElementById("search-results-panel"),
    searchPanelTitle: document.getElementById("search-panel-title"),
    btnSearchClose: document.getElementById("btn-search-close"),
    searchResultsList: document.getElementById("search-results-list"),
    searchPanelEmpty: document.getElementById("search-panel-empty"),
    btnFilterToggle: document.getElementById("btn-filter-toggle"),
    filterBar: document.getElementById("filter-bar"),
    filterInput: document.getElementById("filter-input"),
    btnFilterClear: document.getElementById("btn-filter-clear"),
    playlistTabs: document.getElementById("playlist-tabs"),
    plPickerBackdrop: document.getElementById("pl-picker-backdrop"),
    plPickerMenu: document.getElementById("pl-picker-menu"),
    btnNewPl: document.getElementById("btn-new-pl"),
    btnDiscover: document.getElementById("btn-discover"),
    btnRenamePl: document.getElementById("btn-rename-pl"),
    btnDelPl: document.getElementById("btn-del-pl"),
    btnImportPl: document.getElementById("btn-import-pl"),
    btnExportPl: document.getElementById("btn-export-pl"),
    btnClearPl: document.getElementById("btn-clear-pl"),
    importFileInput: document.getElementById("import-file-input"),
    localAudioInput: document.getElementById("local-audio-input"),
    playlistTimeSummary: document.getElementById("playlist-time-summary"),
    trackList: document.getElementById("track-list"),
    statusSpinner: document.getElementById("status-spinner"),
    statusText: document.getElementById("status-text"),
    engineBadge: document.getElementById("engine-badge"),
    dragGhost: document.getElementById("drag-ghost"),
    dragGhostTitle: document.getElementById("drag-ghost-title"),
    dragGhostDur: document.getElementById("drag-ghost-dur"),
    confirmModal: document.getElementById("confirm-modal"),
    confirmCard: document.getElementById("confirm-card"),
    confirmTitle: document.getElementById("confirm-title"),
    confirmMessage: document.getElementById("confirm-message"),
    confirmDiag: document.getElementById("confirm-diag"),
    confirmCancel: document.getElementById("confirm-cancel"),
    confirmOk: document.getElementById("confirm-ok"),
    discoverModal: document.getElementById("discover-modal"),
    discoverTitle: document.getElementById("discover-title"),
    discoverX: document.getElementById("discover-x"),
    discoverSubtitle: document.getElementById("discover-subtitle"),
    discoverForm: document.getElementById("discover-form"),
    discoverInput: document.getElementById("discover-input"),
    discoverGo: document.getElementById("discover-go"),
    discoverResults: document.getElementById("discover-results"),
    discoverEmpty: document.getElementById("discover-empty"),
    discoverHint: document.getElementById("discover-hint"),
    discoverCancel: document.getElementById("discover-cancel"),
    discoverBar: document.getElementById("discover-bar"),
    discoverModeStrict: document.getElementById("discover-mode-strict"),
    discoverModeFree: document.getElementById("discover-mode-free"),
    discoverModalStrict: document.getElementById("discover-modal-strict"),
    discoverModalFree: document.getElementById("discover-modal-free"),
    discoverModalModeDesc: document.getElementById("discover-modal-mode-desc"),
    discoverTagsWrap: document.getElementById("discover-tags-wrap"),
    discoverTagsList: document.getElementById("discover-tags-list"),
    btnDiscoverTagsMore: document.getElementById("btn-discover-tags-more"),
    discoverTagsBackdrop: document.getElementById("discover-tags-backdrop"),
    discoverTagsPopover: document.getElementById("discover-tags-popover"),
    discoverTagInput: document.getElementById("discover-tag-input"),
    btnDiscoverAddTag: document.getElementById("btn-discover-add-tag"),
    shortcutsModal: document.getElementById("shortcuts-modal"),
    shortcutsTitle: document.getElementById("shortcuts-title"),
    shortcutsList: document.getElementById("shortcuts-list"),
    shortcutsTagline: document.getElementById("shortcuts-tagline"),
    shortcutsClose: document.getElementById("shortcuts-close"),
    shortcutsX: document.getElementById("shortcuts-x"),
    ctxBackdrop: document.getElementById("ctx-backdrop"),
    ctxMenu: document.getElementById("ctx-menu"),
    trackPlBackdrop: document.getElementById("track-pl-backdrop"),
    trackPlPopover: document.getElementById("track-pl-popover"),
    fxCanvas: document.getElementById("fx-canvas"),
    audio: document.getElementById("audio-el"),
  };

  // Proportional UI scale constants (never shrinks below DEFAULT_UI_SCALE)
  const DEFAULT_UI_SCALE = 1.1;
  const MAX_UI_SCALE = 2.0;
  const UI_SCALE_STEP = 0.1;
  const UI_SCALE_PRESETS = [1.1, 1.2, 1.3, 1.4, 1.5, 1.75, 2.0];
  const DISCOVER_PLAYLIST_ID = "__discover__";
  const isMacOS = /mac|iphone|ipad|ipod/i.test(navigator.platform || navigator.userAgent || "");
  const isPrimaryMod = (ev) => (isMacOS ? ev.metaKey || ev.ctrlKey : ev.ctrlKey);

  // App State
  const state = {
    activeSkin: "classic",
    volume: 0.85,
    balance: 0.0,
    muted: false,
    shuffle: false,
    repeatMode: "all", // "none" | "all" | "one"
    eqEnabled: true,
    eqLimiter: true,
    eqPreamp: 0.0,
    eqBands: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    eqPreset: "flat",
    language: "auto",
    uiScale: DEFAULT_UI_SCALE,
    playlists: [{ id: "default", name: "Playlist 1", tracks: [] }],
    activePlaylistId: "default",
    lastNormalPlaylistId: "default",
    plPickerOpen: false,
    plPickerFocusIdx: 0,
    trackPlPopoverOpen: false,
    trackPlPopoverRowEl: null,
    playingPlaylistId: null,
    loadingPlaylistId: null,
    shufflePlaylistId: null,
    shuffleOrder: [],
    shufflePos: -1,
    lastTrackPlaylistId: null,
    lastTrackId: null,
    renamingPlaylistId: null,
    currentTrackIndex: -1,
    loadingTrackIndex: -1,
    isAddingUrl: false,
    isUpdatingYtdlp: false,
    ytdlpVersion: "",
    ytdlpLatestVersion: null,
    ytdlpUpdateAvailable: false,
    ytdlpAlertFlag: false,
    isSearching: false,
    searchOpen: false,
    searchQuery: "",
    searchResults: [],
    searchSeq: 0,
    searchIdleTrackChanges: 0,
    searchHistory: [],
    ghostCandidates: [],
    ghostIdx: 0,
    discoverPool: [],
    discoverPoolStale: false,
    discoverFeeding: false,
    discoverSearchSeq: 0,
    discoverStrict: true,
    discoverTags: [],
    discoverManualTags: new Set(),
    discoverDismissedTags: new Set(),
    discoverTagsLoading: false,
    discoverTagSeq: 0,
    discoverSessionSeq: 0,
    discoverTagsPopoverOpen: false,
    discoverPeerCursor: 0,
    discoverLikedTrackIds: [],
    discoverSkippedArtists: [],
    discoverMixSeeds: new Map(),
    autoSkipChain: 0,
    isSeeking: false,
    isPinned: false,
    normalWindowSnapshot: null,
    miniWindowPos: null,
    isShaded: false,
    isMiniMode: false,
    expandedHeight: 620,
    visMode: "bars", // "bars" | "wave" | "off"
    timeDisplayMode: "elapsed", // "elapsed" | "remaining" | "playlist_remaining"
    filterQuery: "",
    dragFromIndex: -1,
    dragTargetIndex: -1,
    dragInsertAfter: false,
    dragActive: false,
    dragStartY: 0,
    suppressNextClick: false,
    playlistTotalDuration: 0,
    streamCache: new Map(),
    inFlightPrepares: new Map(),
    playSeq: 0,
  };

  // Web Audio API (Preamp + 10-Band EQ + Soft Limiter + Stereo Balance + Visualizer)
  const EQ_FREQS = [
    { hz: 70, label: "70" },
    { hz: 180, label: "180" },
    { hz: 320, label: "320" },
    { hz: 600, label: "600" },
    { hz: 1000, label: "1K" },
    { hz: 3000, label: "3K" },
    { hz: 6000, label: "6K" },
    { hz: 12000, label: "12K" },
    { hz: 14000, label: "14K" },
    { hz: 16000, label: "16K" },
  ];

  const EQ_PRESETS = {
    flat: { label: "Flat", preamp: 0, bands: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
    rock: { label: "Rock", preamp: 0, bands: [5, 3, -3, -5, -2, 2.5, 5.5, 7, 7, 7] },
    pop: { label: "Pop", preamp: 0, bands: [-1, 3, 4.5, 5, 3.5, 0, -1.5, -1.5, -1, -1] },
    electronic: { label: "Electronic", preamp: 0, bands: [4.5, 3.5, 1, 0, -2, 2, 1, 1.5, 4, 5] },
    bass: { label: "Bass Boost", preamp: -1, bands: [7, 6, 4.5, 2, 0, 0, 0, 0, 0, 0] },
    vocal: { label: "Vocal", preamp: 0, bands: [-2, -1, 1, 3.5, 5, 4.5, 2, 0, -1, -2] },
    jazz: { label: "Jazz", preamp: 0, bands: [3.5, 2.5, 1, 2, -1.5, -1.5, 0, 1.5, 3, 4] },
    classic: { label: "Classic", preamp: 0, bands: [0, 0, 0, 0, 0, 0, -4.5, -4.5, -4.5, -6] },
    headphones: { label: "Headphones", preamp: -1, bands: [3, 6.5, 3.5, -2, -1.5, 1, 3, 6, 8, 9] },
    soft: { label: "Soft", preamp: 0, bands: [3, 1, 0, -1.5, 0, 2.5, 5, 6, 7, 7.5] },
    custom: { label: "Custom", preamp: 0, bands: null },
  };

  let audioCtx = null;
  let preampNode = null;
  let limiterNode = null;
  let analyser = null;
  let panner = null;
  let eqFilters = [];
  let eqInputs = [];
  let visPeaks = new Float32Array(32);

  function dbToGain(db) {
    return Math.pow(10, db / 20);
  }

  function colorForDb(db) {
    if (db >= 6) return "#df8522";
    if (db >= 2.5) return "#dbbe2b";
    if (db >= -2.5) return "#95cc32";
    return "#45ab46";
  }

  function applyAudioEqParams() {
    if (!audioCtx) return;
    const now = audioCtx.currentTime;
    const tc = 0.015;

    if (preampNode) {
      const targetGain = state.eqEnabled ? dbToGain(state.eqPreamp) : 1.0;
      preampNode.gain.setTargetAtTime(targetGain, now, tc);
    }

    eqFilters.forEach((filter, idx) => {
      const targetDb = state.eqEnabled ? (state.eqBands[idx] || 0) : 0;
      filter.gain.setTargetAtTime(targetDb, now, tc);
    });

    if (limiterNode) {
      if (state.eqLimiter) {
        limiterNode.threshold.setTargetAtTime(-2.0, now, tc);
        limiterNode.knee.setTargetAtTime(8.0, now, tc);
        limiterNode.ratio.setTargetAtTime(12.0, now, tc);
        limiterNode.attack.setTargetAtTime(0.003, now, tc);
        limiterNode.release.setTargetAtTime(0.15, now, tc);
      } else {
        limiterNode.threshold.setTargetAtTime(0.0, now, tc);
        limiterNode.knee.setTargetAtTime(0.0, now, tc);
        limiterNode.ratio.setTargetAtTime(1.0, now, tc);
      }
    }
  }

  function drawEqCurve() {
    if (!el.eqCurve) return;
    const ctx = el.eqCurve.getContext("2d");
    const w = el.eqCurve.width;
    const h = el.eqCurve.height;
    ctx.clearRect(0, 0, w, h);

    // Subtle Winamp gridlines
    ctx.strokeStyle = "rgba(255, 255, 255, 0.08)";
    ctx.lineWidth = 1;
    for (let i = 1; i < 10; i++) {
      const gx = Math.round((w / 10) * i) + 0.5;
      ctx.beginPath();
      ctx.moveTo(gx, 0);
      ctx.lineTo(gx, h);
      ctx.stroke();
    }

    // 0 dB center hairline
    const midY = Math.round(h / 2) + 0.5;
    ctx.strokeStyle = "rgba(255, 255, 255, 0.22)";
    ctx.beginPath();
    ctx.moveTo(0, midY);
    ctx.lineTo(w, midY);
    ctx.stroke();

    // Curve points across the 10 bands
    const padX = 5;
    const stepX = (w - padX * 2) / (EQ_FREQS.length - 1);
    const pts = EQ_FREQS.map((_, idx) => {
      const db = state.eqEnabled ? (state.eqBands[idx] || 0) : 0;
      const norm = Math.max(-12, Math.min(12, db)) / 12;
      const y = h / 2 - norm * (h / 2 - 4);
      return { x: padX + idx * stepX, y };
    });

    const grad = ctx.createLinearGradient(0, h, 0, 0);
    if (state.eqEnabled) {
      grad.addColorStop(0, "#3be49c");
      grad.addColorStop(0.5, "#d9cf38");
      grad.addColorStop(1, "#f07c2e");
    } else {
      grad.addColorStop(0, "#667085");
      grad.addColorStop(1, "#667085");
    }

    ctx.strokeStyle = grad;
    ctx.lineWidth = 1.8;
    ctx.beginPath();
    pts.forEach((p, idx) => {
      if (idx === 0) {
        ctx.moveTo(p.x, p.y);
      } else {
        const prev = pts[idx - 1];
        const cx = (prev.x + p.x) / 2;
        ctx.quadraticCurveTo(prev.x, prev.y, cx, (prev.y + p.y) / 2);
        if (idx === pts.length - 1) {
          ctx.lineTo(p.x, p.y);
        }
      }
    });
    ctx.stroke();
  }

  function syncEqUI() {
    el.btnEqOn.classList.toggle("active", state.eqEnabled);
    el.btnEqAuto.classList.toggle("active", state.eqLimiter);
    el.eqPanel.classList.toggle("eq-bypassed", !state.eqEnabled);

    el.eqPreampSlider.value = String(state.eqPreamp);
    el.eqPreampSlider.style.setProperty("--eq-track", colorForDb(state.eqPreamp));
    const preampDb = `${state.eqPreamp > 0 ? "+" : ""}${state.eqPreamp}`;
    el.eqPreampSlider.title = t("tip.eq_preamp", { db: preampDb });

    eqInputs.forEach((inp, idx) => {
      const db = state.eqBands[idx] || 0;
      inp.value = String(db);
      inp.style.setProperty("--eq-track", colorForDb(db));
      inp.title = t("tip.eq_band", { hz: EQ_FREQS[idx].label, db: `${db > 0 ? "+" : ""}${db}` });
    });

    el.eqPresetSelect.value = EQ_PRESETS[state.eqPreset] ? state.eqPreset : "custom";
    drawEqCurve();
    applyAudioEqParams();
  }

  function ensureAudioGraph() {
    if (audioCtx) {
      if (audioCtx.state === "suspended") {
        audioCtx.resume().catch(() => {});
      }
      return;
    }
    const AudioContextCtor = window.AudioContext || window.webkitAudioContext;
    if (!AudioContextCtor) return;

    audioCtx = new AudioContextCtor();
    const source = audioCtx.createMediaElementSource(el.audio);

    preampNode = audioCtx.createGain();
    preampNode.gain.value = state.eqEnabled ? dbToGain(state.eqPreamp) : 1.0;

    eqFilters = EQ_FREQS.map((band, idx) => {
      const filter = audioCtx.createBiquadFilter();
      filter.type =
        idx === 0 ? "lowshelf" : idx === EQ_FREQS.length - 1 ? "highshelf" : "peaking";
      filter.frequency.value = band.hz;
      filter.Q.value = 1.4;
      filter.gain.value = state.eqEnabled ? (state.eqBands[idx] || 0) : 0;
      return filter;
    });

    limiterNode = audioCtx.createDynamicsCompressor ? audioCtx.createDynamicsCompressor() : null;

    panner = audioCtx.createStereoPanner ? audioCtx.createStereoPanner() : null;
    if (panner) {
      panner.pan.value = state.balance;
    }

    analyser = audioCtx.createAnalyser();
    analyser.fftSize = 128;
    analyser.smoothingTimeConstant = 0.78;

    let node = source;
    node.connect(preampNode);
    node = preampNode;
    for (const filter of eqFilters) {
      node.connect(filter);
      node = filter;
    }
    if (limiterNode) {
      node.connect(limiterNode);
      node = limiterNode;
    }
    if (panner) {
      node.connect(panner);
      node = panner;
    }
    node.connect(analyser);
    analyser.connect(audioCtx.destination);

    if (audioCtx.sampleRate) {
      el.specKhz.textContent = String(Math.round(audioCtx.sampleRate / 1000));
    }
    applyAudioEqParams();
  }

  function buildEqUI() {
    // Populate Presets select
    el.eqPresetSelect.textContent = "";
    Object.entries(EQ_PRESETS).forEach(([key, preset]) => {
      const opt = document.createElement("option");
      opt.value = key;
      opt.textContent = preset.label;
      el.eqPresetSelect.appendChild(opt);
    });

    // Build 10 vertical band faders
    el.eqBands.textContent = "";
    eqInputs = [];
    EQ_FREQS.forEach((band, idx) => {
      const col = document.createElement("div");
      col.className = "eq-band-col";

      const slot = document.createElement("div");
      slot.className = "eq-fader-slot";

      const input = document.createElement("input");
      input.type = "range";
      input.className = "eq-vslider";
      input.min = "-12";
      input.max = "12";
      input.step = "0.5";
      input.value = "0";
      input.setAttribute("aria-label", `${band.label} Hz`);

      input.addEventListener("input", () => {
        const db = Number(input.value);
        state.eqBands[idx] = db;
        state.eqPreset = "custom";
        syncEqUI();
        setStatus(`EQ ${band.label} Hz: ${db > 0 ? "+" : ""}${db} dB`);
        scheduleSave();
      });

      input.addEventListener("dblclick", () => {
        state.eqBands[idx] = 0;
        state.eqPreset = "custom";
        syncEqUI();
        setStatus(`EQ ${band.label} Hz: 0 dB`);
        scheduleSave();
      });

      slot.appendChild(input);
      eqInputs.push(input);

      const label = document.createElement("span");
      label.className = "eq-band-lbl";
      label.textContent = band.label;

      col.append(slot, label);
      el.eqBands.appendChild(col);
    });

    // Preamp fader listeners
    el.eqPreampSlider.addEventListener("input", () => {
      state.eqPreamp = Number(el.eqPreampSlider.value);
      state.eqPreset = "custom";
      syncEqUI();
      setStatus(`EQ Preamp: ${state.eqPreamp > 0 ? "+" : ""}${state.eqPreamp} dB`);
      scheduleSave();
    });

    el.eqPreampSlider.addEventListener("dblclick", () => {
      state.eqPreamp = 0;
      syncEqUI();
      setStatus("EQ Preamp: 0 dB");
      scheduleSave();
    });

    syncEqUI();
  }

  function applyPreset(presetKey) {
    const preset = EQ_PRESETS[presetKey];
    if (!preset || !preset.bands) return;
    state.eqPreset = presetKey;
    state.eqPreamp = preset.preamp;
    state.eqBands = [...preset.bands];
    syncEqUI();
    setStatus(t("status.eq_preset", { label: preset.label }));
    scheduleSave();
  }

  function resetEq() {
    applyPreset("flat");
  }

  // Visualizer engine (on-demand rAF: 0% CPU when paused/minimized, cached skin palette)
  let visRafId = 0;
  let visCtx = null;
  let visFreqData = null;
  let visWaveData = null;
  let visPalette = {
    barLow: "#28e04e",
    barMid: "#f5cf35",
    barTop: "#f04b3c",
    peakColor: "#e8ffe8",
    idleColor: "#282d38",
    grad: null,
  };

  function refreshVisPalette() {
    const cs = getComputedStyle(document.documentElement);
    visPalette.barLow = cs.getPropertyValue("--vis-bar").trim() || "#28e04e";
    visPalette.barMid = cs.getPropertyValue("--vis-bar-mid").trim() || "#f5cf35";
    visPalette.barTop = cs.getPropertyValue("--vis-bar-top").trim() || "#f04b3c";
    visPalette.peakColor = cs.getPropertyValue("--vis-peak").trim() || "#e8ffe8";
    visPalette.idleColor = cs.getPropertyValue("--border").trim() || "#282d38";
    if (visCtx) {
      const grad = visCtx.createLinearGradient(0, el.canvas.height, 0, 0);
      grad.addColorStop(0, visPalette.barLow);
      grad.addColorStop(0.62, visPalette.barMid);
      grad.addColorStop(1, visPalette.barTop);
      visPalette.grad = grad;
    }
    wakeVisualizer();
  }

  function drawMiniVisualizer(freqData, barLow) {
    if (!el.miniCanvas || !state.isMiniMode) return;
    const mctx = el.miniCanvas.getContext("2d");
    const mw = el.miniCanvas.width;
    const mh = el.miniCanvas.height;
    mctx.clearRect(0, 0, mw, mh);

    const cols = 4;
    const rows = 6;
    const gapX = 2;
    const gapY = 1;
    const cellW = Math.floor((mw - gapX * (cols - 1)) / cols);
    const cellH = Math.floor((mh - gapY * (rows - 1)) / rows);

    const isPlaying = analyser && !el.audio.paused;
    const buckets = [1, 4, 9, 16];

    for (let c = 0; c < cols; c++) {
      let litRows = 1;
      if (isPlaying) {
        const val = freqData[buckets[c]] / 255;
        litRows = Math.max(1, Math.min(rows, Math.round(val * rows)));
      }
      const x = c * (cellW + gapX);
      for (let r = 0; r < litRows; r++) {
        const y = mh - (r + 1) * cellH - r * gapY;
        mctx.fillStyle = barLow;
        mctx.globalAlpha = isPlaying ? 1 : 0.35;
        mctx.fillRect(x, y, cellW, cellH);
      }
    }
    mctx.globalAlpha = 1;
  }

  function drawVisualizerFrame() {
    visRafId = 0;
    if (document.hidden) return;

    const isPlaying = Boolean(analyser && !el.audio.paused);

    if (state.isMiniMode) {
      if (isPlaying) {
        analyser.getByteFrequencyData(visFreqData);
      }
      drawMiniVisualizer(visFreqData, visPalette.barLow);
      if (isPlaying) {
        visRafId = requestAnimationFrame(drawVisualizerFrame);
      }
      return;
    }

    const ctx = visCtx;
    const w = el.canvas.width;
    const h = el.canvas.height;
    ctx.clearRect(0, 0, w, h);

    if (state.visMode === "off") {
      ctx.fillStyle = visPalette.idleColor;
      ctx.fillRect(0, Math.floor(h / 2), w, 1);
      return;
    }

    const bars = 20;
    const gap = 2;
    const bw = (w - gap * (bars - 1)) / bars;

    if (!isPlaying) {
      let anyFalling = false;
      ctx.fillStyle = visPalette.idleColor;
      for (let i = 0; i < bars; i++) {
        if (visPeaks[i] > 0) {
          visPeaks[i] = Math.max(0, visPeaks[i] - 0.8);
          if (visPeaks[i] > 0) anyFalling = true;
        }
        const bh = Math.max(2, visPeaks[i]);
        ctx.fillRect(i * (bw + gap), h - bh, bw, bh);
      }
      if (anyFalling) {
        visRafId = requestAnimationFrame(drawVisualizerFrame);
      }
      return;
    }

    if (state.visMode === "wave") {
      analyser.getByteTimeDomainData(visWaveData);
      ctx.strokeStyle = visPalette.barLow;
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      const slice = w / visWaveData.length;
      for (let i = 0; i < visWaveData.length; i++) {
        const v = visWaveData[i] / 128.0;
        const y = (v * h) / 2;
        if (i === 0) ctx.moveTo(0, y);
        else ctx.lineTo(i * slice, y);
      }
      ctx.stroke();
      visRafId = requestAnimationFrame(drawVisualizerFrame);
      return;
    }

    analyser.getByteFrequencyData(visFreqData);
    ctx.fillStyle = visPalette.grad || visPalette.barLow;

    for (let i = 0; i < bars; i++) {
      const val = visFreqData[i] / 255;
      const bh = Math.max(2, Math.round(val * (h - 3)));
      if (bh > visPeaks[i]) {
        visPeaks[i] = bh;
      } else {
        visPeaks[i] = Math.max(bh, visPeaks[i] - 0.5);
      }
      const x = i * (bw + gap);
      ctx.fillStyle = visPalette.grad || visPalette.barLow;
      ctx.fillRect(x, h - bh, bw, bh);

      ctx.fillStyle = visPalette.peakColor;
      ctx.fillRect(x, Math.max(0, h - Math.round(visPeaks[i]) - 2), bw, 1.5);
    }

    visRafId = requestAnimationFrame(drawVisualizerFrame);
  }

  function wakeVisualizer() {
    if (!visCtx || document.hidden) return;
    if (!visRafId) {
      visRafId = requestAnimationFrame(drawVisualizerFrame);
    }
  }

  function startVisualizerLoop() {
    visCtx = el.canvas.getContext("2d");
    visFreqData = new Uint8Array(64);
    visWaveData = new Uint8Array(128);
    refreshVisPalette();
  }

  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) wakeVisualizer();
  });

  // Helpers
  function formatTime(sec) {
    if (!Number.isFinite(sec) || sec < 0) return "00:00";
    const total = Math.floor(sec);
    const hrs = Math.floor(total / 3600);
    const mins = Math.floor((total % 3600) / 60);
    const secs = total % 60;
    const mm = String(mins).padStart(2, "0");
    const ss = String(secs).padStart(2, "0");
    return hrs > 0 ? `${hrs}:${mm}:${ss}` : `${mm}:${ss}`;
  }

  function logPerf(stage, detail) {
    if (!invoke) return;
    invoke("log_perf_event", { stage, detail }).catch(() => {});
  }

  function updateMarquee(text, miniText = null) {
    el.trackTitle.classList.remove("scrolling");
    el.trackTitle.textContent = text;

    const shortLabel = miniText !== null ? miniText : text;
    el.miniTrackTitle.classList.remove("scrolling");
    el.miniTrackTitle.textContent = shortLabel;

    requestAnimationFrame(() => {
      const boxW = el.marqueeBox.clientWidth - 14;
      const textW = el.trackTitle.scrollWidth;
      if (textW > boxW + 6 && boxW > 20) {
        const shift = -(textW - boxW + 12);
        const dur = Math.max(7, Math.min(22, Math.round((textW - boxW) / 18) + 6));
        el.trackTitle.style.setProperty("--marquee-shift", `${shift}px`);
        el.trackTitle.style.setProperty("--marquee-dur", `${dur}s`);
        el.trackTitle.classList.add("scrolling");
      }

      if (state.isMiniMode) {
        const mBoxW = el.miniTitleWrap.clientWidth;
        const mTextW = el.miniTrackTitle.scrollWidth;
        if (mTextW > mBoxW + 4 && mBoxW > 20) {
          const shift = -(mTextW - mBoxW + 8);
          const dur = Math.max(6, Math.min(18, Math.round((mTextW - mBoxW) / 18) + 5));
          el.miniTrackTitle.style.setProperty("--marquee-shift", `${shift}px`);
          el.miniTrackTitle.style.setProperty("--marquee-dur", `${dur}s`);
          el.miniTrackTitle.classList.add("scrolling");
        }
      }
    });
  }

  function updatePlayGlyph() {
    if (!el.audio.src) {
      el.playGlyph.textContent = "\u25A0";
      el.playGlyph.className = "play-glyph";
      el.chStereo.classList.remove("lit");
      el.chMono.classList.remove("lit");
    } else if (el.audio.paused) {
      el.playGlyph.textContent = "\u275A\u275A";
      el.playGlyph.className = "play-glyph paused";
      el.chStereo.classList.remove("lit");
    } else {
      el.playGlyph.textContent = "\u25B6";
      el.playGlyph.className = "play-glyph playing";
      el.chStereo.classList.add("lit");
      el.chMono.classList.remove("lit");
    }
  }

  // Canonical deduplication helpers (detects duplicate YouTube video IDs before any network fetch)
  function extractYoutubeVideoId(rawUrl) {
    try {
      const u = new URL(rawUrl);
      const host = u.hostname.toLowerCase();
      if (host === "youtu.be") {
        const seg = u.pathname.replace(/^\/+/, "").split("/")[0];
        if (seg && /^[A-Za-z0-9_-]{11}$/.test(seg)) return seg;
      }
      if (
        host === "youtube.com" ||
        host === "www.youtube.com" ||
        host === "m.youtube.com" ||
        host === "music.youtube.com"
      ) {
        const v = u.searchParams.get("v");
        if (v && /^[A-Za-z0-9_-]{11}$/.test(v)) return v;
        const m = u.pathname.match(/^\/(?:shorts|embed|live)\/([A-Za-z0-9_-]{11})(?:\/|$)/);
        if (m) return m[1];
      }
    } catch (_) {}
    return null;
  }

  function isYoutubePlaylistUrl(rawUrl) {
    try {
      const u = new URL(rawUrl);
      const host = u.hostname.toLowerCase();
      if (
        host !== "youtube.com" &&
        host !== "www.youtube.com" &&
        host !== "m.youtube.com" &&
        host !== "music.youtube.com" &&
        host !== "youtu.be"
      ) {
        return false;
      }
      const list = u.searchParams.get("list") || "";
      if (!list) return false;
      if (u.pathname.startsWith("/playlist")) return true;
      return /^(PL|OLAK|UU|FL|LL|WL)/.test(list);
    } catch (_) {
      return false;
    }
  }

  function canonicalTrackKey(source, target) {
    const cleanTarget = String(target || "").trim();
    if (source === "local") {
      return `local:${cleanTarget.toLowerCase()}`;
    }
    const ytId = extractYoutubeVideoId(cleanTarget);
    if (ytId) return `yt:${ytId}`;
    try {
      const u = new URL(cleanTarget);
      u.hash = "";
      return `url:${u.origin.toLowerCase()}${u.pathname.replace(/\/+$/, "")}${u.search}`;
    } catch (_) {
      return `remote:${cleanTarget}`;
    }
  }

  // Virtual Shuffle Queue (lightweight Fisher-Yates index permutation: zero repeats per cycle)
  function shuffleInPlace(arr) {
    for (let i = arr.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      const tmp = arr[i];
      arr[i] = arr[j];
      arr[j] = tmp;
    }
    return arr;
  }

  function clearShuffleQueue() {
    state.shufflePlaylistId = null;
    state.shuffleOrder = [];
    state.shufflePos = -1;
  }

  function buildShuffleOrder(pl, anchorIdx = -1, avoidFirstIdx = -1) {
    if (!pl || pl.tracks.length === 0) {
      clearShuffleQueue();
      return;
    }
    const n = pl.tracks.length;
    if (anchorIdx >= 0 && anchorIdx < n) {
      const rest = [];
      for (let i = 0; i < n; i++) {
        if (i !== anchorIdx) rest.push(i);
      }
      shuffleInPlace(rest);
      state.shufflePlaylistId = pl.id;
      state.shuffleOrder = [anchorIdx, ...rest];
      state.shufflePos = 0;
    } else {
      const all = Array.from({ length: n }, (_, i) => i);
      shuffleInPlace(all);
      if (n > 1 && avoidFirstIdx >= 0 && all[0] === avoidFirstIdx) {
        const swapAt = 1 + Math.floor(Math.random() * (n - 1));
        const tmp = all[0];
        all[0] = all[swapAt];
        all[swapAt] = tmp;
      }
      state.shufflePlaylistId = pl.id;
      state.shuffleOrder = all;
      state.shufflePos = -1;
    }
  }

  function ensureShuffleQueue(pl) {
    if (!state.shuffle || !pl || pl.isDiscover || pl.tracks.length === 0) return false;
    if (state.shufflePlaylistId !== pl.id || state.shuffleOrder.length !== pl.tracks.length) {
      const anchor =
        pl.id === state.playingPlaylistId &&
        state.currentTrackIndex >= 0 &&
        state.currentTrackIndex < pl.tracks.length
          ? state.currentTrackIndex
          : -1;
      buildShuffleOrder(pl, anchor);
    }
    return true;
  }

  function insertIntoShufflePending(pl, startNewIdx, count) {
    if (!state.shuffle || !pl || pl.isDiscover || count <= 0) return;
    if (state.shufflePlaylistId !== pl.id) return;
    for (let k = 0; k < count; k++) {
      const trackIdx = startNewIdx + k;
      const minPos = Math.max(0, state.shufflePos + 1);
      const span = state.shuffleOrder.length - minPos + 1;
      const insertAt = minPos + Math.floor(Math.random() * Math.max(1, span));
      state.shuffleOrder.splice(insertAt, 0, trackIdx);
    }
  }

  function syncShuffleOnPlay(pl, index, explicitPos = null) {
    if (!state.shuffle || !pl || pl.isDiscover) return;
    if (state.shufflePlaylistId !== pl.id || state.shuffleOrder.length !== pl.tracks.length) {
      buildShuffleOrder(pl, index);
      return;
    }
    if (
      explicitPos !== null &&
      explicitPos >= 0 &&
      explicitPos < state.shuffleOrder.length &&
      state.shuffleOrder[explicitPos] === index
    ) {
      state.shufflePos = explicitPos;
      return;
    }
    const existingPos = state.shuffleOrder.indexOf(index);
    if (existingPos === -1) {
      buildShuffleOrder(pl, index);
      return;
    }
    if (existingPos === state.shufflePos) return;
    if (existingPos > state.shufflePos) {
      state.shuffleOrder.splice(existingPos, 1);
      const nextPos = state.shufflePos + 1;
      state.shuffleOrder.splice(nextPos, 0, index);
      state.shufflePos = nextPos;
    } else {
      // User manually re-clicked an already-played track: keep unplayed pool intact
      state.shuffleOrder.splice(existingPos, 1);
      const targetPos = Math.max(0, state.shufflePos);
      state.shuffleOrder.splice(targetPos, 0, index);
      state.shufflePos = targetPos;
    }
  }

  function computePlaylistRemaining(currentSec) {
    const pl = getPlayingPlaylist() || getActivePlaylist();
    if (!pl || pl.tracks.length === 0) return 0;

    if (
      pl.id !== state.playingPlaylistId ||
      state.currentTrackIndex < 0 ||
      state.currentTrackIndex >= pl.tracks.length
    ) {
      return pl.tracks.reduce(
        (acc, t) => acc + (Number.isFinite(t.duration) && t.duration > 0 ? t.duration : 0),
        0
      );
    }

    const activeTrack = pl.tracks[state.currentTrackIndex];
    const activeDur =
      Number.isFinite(el.audio.duration) && el.audio.duration > 0
        ? el.audio.duration
        : activeTrack && Number.isFinite(activeTrack.duration)
          ? activeTrack.duration
          : 0;
    let remaining = Math.max(0, activeDur - currentSec);

    if (state.shuffle && ensureShuffleQueue(pl)) {
      for (let p = state.shufflePos + 1; p < state.shuffleOrder.length; p++) {
        const idx = state.shuffleOrder[p];
        const d = pl.tracks[idx]?.duration;
        if (Number.isFinite(d) && d > 0) {
          remaining += d;
        }
      }
      return remaining;
    }

    for (let i = state.currentTrackIndex + 1; i < pl.tracks.length; i++) {
      const d = pl.tracks[i].duration;
      if (Number.isFinite(d) && d > 0) {
        remaining += d;
      }
    }
    return remaining;
  }

  function updateTimeDisplay(overrideSec = null) {
    const currentSec =
      overrideSec !== null
        ? overrideSec
        : Number.isFinite(el.audio.currentTime)
          ? el.audio.currentTime
          : 0;

    const pl = getPlayingPlaylist();
    const activeTrack =
      pl && state.currentTrackIndex >= 0 ? pl.tracks[state.currentTrackIndex] : null;
    const trackDur =
      Number.isFinite(el.audio.duration) && el.audio.duration > 0
        ? el.audio.duration
        : activeTrack && Number.isFinite(activeTrack.duration)
          ? activeTrack.duration
          : 0;

    let displayText = formatTime(currentSec);
    let modeTag = "";

    if (state.timeDisplayMode === "remaining") {
      const rem = Math.max(0, trackDur - currentSec);
      displayText = `-${formatTime(rem)}`;
      modeTag = "REM";
      el.timeElapsed.title = t("tip.clock_remaining");
    } else if (state.timeDisplayMode === "playlist_remaining") {
      const plRem = computePlaylistRemaining(currentSec);
      displayText = `-${formatTime(plRem)}`;
      modeTag = "PL";
      el.timeElapsed.title = t("tip.clock_playlist");
    } else {
      el.timeElapsed.title = t("tip.clock_elapsed");
    }

    el.timeElapsed.textContent = displayText;
    el.timeElapsed.classList.toggle("compact", displayText.length > 6);
    el.timeModeTag.textContent = modeTag;
    updatePlaylistTimeSummary(currentSec);

    if (el.miniTime && !miniVolFlashTimer) {
      if (state.timeDisplayMode === "playlist_remaining") {
        el.miniTime.textContent = `PL ${displayText}`;
      } else {
        el.miniTime.textContent = `${displayText} / ${formatTime(trackDur)}`;
      }
    }
  }

  function updatePlaylistTimeSummary(currentSec = 0) {
    const total = state.playlistTotalDuration;
    el.playlistTimeSummary.textContent = `${formatTime(currentSec)} / ${formatTime(total)}`;
  }

  function createDiscoverFlameSvg(extraClass = "") {
    const ns = "http://www.w3.org/2000/svg";
    const svg = document.createElementNS(ns, "svg");
    svg.setAttribute("class", `discover-flame-svg ${extraClass}`.trim());
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("aria-hidden", "true");
    const paths = [
      [
        "flame-outer",
        "M12.3 1.8C12.3 1.8 16.4 5.7 16.4 9.7C16.4 10.6 16.1 11.4 15.7 12.1C16.9 11.2 17.6 9.8 17.7 8.1C19.8 10.1 21 12.7 21 15.1C21 19.6 17 22.4 12 22.4C7 22.4 3 19.6 3 15.1C3 12 4.9 9.5 6.3 7.6C6.5 9.1 7.1 10.2 8 10.9C7.5 8.1 9.1 4.4 12.3 1.8Z",
      ],
      [
        "flame-mid",
        "M12.1 8.4C12.1 8.4 14.9 11.2 14.9 14.1C14.9 14.8 14.7 15.4 14.4 15.9C15.3 15.2 15.9 14.2 16 12.9C17.3 14.3 18 16 18 17.5C18 20.4 15.4 22.3 12 22.3C8.6 22.3 6 20.4 6 17.5C6 15.4 7.3 13.7 8.2 12.5C8.4 13.5 8.8 14.3 9.4 14.8C9.1 12.9 10.1 10.3 12.1 8.4Z",
      ],
      [
        "flame-core",
        "M12 14.2C12 14.2 13.8 16 13.8 17.9C13.8 18.4 13.7 18.8 13.5 19.1C14.1 18.7 14.5 18 14.6 17.2C15.3 18.1 15.7 19.1 15.7 19.9C15.7 21.4 14.1 22.3 12 22.3C9.9 22.3 8.3 21.4 8.3 19.9C8.3 18.7 9.1 17.6 9.7 16.9C9.8 17.6 10.1 18.1 10.5 18.4C10.3 17.1 10.8 15.4 12 14.2Z",
      ],
    ];
    for (const [cls, d] of paths) {
      const p = document.createElementNS(ns, "path");
      p.setAttribute("class", cls);
      p.setAttribute("d", d);
      svg.appendChild(p);
    }
    return svg;
  }

  function createSearchIconSvg() {
    const ns = "http://www.w3.org/2000/svg";
    const svg = document.createElementNS(ns, "svg");
    svg.setAttribute("class", "url-search-svg");
    svg.setAttribute("viewBox", "0 0 20 20");
    svg.setAttribute("fill", "none");
    svg.setAttribute("stroke", "currentColor");
    svg.setAttribute("stroke-width", "2.1");
    svg.setAttribute("stroke-linecap", "round");
    svg.setAttribute("stroke-linejoin", "round");
    svg.setAttribute("aria-hidden", "true");
    const circle = document.createElementNS(ns, "circle");
    circle.setAttribute("cx", "8.5");
    circle.setAttribute("cy", "8.5");
    circle.setAttribute("r", "5");
    const line = document.createElementNS(ns, "line");
    line.setAttribute("x1", "12.4");
    line.setAttribute("y1", "12.4");
    line.setAttribute("x2", "16.8");
    line.setAttribute("y2", "16.8");
    svg.append(circle, line);
    return svg;
  }

  function syncLoadingIndicators() {
    const inputBusy = state.isAddingUrl || state.isSearching;
    const busy = inputBusy || state.isUpdatingYtdlp || state.loadingTrackIndex !== -1;
    el.statusSpinner.classList.toggle("hidden", !busy);
    if (el.engineBadge) {
      el.engineBadge.disabled = state.isUpdatingYtdlp;
    }

    el.btnAddUrl.disabled = inputBusy;
    el.btnAddUrl.classList.toggle("is-loading", inputBusy);
    if (el.urlPill) {
      el.urlPill.classList.toggle("is-loading", inputBusy);
    }
    el.btnAddUrl.textContent = "";
    if (inputBusy) {
      const sp = document.createElement("span");
      sp.className = "spinner";
      sp.setAttribute("aria-hidden", "true");
      el.btnAddUrl.appendChild(sp);
    } else {
      el.btnAddUrl.appendChild(createSearchIconSvg());
    }

    if (busy) {
      el.led.className = "led loading";
    } else if (!el.audio.paused && el.audio.src) {
      el.led.className = "led playing";
    }
    syncMiniPlayButton();
  }

  function syncMiniPlayButton() {
    if (!el.miniPlayIcon) return;
    const isLoading = state.loadingTrackIndex !== -1;
    el.miniPlayIcon.className = "mini-play-icon";
    el.miniPlayIcon.textContent = "";
    if (isLoading) {
      el.miniPlayIcon.classList.add("is-loading");
      const sp = document.createElement("span");
      sp.className = "spinner spinner-warn";
      sp.setAttribute("aria-hidden", "true");
      el.miniPlayIcon.appendChild(sp);
    } else if (!el.audio.paused && el.audio.src) {
      el.miniPlayIcon.classList.add("is-paused");
      el.miniPlayIcon.textContent = "\u275A\u275A";
    } else {
      el.miniPlayIcon.textContent = "\u25B6";
    }
  }

  function setStatus(msg, ledState = null) {
    el.statusText.textContent = msg;
    if (ledState !== null) {
      el.led.className = "led" + (ledState ? " " + ledState : "");
    }
  }

  function getActivePlaylist() {
    let pl = state.playlists.find((p) => p.id === state.activePlaylistId);
    if (!pl) {
      if (state.playlists.length === 0) {
        state.playlists.push({ id: "default", name: "Playlist 1", tracks: [] });
      }
      pl = state.playlists[0];
      state.activePlaylistId = pl.id;
    }
    return pl;
  }

  function getPlayingPlaylist() {
    if (!state.playingPlaylistId) return null;
    return state.playlists.find((p) => p.id === state.playingPlaylistId) || null;
  }

  // Windows Media Session API (hardware media keys + taskbar overlay)
  function updateMediaSession(track) {
    const pl = getPlayingPlaylist() || getActivePlaylist();
    const playbackStatus = !el.audio.src
      ? "stopped"
      : el.audio.paused
        ? "paused"
        : "playing";

    if (invoke) {
      const dur =
        Number.isFinite(el.audio.duration) && el.audio.duration > 0
          ? el.audio.duration
          : track && Number.isFinite(track.duration) && track.duration > 0
            ? track.duration
            : null;
      const pos =
        el.audio.src && Number.isFinite(el.audio.currentTime) && el.audio.currentTime >= 0
          ? el.audio.currentTime
          : 0;
      invoke("update_os_media_state", {
        payload: {
          status: playbackStatus,
          title: track ? track.title || "WenVox" : null,
          artist: track ? track.artist || "WenVox" : null,
          album: pl ? pl.name || "WenVox" : "WenVox",
          duration: dur,
          position: pos,
          volume: state.muted ? 0 : state.volume,
        },
      }).catch(() => {});
      return;
    }

    if (!("mediaSession" in navigator)) return;
    if (track) {
      try {
        navigator.mediaSession.metadata = new MediaMetadata({
          title: track.title || "WenVox",
          artist: track.artist || "WenVox",
          album: pl.name || "WenVox",
        });
      } catch (_) {}
    }
    navigator.mediaSession.playbackState =
      playbackStatus === "stopped" ? "none" : playbackStatus;
  }

  function handleOsMediaControlAction(payload) {
    if (!payload || typeof payload.action !== "string") return;
    switch (payload.action) {
      case "play":
        if (!el.audio.src || el.audio.paused) el.btnPlay.click();
        break;
      case "pause":
        if (el.audio.src && !el.audio.paused) el.btnPause.click();
        break;
      case "toggle":
        if (!el.audio.src || el.audio.paused) el.btnPlay.click();
        else el.btnPause.click();
        break;
      case "next":
        el.btnNext.click();
        break;
      case "previous":
        el.btnPrev.click();
        break;
      case "stop":
        stopPlayback();
        break;
      case "seek_by":
        if (
          el.audio.src &&
          Number.isFinite(el.audio.duration) &&
          el.audio.duration > 0 &&
          Number.isFinite(payload.value)
        ) {
          el.audio.currentTime = Math.max(
            0,
            Math.min(el.audio.duration, el.audio.currentTime + payload.value)
          );
          updateTimeDisplay(el.audio.currentTime);
          const pl = getPlayingPlaylist();
          updateMediaSession(pl ? pl.tracks[state.currentTrackIndex] : null);
        }
        break;
      case "set_position":
        if (
          el.audio.src &&
          Number.isFinite(el.audio.duration) &&
          el.audio.duration > 0 &&
          Number.isFinite(payload.value)
        ) {
          el.audio.currentTime = Math.max(0, Math.min(el.audio.duration, payload.value));
          updateTimeDisplay(el.audio.currentTime);
          const pl = getPlayingPlaylist();
          updateMediaSession(pl ? pl.tracks[state.currentTrackIndex] : null);
        }
        break;
      case "set_volume":
        if (Number.isFinite(payload.value)) {
          const v = Math.max(0, Math.min(1, payload.value));
          state.volume = v;
          state.muted = v <= 0.001;
          el.volSlider.value = String(Math.round(v * 100));
          el.audio.volume = state.muted ? 0 : state.volume;
          scheduleSave();
          const pl = getPlayingPlaylist();
          updateMediaSession(pl ? pl.tracks[state.currentTrackIndex] : null);
        }
        break;
      default:
        break;
    }
  }

  function initMediaSessionHandlers() {
    const tauriListen = window.__TAURI__?.event?.listen;
    if (invoke && typeof tauriListen === "function") {
      tauriListen("wenvox:media-control", (ev) => {
        handleOsMediaControlAction(ev?.payload);
      }).catch(() => {});
      return;
    }

    if (!("mediaSession" in navigator)) return;
    const safeHandler = (action, fn) => {
      try {
        navigator.mediaSession.setActionHandler(action, fn);
      } catch (_) {}
    };
    safeHandler("play", () => el.btnPlay.click());
    safeHandler("pause", () => el.btnPause.click());
    safeHandler("stop", () => stopPlayback());
    safeHandler("previoustrack", () => el.btnPrev.click());
    safeHandler("nexttrack", () => el.btnNext.click());
    safeHandler("seekto", (details) => {
      if (details.seekTime != null && Number.isFinite(el.audio.duration)) {
        el.audio.currentTime = Math.max(0, Math.min(el.audio.duration, details.seekTime));
      }
    });
  }

  // Persistence
  let saveTimer = null;
  function scheduleSave() {
    if (!invoke) return;
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      invoke("save_saved_state", {
        payload: {
          active_skin: state.activeSkin,
          volume: state.volume,
          balance: state.balance,
          shuffle: state.shuffle,
          repeat_mode: state.repeatMode,
          eq_enabled: state.eqEnabled,
          eq_limiter: state.eqLimiter,
          eq_preamp: state.eqPreamp,
          eq_bands: state.eqBands,
          eq_preset: state.eqPreset,
          language: state.language,
          ui_scale: state.uiScale,
          last_track_playlist_id: state.lastTrackPlaylistId,
          last_track_id: state.lastTrackId,
          mini_pos: state.miniWindowPos,
          search_history: state.searchHistory,
          discover_strict: Boolean(state.discoverStrict),
          discover_tags: state.discoverTags.slice(0, 8),
          playlists: state.playlists.map((p) => ({
            id: p.id,
            name: p.name,
            is_discover: Boolean(p.isDiscover),
            last_added_at: Number(p.lastAddedAt) || 0,
            tracks: p.tracks,
          })),
          active_playlist_id: state.activePlaylistId,
        },
      }).catch(() => {});
    }, 350);
  }

  // Track reordering (Drag & Drop)
  function reorderTrack(fromIdx, toIdx) {
    const pl = getActivePlaylist();
    if (
      fromIdx < 0 ||
      fromIdx >= pl.tracks.length ||
      toIdx < 0 ||
      toIdx >= pl.tracks.length ||
      fromIdx === toIdx
    ) {
      return;
    }

    const [moved] = pl.tracks.splice(fromIdx, 1);
    pl.tracks.splice(toIdx, 0, moved);

    const remapIndex = (idx) => {
      if (idx === -1) return -1;
      if (idx === fromIdx) return toIdx;
      if (fromIdx < idx && idx <= toIdx) return idx - 1;
      if (toIdx <= idx && idx < fromIdx) return idx + 1;
      return idx;
    };

    if (pl.id === state.playingPlaylistId) {
      state.currentTrackIndex = remapIndex(state.currentTrackIndex);
    }
    if (pl.id === state.loadingPlaylistId) {
      state.loadingTrackIndex = remapIndex(state.loadingTrackIndex);
    }
    if (state.shuffle && state.shufflePlaylistId === pl.id) {
      state.shuffleOrder = state.shuffleOrder.map(remapIndex);
    }
    renderTrackList();
    scheduleSave();
  }

  // Renderers (strictly DOM-safe: zero innerHTML)
  function getNormalPlaylists() {
    return state.playlists.filter((p) => !p.isDiscover && p.id !== DISCOVER_PLAYLIST_ID);
  }

  function getDiscoverPlaylist() {
    return state.playlists.find((p) => p.isDiscover || p.id === DISCOVER_PLAYLIST_ID) || null;
  }

  function getShownNormalPlaylist() {
    const normals = getNormalPlaylists();
    if (normals.length === 0) return state.playlists[0] || null;
    const active = normals.find((p) => p.id === state.activePlaylistId);
    if (active) {
      state.lastNormalPlaylistId = active.id;
      return active;
    }
    const remembered = normals.find((p) => p.id === state.lastNormalPlaylistId);
    if (remembered) return remembered;
    state.lastNormalPlaylistId = normals[0].id;
    return normals[0];
  }

  function createChevronSvg() {
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "0 0 12 12");
    svg.setAttribute("fill", "none");
    svg.setAttribute("stroke", "currentColor");
    svg.setAttribute("stroke-width", "1.9");
    svg.setAttribute("stroke-linecap", "round");
    svg.setAttribute("stroke-linejoin", "round");
    svg.setAttribute("aria-hidden", "true");
    const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
    path.setAttribute("d", "M2.5 4.2L6 7.8L9.5 4.2");
    svg.appendChild(path);
    return svg;
  }

  function createAddToPlaylistNoteSvg() {
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("fill", "none");
    svg.setAttribute("stroke", "currentColor");
    svg.setAttribute("stroke-width", "2.1");
    svg.setAttribute("stroke-linecap", "round");
    svg.setAttribute("stroke-linejoin", "round");
    svg.setAttribute("aria-hidden", "true");

    const noteHead = document.createElementNS("http://www.w3.org/2000/svg", "circle");
    noteHead.setAttribute("cx", "7.2");
    noteHead.setAttribute("cy", "17.2");
    noteHead.setAttribute("r", "2.8");

    const stemBeam = document.createElementNS("http://www.w3.org/2000/svg", "path");
    stemBeam.setAttribute("d", "M10 17.2V6.6l9-2v5.4");

    const plus = document.createElementNS("http://www.w3.org/2000/svg", "path");
    plus.setAttribute("d", "M17.2 13.6v6.4M14 16.8h6.4");

    svg.append(noteHead, stemBeam, plus);
    return svg;
  }

  function closeTrackPlPopover() {
    if (!state.trackPlPopoverOpen) return;
    state.trackPlPopoverOpen = false;
    if (state.trackPlPopoverRowEl) {
      state.trackPlPopoverRowEl.classList.remove("is-picker-target");
      state.trackPlPopoverRowEl = null;
    }
    if (el.trackPlPopover) {
      el.trackPlPopover.classList.add("hidden");
      el.trackPlPopover.setAttribute("aria-hidden", "true");
    }
    if (el.trackPlBackdrop) {
      el.trackPlBackdrop.classList.add("hidden");
    }
  }

  function touchPlaylistAdded(pl) {
    if (!pl || pl.isDiscover || pl.id === DISCOVER_PLAYLIST_ID) return;
    let maxPrev = 0;
    for (const item of state.playlists) {
      const ts = Number(item.lastAddedAt) || 0;
      if (ts > maxPrev) maxPrev = ts;
    }
    pl.lastAddedAt = Math.max(Date.now(), maxPrev + 1);
  }

  function sortPlaylistsByRecentAdded(list) {
    const orderIdx = new Map(state.playlists.map((p, i) => [p.id, i]));
    return [...list].sort((a, b) => {
      const aDisc = Boolean(a.isDiscover || a.id === DISCOVER_PLAYLIST_ID);
      const bDisc = Boolean(b.isDiscover || b.id === DISCOVER_PLAYLIST_ID);
      if (aDisc !== bDisc) return aDisc ? 1 : -1;
      const aTs = Number(a.lastAddedAt) || 0;
      const bTs = Number(b.lastAddedAt) || 0;
      if (bTs !== aTs) return bTs - aTs;
      return (orderIdx.get(a.id) ?? 0) - (orderIdx.get(b.id) ?? 0);
    });
  }

  function openTrackPlPopover(track, anchorBtn, rowEl) {
    if (!el.trackPlPopover || !track || !anchorBtn) return;
    const normals = sortPlaylistsByRecentAdded(getNormalPlaylists());
    if (normals.length === 0) return;

    const wasSameRow = state.trackPlPopoverOpen && state.trackPlPopoverRowEl === rowEl;
    closeTrackPlPopover();
    if (wasSameRow) return;

    hideContextMenu();
    closePlaylistPicker();
    if (state.searchOpen) {
      minimizeSearchPanel();
    }

    el.trackPlPopover.textContent = "";

    const header = document.createElement("div");
    header.className = "track-pl-popover-header";
    header.textContent = t("discover.add_to_pl_header");
    el.trackPlPopover.appendChild(header);

    const list = document.createElement("div");
    list.className = "track-pl-popover-list";
    const key = canonicalTrackKey(track.source, track.target);

    for (const destPl of normals) {
      const alreadyIn = destPl.tracks.some(
        (item) => canonicalTrackKey(item.source, item.target) === key
      );
      const itemBtn = document.createElement("button");
      itemBtn.type = "button";
      itemBtn.role = "option";
      itemBtn.className = "track-pl-popover-item" + (alreadyIn ? " is-saved" : "");

      const glyph = document.createElement("span");
      glyph.className = "track-pl-popover-glyph";
      glyph.textContent = alreadyIn ? "✓" : "+";

      const name = document.createElement("span");
      name.className = "track-pl-popover-name";
      name.textContent = destPl.name;

      const count = document.createElement("span");
      count.className = "track-pl-popover-count";
      count.textContent = String(destPl.tracks.length);

      itemBtn.append(glyph, name, count);
      itemBtn.addEventListener("click", (ev) => {
        ev.stopPropagation();
        closeTrackPlPopover();
        sendTrackToPlaylist(track, destPl.id, rowEl);
      });
      list.appendChild(itemBtn);
    }

    el.trackPlPopover.appendChild(list);
    el.trackPlPopover.classList.remove("hidden");
    el.trackPlPopover.setAttribute("aria-hidden", "false");
    if (el.trackPlBackdrop) {
      el.trackPlBackdrop.classList.remove("hidden");
    }

    state.trackPlPopoverOpen = true;
    state.trackPlPopoverRowEl = rowEl || null;
    if (rowEl) rowEl.classList.add("is-picker-target");

    // Position cleanly near the button, flipping upward if close to bottom edge
    const btnRect = anchorBtn.getBoundingClientRect();
    const popRect = el.trackPlPopover.getBoundingClientRect();
    const margin = 8;
    let left = btnRect.right - popRect.width;
    if (left < margin) left = margin;
    if (left + popRect.width > window.innerWidth - margin) {
      left = Math.max(margin, window.innerWidth - popRect.width - margin);
    }
    let top = btnRect.bottom + 4;
    if (top + popRect.height > window.innerHeight - margin) {
      top = Math.max(margin, btnRect.top - popRect.height - 4);
    }
    el.trackPlPopover.style.left = `${Math.round(left)}px`;
    el.trackPlPopover.style.top = `${Math.round(top)}px`;
  }

  if (el.trackPlBackdrop) {
    el.trackPlBackdrop.addEventListener("pointerdown", (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      closeTrackPlPopover();
      armCtxDismissSwallow();
    });
  }

  function formatPlaylistSummaryMeta(pl) {
    const count = pl.tracks.length;
    const totalSec = pl.tracks.reduce(
      (acc, tr) => acc + (Number.isFinite(tr.duration) && tr.duration > 0 ? tr.duration : 0),
      0
    );
    if (totalSec > 0) {
      return `${count} · ${formatTime(totalSec)}`;
    }
    return String(count);
  }

  function closePlaylistPicker() {
    if (!state.plPickerOpen) return;
    state.plPickerOpen = false;
    if (el.plPickerMenu) {
      el.plPickerMenu.classList.add("hidden");
      el.plPickerMenu.setAttribute("aria-hidden", "true");
    }
    if (el.plPickerBackdrop) {
      el.plPickerBackdrop.classList.add("hidden");
    }
    const selTab = el.playlistTabs?.querySelector(".pl-tab-selector");
    if (selTab) {
      selTab.classList.remove("picker-open");
      selTab.setAttribute("aria-expanded", "false");
    }
  }

  function renderPlaylistPickerMenu() {
    if (!el.plPickerMenu) return;
    const normals = getNormalPlaylists();
    el.plPickerMenu.textContent = "";
    if (normals.length === 0) {
      closePlaylistPicker();
      return;
    }
    if (state.plPickerFocusIdx < 0 || state.plPickerFocusIdx >= normals.length) {
      state.plPickerFocusIdx = Math.max(
        0,
        normals.findIndex((p) => p.id === state.activePlaylistId)
      );
    }

    const isAudioPlaying = !el.audio.paused && Boolean(el.audio.src);
    normals.forEach((pl, idx) => {
      const isActive = pl.id === state.activePlaylistId;
      const isPlayingHere = pl.id === state.playingPlaylistId && isAudioPlaying;
      const isFocused = idx === state.plPickerFocusIdx;

      const btn = document.createElement("button");
      btn.type = "button";
      btn.role = "option";
      btn.setAttribute("aria-selected", isActive ? "true" : "false");
      btn.className =
        "pl-picker-item" +
        (isActive ? " is-active" : "") +
        (isPlayingHere ? " is-playing" : "") +
        (isFocused ? " is-focused" : "");

      const glyph = document.createElement("span");
      glyph.className = "pl-picker-glyph";
      glyph.textContent = isPlayingHere ? "▶" : isActive ? "●" : "";

      const name = document.createElement("span");
      name.className = "pl-picker-name";
      name.textContent = pl.name;

      const meta = document.createElement("span");
      meta.className = "pl-picker-meta";
      meta.textContent = formatPlaylistSummaryMeta(pl);

      btn.append(glyph, name, meta);
      btn.addEventListener("mouseenter", () => {
        state.plPickerFocusIdx = idx;
        el.plPickerMenu
          .querySelectorAll(".pl-picker-item.is-focused")
          .forEach((n) => n.classList.remove("is-focused"));
        btn.classList.add("is-focused");
      });
      btn.addEventListener("click", (ev) => {
        ev.stopPropagation();
        closePlaylistPicker();
        if (pl.id !== state.activePlaylistId) {
          switchPlaylist(pl.id);
        }
      });

      el.plPickerMenu.appendChild(btn);
    });
  }

  function openPlaylistPicker() {
    const normals = getNormalPlaylists();
    if (normals.length === 0 || !el.plPickerMenu) return;
    if (state.renamingPlaylistId) {
      finishRenamePlaylist(true);
    }
    hideContextMenu();
    if (state.searchOpen) {
      minimizeSearchPanel();
    }
    state.plPickerOpen = true;
    const activeIdx = normals.findIndex((p) => p.id === state.activePlaylistId);
    state.plPickerFocusIdx = activeIdx >= 0 ? activeIdx : 0;
    renderPlaylistPickerMenu();
    el.plPickerMenu.classList.remove("hidden");
    el.plPickerMenu.setAttribute("aria-hidden", "false");
    if (el.plPickerBackdrop) {
      el.plPickerBackdrop.classList.remove("hidden");
    }
    const selTab = el.playlistTabs?.querySelector(".pl-tab-selector");
    if (selTab) {
      selTab.classList.add("picker-open");
      selTab.setAttribute("aria-expanded", "true");
    }
    const focusedRow = el.plPickerMenu.querySelector(".pl-picker-item.is-focused");
    if (focusedRow) {
      focusedRow.scrollIntoView({ block: "nearest" });
    }
  }

  function togglePlaylistPicker() {
    if (state.plPickerOpen) {
      closePlaylistPicker();
    } else {
      openPlaylistPicker();
    }
  }

  if (el.plPickerBackdrop) {
    el.plPickerBackdrop.addEventListener("pointerdown", (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      closePlaylistPicker();
      armCtxDismissSwallow();
    });
  }

  function scrollActiveTrackIntoView({ smooth = true, preferTail = false } = {}) {
    if (!el.trackList || state.dragActive || state.filterQuery.trim()) return;
    const pl = getActivePlaylist();
    if (!pl || pl.id !== state.playingPlaylistId || state.currentTrackIndex < 0) return;

    const behavior = smooth ? "smooth" : "auto";
    const isNearTail = state.currentTrackIndex >= Math.max(0, pl.tracks.length - 4);
    if (pl.isDiscover && (preferTail || isNearTail)) {
      el.trackList.scrollTo({ top: el.trackList.scrollHeight, behavior });
      return;
    }

    const row = el.trackList.querySelector(
      `.track-item[data-index="${state.currentTrackIndex}"]`
    );
    if (!row) return;
    const block = state.shuffle && !pl.isDiscover ? "center" : "nearest";
    row.scrollIntoView({ behavior, block });
  }

  function switchPlaylist(playlistId) {
    closePlaylistPicker();
    closeTrackPlPopover();
    if (!playlistId || playlistId === state.activePlaylistId) return;
    if (state.renamingPlaylistId) {
      finishRenamePlaylist(true);
    }
    const targetPl = state.playlists.find((p) => p.id === playlistId);
    if (targetPl && !targetPl.isDiscover && targetPl.id !== DISCOVER_PLAYLIST_ID) {
      state.lastNormalPlaylistId = targetPl.id;
    }
    state.activePlaylistId = playlistId;
    state.filterQuery = "";
    el.filterInput.value = "";
    renderPlaylistTabs();
    renderTrackList();
    scrollActiveTrackIntoView({ smooth: false });
    updateModeButtons();
    scheduleSave();
  }

  function renderPlaylistTabs() {
    if (!el.playlistTabs) return;
    el.playlistTabs.textContent = "";
    let renameInputEl = null;

    const normals = getNormalPlaylists();
    const shownNormal = getShownNormalPlaylist();
    const discoverPl = getDiscoverPlaylist();
    const isAudioPlaying = !el.audio.paused && Boolean(el.audio.src);

    // Slot 1 (left): Normal Playlist Tab-Selector (never overflows horizontally)
    if (shownNormal) {
      const isActive = shownNormal.id === state.activePlaylistId;
      const isRenaming = shownNormal.id === state.renamingPlaylistId;
      const isPlayingShown = shownNormal.id === state.playingPlaylistId && isAudioPlaying;
      const isOtherNormalPlaying =
        !isPlayingShown &&
        isAudioPlaying &&
        normals.some((p) => p.id === state.playingPlaylistId);

      const tab = document.createElement("div");
      tab.className =
        "pl-tab pl-tab-selector" +
        (isActive ? " active" : "") +
        (isPlayingShown ? " is-playing" : "") +
        (state.plPickerOpen ? " picker-open" : "");
      tab.setAttribute("role", "tab");
      tab.setAttribute("aria-selected", isActive ? "true" : "false");
      tab.setAttribute("aria-haspopup", "listbox");
      tab.setAttribute("aria-expanded", state.plPickerOpen ? "true" : "false");
      tab.dataset.playlistId = shownNormal.id;
      tab.tabIndex = isActive ? 0 : -1;
      const trackCountText =
        shownNormal.tracks.length === 1
          ? t("pl.track_one")
          : t("pl.track_many", { count: shownNormal.tracks.length });
      tab.title = t("tip.pl_selector", { name: shownNormal.name, count: trackCountText });

      if (isRenaming) {
        const input = document.createElement("input");
        input.className = "pl-tab-rename-input";
        input.type = "text";
        input.maxLength = 48;
        input.value = shownNormal.name;
        input.setAttribute("aria-label", t("aria.rename_input"));
        input.addEventListener("click", (ev) => ev.stopPropagation());
        input.addEventListener("dblclick", (ev) => ev.stopPropagation());
        input.addEventListener("keydown", (ev) => {
          if (ev.key === "Enter") {
            ev.preventDefault();
            finishRenamePlaylist(true, input.value);
          } else if (ev.key === "Escape") {
            ev.preventDefault();
            finishRenamePlaylist(false);
          }
        });
        input.addEventListener("blur", () => finishRenamePlaylist(true, input.value));
        tab.appendChild(input);
        renameInputEl = input;
      } else {
        if (isOtherNormalPlaying) {
          const dot = document.createElement("span");
          dot.className = "pl-tab-playing-dot";
          dot.setAttribute("aria-hidden", "true");
          tab.appendChild(dot);
        }

        const nameSpan = document.createElement("span");
        nameSpan.className = "pl-tab-name";
        nameSpan.textContent = shownNormal.name;
        tab.appendChild(nameSpan);

        const countSpan = document.createElement("span");
        countSpan.className = "pl-tab-count";
        countSpan.textContent = String(shownNormal.tracks.length);
        tab.appendChild(countSpan);

        const chev = document.createElement("span");
        chev.className = "pl-tab-chevron";
        chev.appendChild(createChevronSvg());
        chev.addEventListener("click", (ev) => {
          ev.stopPropagation();
          togglePlaylistPicker();
        });
        tab.appendChild(chev);

        tab.addEventListener("click", () => {
          if (shownNormal.id !== state.activePlaylistId) {
            switchPlaylist(shownNormal.id);
          } else {
            togglePlaylistPicker();
          }
        });
        tab.addEventListener("dblclick", (ev) => {
          ev.stopPropagation();
          closePlaylistPicker();
          if (shownNormal.id !== state.activePlaylistId) {
            switchPlaylist(shownNormal.id);
          }
          startRenamePlaylist(shownNormal.id);
        });
        tab.addEventListener("keydown", (ev) => {
          if (ev.key === "ArrowDown" || ev.key === "Enter" || ev.key === " ") {
            ev.preventDefault();
            if (shownNormal.id !== state.activePlaylistId && ev.key !== "ArrowDown") {
              switchPlaylist(shownNormal.id);
            } else {
              togglePlaylistPicker();
            }
          } else if (ev.key === "F2") {
            ev.preventDefault();
            closePlaylistPicker();
            startRenamePlaylist(shownNormal.id);
          }
        });
      }

      el.playlistTabs.appendChild(tab);
    }

    // Slot 2 (right of playlist selector): Reserved exclusively for Discover when active
    if (discoverPl) {
      const isActive = discoverPl.id === state.activePlaylistId;
      const isPlayingHere = discoverPl.id === state.playingPlaylistId && isAudioPlaying;

      const tab = document.createElement("div");
      tab.className =
        "pl-tab is-discover" +
        (isActive ? " active" : "") +
        (isPlayingHere ? " is-playing" : "");
      tab.setAttribute("role", "tab");
      tab.setAttribute("aria-selected", isActive ? "true" : "false");
      tab.dataset.playlistId = discoverPl.id;
      tab.tabIndex = isActive ? 0 : -1;
      const trackCountText =
        discoverPl.tracks.length === 1
          ? t("pl.track_one")
          : t("pl.track_many", { count: discoverPl.tracks.length });
      tab.title = `${discoverPl.name} (${trackCountText})`;

      tab.appendChild(createDiscoverFlameSvg("pl-tab-discover-glyph"));

      const nameSpan = document.createElement("span");
      nameSpan.className = "pl-tab-name";
      nameSpan.textContent = discoverPl.name;
      tab.appendChild(nameSpan);

      const countSpan = document.createElement("span");
      countSpan.className = "pl-tab-count";
      countSpan.textContent = String(discoverPl.tracks.length);
      tab.appendChild(countSpan);

      tab.addEventListener("click", () => switchPlaylist(discoverPl.id));
      tab.addEventListener("keydown", (ev) => {
        if (ev.key === "Enter" || ev.key === " ") {
          ev.preventDefault();
          switchPlaylist(discoverPl.id);
        }
      });

      el.playlistTabs.appendChild(tab);
    } else {
      const emptySlot = document.createElement("div");
      emptySlot.className = "pl-discover-slot-empty";
      emptySlot.setAttribute("aria-hidden", "true");
      el.playlistTabs.appendChild(emptySlot);
    }

    const activePl = getActivePlaylist();
    const isViewingDiscover = Boolean(activePl && activePl.isDiscover);
    if (el.btnRenamePl) {
      el.btnRenamePl.classList.toggle("is-disabled", isViewingDiscover);
    }
    if (el.btnDelPl) {
      el.btnDelPl.classList.toggle("is-disabled", !isViewingDiscover && normals.length <= 1);
    }
    if (el.btnClearPl) {
      el.btnClearPl.disabled = isViewingDiscover;
      el.btnClearPl.setAttribute("aria-disabled", String(isViewingDiscover));
    }

    renderDiscoverBar();

    if (state.plPickerOpen) {
      renderPlaylistPickerMenu();
    }
    if (renameInputEl) {
      renameInputEl.focus();
      renameInputEl.select();
    }
  }

  function renderTrackList() {
    const pl = getActivePlaylist();
    el.trackList.textContent = "";

    const totalSec = pl.tracks.reduce(
      (acc, t) => acc + (Number.isFinite(t.duration) ? t.duration : 0),
      0
    );
    state.playlistTotalDuration = totalSec;

    const query = state.filterQuery.trim().toLowerCase();
    const visibleItems = pl.tracks
      .map((track, idx) => ({ track, idx }))
      .filter(({ track }) => {
        if (!query) return true;
        return (
          (track.title || "").toLowerCase().includes(query) ||
          (track.artist || "").toLowerCase().includes(query)
        );
      });

    const badgeText = query
      ? `${visibleItems.length}/${pl.tracks.length}`
      : String(pl.tracks.length);
    const activeTabCount = el.playlistTabs?.querySelector(".pl-tab.active .pl-tab-count");
    if (activeTabCount) {
      activeTabCount.textContent = badgeText;
    }
    const activeTab = el.playlistTabs?.querySelector(".pl-tab.active");
    if (activeTab) {
      const countLabel =
        query
          ? t("pl.track_filtered", { visible: visibleItems.length, total: pl.tracks.length })
          : pl.tracks.length === 1
            ? t("pl.track_one")
            : t("pl.track_many", { count: pl.tracks.length });
      activeTab.title = t("tip.tab_info", { name: pl.name, count: countLabel });
    }
    updateTimeDisplay();
    if (state.searchOpen) {
      syncSearchPanelButtons();
    }

    if (pl.tracks.length === 0) {
      const empty = document.createElement("li");
      empty.className = "empty-state";
      empty.textContent = t("pl.empty");
      el.trackList.appendChild(empty);
      return;
    }

    if (visibleItems.length === 0) {
      const empty = document.createElement("li");
      empty.className = "empty-state";
      empty.textContent = t("pl.no_match", { query: state.filterQuery });
      el.trackList.appendChild(empty);
      return;
    }

    const canDrag = !query;

    visibleItems.forEach(({ track, idx }) => {
      const isPlayingRow = pl.id === state.playingPlaylistId && idx === state.currentTrackIndex;
      const isLoadingRow = pl.id === state.loadingPlaylistId && idx === state.loadingTrackIndex;
      const li = document.createElement("li");
      li.className =
        "track-item" +
        (isPlayingRow ? " active" : "") +
        (isLoadingRow ? " loading" : "") +
        (track.unavailable ? " is-unavailable" : "");
      li.dataset.index = String(idx);

      const idxEl = document.createElement("span");
      idxEl.className = "track-idx";
      if (isLoadingRow) {
        const sp = document.createElement("span");
        sp.className = "spinner spinner-warn";
        sp.setAttribute("aria-hidden", "true");
        idxEl.appendChild(sp);
      } else {
        idxEl.textContent = `${idx + 1}.`;
      }

      const info = document.createElement("div");
      info.className = "track-info";

      const name = document.createElement("div");
      name.className = "track-name";
      name.textContent = track.title;

      const sub = document.createElement("div");
      sub.className = "track-sub";
      sub.textContent = track.artist;

      info.append(name, sub);

      const dur = document.createElement("span");
      dur.className = "track-dur";
      dur.textContent = track.duration ? formatTime(track.duration) : "--:--";

      let addPlBtn = null;
      if (pl.isDiscover) {
        addPlBtn = document.createElement("button");
        addPlBtn.className = "track-add-pl";
        addPlBtn.type = "button";
        addPlBtn.title = t("tip.add_to_pl");
        addPlBtn.setAttribute("aria-label", t("tip.add_to_pl"));
        addPlBtn.appendChild(createAddToPlaylistNoteSvg());
        addPlBtn.addEventListener("click", (ev) => {
          ev.stopPropagation();
          openTrackPlPopover(track, addPlBtn, li);
        });
      }

      const rm = document.createElement("button");
      rm.className = "track-rm";
      rm.type = "button";
      rm.title = t("tip.remove_track");
      rm.textContent = "×";
      rm.addEventListener("click", (ev) => {
        ev.stopPropagation();
        closeTrackPlPopover();
        removeTrack(idx);
      });

      li.addEventListener("click", () => {
        if (state.suppressNextClick) {
          state.suppressNextClick = false;
          return;
        }
        if (state.filterQuery.trim() !== "" || !el.filterBar.classList.contains("hidden")) {
          jumpToTrack(idx);
          return;
        }
        playTrackAt(idx);
      });

      if (canDrag) {
        li.addEventListener("pointerdown", (ev) => {
          if (ev.button !== 0) return;
          if (ev.target.closest(".track-rm, .track-add-pl")) return;
          state.dragFromIndex = idx;
          state.dragTargetIndex = idx;
          state.dragInsertAfter = false;
          state.dragActive = false;
          state.dragStartY = ev.clientY;
        });
      }

      const rowTail = addPlBtn ? [dur, addPlBtn, rm] : [dur, rm];
      if (track.unavailable) {
        const deadBadge = document.createElement("span");
        deadBadge.className = "track-badge-dead";
        deadBadge.textContent = t("track.source_removed");
        deadBadge.title = t("tip.source_removed");
        li.append(idxEl, info, deadBadge, ...rowTail);
      } else {
        li.append(idxEl, info, ...rowTail);
      }
      el.trackList.appendChild(li);
    });
  }

  // 8-bit / 16-bit Retro Particle & Dithered Ember FX Engine (0% idle CPU when inactive)
  const fxParticles = [];
  const fxEmberSweeps = [];
  let fxRafId = 0;

  // Classic 4x4 ordered Bayer dithering matrix normalized to [0..1)
  const BAYER4 = [
    [0 / 16, 8 / 16, 2 / 16, 10 / 16],
    [12 / 16, 4 / 16, 14 / 16, 6 / 16],
    [3 / 16, 11 / 16, 1 / 16, 9 / 16],
    [15 / 16, 7 / 16, 13 / 16, 5 / 16],
  ];

  function ensureFxCanvasSize() {
    if (!el.fxCanvas) return false;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const w = window.innerWidth;
    const h = window.innerHeight;
    if (el.fxCanvas.width !== Math.round(w * dpr) || el.fxCanvas.height !== Math.round(h * dpr)) {
      el.fxCanvas.width = Math.round(w * dpr);
      el.fxCanvas.height = Math.round(h * dpr);
    }
    return true;
  }

  function startFxLoop() {
    if (!fxRafId) {
      fxRafId = requestAnimationFrame(stepPixelDust);
    }
  }

  function spawnPixelDust(leftX, rightX, lineY) {
    if (!ensureFxCanvasSize()) return;

    const cs = getComputedStyle(document.documentElement);
    const palette = [
      cs.getPropertyValue("--accent").trim() || "#2eff57",
      cs.getPropertyValue("--warn").trim() || "#f5b935",
      cs.getPropertyValue("--vis-peak").trim() || "#e8ffe8",
      "#f7e6a3",
    ];

    const span = Math.max(40, rightX - leftX);
    const count = 22;
    for (let i = 0; i < count; i++) {
      // Spread puffs cleanly along the landing seam, denser near edges like retro impact dust
      const t = i / (count - 1);
      const px = leftX + t * span + (Math.random() - 0.5) * 14;
      const py = lineY + (Math.random() - 0.5) * 4;
      const dir = t < 0.5 ? -1 : 1;
      fxParticles.push({
        x: px,
        y: py,
        vx: dir * (0.4 + Math.random() * 1.9) + (Math.random() - 0.5) * 0.8,
        vy: -(0.7 + Math.random() * 1.9),
        gravity: 0.11,
        drag: 0.94,
        sway: 0,
        size: Math.random() < 0.65 ? 3 : 2,
        life: 1.0,
        decay: 0.032 + Math.random() * 0.025,
        color: palette[i % palette.length],
      });
    }

    startFxLoop();
  }

  function spawnDiscoverEmberSweep(rowEl) {
    if (!rowEl || !ensureFxCanvasSize()) return;
    const rect = rowEl.getBoundingClientRect();
    if (rect.width < 20 || rect.height < 10) return;

    const listRect = el.trackList ? el.trackList.getBoundingClientRect() : null;
    const cs = getComputedStyle(document.documentElement);
    const fireMain = cs.getPropertyValue("--discover-accent").trim() || "#ff9c3b";
    const fireWarm = cs.getPropertyValue("--warn").trim() || "#f5b935";
    const fireDeep = cs.getPropertyValue("--danger").trim() || "#f05454";
    const skinGlint = cs.getPropertyValue("--accent").trim() || "#2eff57";
    const fireCore = cs.getPropertyValue("--vis-peak").trim() || "#fff4c2";
    const palette = [fireMain, fireWarm, fireDeep, fireCore, skinGlint];

    // Subtle warm row pulse synchronized with the 16-bit dithered sweep
    rowEl.classList.remove("track-ember-saved");
    void rowEl.offsetWidth;
    rowEl.classList.add("track-ember-saved");
    setTimeout(() => rowEl.classList.remove("track-ember-saved"), 700);

    fxEmberSweeps.push({
      left: rect.left,
      top: rect.top,
      width: rect.width,
      height: rect.height,
      clip: listRect
        ? {
            left: listRect.left,
            top: listRect.top,
            width: listRect.width,
            height: listRect.height,
          }
        : null,
      startAt: performance.now(),
      duration: 720,
      palette,
      lastSparkAt: 0,
    });

    // Initial tiny rising ember sparks along the right-hand ignition edge
    for (let i = 0; i < 9; i++) {
      fxParticles.push({
        x: rect.right - 8 - Math.random() * 28,
        y: rect.top + 3 + Math.random() * Math.max(4, rect.height - 6),
        vx: -(0.35 + Math.random() * 0.9),
        vy: -(0.35 + Math.random() * 0.75),
        gravity: -0.018,
        drag: 0.96,
        sway: (Math.random() - 0.5) * 0.14,
        size: 2,
        life: 0.85 + Math.random() * 0.15,
        decay: 0.022 + Math.random() * 0.018,
        color: palette[i % 4],
      });
    }

    startFxLoop();
  }

  function stepPixelDust(nowTs) {
    const now = typeof nowTs === "number" ? nowTs : performance.now();
    const ctx = el.fxCanvas.getContext("2d");
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, window.innerWidth, window.innerHeight);

    // 1. Render 16-bit Bayer-dithered ember sweeps embracing saved Discover rows
    for (let s = fxEmberSweeps.length - 1; s >= 0; s--) {
      const sw = fxEmberSweeps[s];
      const elapsed = now - sw.startAt;
      const p = elapsed / sw.duration;
      if (p >= 1) {
        fxEmberSweeps.splice(s, 1);
        continue;
      }

      const step = 3; // 16-bit pixel matrix spacing (2x2 glowing pixels with 1px gap)
      const cols = Math.ceil(sw.width / step);
      const rows = Math.ceil(sw.height / step);
      // Wavefront sweeps from right -> left across the row during first 58% of animation
      const waveX = 1.08 - Math.min(1, p / 0.58) * 1.22;
      const flickerFrame = Math.floor(elapsed / 55);

      // Emit a few delicate rising 2x2 embers along the moving flame front
      if (p < 0.65 && elapsed - sw.lastSparkAt >= 52) {
        sw.lastSparkAt = elapsed;
        const frontPx = sw.left + Math.max(0, Math.min(1, waveX)) * sw.width;
        for (let k = 0; k < 2; k++) {
          const onTop = Math.random() < 0.55;
          fxParticles.push({
            x: frontPx + (Math.random() - 0.5) * 26,
            y: onTop ? sw.top + Math.random() * 5 : sw.top + sw.height - Math.random() * 6,
            vx: (Math.random() - 0.5) * 0.55,
            vy: -(0.35 + Math.random() * 0.7),
            gravity: -0.016,
            drag: 0.96,
            sway: (Math.random() - 0.5) * 0.16,
            size: 2,
            life: 0.82 + Math.random() * 0.18,
            decay: 0.024 + Math.random() * 0.018,
            color: sw.palette[Math.floor(Math.random() * 4)],
          });
        }
      }

      ctx.save();
      if (sw.clip) {
        ctx.beginPath();
        ctx.rect(sw.clip.left, sw.clip.top, sw.clip.width, sw.clip.height);
        ctx.clip();
      }

      for (let r = 0; r < rows; r++) {
        const py = Math.round(sw.top + r * step);
        const ny = rows > 1 ? r / (rows - 1) : 0.5;
        const edgeY = Math.min(ny, 1 - ny) * 2; // 0 at top/bottom edge, 1 at center

        for (let c = 0; c < cols; c++) {
          const px = Math.round(sw.left + c * step);
          const nx = cols > 1 ? c / (cols - 1) : 0.5;
          const edgeX = Math.min(nx, 1 - nx) * 2; // 0 at left/right edge

          // Perimeter embrace factor: strongest right along the top/bottom/side edges
          const borderProximity = Math.max(
            Math.max(0, 1 - edgeY * 2.55),
            Math.max(0, 1 - edgeX * 6.5) * 0.85
          );

          // Traveling dithered ember wave (dense at wavefront, dissolves smoothly behind)
          const distWave = nx - waveX;
          let waveEnergy = 0;
          if (distWave >= -0.06 && distWave <= 0.34) {
            const norm = distWave < 0 ? 1 + distWave / 0.06 : 1 - distWave / 0.34;
            waveEnergy = norm * norm * Math.max(0, 1 - p * 1.12);
          }

          // Perimeter ember halo rises as wave sweeps past, then dissolves into twinkling edge dots
          const passed = nx >= waveX - 0.04 ? 1 : Math.max(0, 1 - (waveX - nx) * 5);
          const rimDecay = p < 0.32 ? p / 0.32 : Math.max(0, 1 - (p - 0.32) / 0.68);
          const rimEnergy = borderProximity * passed * rimDecay * 0.92;

          const intensity = Math.min(1, waveEnergy * 0.95 + rimEnergy);
          if (intensity <= 0.08) continue;

          // 4x4 Bayer matrix threshold with subtle animated shift for living 16-bit ember shimmer
          const thresh = BAYER4[(r + flickerFrame) & 3][(c + (flickerFrame >> 1)) & 3];
          if (intensity <= thresh) continue;

          // Pick skin-adapted fire color by heat level (core -> main discover orange -> warn -> deep ember -> rare accent glint)
          let color;
          if (intensity > 0.82 && ((c + r + flickerFrame) & 3) === 0) {
            color = sw.palette[3]; // bright hot spark
          } else if (intensity > 0.58) {
            color = sw.palette[0]; // skin --discover-accent
          } else if (intensity > 0.36) {
            color = ((c * 3 + r + flickerFrame) & 7) === 0 ? sw.palette[4] : sw.palette[1]; // --warn (+ subtle skin --accent glint)
          } else {
            color = sw.palette[2]; // deep --danger ember edge
          }

          // Stepped 16-bit alpha (subtle so track title stays legible underneath!)
          const alpha = (Math.ceil(intensity * 4) / 4) * (p > 0.72 ? (1 - p) / 0.28 : 0.78);
          ctx.globalAlpha = Math.max(0, Math.min(0.82, alpha));
          ctx.fillStyle = color;
          ctx.fillRect(px, py, 2, 2);
        }
      }
      ctx.restore();
    }

    // 2. Render discrete retro particles (drop dust + rising Discover ember sparks)
    for (let i = fxParticles.length - 1; i >= 0; i--) {
      const p = fxParticles[i];
      p.x += p.vx + (p.sway || 0) * Math.sin(p.life * 14);
      p.y += p.vy;
      p.vy += typeof p.gravity === "number" ? p.gravity : 0.11;
      p.vx *= typeof p.drag === "number" ? p.drag : 0.94;
      p.life -= p.decay;

      if (p.life <= 0) {
        fxParticles.splice(i, 1);
        continue;
      }

      // Stepped retro alpha fade (4 discrete levels)
      const steppedAlpha = Math.ceil(p.life * 4) / 4;
      ctx.globalAlpha = steppedAlpha;
      ctx.fillStyle = p.color;
      const gx = Math.round(p.x / 2) * 2;
      const gy = Math.round(p.y / 2) * 2;
      ctx.fillRect(gx, gy, p.size, p.size);
    }

    ctx.globalAlpha = 1;

    if (fxParticles.length > 0 || fxEmberSweeps.length > 0) {
      fxRafId = requestAnimationFrame(stepPixelDust);
    } else {
      fxRafId = 0;
      ctx.clearRect(0, 0, window.innerWidth, window.innerHeight);
    }
  }

  function clearDragVisuals() {
    el.trackList.classList.remove("is-reordering");
    el.dragGhost.classList.add("hidden");
    el.trackList.querySelectorAll(".track-item").forEach((node) => {
      node.classList.remove("dragging", "drag-over-top", "drag-over-bottom");
    });
  }

  function positionDragGhost(clientX, clientY) {
    const listRect = el.trackList.getBoundingClientRect();
    const x = Math.max(8, Math.min(window.innerWidth - 220, listRect.left + 8));
    const y = Math.max(8, Math.min(window.innerHeight - 36, clientY - 14));
    el.dragGhost.style.width = `${Math.max(180, Math.round(listRect.width - 20))}px`;
    el.dragGhost.style.transform = `translate3d(${Math.round(x)}px, ${Math.round(y)}px, 0) rotate(-0.7deg)`;
  }

  window.addEventListener("pointermove", (ev) => {
    if (state.dragFromIndex === -1) return;

    if (!state.dragActive) {
      if (Math.abs(ev.clientY - state.dragStartY) < 5) return;
      state.dragActive = true;
      el.trackList.classList.add("is-reordering");
      const pl = getActivePlaylist();
      const draggedTrack = pl.tracks[state.dragFromIndex];
      if (draggedTrack) {
        el.dragGhostTitle.textContent = `${state.dragFromIndex + 1}. ${draggedTrack.title}`;
        el.dragGhostDur.textContent = draggedTrack.duration
          ? formatTime(draggedTrack.duration)
          : "--:--";
        el.dragGhost.classList.remove("hidden");
      }
      const srcRow = el.trackList.querySelector(
        `.track-item[data-index="${state.dragFromIndex}"]`
      );
      if (srcRow) srcRow.classList.add("dragging");
    }

    positionDragGhost(ev.clientX, ev.clientY);

    // Auto-scroll playlist when dragging near top/bottom edges
    const listRect = el.trackList.getBoundingClientRect();
    if (ev.clientY < listRect.top + 24) {
      el.trackList.scrollTop -= 10;
    } else if (ev.clientY > listRect.bottom - 24) {
      el.trackList.scrollTop += 10;
    }

    const rows = Array.from(el.trackList.querySelectorAll(".track-item"));
    rows.forEach((r) => r.classList.remove("drag-over-top", "drag-over-bottom"));

    let matched = null;
    for (const row of rows) {
      const rect = row.getBoundingClientRect();
      if (ev.clientY >= rect.top && ev.clientY <= rect.bottom) {
        matched = { row, rect };
        break;
      }
    }
    if (!matched && rows.length > 0) {
      const firstRect = rows[0].getBoundingClientRect();
      const lastRect = rows[rows.length - 1].getBoundingClientRect();
      if (ev.clientY < firstRect.top) matched = { row: rows[0], rect: firstRect };
      else if (ev.clientY > lastRect.bottom) matched = { row: rows[rows.length - 1], rect: lastRect };
    }

    if (matched) {
      const idx = Number(matched.row.dataset.index);
      const after = ev.clientY >= matched.rect.top + matched.rect.height / 2;
      state.dragTargetIndex = idx;
      state.dragInsertAfter = after;
      if (idx !== state.dragFromIndex) {
        matched.row.classList.add(after ? "drag-over-bottom" : "drag-over-top");
      }
    }
  });

  window.addEventListener("pointerup", () => {
    if (state.dragFromIndex === -1) return;
    const from = state.dragFromIndex;
    const targetIdx = state.dragTargetIndex;
    const after = state.dragInsertAfter;
    const wasActive = state.dragActive;

    state.dragFromIndex = -1;
    state.dragTargetIndex = -1;
    state.dragActive = false;
    clearDragVisuals();

    if (wasActive) {
      state.suppressNextClick = true;
      setTimeout(() => {
        state.suppressNextClick = false;
      }, 150);

      let dest = targetIdx;
      if (from < targetIdx && !after) dest = targetIdx - 1;
      else if (from > targetIdx && after) dest = targetIdx + 1;
      if (dest !== from && dest >= 0) {
        reorderTrack(from, dest);
        // Trigger crisp 8-bit pixel dust burst + phosphor settle flash on the newly landed row
        requestAnimationFrame(() => {
          const landedRow = el.trackList.querySelector(`.track-item[data-index="${dest}"]`);
          if (landedRow) {
            landedRow.classList.add("track-landed");
            const rect = landedRow.getBoundingClientRect();
            spawnPixelDust(rect.left + 8, rect.right - 8, rect.bottom - 2);
            setTimeout(() => landedRow.classList.remove("track-landed"), 340);
          }
        });
      }
    }
  });

  window.addEventListener("pointercancel", () => {
    if (state.dragFromIndex === -1) return;
    state.dragFromIndex = -1;
    state.dragTargetIndex = -1;
    state.dragActive = false;
    clearDragVisuals();
  });

  function updateModeButtons() {
    const inDiscover = Boolean(getActivePlaylist()?.isDiscover);
    el.btnShuffle.disabled = inDiscover;
    el.btnShuffle.classList.toggle("is-disabled", inDiscover);
    el.btnShuffle.classList.toggle("active", state.shuffle && !inDiscover);
    el.btnShuffle.title = inDiscover ? t("tip.shuffle_discover_off") : t("tip.shuffle");
    el.btnRepeat.classList.toggle("active", state.repeatMode !== "none");
    el.repeatLabel.textContent = state.repeatMode === "one" ? "RPT 1" : "RPT";
    el.btnPlay.classList.toggle("active", !el.audio.paused && Boolean(el.audio.src));
    el.btnPause.classList.toggle("active", el.audio.paused && Boolean(el.audio.src));
    el.btnMute.classList.toggle("muted", state.muted || state.volume === 0);
    el.btnPl.classList.toggle("active", !state.isShaded);
    updatePlayGlyph();
    syncMiniPlayButton();
  }

  // Playback engine
  let prefetchTimer = null;

  async function resolveStreamCached(track, allowRetry = true) {
    const key = `${track.source}:${track.target}`;
    const cached = state.streamCache.get(key);
    const now = Date.now();
    if (cached && now - cached.ts < 20 * 60 * 1000) {
      return cached.prepared;
    }
    const existing = state.inFlightPrepares.get(key);
    if (existing && now - existing.startedAt < 25 * 1000) {
      return existing.promise;
    }
    const entry = { startedAt: now, promise: null };
    const promise = invoke("prepare_track", { track, allowRetry })
      .then((prepared) => {
        if (state.streamCache.size >= 48) {
          const oldestKey = state.streamCache.keys().next().value;
          if (oldestKey !== undefined) state.streamCache.delete(oldestKey);
        }
        state.streamCache.set(key, { prepared, ts: Date.now() });
        return prepared;
      })
      .finally(() => {
        if (state.inFlightPrepares.get(key) === entry) {
          state.inFlightPrepares.delete(key);
        }
      });
    entry.promise = promise;
    state.inFlightPrepares.set(key, entry);
    return promise;
  }

  function cancelPendingPrefetch() {
    clearTimeout(prefetchTimer);
    prefetchTimer = null;
  }

  function getUpcomingTrackIndices(pl, currentIdx, maxCount = 2) {
    if (!pl || pl.tracks.length <= 1) return [];
    const upcoming = [];

    if (state.shuffle && ensureShuffleQueue(pl)) {
      for (let step = 1; step <= maxCount; step++) {
        const pos = state.shufflePos + step;
        if (pos < state.shuffleOrder.length) {
          const idx = state.shuffleOrder[pos];
          if (idx !== currentIdx && !upcoming.includes(idx)) {
            upcoming.push(idx);
          }
        }
      }
      return upcoming;
    }

    for (let step = 1; step <= maxCount; step++) {
      let idx = currentIdx + step;
      if (idx >= pl.tracks.length) {
        if (!pl.isDiscover && state.repeatMode === "all") {
          idx = idx % pl.tracks.length;
        } else {
          break;
        }
      }
      if (idx !== currentIdx && !upcoming.includes(idx)) {
        upcoming.push(idx);
      }
    }
    return upcoming;
  }

  function schedulePrefetchNext(
    currentIdx,
    seq,
    playlistId = state.playingPlaylistId,
    delayMs = 1500
  ) {
    cancelPendingPrefetch();
    const pl = state.playlists.find((p) => p.id === playlistId) || getPlayingPlaylist();
    if (!pl || pl.tracks.length <= 1) return;
    if (state.repeatMode === "one") return;

    const upcoming = getUpcomingTrackIndices(pl, currentIdx, 2)
      .map((i) => pl.tracks[i])
      .filter((tr) => tr && tr.source === "remote");
    if (upcoming.length === 0) return;

    // Wait briefly before prefetching +1, then chain +2 sequentially (no parallel yt-dlp burst / 403)
    prefetchTimer = setTimeout(async () => {
      if (seq !== state.playSeq || el.audio.paused) return;
      try {
        await resolveStreamCached(upcoming[0], false);
      } catch (_) {}
      if (!upcoming[1] || seq !== state.playSeq || el.audio.paused) return;
      prefetchTimer = setTimeout(() => {
        if (seq !== state.playSeq || el.audio.paused) return;
        resolveStreamCached(upcoming[1], false).catch(() => {});
      }, 600);
    }, delayMs);
  }

  function formatLcdTitle(track) {
    if (!track) return t("lcd.idle");
    const artist =
      track.artist && track.artist !== "Desconocido" && track.artist !== "Unknown"
        ? `${track.artist} — `
        : "";
    return `${artist}${track.title}`.toUpperCase();
  }

  async function playTrackAt(
    index,
    playlistId = null,
    targetShufflePos = null,
    { fromAutoAdvance = false } = {}
  ) {
    const pl = playlistId
      ? state.playlists.find((p) => p.id === playlistId) || getActivePlaylist()
      : getActivePlaylist();
    if (!pl || index < 0 || index >= pl.tracks.length) return;

    if (!fromAutoAdvance) {
      state.autoSkipChain = 0;
      // Record negative reinforcement when user manually skips a Discover track within the first 20s
      const prevPlayingPl = getPlayingPlaylist();
      if (
        prevPlayingPl &&
        prevPlayingPl.isDiscover &&
        state.currentTrackIndex > 0 &&
        (prevPlayingPl.id !== pl.id || state.currentTrackIndex !== index) &&
        el.audio.src &&
        Number.isFinite(el.audio.currentTime) &&
        el.audio.currentTime > 1.5 &&
        el.audio.currentTime < 20
      ) {
        const skippedTrack = prevPlayingPl.tracks[state.currentTrackIndex];
        if (skippedTrack) {
          const skippedVid = extractYoutubeVideoId(skippedTrack.target);
          if (!skippedVid || !state.discoverLikedTrackIds.includes(skippedVid)) {
            const sig = `${skippedTrack.artist || ""}||${skippedTrack.title || ""}`;
            if (sig !== "||" && !state.discoverSkippedArtists.includes(sig)) {
              state.discoverSkippedArtists.push(sig);
              if (state.discoverSkippedArtists.length > 10) {
                state.discoverSkippedArtists.shift();
              }
              state.discoverPool = [];
            }
          }
        }
      }
    }

    const mySeq = ++state.playSeq;
    cancelPendingPrefetch();
    const track = pl.tracks[index];
    const isCurrentlyPlaying = !el.audio.paused && Boolean(el.audio.src);

    // Keep current track playing smoothly until the requested one is ready
    state.loadingPlaylistId = pl.id;
    state.loadingTrackIndex = index;
    renderTrackList();
    syncLoadingIndicators();
    setStatus(t("status.loading_track", { title: track.title }), "loading");

    if (!isCurrentlyPlaying) {
      updateMarquee(formatLcdTitle(track), track.title);
      el.seekSlider.value = "0";
      el.specKbps.textContent = track.bitrate ? String(track.bitrate) : "--";
      updateTimeDisplay(0);
    }

    try {
      const tPlayStart = performance.now();
      ensureAudioGraph();
      const cacheKey = `${track.source}:${track.target}`;
      const wasCached = state.streamCache.has(cacheKey);
      const prepared = await resolveStreamCached(track);
      const prepareMs = Math.round(performance.now() - tPlayStart);
      if (mySeq !== state.playSeq) return;

      if (prepared.title) track.title = prepared.title;
      if (prepared.artist) track.artist = prepared.artist;
      if (prepared.duration && !track.duration) track.duration = prepared.duration;
      if (prepared.bitrate) track.bitrate = prepared.bitrate;
      if (track.unavailable) track.unavailable = false;

      state.autoSkipChain = 0;
      state.loadingPlaylistId = null;
      state.loadingTrackIndex = -1;
      state.playingPlaylistId = pl.id;
      state.currentTrackIndex = index;
      if (state.shuffle) {
        syncShuffleOnPlay(pl, index, targetShufflePos);
      }
      state.lastTrackPlaylistId = pl.id;
      state.lastTrackId = track.id;
      scheduleSave();
      updateMarquee(formatLcdTitle(track), track.title);
      el.seekSlider.value = "0";
      el.specKbps.textContent = track.bitrate ? String(track.bitrate) : "--";
      renderPlaylistTabs();
      renderTrackList();
      scrollActiveTrackIntoView({ smooth: true });
      updateTimeDisplay(0);
      syncLoadingIndicators();

      const tAudioStart = performance.now();
      el.audio.src = prepared.stream_url;
      el.audio.volume = state.muted ? 0 : state.volume;
      try {
        await el.audio.play();
      } catch (playErr) {
        if (mySeq !== state.playSeq) return;
        const isAbort = playErr && playErr.name === "AbortError";
        if (isAbort || track.source !== "remote") {
          throw playErr;
        }
        // Stream URL returned 403/failed right at playback start (e.g. stale prefetch):
        // invalidate cache and do one clean re-resolve before surfacing an error.
        state.streamCache.delete(cacheKey);
        const fresh = await resolveStreamCached(track, true);
        if (mySeq !== state.playSeq) return;
        if (fresh.bitrate) {
          track.bitrate = fresh.bitrate;
          el.specKbps.textContent = String(fresh.bitrate);
        }
        el.audio.src = fresh.stream_url;
        el.audio.volume = state.muted ? 0 : state.volume;
        await el.audio.play();
      }
      if (mySeq !== state.playSeq) return;
      const audioStartMs = Math.round(performance.now() - tAudioStart);
      const totalPlayMs = Math.round(performance.now() - tPlayStart);

      logPerf(
        "ui.play_track",
        `source=${track.source} cached=${wasCached} prepare_ms=${prepareMs} audio_start_ms=${audioStartMs} total_ms=${totalPlayMs}`
      );
      setStatus(
        t("status.playing_detail", {
          idx: index + 1,
          total: pl.tracks.length,
          sec: (totalPlayMs / 1000).toFixed(1),
        }),
        "playing"
      );
      updateModeButtons();
      renderPlaylistTabs();
      updateMediaSession(track);
      tickSearchAutoClean();
      schedulePrefetchNext(index, mySeq, pl.id);
      if (pl.isDiscover) {
        maybeTopUpDiscover(pl, index);
      }
    } catch (err) {
      if (mySeq !== state.playSeq) return;
      state.loadingPlaylistId = null;
      state.loadingTrackIndex = -1;
      state.streamCache.delete(`${track.source}:${track.target}`);

      const rawErr = String(err || "");
      if (rawErr.startsWith("SOURCE_UNAVAILABLE::")) {
        track.unavailable = true;
        scheduleSave();
        renderTrackList();
        syncLoadingIndicators();
        setStatus(
          t("status.source_unavailable", { title: track.title }),
          isCurrentlyPlaying ? "playing" : "error"
        );
        updateModeButtons();

        // In continuous playback (auto-advance), skip removed YouTube track cleanly (capped to avoid infinite loop)
        if (fromAutoAdvance) {
          state.playingPlaylistId = pl.id;
          state.currentTrackIndex = index;
          if (state.shuffle) {
            syncShuffleOnPlay(pl, index, targetShufflePos);
          }
          const maxSkips = Math.min(5, Math.max(0, pl.tracks.length - 1));
          if (state.autoSkipChain < maxSkips) {
            state.autoSkipChain++;
            const nextTarget = pickNextTarget(1);
            if (nextTarget && nextTarget.index !== index) {
              setTimeout(() => {
                if (mySeq === state.playSeq) {
                  playTrackAt(nextTarget.index, nextTarget.playlistId, nextTarget.shufflePos, {
                    fromAutoAdvance: true,
                  });
                }
              }, 650);
            }
          }
        }
        return;
      }

      renderTrackList();
      syncLoadingIndicators();
      handleBackendPlaybackError(err, isCurrentlyPlaying);
      updateModeButtons();
    }
  }

  function stopPlayback() {
    state.playSeq++;
    cancelPendingPrefetch();
    state.playingPlaylistId = null;
    state.currentTrackIndex = -1;
    state.loadingPlaylistId = null;
    state.loadingTrackIndex = -1;
    clearShuffleQueue();
    el.audio.pause();
    el.audio.removeAttribute("src");
    el.audio.load();
    el.seekSlider.value = "0";
    el.specKbps.textContent = "--";
    renderPlaylistTabs();
    renderTrackList();
    updateTimeDisplay(0);
    syncLoadingIndicators();
    setStatus(t("status.stopped"), "");
    updateModeButtons();
    updateMediaSession(null);
  }

  function pickNextTarget(step = 1) {
    const pl = getPlayingPlaylist() || getActivePlaylist();
    if (!pl || pl.tracks.length === 0) return null;
    const isPlayingThis = pl.id === state.playingPlaylistId;
    const curIdx = isPlayingThis ? state.currentTrackIndex : -1;

    if (state.repeatMode === "one" && step === 1 && curIdx >= 0) {
      return { index: curIdx, playlistId: pl.id, shufflePos: state.shuffle ? state.shufflePos : null };
    }

    if (state.shuffle && ensureShuffleQueue(pl)) {
      if (step >= 0) {
        const nextPos = state.shufflePos + 1;
        if (nextPos < state.shuffleOrder.length) {
          return { index: state.shuffleOrder[nextPos], playlistId: pl.id, shufflePos: nextPos };
        }
        if (state.repeatMode === "all") {
          buildShuffleOrder(pl, -1, curIdx);
          if (state.shuffleOrder.length > 0) {
            return { index: state.shuffleOrder[0], playlistId: pl.id, shufflePos: 0 };
          }
        }
        return null;
      } else {
        const prevPos = state.shufflePos - 1;
        if (prevPos >= 0) {
          return { index: state.shuffleOrder[prevPos], playlistId: pl.id, shufflePos: prevPos };
        }
        if (state.repeatMode === "all" && state.shuffleOrder.length > 0) {
          const lastPos = state.shuffleOrder.length - 1;
          return { index: state.shuffleOrder[lastPos], playlistId: pl.id, shufflePos: lastPos };
        }
        return state.shuffleOrder.length > 0
          ? { index: state.shuffleOrder[0], playlistId: pl.id, shufflePos: 0 }
          : null;
      }
    }

    const next = curIdx + step;
    if (next >= pl.tracks.length) {
      return state.repeatMode === "all" ? { index: 0, playlistId: pl.id, shufflePos: null } : null;
    }
    if (next < 0) {
      return state.repeatMode === "all"
        ? { index: pl.tracks.length - 1, playlistId: pl.id, shufflePos: null }
        : { index: 0, playlistId: pl.id, shufflePos: null };
    }
    return { index: next, playlistId: pl.id, shufflePos: null };
  }

  function removeTrack(idx) {
    const pl = getActivePlaylist();
    if (idx < 0 || idx >= pl.tracks.length) return;
    pl.tracks.splice(idx, 1);

    if (state.shuffle && state.shufflePlaylistId === pl.id) {
      const removedPos = state.shuffleOrder.indexOf(idx);
      if (removedPos !== -1) {
        state.shuffleOrder.splice(removedPos, 1);
        if (removedPos <= state.shufflePos) {
          state.shufflePos--;
        }
      }
      state.shuffleOrder = state.shuffleOrder.map((i) => (i > idx ? i - 1 : i));
    }

    if (pl.id === state.loadingPlaylistId) {
      if (idx === state.loadingTrackIndex) {
        state.loadingPlaylistId = null;
        state.loadingTrackIndex = -1;
        state.playSeq++;
      } else if (idx < state.loadingTrackIndex) {
        state.loadingTrackIndex--;
      }
    }

    if (pl.id === state.playingPlaylistId) {
      if (idx === state.currentTrackIndex) {
        stopPlayback();
      } else if (idx < state.currentTrackIndex) {
        state.currentTrackIndex--;
      }
    }

    renderTrackList();
    syncLoadingIndicators();
    scheduleSave();
  }

  // Skins
  async function loadSkin(skinId) {
    if (!invoke) return;
    try {
      const css = await invoke("load_skin", { skinId });
      el.skinStyle.textContent = css;
      state.activeSkin = skinId;
      el.skinSelect.value = skinId;
      requestAnimationFrame(() => {
        refreshVisPalette();
        drawEqCurve();
      });
      scheduleSave();
    } catch (err) {
      setStatus(t("status.skin_error", { err: String(err) }), "error");
    }
  }

  async function refreshSkinsDropdown() {
    if (!invoke) return [];
    const skins = await invoke("list_skins");
    el.skinSelect.textContent = "";
    for (const s of skins) {
      const opt = document.createElement("option");
      opt.value = s.id;
      opt.textContent = s.label;
      el.skinSelect.appendChild(opt);
    }
    if (skins.some((s) => s.id === state.activeSkin)) {
      el.skinSelect.value = state.activeSkin;
    }
    return skins;
  }

  async function initSkins() {
    if (!invoke) return;
    try {
      const skins = await refreshSkinsDropdown();
      if (skins.length > 0) {
        const chosen = skins.some((s) => s.id === state.activeSkin)
          ? state.activeSkin
          : skins[0].id;
        await loadSkin(chosen);
      }
    } catch (err) {
      setStatus(t("status.skins_load_error", { err: String(err) }), "error");
    }
  }

  // Proportional UI Scale (default 110%, never shrinks below DEFAULT_UI_SCALE)
  async function applyUiScale(nextScale, notify = true) {
    const clamped = Math.round(Math.max(DEFAULT_UI_SCALE, Math.min(MAX_UI_SCALE, nextScale)) * 100) / 100;
    const prev = state.uiScale;
    const hitFloor = nextScale < DEFAULT_UI_SCALE - 0.001 && Math.abs(prev - DEFAULT_UI_SCALE) < 0.001;

    if (hitFloor) {
      if (notify) setStatus(t("status.scale_min", { pct: Math.round(DEFAULT_UI_SCALE * 100) }));
      return;
    }

    if (invoke) {
      try {
        const applied = await invoke("set_ui_scale", {
          oldScale: prev,
          newScale: clamped,
          isMini: state.isMiniMode,
          isShaded: state.isShaded,
        });
        state.uiScale = typeof applied === "number" ? applied : clamped;
      } catch (_) {
        state.uiScale = clamped;
      }
    } else {
      state.uiScale = clamped;
    }

    if (state.isShaded && !state.isMiniMode) {
      fitCompactWindowHeight();
    }
    if (notify) {
      setStatus(t("status.scale_changed", { pct: Math.round(state.uiScale * 100) }));
      scheduleSave();
    }
  }

  // Exact compact height when playlist is hidden (eliminates dead space at bottom)
  function fitCompactWindowHeight() {
    if (!state.isShaded || state.isMiniMode || !invoke) return;
    requestAnimationFrame(() => {
      const eqH = el.eqPanel.classList.contains("hidden") ? 0 : el.eqPanel.offsetHeight;
      const exactCssH = el.mainModule.offsetHeight + eqH + el.statusbar.offsetHeight + 2;
      const logicalH = Math.round(Math.max(180, exactCssH) * state.uiScale);
      invoke("set_window_logical_height", {
        height: logicalH,
        uiScale: state.uiScale,
        isShaded: true,
      }).catch(() => {});
    });
  }

  // PL button: toggle playlist drawer cleanly with exact window fit
  async function togglePlaylistShade() {
    if (state.isMiniMode) return;
    state.isShaded = !state.isShaded;
    if (state.isShaded) closeSearchPanel();
    el.playlistSection.classList.toggle("shaded", state.isShaded);
    el.btnPl.classList.toggle("active", !state.isShaded);
    if (!invoke) return;
    try {
      if (state.isShaded) {
        if (currentWindow) {
          const size = await currentWindow.innerSize();
          const factor = window.devicePixelRatio || 1;
          state.expandedHeight = Math.max(380, Math.round(size.height / factor));
        }
        fitCompactWindowHeight();
      } else {
        await invoke("set_window_logical_height", {
          height: Math.round(state.expandedHeight * state.uiScale),
          uiScale: state.uiScale,
          isShaded: false,
        });
      }
    } catch (_) {}
  }

  // Mini-Pill Capsule Mode (272x52 base scaled proportionally by uiScale, always-on-top & restores previous position or centers)
  async function toggleMiniMode(forceMini = null) {
    const enterMini = forceMini !== null ? forceMini : !state.isMiniMode;
    if (enterMini === state.isMiniMode) return;

    if (enterMini) {
      closeSearchPanel();
      state.isMiniMode = true;
      el.app.classList.add("hidden");
      el.miniPlayer.classList.remove("hidden");
      if (invoke) {
        try {
          state.normalWindowSnapshot = await invoke("enter_mini_window", {
            wasPinned: state.isPinned,
            uiScale: state.uiScale,
            savedMiniPos: state.miniWindowPos,
          });
        } catch (_) {}
      }
      const pl = getPlayingPlaylist();
      const active = pl && state.currentTrackIndex >= 0 ? pl.tracks[state.currentTrackIndex] : null;
      updateMarquee(formatLcdTitle(active), active ? active.title : "WenVox");
      updateTimeDisplay();
      syncMiniPlayButton();
      wakeVisualizer();
    } else {
      state.isMiniMode = false;
      el.miniPlayer.classList.add("hidden");
      el.app.classList.remove("hidden");
      if (invoke) {
        try {
          const lastMiniPos = await invoke("exit_mini_window", {
            snapshot: state.normalWindowSnapshot,
            uiScale: state.uiScale,
          });
          if (Array.isArray(lastMiniPos) && lastMiniPos.length === 2) {
            state.miniWindowPos = lastMiniPos;
            scheduleSave();
          }
        } catch (_) {}
      }
      if (state.isShaded) fitCompactWindowHeight();
      const pl = getPlayingPlaylist();
      const active = pl && state.currentTrackIndex >= 0 ? pl.tracks[state.currentTrackIndex] : null;
      updateMarquee(formatLcdTitle(active), active ? active.title : "WenVox");
      wakeVisualizer();
    }
  }

  // Jump to File (Winamp J action — not a persistent switch)
  function getMatchingTrackIndices(rawQuery) {
    const q = (rawQuery || "").trim().toLowerCase();
    const pl = getActivePlaylist();
    if (!q || !pl) return [];
    const matches = [];
    pl.tracks.forEach((track, idx) => {
      if (
        (track.title || "").toLowerCase().includes(q) ||
        (track.artist || "").toLowerCase().includes(q)
      ) {
        matches.push(idx);
      }
    });
    return matches;
  }

  function jumpToTrack(idx) {
    const pl = getActivePlaylist();
    if (!pl || idx < 0 || idx >= pl.tracks.length) return;
    el.filterBar.classList.add("hidden");
    state.filterQuery = "";
    el.filterInput.value = "";
    renderTrackList();
    // Scroll directly to the jumped track's true position in the full playlist
    requestAnimationFrame(() => {
      const row = el.trackList?.querySelector(`.track-item[data-index="${idx}"]`);
      if (row) {
        row.scrollIntoView({ block: "center", behavior: "smooth" });
        row.classList.add("track-landed");
        setTimeout(() => row.classList.remove("track-landed"), 360);
      }
    });
    // Preserves active shuffle cycle, visited marks, and upcoming randomized order
    playTrackAt(idx, pl.id);
  }

  function toggleFilterBar(forceOpen = null) {
    const willOpen = forceOpen !== null ? forceOpen : el.filterBar.classList.contains("hidden");
    el.filterBar.classList.toggle("hidden", !willOpen);
    if (willOpen) {
      el.filterInput.focus();
      el.filterInput.select();
    } else {
      state.filterQuery = "";
      el.filterInput.value = "";
      renderTrackList();
    }
  }

  // Inline Playlist Rename (directly inside the active cassette tab)
  function startRenamePlaylist(targetId = null) {
    closePlaylistPicker();
    const pl = targetId
      ? state.playlists.find((p) => p.id === targetId) || getActivePlaylist()
      : getActivePlaylist();
    if (!pl || pl.isDiscover || pl.id === DISCOVER_PLAYLIST_ID) return;
    state.lastNormalPlaylistId = pl.id;
    state.activePlaylistId = pl.id;
    state.renamingPlaylistId = pl.id;
    renderPlaylistTabs();
  }

  function finishRenamePlaylist(save, rawValue = null) {
    if (!state.renamingPlaylistId) return;
    const targetId = state.renamingPlaylistId;
    state.renamingPlaylistId = null;
    if (save) {
      const inputVal =
        rawValue !== null
          ? rawValue
          : el.playlistTabs?.querySelector(".pl-tab-rename-input")?.value || "";
      const nextName = inputVal.trim();
      if (nextName) {
        const pl = state.playlists.find((p) => p.id === targetId);
        if (pl) {
          pl.name = nextName;
          scheduleSave();
        }
      }
    }
    renderPlaylistTabs();
  }

  // URL submission helper (deduplicates before fetch for single videos + after fetch for playlists)
  async function submitUrl(raw) {
    const trimmed = raw.trim();
    if (!trimmed || !invoke || state.isAddingUrl) return;

    const currentPl = getActivePlaylist();

    // Fast zero-network duplicate check for single-track URLs
    if (!isYoutubePlaylistUrl(trimmed)) {
      const incomingKey = canonicalTrackKey("remote", trimmed);
      const existingIdx = currentPl.tracks.findIndex(
        (tr) => canonicalTrackKey(tr.source, tr.target) === incomingKey
      );
      if (existingIdx >= 0) {
        const existingTrack = currentPl.tracks[existingIdx];
        el.urlInput.value = "";
        const row = el.trackList?.querySelector(`.track-item[data-index="${existingIdx}"]`);
        if (row) {
          row.scrollIntoView({ block: "nearest" });
          row.classList.add("track-landed");
          setTimeout(() => row.classList.remove("track-landed"), 340);
        }
        setStatus(t("status.dup_skipped"), !el.audio.paused && el.audio.src ? "playing" : "");
        await showInfoModal({
          title: t("dup.title"),
          message: t("dup.single_msg", { title: existingTrack.title }),
          okLabel: t("dup.ok"),
        });
        return;
      }
    }

    ensureAudioGraph();
    state.isAddingUrl = true;
    syncLoadingIndicators();
    setStatus(t("status.loading_url"), "loading");

    try {
      const tUrl = performance.now();
      const result = await invoke("resolve_playlist", { url: trimmed });
      const urlMs = Math.round(performance.now() - tUrl);
      const pl = getActivePlaylist();
      const existingKeys = new Set(pl.tracks.map((tr) => canonicalTrackKey(tr.source, tr.target)));

      const freshTracks = [];
      let skippedDupes = 0;
      for (const tr of result.tracks) {
        const key = canonicalTrackKey(tr.source, tr.target);
        if (existingKeys.has(key)) {
          skippedDupes++;
          continue;
        }
        existingKeys.add(key);
        freshTracks.push(tr);
      }

      el.urlInput.value = "";

      if (freshTracks.length === 0) {
        const isPlayingNow = !el.audio.paused && Boolean(el.audio.src);
        setStatus(t("status.dup_skipped"), isPlayingNow ? "playing" : "");
        const msg =
          result.tracks.length === 1
            ? t("dup.single_msg", { title: result.tracks[0].title })
            : t("dup.all_msg", { count: result.tracks.length });
        await showInfoModal({
          title: t("dup.title"),
          message: msg,
          okLabel: t("dup.ok"),
        });
        return;
      }

      const wasEmpty = pl.tracks.length === 0;
      const isIdle = wasEmpty || el.audio.paused || !el.audio.src;
      const startIndex = pl.tracks.length;

      if (result.pre_resolved && freshTracks.length === 1 && result.tracks.length === 1) {
        const single = freshTracks[0];
        if (result.pre_resolved.bitrate) single.bitrate = result.pre_resolved.bitrate;
        state.streamCache.set(`${single.source}:${single.target}`, {
          prepared: result.pre_resolved,
          ts: Date.now(),
        });
      }

      pl.tracks.push(...freshTracks);
      touchPlaylistAdded(pl);
      insertIntoShufflePending(pl, startIndex, freshTracks.length);
      renderTrackList();
      scheduleSave();

      logPerf(
        "ui.add_url",
        `tracks=${freshTracks.length} skipped_dupes=${skippedDupes} pre_resolved=${Boolean(result.pre_resolved)} total_ms=${urlMs}`
      );
      setStatus(
        t("status.added_urls", { count: freshTracks.length, sec: (urlMs / 1000).toFixed(1) }),
        isIdle ? "" : "playing"
      );
      if (isIdle && freshTracks.length > 0) {
        playTrackAt(startIndex, pl.id);
      } else if (
        freshTracks.length > 0 &&
        freshTracks[0].source === "remote" &&
        !result.pre_resolved
      ) {
        resolveStreamCached(freshTracks[0], false).catch(() => {});
      }

      if (skippedDupes > 0) {
        await showInfoModal({
          title: t("dup.title"),
          message: t("dup.partial_msg", { added: freshTracks.length, skipped: skippedDupes }),
          okLabel: t("dup.ok"),
        });
      }
    } catch (err) {
      const isPlayingNow = !el.audio.paused && Boolean(el.audio.src);
      handleBackendPlaybackError(err, isPlayingNow);
    } finally {
      state.isAddingUrl = false;
      syncLoadingIndicators();
    }
  }

  // Event Listeners
  el.btnPlay.addEventListener("click", () => {
    if (!el.audio.src) {
      const playingPl = getPlayingPlaylist();
      if (
        playingPl &&
        state.currentTrackIndex >= 0 &&
        state.currentTrackIndex < playingPl.tracks.length
      ) {
        playTrackAt(state.currentTrackIndex, playingPl.id);
        return;
      }
      const activePl = getActivePlaylist();
      if (activePl.tracks.length === 0) return;
      playTrackAt(0, activePl.id);
      return;
    }
    ensureAudioGraph();
    if (el.audio.paused) {
      el.audio.play().catch(() => {});
    } else {
      el.audio.currentTime = 0;
    }
  });

  el.btnPause.addEventListener("click", () => {
    if (!el.audio.src) return;
    ensureAudioGraph();
    if (el.audio.paused) {
      el.audio.play().catch(() => {});
    } else {
      el.audio.pause();
    }
  });

  el.btnStop.addEventListener("click", stopPlayback);

  el.btnNext.addEventListener("click", () => {
    const target = pickNextTarget(1);
    if (target) playTrackAt(target.index, target.playlistId, target.shufflePos);
  });

  el.btnPrev.addEventListener("click", () => {
    if (el.audio.currentTime > 3) {
      el.audio.currentTime = 0;
      return;
    }
    const target = pickNextTarget(-1);
    if (target) playTrackAt(target.index, target.playlistId, target.shufflePos);
  });

  el.btnShuffle.addEventListener("click", () => {
    if (getActivePlaylist()?.isDiscover) return;
    state.shuffle = !state.shuffle;
    const pl = getPlayingPlaylist() || getActivePlaylist();
    if (state.shuffle && pl && !pl.isDiscover) {
      const anchor =
        pl.id === state.playingPlaylistId &&
        state.currentTrackIndex >= 0 &&
        state.currentTrackIndex < pl.tracks.length
          ? state.currentTrackIndex
          : -1;
      buildShuffleOrder(pl, anchor);
    } else {
      clearShuffleQueue();
    }
    updateModeButtons();
    updateTimeDisplay();
    if (!el.audio.paused && el.audio.src && state.currentTrackIndex >= 0) {
      schedulePrefetchNext(state.currentTrackIndex, state.playSeq, state.playingPlaylistId);
    }
    scheduleSave();
  });

  el.btnRepeat.addEventListener("click", () => {
    const order = ["none", "all", "one"];
    const next = (order.indexOf(state.repeatMode) + 1) % order.length;
    state.repeatMode = order[next];
    updateModeButtons();
    scheduleSave();
  });

  function toggleEqPanel() {
    el.eqPanel.classList.toggle("hidden");
    const open = !el.eqPanel.classList.contains("hidden");
    el.btnEq.classList.toggle("active", open);
    if (open) {
      requestAnimationFrame(drawEqCurve);
    }
    if (state.isShaded) {
      fitCompactWindowHeight();
    }
  }

  el.btnEq.addEventListener("click", toggleEqPanel);
  el.btnEqClose.addEventListener("click", toggleEqPanel);

  el.btnEqOn.addEventListener("click", () => {
    state.eqEnabled = !state.eqEnabled;
    syncEqUI();
    setStatus(state.eqEnabled ? t("status.eq_on") : t("status.eq_off"));
    scheduleSave();
  });

  el.btnEqAuto.addEventListener("click", () => {
    state.eqLimiter = !state.eqLimiter;
    syncEqUI();
    setStatus(state.eqLimiter ? t("status.limiter_on") : t("status.limiter_off"));
    scheduleSave();
  });

  el.eqPresetSelect.addEventListener("change", () => {
    const chosen = el.eqPresetSelect.value;
    if (chosen !== "custom") {
      applyPreset(chosen);
    }
  });

  el.btnPl.addEventListener("click", togglePlaylistShade);
  el.btnMini.addEventListener("click", () => toggleMiniMode(true));
  el.miniBtnExpand.addEventListener("click", () => toggleMiniMode(false));
  el.miniLcd.addEventListener("dblclick", () => toggleMiniMode(false));
  el.miniBtnPrev.addEventListener("click", () => el.btnPrev.click());
  el.miniBtnNext.addEventListener("click", () => el.btnNext.click());
  el.miniBtnPlay.addEventListener("click", () => {
    if (!el.audio.src || el.audio.paused) {
      el.btnPlay.click();
    } else {
      el.btnPause.click();
    }
  });
  // Reliable whole-capsule dragging in Mini-Pill mode (no dead zones on LCD, mini-EQ, clock, or gaps)
  let miniDrag = null;
  let suppressMiniTimeClick = false;

  el.miniPlayer.addEventListener("pointerdown", (ev) => {
    if (!state.isMiniMode || ev.button !== 0) return;
    if (ev.target.closest("button")) return;
    miniDrag = { x: ev.clientX, y: ev.clientY, started: false };
  });

  window.addEventListener("pointermove", (ev) => {
    if (!miniDrag || miniDrag.started) return;
    if ((ev.buttons & 1) === 0) {
      miniDrag = null;
      return;
    }
    const dx = ev.clientX - miniDrag.x;
    const dy = ev.clientY - miniDrag.y;
    if (Math.hypot(dx, dy) >= 3) {
      miniDrag.started = true;
      suppressMiniTimeClick = true;
      setTimeout(() => {
        suppressMiniTimeClick = false;
      }, 220);
      currentWindow?.startDragging().catch(() => {});
    }
  });

  window.addEventListener("pointerup", () => {
    miniDrag = null;
  });
  window.addEventListener("pointercancel", () => {
    miniDrag = null;
  });
  window.addEventListener("blur", () => {
    miniDrag = null;
  });

  el.miniTime.addEventListener("click", (ev) => {
    ev.stopPropagation();
    if (suppressMiniTimeClick) return;
    el.timeElapsed.click();
  });

  el.btnEqReset.addEventListener("click", resetEq);

  // Volume wheel helper (works on main deck & Walkman Mini-Bar with instant HUD feedback)
  let miniVolFlashTimer = null;

  function adjustVolumeBy(delta) {
    const next = Math.max(0, Math.min(1, Math.round((state.volume + delta) * 100) / 100));
    state.volume = next;
    state.muted = next === 0;
    el.volSlider.value = String(Math.round(state.volume * 100));
    el.audio.volume = state.muted ? 0 : state.volume;
    updateModeButtons();
    const pct = Math.round(state.volume * 100);
    setStatus(t("status.vol_pct", { pct }));
    if (state.isMiniMode && el.miniTime) {
      el.miniTime.textContent = `VOL ${pct}%`;
      clearTimeout(miniVolFlashTimer);
      miniVolFlashTimer = setTimeout(() => {
        miniVolFlashTimer = null;
        updateTimeDisplay();
      }, 1100);
    }
    scheduleSave();
  }

  function handleVolumeWheel(ev) {
    if (ev.ctrlKey || ev.metaKey) return;
    ev.preventDefault();
    const dir = ev.deltaY < 0 ? 1 : -1;
    adjustVolumeBy(dir * 0.05);
  }

  if (el.deck) {
    el.deck.addEventListener("wheel", handleVolumeWheel, { passive: false });
  }
  if (el.miniPlayer) {
    el.miniPlayer.addEventListener("wheel", handleVolumeWheel, { passive: false });
  }

  el.volSlider.addEventListener("input", () => {
    state.volume = Number(el.volSlider.value) / 100;
    state.muted = false;
    el.audio.volume = state.volume;
    updateModeButtons();
    setStatus(t("status.vol_pct", { pct: Math.round(state.volume * 100) }));
    scheduleSave();
  });

  el.btnMute.addEventListener("click", () => {
    state.muted = !state.muted;
    el.audio.volume = state.muted ? 0 : state.volume;
    updateModeButtons();
  });

  function syncBalanceVisual() {
    if (!el.balGroup) return;
    const clamped = Math.max(-1, Math.min(1, state.balance));
    const ratio = (clamped + 1) / 2;
    el.balGroup.style.setProperty("--bal-ratio", String(ratio));
  }

  el.balSlider.addEventListener("input", () => {
    let raw = Number(el.balSlider.value);
    // Gentle magnetic detent at center (0) like classic hardware mixers / Winamp
    if (Math.abs(raw) <= 6) {
      raw = 0;
      el.balSlider.value = "0";
    }
    state.balance = raw / 100;
    syncBalanceVisual();
    if (panner) panner.pan.value = state.balance;
    const pct = Math.round(Math.abs(raw));
    setStatus(
      raw === 0
        ? t("status.bal_center")
        : raw < 0
          ? t("status.bal_left", { pct })
          : t("status.bal_right", { pct })
    );
    scheduleSave();
  });

  el.balSlider.addEventListener("dblclick", () => {
    state.balance = 0;
    el.balSlider.value = "0";
    syncBalanceVisual();
    if (panner) panner.pan.value = 0;
    setStatus(t("status.bal_center"));
    scheduleSave();
  });

  el.seekSlider.addEventListener("pointerdown", () => {
    state.isSeeking = true;
  });

  el.seekSlider.addEventListener("input", () => {
    if (Number.isFinite(el.audio.duration) && el.audio.duration > 0) {
      const target = (Number(el.seekSlider.value) / 1000) * el.audio.duration;
      updateTimeDisplay(target);
    }
  });

  el.seekSlider.addEventListener("change", () => {
    if (Number.isFinite(el.audio.duration) && el.audio.duration > 0) {
      el.audio.currentTime = (Number(el.seekSlider.value) / 1000) * el.audio.duration;
      updateTimeDisplay(el.audio.currentTime);
    }
    state.isSeeking = false;
  });

  el.timeElapsed.addEventListener("click", () => {
    const order = ["elapsed", "remaining", "playlist_remaining"];
    const next = (order.indexOf(state.timeDisplayMode) + 1) % order.length;
    state.timeDisplayMode = order[next];
    updateTimeDisplay();
    const labels = {
      elapsed: t("status.clock_elapsed"),
      remaining: t("status.clock_remaining"),
      playlist_remaining: t("status.clock_playlist"),
    };
    setStatus(labels[state.timeDisplayMode]);
  });

  el.canvas.addEventListener("click", () => {
    const modes = ["bars", "wave", "off"];
    state.visMode = modes[(modes.indexOf(state.visMode) + 1) % modes.length];
    wakeVisualizer();
  });

  // Audio events
  el.audio.addEventListener("play", () => {
    setStatus(t("status.playing"), "playing");
    updateModeButtons();
    renderPlaylistTabs();
    wakeVisualizer();
    const pl = getPlayingPlaylist();
    updateMediaSession(pl ? pl.tracks[state.currentTrackIndex] : null);
  });

  el.audio.addEventListener("pause", () => {
    const isLoadingNext = state.loadingTrackIndex >= 0 && state.loadingPlaylistId !== null;
    if (el.audio.src && !(el.audio.ended && isLoadingNext)) {
      setStatus(t("status.paused"), "");
    }
    updateModeButtons();
    renderPlaylistTabs();
    wakeVisualizer();
    const pl = getPlayingPlaylist();
    updateMediaSession(pl ? pl.tracks[state.currentTrackIndex] : null);
  });

  el.audio.addEventListener("timeupdate", () => {
    if (!state.isSeeking && Number.isFinite(el.audio.duration) && el.audio.duration > 0) {
      const ratio = el.audio.currentTime / el.audio.duration;
      el.seekSlider.value = String(Math.round(ratio * 1000));
      updateTimeDisplay(el.audio.currentTime);
    }
  });

  el.audio.addEventListener("loadedmetadata", () => {
    const pl = getPlayingPlaylist();
    const active = pl && state.currentTrackIndex >= 0 ? pl.tracks[state.currentTrackIndex] : null;
    if (Number.isFinite(el.audio.duration) && el.audio.duration > 0) {
      const metaDur =
        active && Number.isFinite(active.duration) && active.duration > 0
          ? active.duration.toFixed(1)
          : "-";
      logPerf(
        "ui.audio_meta",
        `audio_dur=${el.audio.duration.toFixed(2)} meta_dur=${metaDur}`
      );
    }
    if (active && Number.isFinite(el.audio.duration) && el.audio.duration > 0 && !active.duration) {
      active.duration = el.audio.duration;
      renderTrackList();
    } else {
      updateTimeDisplay();
    }
    if (active) {
      updateMediaSession(active);
    }
  });

  el.audio.addEventListener("seeked", () => {
    const pl = getPlayingPlaylist();
    const active = pl && state.currentTrackIndex >= 0 ? pl.tracks[state.currentTrackIndex] : null;
    if (active) {
      updateMediaSession(active);
    }
  });

  el.audio.addEventListener("ended", () => {
    // If another track is already loading (e.g. user clicked a song right before the current one ended),
    // never let auto-advance hijack `state.playSeq` and override the user's selection.
    if (state.loadingTrackIndex >= 0 && state.loadingPlaylistId !== null) {
      return;
    }
    const target = pickNextTarget(1);
    if (target) {
      playTrackAt(target.index, target.playlistId, target.shufflePos, { fromAutoAdvance: true });
    } else {
      setStatus(t("status.ended"), "");
      updateModeButtons();
      renderPlaylistTabs();
    }
  });

  el.audio.addEventListener("error", () => {
    if (el.audio.src) {
      const code = el.audio.error ? el.audio.error.code : 0;
      logPerf("ui.audio_error", `code=${code}`);
      setStatus(t("status.audio_error", { code }), "error");
      updateModeButtons();
    }
  });

  // Unified URL vs Search detection + Decoupled Search UI Controller
  function looksLikeUrl(raw) {
    const s = (raw || "").trim();
    if (!s || /\s/.test(s)) return false;
    if (/^https?:\/\//i.test(s)) return true;
    if (/^www\.[a-z0-9-]+(?:\.[a-z0-9-]+)+/i.test(s)) return true;
    if (/^(?:(?:m|music|www)\.)?(?:youtube\.com|youtu\.be)\//i.test(s)) return true;
    if (
      /^[a-z0-9-]+(?:\.[a-z0-9-]+)*\.(?:com|org|net|io|tv|fm|me|be|co|es|uk|de|fr|it|pt|br|mx|ar|jp|music|audio|stream|live|app|dev|xyz|gg|ly|to|cc)(?:\/[^\s]*)?$/i.test(
        s
      )
    ) {
      return true;
    }
    return false;
  }

  function normalizeUrlInput(raw) {
    const s = (raw || "").trim();
    if (/^https?:\/\//i.test(s)) return s;
    return `https://${s}`;
  }

  // Pluggable search provider boundary (logic injected independently of the UI shell).
  // Expected resolved shape: { status: "ok" | "unconfigured", items: Array<TrackLike>, message?: string }
  let activeSearchProvider = async (_query) => ({
    status: "unconfigured",
    items: [],
  });

  function setSearchProvider(fn) {
    if (typeof fn === "function") {
      activeSearchProvider = fn;
    }
  }

  function normalizeSearchKeyLocal(raw) {
    return (raw || "").trim().replace(/\s+/g, " ").toLowerCase();
  }

  function minimizeSearchPanel() {
    if (!el.searchPanel) return;
    const wasSearching = state.isSearching;
    state.searchOpen = false;
    if (wasSearching) {
      state.searchSeq++;
      state.isSearching = false;
      syncLoadingIndicators();
      if (invoke) {
        invoke("cancel_search").catch(() => {});
      }
    }
    el.searchPanel.classList.add("hidden");
    el.searchPanel.setAttribute("aria-hidden", "true");
    if (el.searchBackdrop) {
      el.searchBackdrop.classList.add("hidden");
    }
  }

  const SEARCH_IDLE_CLEAN_TRACKS = 2;

  function tickSearchAutoClean() {
    if (!el.urlInput) return;
    const hasSearchContent = el.urlInput.value.trim() !== "" || state.searchResults.length > 0;
    if (!hasSearchContent) {
      state.searchIdleTrackChanges = 0;
      return;
    }
    if (state.searchOpen || document.activeElement === el.urlInput) {
      state.searchIdleTrackChanges = 0;
      return;
    }
    state.searchIdleTrackChanges++;
    if (state.searchIdleTrackChanges >= SEARCH_IDLE_CLEAN_TRACKS) {
      clearSearchState();
      el.urlInput.value = "";
    }
  }

  const MAX_SEARCH_HISTORY = 60;

  function recordSearchHistory(rawQuery) {
    const clean = (rawQuery || "").trim().replace(/\s+/g, " ").slice(0, 120);
    if (clean.length < 2 || looksLikeUrl(clean)) return;
    const lower = clean.toLowerCase();
    state.searchHistory = [
      clean,
      ...state.searchHistory.filter((item) => item.toLowerCase() !== lower),
    ].slice(0, MAX_SEARCH_HISTORY);
    scheduleSave();
  }

  function clearSearchGhost() {
    state.ghostCandidates = [];
    state.ghostIdx = 0;
    if (el.urlGhostTyped) el.urlGhostTyped.textContent = "";
    if (el.urlGhostSuffix) el.urlGhostSuffix.textContent = "";
  }

  function renderCurrentGhost() {
    if (!el.urlGhostTyped || !el.urlGhostSuffix || !el.urlInput) return;
    const val = el.urlInput.value;
    const suffix = state.ghostCandidates[state.ghostIdx] || "";
    if (!suffix) {
      el.urlGhostTyped.textContent = "";
      el.urlGhostSuffix.textContent = "";
      return;
    }
    el.urlGhostTyped.textContent = val;
    el.urlGhostSuffix.textContent = suffix;
    if (el.urlGhost) {
      el.urlGhost.scrollLeft = el.urlInput.scrollLeft;
    }
  }

  // Word-by-word terminal-style completion from local search history (never completes whole query at once)
  function computeWordGhostCandidates(rawVal) {
    if (!rawVal || rawVal.trim().length < 2 || looksLikeUrl(rawVal)) return [];
    if (
      document.activeElement !== el.urlInput ||
      el.urlInput.selectionStart !== rawVal.length ||
      el.urlInput.selectionEnd !== rawVal.length
    ) {
      return [];
    }
    if (state.searchHistory.length === 0) return [];

    const endsWithSpace = /\s$/.test(rawVal);
    const normPrefix = rawVal.replace(/\s+/g, " ");
    const lowerPrefix = normPrefix.toLowerCase();
    const candidates = [];
    const seen = new Set();

    const pushCandidate = (suffix) => {
      if (!suffix) return;
      const key = suffix.toLowerCase();
      if (seen.has(key)) return;
      seen.add(key);
      candidates.push(suffix);
    };

    if (endsWithSpace) {
      // Suggest ONLY the next single word from matching history phrases
      for (const entry of state.searchHistory) {
        const normEntry = entry.replace(/\s+/g, " ").trim();
        if (!normEntry.toLowerCase().startsWith(lowerPrefix)) continue;
        const rest = normEntry.slice(lowerPrefix.length).trim();
        if (!rest) continue;
        const nextWord = rest.split(/\s+/)[0];
        if (nextWord) pushCandidate(nextWord);
        if (candidates.length >= 8) break;
      }
      return candidates;
    }

    const match = rawVal.match(/^(.*?)(\S+)$/);
    if (!match) return [];
    const curWord = match[2];
    const curLower = curWord.toLowerCase();

    // Priority 1: Phrase prefix match in history — complete ONLY the current word
    for (const entry of state.searchHistory) {
      const normEntry = entry.replace(/\s+/g, " ").trim();
      if (!normEntry.toLowerCase().startsWith(lowerPrefix)) continue;
      const tail = normEntry.slice(lowerPrefix.length);
      if (!tail || /^\s/.test(tail)) continue;
      const wordRemainder = tail.split(/\s+/)[0];
      if (wordRemainder) pushCandidate(wordRemainder);
      if (candidates.length >= 8) break;
    }

    // Priority 2: Individual vocabulary words from history (when current word has >= 2 chars)
    if (curLower.length >= 2 && candidates.length < 8) {
      for (const entry of state.searchHistory) {
        const words = entry.split(/\s+/);
        for (const w of words) {
          if (w.length > curWord.length && w.toLowerCase().startsWith(curLower)) {
            pushCandidate(w.slice(curWord.length));
            if (candidates.length >= 8) break;
          }
        }
        if (candidates.length >= 8) break;
      }
    }

    return candidates;
  }

  function updateSearchGhost() {
    if (!el.urlInput) return;
    const next = computeWordGhostCandidates(el.urlInput.value);
    state.ghostCandidates = next;
    state.ghostIdx = 0;
    renderCurrentGhost();
  }

  function acceptSearchGhostWord() {
    if (!el.urlInput || state.ghostCandidates.length === 0) return false;
    const suffix = state.ghostCandidates[state.ghostIdx];
    if (!suffix) return false;
    el.urlInput.value += suffix;
    const end = el.urlInput.value.length;
    el.urlInput.setSelectionRange(end, end);
    state.searchIdleTrackChanges = 0;
    updateSearchGhost();
    return true;
  }

  function clearSearchState() {
    minimizeSearchPanel();
    clearSearchGhost();
    state.searchQuery = "";
    state.searchResults = [];
    state.searchIdleTrackChanges = 0;
    if (el.searchResultsList) {
      el.searchResultsList.textContent = "";
      el.searchResultsList.classList.add("hidden");
    }
    if (el.searchPanelEmpty) {
      el.searchPanelEmpty.textContent = "";
      el.searchPanelEmpty.classList.add("hidden");
    }
  }

  function closeSearchPanel() {
    minimizeSearchPanel();
  }

  function openSearchPanel(titleText) {
    if (!el.searchPanel) return;
    state.searchOpen = true;
    state.searchIdleTrackChanges = 0;
    el.searchPanelTitle.textContent = titleText;
    if (el.searchBackdrop) {
      el.searchBackdrop.classList.remove("hidden");
    }
    el.searchPanel.classList.remove("hidden");
    el.searchPanel.setAttribute("aria-hidden", "false");
  }

  function isTrackInSavedPlaylists(item) {
    if (!item || !item.target) return false;
    const key = canonicalTrackKey(item.source || "remote", item.target);
    return getNormalPlaylists().some((pl) =>
      pl.tracks.some((tr) => canonicalTrackKey(tr.source, tr.target) === key)
    );
  }

  function syncSearchPanelButtons() {
    if (!el.searchResultsList) return;
    const buttons = el.searchResultsList.querySelectorAll(".search-add-btn");
    buttons.forEach((btn, idx) => {
      const item = state.searchResults[idx];
      if (!item) return;
      const added = isTrackInSavedPlaylists(item);
      btn.classList.toggle("is-added", added);
      btn.textContent = added ? "\u2713" : "+";
      btn.title = added ? t("search.added") : t("search.add");
      btn.setAttribute("aria-label", btn.title);
    });
  }

  async function addSearchResultToPlaylist(item, { playNow = false } = {}) {
    if (!item || !item.target) return;
    const pl = getShownNormalPlaylist();
    if (!pl) return;
    const source = item.source || "remote";
    const incomingKey = canonicalTrackKey(source, item.target);
    const existingIdx = pl.tracks.findIndex(
      (tr) => canonicalTrackKey(tr.source, tr.target) === incomingKey
    );
    if (existingIdx >= 0) {
      if (playNow) {
        closeSearchPanel();
        if (state.activePlaylistId !== pl.id) {
          switchPlaylist(pl.id);
        }
        playTrackAt(existingIdx, pl.id);
        return;
      }
      const existingTrack = pl.tracks[existingIdx];
      syncSearchPanelButtons();
      setStatus(t("status.dup_skipped"), !el.audio.paused && el.audio.src ? "playing" : "");
      await showInfoModal({
        title: t("dup.title"),
        message: t("dup.single_msg", { title: existingTrack.title }),
        okLabel: t("dup.ok"),
      });
      return;
    }

    const startIdx = pl.tracks.length;
    const track = {
      id: item.id || `sr-${Date.now()}-${Math.floor(Math.random() * 10000)}`,
      title: String(item.title || t("pl.imported_track")),
      artist: String(item.artist || t("pl.unknown_artist")),
      duration: Number.isFinite(item.duration) && item.duration > 0 ? item.duration : null,
      source,
      target: String(item.target),
      bitrate: null,
    };

    pl.tracks.push(track);
    touchPlaylistAdded(pl);
    insertIntoShufflePending(pl, startIdx, 1);
    renderPlaylistTabs();
    renderTrackList();
    scheduleSave();
    syncSearchPanelButtons();
    if (playNow) {
      minimizeSearchPanel();
      if (state.activePlaylistId !== pl.id) {
        switchPlaylist(pl.id);
      }
      playTrackAt(startIdx, pl.id);
      return;
    }
    minimizeSearchPanel();
    setStatus(
      t("status.search_added", { title: track.title }),
      !el.audio.paused && el.audio.src ? "playing" : ""
    );
  }

  function renderSearchPanelMessage(titleText, bodyText) {
    state.searchResults = [];
    openSearchPanel(titleText);
    el.searchResultsList.textContent = "";
    el.searchResultsList.classList.add("hidden");
    el.searchPanelEmpty.textContent = bodyText;
    el.searchPanelEmpty.classList.remove("hidden");
  }

  function renderSearchResults(query, items) {
    const cleanItems = Array.isArray(items) ? items : [];
    state.searchQuery = query;
    state.searchResults = cleanItems;
    openSearchPanel(t("search.title", { query }));
    el.searchResultsList.textContent = "";

    if (cleanItems.length === 0) {
      el.searchResultsList.classList.add("hidden");
      el.searchPanelEmpty.textContent = t("search.empty", { query });
      el.searchPanelEmpty.classList.remove("hidden");
      return;
    }

    el.searchPanelEmpty.classList.add("hidden");
    el.searchResultsList.classList.remove("hidden");

    cleanItems.forEach((item) => {
      const li = document.createElement("li");
      li.className = "search-result-item" + (item.is_official_audio ? " is-official" : "");
      li.title = t("search.dblclick_tip");

      const info = document.createElement("div");
      info.className = "search-result-info";

      const head = document.createElement("div");
      head.className = "search-result-head";

      const titleEl = document.createElement("span");
      titleEl.className = "search-result-title";
      titleEl.textContent = item.title || t("pl.imported_track");
      titleEl.title = titleEl.textContent;
      head.appendChild(titleEl);

      if (item.is_official_audio) {
        const badge = document.createElement("span");
        badge.className = "search-badge-official";
        badge.textContent = t("search.official_audio");
        head.appendChild(badge);
      }

      const metaEl = document.createElement("div");
      metaEl.className = "search-result-meta";
      metaEl.textContent = item.artist || t("pl.unknown_artist");

      info.append(head, metaEl);

      const right = document.createElement("div");
      right.className = "search-result-right";

      const durEl = document.createElement("span");
      durEl.className = "search-result-dur" + (item.is_live ? " is-live" : "");
      if (item.is_live) {
        durEl.textContent = t("search.live");
      } else if (Number.isFinite(item.duration) && item.duration > 0) {
        durEl.textContent = formatTime(item.duration);
      } else {
        durEl.textContent = "--:--";
      }

      const added = isTrackInSavedPlaylists(item);
      const addBtn = document.createElement("button");
      addBtn.type = "button";
      addBtn.className = "search-add-btn" + (added ? " is-added" : "");
      addBtn.textContent = added ? "\u2713" : "+";
      addBtn.title = added ? t("search.added") : t("search.add");
      addBtn.setAttribute("aria-label", addBtn.title);
      addBtn.addEventListener("click", (ev) => {
        ev.stopPropagation();
        addSearchResultToPlaylist(item);
      });

      li.addEventListener("dblclick", (ev) => {
        if (ev.target.closest("button")) return;
        addSearchResultToPlaylist(item, { playNow: true });
      });

      right.append(durEl, addBtn);
      li.append(info, right);
      el.searchResultsList.appendChild(li);
    });
  }

  async function runDecoupledSearch(rawQuery) {
    const query = (rawQuery || "").trim();
    if (!query || state.isAddingUrl || state.isSearching) return;

    const mySeq = ++state.searchSeq;
    recordSearchHistory(query);
    clearSearchGhost();
    state.isSearching = true;
    state.searchQuery = query;
    syncLoadingIndicators();
    renderSearchPanelMessage(
      t("search.title", { query }),
      t("search.loading", { query })
    );
    setStatus(t("status.searching", { query }), "loading");

    try {
      const res = await activeSearchProvider(query);
      if (mySeq !== state.searchSeq) return;
      const isPlayingNow = !el.audio.paused && Boolean(el.audio.src);

      if (res && res.status === "unconfigured") {
        renderSearchPanelMessage(
          t("search.title", { query }),
          res.message || t("search.unconfigured")
        );
        setStatus(t("status.ready"), isPlayingNow ? "playing" : "");
        return;
      }

      const items = Array.isArray(res) ? res : Array.isArray(res?.items) ? res.items : [];
      renderSearchResults(query, items);
      setStatus(t("status.ready"), isPlayingNow ? "playing" : "");
    } catch (err) {
      if (mySeq !== state.searchSeq) return;
      const rawErr = String(err || "");
      if (rawErr.includes("SEARCH_CANCELLED")) return;
      if (!rawErr.includes("al menos 2 caracteres")) {
        state.ytdlpAlertFlag = true;
        renderEngineBadge();
      }
      const isPlayingNow = !el.audio.paused && Boolean(el.audio.src);
      const msg = t("search.error", { err: rawErr });
      renderSearchPanelMessage(t("search.title", { query }), msg);
      setStatus(msg, isPlayingNow ? "playing" : "error");
    } finally {
      if (mySeq === state.searchSeq) {
        state.isSearching = false;
        syncLoadingIndicators();
      }
    }
  }

  // Wire default YouTube curated music search provider (Tauri Rust InnerTube + yt-dlp fallback)
  if (invoke) {
    setSearchProvider(async (query) => {
      const items = await invoke("search_youtube", { query });
      return { status: "ok", items };
    });
  }

  window.WenVoxSearch = {
    setProvider: setSearchProvider,
    renderResults: renderSearchResults,
    close: closeSearchPanel,
  };

  // Organic search lifecycle:
  // - Clearing input wipes & closes search results.
  // - Clicking inside input while results are open minimizes panel without wiping results.
  // - Re-opens ONLY when pressing Enter or clicking the magnifying glass.
  el.urlInput.addEventListener("input", () => {
    state.searchIdleTrackChanges = 0;
    if (el.urlInput.value.trim() === "") {
      clearSearchState();
      return;
    }
    updateSearchGhost();
  });

  el.urlInput.addEventListener("keydown", (ev) => {
    const val = el.urlInput.value;
    const atEnd =
      el.urlInput.selectionStart === val.length && el.urlInput.selectionEnd === val.length;
    if ((ev.key === "Tab" || ev.key === "ArrowRight") && atEnd && state.ghostCandidates.length > 0) {
      ev.preventDefault();
      acceptSearchGhostWord();
      return;
    }
    if ((ev.key === "ArrowUp" || ev.key === "ArrowDown") && state.ghostCandidates.length > 1) {
      ev.preventDefault();
      const len = state.ghostCandidates.length;
      state.ghostIdx =
        ev.key === "ArrowDown" ? (state.ghostIdx + 1) % len : (state.ghostIdx - 1 + len) % len;
      renderCurrentGhost();
    }
  });

  el.urlInput.addEventListener("keyup", (ev) => {
    if (ev.key === "ArrowLeft" || ev.key === "Home" || ev.key === "End") {
      updateSearchGhost();
    }
  });

  el.urlInput.addEventListener("focus", updateSearchGhost);
  el.urlInput.addEventListener("blur", clearSearchGhost);
  el.urlInput.addEventListener("click", updateSearchGhost);
  el.urlInput.addEventListener("scroll", () => {
    if (el.urlGhost) el.urlGhost.scrollLeft = el.urlInput.scrollLeft;
  });

  el.urlInput.addEventListener("pointerdown", () => {
    if (state.searchOpen) {
      minimizeSearchPanel();
    }
  });

  // Auto-submit ONLY when pasting a URL pattern (Ctrl+V). Plain text paste never auto-searches.
  el.urlInput.addEventListener("paste", (ev) => {
    if (state.isAddingUrl || state.isSearching) return;
    const pasted = ev.clipboardData?.getData("text")?.trim() || "";
    if (!pasted) return;
    const wasEmpty = el.urlInput.value.trim() === "";
    if (looksLikeUrl(pasted) && wasEmpty) {
      setTimeout(() => {
        const val = el.urlInput.value.trim();
        if (!state.isAddingUrl && !state.isSearching && looksLikeUrl(val)) {
          clearSearchState();
          submitUrl(normalizeUrlInput(val));
        }
      }, 0);
    }
  });

  el.urlForm.addEventListener("submit", (ev) => {
    ev.preventDefault();
    const val = el.urlInput.value.trim();
    if (!val || state.isAddingUrl || state.isSearching) return;
    if (looksLikeUrl(val)) {
      clearSearchState();
      submitUrl(normalizeUrlInput(val));
      return;
    }
    // Reopen preserved results instantly if minimized for the exact same query
    if (
      !state.searchOpen &&
      state.searchResults.length > 0 &&
      normalizeSearchKeyLocal(val) === normalizeSearchKeyLocal(state.searchQuery)
    ) {
      renderSearchResults(state.searchQuery, state.searchResults);
      return;
    }
    runDecoupledSearch(val);
  });

  function resetAndCloseSearch() {
    clearSearchState();
    el.urlInput.value = "";
    el.urlInput.focus();
  }

  if (el.btnSearchClose) {
    el.btnSearchClose.addEventListener("click", resetAndCloseSearch);
  }

  if (el.searchBackdrop) {
    el.searchBackdrop.addEventListener("pointerdown", (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      minimizeSearchPanel();
      armCtxDismissSwallow();
    });
  }

  // Allow dropping a browser URL anywhere on WenVox
  el.app.addEventListener("dragover", (ev) => {
    if (state.dragFromIndex !== -1) return; // Internal track reorder
    if (ev.dataTransfer && Array.from(ev.dataTransfer.types).includes("text/plain")) {
      ev.preventDefault();
      el.app.classList.add("drop-url-active");
    }
  });

  el.app.addEventListener("dragleave", (ev) => {
    if (ev.target === el.app) {
      el.app.classList.remove("drop-url-active");
    }
  });

  el.app.addEventListener("drop", (ev) => {
    el.app.classList.remove("drop-url-active");
    if (state.dragFromIndex !== -1) return;
    const text = ev.dataTransfer?.getData("text/plain")?.trim() || "";
    if (looksLikeUrl(text)) {
      ev.preventDefault();
      closeSearchPanel();
      submitUrl(normalizeUrlInput(text));
    }
  });

  // Quick Filter (Jump to File)
  el.btnFilterToggle.addEventListener("click", () => toggleFilterBar());
  el.btnFilterClear.addEventListener("click", () => toggleFilterBar(false));
  el.filterInput.addEventListener("input", () => {
    state.filterQuery = el.filterInput.value;
    renderTrackList();
  });
  el.filterInput.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape") {
      ev.preventDefault();
      toggleFilterBar(false);
    } else if (ev.key === "Enter") {
      ev.preventDefault();
      const matches = getMatchingTrackIndices(el.filterInput.value);
      if (matches.length === 1) {
        jumpToTrack(matches[0]);
      }
    }
  });

  // Open native Windows file picker to add local audio files (persisted in confined media/)
  el.btnLoadLocal.addEventListener("click", () => {
    if (!invoke || !el.localAudioInput) return;
    el.localAudioInput.value = "";
    el.localAudioInput.click();
  });

  el.localAudioInput.addEventListener("change", async () => {
    const files = Array.from(el.localAudioInput.files || []);
    if (!invoke || files.length === 0) return;

    const pl = getActivePlaylist();
    const existing = new Set(pl.tracks.map((tr) => canonicalTrackKey(tr.source, tr.target)));
    const isIdle = pl.tracks.length === 0 || el.audio.paused || !el.audio.src;
    const startIdx = pl.tracks.length;
    let addedCount = 0;
    let failedCount = 0;

    setStatus(
      files.length === 1
        ? t("status.local_importing_one", { name: files[0].name })
        : t("status.local_importing_many", { count: files.length }),
      "loading"
    );

    for (const file of files) {
      try {
        if (file.size > 150 * 1024 * 1024) {
          failedCount++;
          continue;
        }
        const buf = await file.arrayBuffer();
        const track = await invoke("import_local_audio", new Uint8Array(buf), {
          headers: { "x-wenvox-filename": encodeURIComponent(file.name) },
        });
        const key = canonicalTrackKey(track.source, track.target);
        if (!existing.has(key)) {
          existing.add(key);
          pl.tracks.push(track);
          addedCount++;
        }
      } catch (_) {
        failedCount++;
      }
    }

    if (addedCount > 0) {
      touchPlaylistAdded(pl);
    }
    insertIntoShufflePending(pl, startIdx, addedCount);
    renderTrackList();
    scheduleSave();

    if (addedCount > 0) {
      const warn = failedCount > 0 ? t("status.local_skipped", { count: failedCount }) : "";
      setStatus(t("status.local_added", { count: addedCount, warn }), isIdle ? "" : "playing");
      if (isIdle) {
        playTrackAt(startIdx);
      }
    } else if (failedCount > 0) {
      setStatus(t("status.local_fail"), "error");
    } else {
      setStatus(t("status.local_exists"), "");
    }
  });

  // Playlists management & cassette tabs
  el.playlistTabs.addEventListener(
    "wheel",
    (ev) => {
      if (Math.abs(ev.deltaY) > Math.abs(ev.deltaX)) {
        el.playlistTabs.scrollLeft += ev.deltaY;
        ev.preventDefault();
      }
    },
    { passive: false }
  );

  async function deletePlaylistById(targetId) {
    closePlaylistPicker();
    const targetPl = state.playlists.find((p) => p.id === targetId);
    if (!targetPl) return;
    const isTargetDiscover = Boolean(targetPl.isDiscover || targetPl.id === DISCOVER_PLAYLIST_ID);
    if (!isTargetDiscover && getNormalPlaylists().length <= 1) {
      setStatus(t("status.min_one_pl"), "");
      return;
    }

    const countText =
      targetPl.tracks.length === 1
        ? t("pl.track_one")
        : t("pl.track_many", { count: targetPl.tracks.length });
    const confirmed = await askConfirm({
      title: t("confirm.delete_pl_title"),
      message: t("confirm.delete_pl_msg", { name: targetPl.name, count: countText }),
      okLabel: t("confirm.delete_ok"),
      cancelLabel: t("confirm.cancel"),
    });
    if (!confirmed) return;
    if (!isTargetDiscover && getNormalPlaylists().length <= 1) return;

    const deletingPlaying = targetId === state.playingPlaylistId;
    const deletingLoading = targetId === state.loadingPlaylistId;
    const deletingActive = targetId === state.activePlaylistId;

    if (state.renamingPlaylistId === targetId) {
      state.renamingPlaylistId = null;
    }
    if (isTargetDiscover) {
      state.discoverPool = [];
      state.discoverFeeding = false;
      state.discoverTags = [];
      state.discoverManualTags = new Set();
      state.discoverDismissedTags = new Set();
      state.discoverTagsLoading = false;
      state.discoverTagSeq++;
      state.discoverSessionSeq++;
      state.discoverPeerCursor = 0;
      state.discoverLikedTrackIds = [];
      state.discoverSkippedArtists = [];
    }
    state.playlists = state.playlists.filter((p) => p.id !== targetId);

    if (deletingActive) {
      const normalsLeft = getNormalPlaylists();
      let fallback = null;
      if (isTargetDiscover) {
        fallback =
          normalsLeft.find((p) => p.id === state.lastNormalPlaylistId)?.id ||
          normalsLeft[0]?.id ||
          state.playlists[0]?.id;
      } else {
        fallback =
          (state.playingPlaylistId &&
            state.playlists.some((p) => p.id === state.playingPlaylistId) &&
            state.playingPlaylistId) ||
          normalsLeft[0]?.id ||
          state.playlists[0]?.id;
      }
      state.activePlaylistId = fallback;
      const fallbackPl = state.playlists.find((p) => p.id === fallback);
      if (fallbackPl && !fallbackPl.isDiscover) {
        state.lastNormalPlaylistId = fallbackPl.id;
      }
      state.filterQuery = "";
      el.filterInput.value = "";
    } else if (state.lastNormalPlaylistId === targetId) {
      const firstNormal = getNormalPlaylists()[0];
      if (firstNormal) state.lastNormalPlaylistId = firstNormal.id;
    }

    if (deletingPlaying) {
      stopPlayback();
    } else if (deletingLoading) {
      state.playSeq++;
      state.loadingPlaylistId = null;
      state.loadingTrackIndex = -1;
      syncLoadingIndicators();
    }

    renderPlaylistTabs();
    renderTrackList();
    updateModeButtons();
    scheduleSave();
  }

  el.btnNewPl.addEventListener("click", () => {
    closePlaylistPicker();
    const idx = getNormalPlaylists().length + 1;
    const id = `pl-${Date.now()}`;
    state.playlists.push({ id, name: `Playlist ${idx}`, isDiscover: false, tracks: [] });
    state.lastNormalPlaylistId = id;
    state.activePlaylistId = id;
    state.filterQuery = "";
    el.filterInput.value = "";
    renderTrackList();
    updateModeButtons();
    scheduleSave();
    startRenamePlaylist(id);
  });

  // Discover Mode (ephemeral orange tab with seed picker & progressive +2 related feeding)

  function isDiscoverModalOpen() {
    return el.discoverModal && !el.discoverModal.classList.contains("hidden");
  }

  function closeDiscoverModal() {
    if (!isDiscoverModalOpen()) return;
    state.discoverSearchSeq++;
    el.discoverModal.classList.add("hidden");
    el.discoverModal.setAttribute("aria-hidden", "true");
    if (el.discoverGo) el.discoverGo.disabled = false;
  }

  async function confirmReplaceDiscoverIfNeeded() {
    const existing = state.playlists.find((p) => p.isDiscover || p.id === DISCOVER_PLAYLIST_ID);
    if (!existing || existing.tracks.length === 0) return true;
    const countText =
      existing.tracks.length === 1
        ? t("pl.track_one")
        : t("pl.track_many", { count: existing.tracks.length });
    return askConfirm({
      title: t("discover.replace_title"),
      message: t("discover.replace_msg", { count: countText }),
      okLabel: t("discover.replace_ok"),
      cancelLabel: t("confirm.cancel"),
      danger: false,
      variant: "discover",
    });
  }

  function syncDiscoverModeButtons() {
    const strict = Boolean(state.discoverStrict);
    if (el.discoverModeStrict) {
      el.discoverModeStrict.classList.toggle("is-active", strict);
      el.discoverModeStrict.setAttribute("aria-pressed", String(strict));
    }
    if (el.discoverModeFree) {
      el.discoverModeFree.classList.toggle("is-active", !strict);
      el.discoverModeFree.setAttribute("aria-pressed", String(!strict));
    }
    if (el.discoverModalStrict) {
      el.discoverModalStrict.classList.toggle("is-active", strict);
      el.discoverModalStrict.setAttribute("aria-pressed", String(strict));
    }
    if (el.discoverModalFree) {
      el.discoverModalFree.classList.toggle("is-active", !strict);
      el.discoverModalFree.setAttribute("aria-pressed", String(!strict));
    }
    if (el.discoverModalModeDesc) {
      el.discoverModalModeDesc.textContent = strict
        ? t("discover.mode_strict_desc")
        : t("discover.mode_free_desc");
    }
    if (el.discoverTagsWrap) {
      el.discoverTagsWrap.classList.toggle("is-free", !strict);
    }
  }

  function closeDiscoverTagsPopover() {
    state.discoverTagsPopoverOpen = false;
    if (el.discoverTagsPopover) {
      el.discoverTagsPopover.classList.add("hidden");
      el.discoverTagsPopover.setAttribute("aria-hidden", "true");
    }
    if (el.discoverTagsBackdrop) {
      el.discoverTagsBackdrop.classList.add("hidden");
    }
    if (el.btnDiscoverTagsMore) {
      el.btnDiscoverTagsMore.setAttribute("aria-expanded", "false");
    }
  }

  function renderDiscoverTagsPopoverContent() {
    if (!el.discoverTagsPopover) return;
    el.discoverTagsPopover.textContent = "";
    const header = document.createElement("div");
    header.className = "discover-tags-popover-header";
    header.textContent = `${t("discover.tags_popover_title")} (${state.discoverTags.length})`;
    el.discoverTagsPopover.appendChild(header);

    const list = document.createElement("div");
    list.className = "discover-tags-popover-list";
    for (const tag of state.discoverTags) {
      const row = document.createElement("div");
      row.className = "discover-tags-popover-row";
      row.role = "option";

      const name = document.createElement("span");
      name.className = "discover-tags-popover-name";
      name.textContent = tag;
      name.title = tag;

      const delBtn = document.createElement("button");
      delBtn.type = "button";
      delBtn.className = "discover-tags-popover-del";
      delBtn.textContent = "×";
      delBtn.title = t("discover.remove_tag_tip");
      delBtn.setAttribute("aria-label", `${t("discover.remove_tag_tip")}: ${tag}`);
      delBtn.addEventListener("click", (ev) => {
        ev.stopPropagation();
        removeDiscoverTag(tag);
      });

      row.append(name, delBtn);
      list.appendChild(row);
    }
    el.discoverTagsPopover.appendChild(list);
  }

  function openDiscoverTagsPopover() {
    if (!el.discoverTagsPopover || !el.btnDiscoverTagsMore || state.discoverTags.length === 0) return;
    if (state.discoverTagsPopoverOpen) {
      closeDiscoverTagsPopover();
      return;
    }
    hideContextMenu();
    closePlaylistPicker();
    closeTrackPlPopover();
    renderDiscoverTagsPopoverContent();

    el.discoverTagsPopover.classList.remove("hidden");
    el.discoverTagsPopover.setAttribute("aria-hidden", "false");
    if (el.discoverTagsBackdrop) {
      el.discoverTagsBackdrop.classList.remove("hidden");
    }
    el.btnDiscoverTagsMore.setAttribute("aria-expanded", "true");
    state.discoverTagsPopoverOpen = true;

    const btnRect = el.btnDiscoverTagsMore.getBoundingClientRect();
    const popRect = el.discoverTagsPopover.getBoundingClientRect();
    const margin = 8;
    let left = btnRect.left;
    if (left + popRect.width > window.innerWidth - margin) {
      left = Math.max(margin, window.innerWidth - popRect.width - margin);
    }
    if (left < margin) left = margin;
    let top = btnRect.bottom + 4;
    if (top + popRect.height > window.innerHeight - margin) {
      top = Math.max(margin, btnRect.top - popRect.height - 4);
    }
    el.discoverTagsPopover.style.left = `${Math.round(left)}px`;
    el.discoverTagsPopover.style.top = `${Math.round(top)}px`;
  }

  function layoutDiscoverTagChips() {
    if (!el.discoverTagsWrap || !el.discoverTagsList || !el.btnDiscoverTagsMore) return;
    const chips = Array.from(el.discoverTagsList.querySelectorAll(".discover-tag-chip"));
    if (chips.length === 0) {
      el.btnDiscoverTagsMore.classList.add("hidden");
      closeDiscoverTagsPopover();
      return;
    }

    // Reset all chips visible to measure their real widths cleanly
    for (const ch of chips) ch.classList.remove("is-overflow");
    el.btnDiscoverTagsMore.classList.add("hidden");

    const wrapWidth = el.discoverTagsWrap.clientWidth;
    if (wrapWidth <= 0) return;

    const gap = 4;
    const widths = chips.map((ch) => Math.ceil(ch.getBoundingClientRect().width));
    const totalAll = widths.reduce((sum, w, i) => sum + w + (i > 0 ? gap : 0), 0);

    if (totalAll <= wrapWidth) {
      el.btnDiscoverTagsMore.classList.add("hidden");
      if (state.discoverTagsPopoverOpen) closeDiscoverTagsPopover();
      return;
    }

    // Measure the "+N ▾" trigger pill so we reserve its exact width without any clipping
    el.btnDiscoverTagsMore.textContent = `+${chips.length} ▾`;
    el.btnDiscoverTagsMore.title = t("discover.tags_more_tip");
    el.btnDiscoverTagsMore.classList.remove("hidden");
    const moreWidth = Math.ceil(el.btnDiscoverTagsMore.getBoundingClientRect().width) || 38;
    const budget = Math.max(0, wrapWidth - moreWidth - gap);

    let used = 0;
    let visibleCount = 0;
    for (let i = 0; i < chips.length; i++) {
      const needed = widths[i] + (visibleCount > 0 ? gap : 0);
      if (used + needed <= budget) {
        used += needed;
        visibleCount++;
      } else {
        chips[i].classList.add("is-overflow");
      }
    }

    const hiddenCount = chips.length - visibleCount;
    if (hiddenCount > 0) {
      el.btnDiscoverTagsMore.textContent = `+${hiddenCount} ▾`;
      el.btnDiscoverTagsMore.classList.remove("hidden");
    } else {
      el.btnDiscoverTagsMore.classList.add("hidden");
      if (state.discoverTagsPopoverOpen) closeDiscoverTagsPopover();
    }
  }

  function renderDiscoverBar() {
    if (!el.discoverBar) return;
    const activePl = getActivePlaylist();
    const show = Boolean(activePl && activePl.isDiscover);
    el.discoverBar.classList.toggle("hidden", !show);
    el.discoverBar.setAttribute("aria-hidden", String(!show));
    if (!show && state.discoverTagsPopoverOpen) {
      closeDiscoverTagsPopover();
    }
    syncDiscoverModeButtons();
    if (!show || !el.discoverTagsList) return;

    el.discoverTagsList.textContent = "";
    if (state.discoverTagsLoading && state.discoverTags.length === 0) {
      const hint = document.createElement("span");
      hint.className = "discover-tag-hint";
      hint.textContent = t("discover.tags_loading");
      el.discoverTagsList.appendChild(hint);
    } else if (state.discoverTags.length > 0) {
      for (const tag of state.discoverTags) {
        const chip = document.createElement("span");
        chip.className = "discover-tag-chip";

        const txt = document.createElement("span");
        txt.className = "discover-tag-chip-text";
        txt.textContent = tag;
        txt.title = tag;

        const rmBtn = document.createElement("button");
        rmBtn.type = "button";
        rmBtn.className = "discover-tag-chip-x";
        rmBtn.textContent = "×";
        rmBtn.title = t("discover.remove_tag_tip");
        rmBtn.setAttribute("aria-label", `${t("discover.remove_tag_tip")}: ${tag}`);
        rmBtn.addEventListener("click", (ev) => {
          ev.stopPropagation();
          removeDiscoverTag(tag);
        });

        chip.append(txt, rmBtn);
        el.discoverTagsList.appendChild(chip);
      }
    } else if (!state.discoverStrict) {
      const note = document.createElement("span");
      note.className = "discover-tag-hint";
      note.textContent = t("discover.tags_free_note");
      el.discoverTagsList.appendChild(note);
    } else {
      const note = document.createElement("span");
      note.className = "discover-tag-hint";
      note.textContent = t("discover.tags_empty_note");
      el.discoverTagsList.appendChild(note);
    }

    if (el.btnDiscoverAddTag) {
      el.btnDiscoverAddTag.classList.toggle("hidden", state.discoverTags.length >= 8);
    }

    layoutDiscoverTagChips();
    requestAnimationFrame(layoutDiscoverTagChips);
    if (state.discoverTagsPopoverOpen) {
      if (state.discoverTags.length === 0) {
        closeDiscoverTagsPopover();
      } else {
        renderDiscoverTagsPopoverContent();
      }
    }
  }

  function setDiscoverStrictMode(strict) {
    const next = Boolean(strict);
    if (state.discoverStrict === next) {
      syncDiscoverModeButtons();
      return;
    }
    state.discoverStrict = next;
    state.discoverPool = [];
    renderDiscoverBar();
    scheduleSave();

    if (next && state.discoverTags.length === 0 && !state.discoverTagsLoading) {
      const discPl = state.playlists.find((p) => p.isDiscover || p.id === DISCOVER_PLAYLIST_ID);
      if (discPl && discPl.tracks[0]) {
        loadDiscoverTagsForSeed(discPl.tracks[0]);
      }
    }
  }

  let discoverTagsSwapTimer = null;

  function cancelDiscoverTagsSwap() {
    if (discoverTagsSwapTimer) {
      clearTimeout(discoverTagsSwapTimer);
      discoverTagsSwapTimer = null;
    }
    if (el.discoverTagsWrap) {
      el.discoverTagsWrap.classList.remove("is-swapping");
    }
  }

  function addDiscoverTag(raw) {
    const clean = String(raw || "")
      .trim()
      .toLowerCase()
      .replace(/\s+/g, " ")
      .slice(0, 24);
    if (clean.length < 2) return;
    if (state.discoverTags.length >= 8) return;
    if (state.discoverTags.includes(clean)) return;
    cancelDiscoverTagsSwap();
    state.discoverManualTags.add(clean);
    state.discoverDismissedTags.delete(clean);
    state.discoverTags.push(clean);
    state.discoverPool = [];
    renderDiscoverBar();
    scheduleSave();
  }

  function removeDiscoverTag(tag) {
    const before = state.discoverTags.length;
    state.discoverTags = state.discoverTags.filter((item) => item !== tag);
    if (state.discoverTags.length !== before) {
      cancelDiscoverTagsSwap();
      state.discoverManualTags.delete(tag);
      state.discoverDismissedTags.add(tag);
      state.discoverPool = [];
      renderDiscoverBar();
      scheduleSave();
    }
  }

  function applyAutoDiscoverTags(incomingTags, replaceAuto, smoothSwap = false) {
    const cleanIncoming = [];
    for (const tg of incomingTags || []) {
      const clean = String(tg || "").trim().toLowerCase();
      if (
        clean.length >= 2 &&
        !state.discoverDismissedTags.has(clean) &&
        !cleanIncoming.includes(clean)
      ) {
        cleanIncoming.push(clean);
      }
    }
    if (cleanIncoming.length === 0) return false;

    const hadVisibleTags = state.discoverTags.length > 0;
    const base = replaceAuto
      ? state.discoverTags.filter((tg) => state.discoverManualTags.has(tg))
      : [...state.discoverTags];
    for (const tg of cleanIncoming) {
      if (!base.includes(tg) && base.length < 6) {
        base.push(tg);
      }
    }
    const changed =
      base.length !== state.discoverTags.length ||
      base.some((tg, idx) => state.discoverTags[idx] !== tg);
    if (!changed) return false;

    state.discoverTags = base;
    // Refresh remaining queued pool on next top-up without wiping it mid-flight
    if (state.discoverFeeding) {
      state.discoverPoolStale = true;
    } else {
      state.discoverPool = [];
      state.discoverPoolStale = false;
    }
    scheduleSave();

    if (smoothSwap && hadVisibleTags && el.discoverTagsWrap) {
      const swapSeq = state.discoverTagSeq;
      cancelDiscoverTagsSwap();
      el.discoverTagsWrap.classList.add("is-swapping");
      discoverTagsSwapTimer = setTimeout(() => {
        discoverTagsSwapTimer = null;
        if (swapSeq !== state.discoverTagSeq) {
          el.discoverTagsWrap?.classList.remove("is-swapping");
          return;
        }
        renderDiscoverBar();
        requestAnimationFrame(() => {
          el.discoverTagsWrap?.classList.remove("is-swapping");
        });
      }, 260);
    } else {
      cancelDiscoverTagsSwap();
      renderDiscoverBar();
    }
    return true;
  }

  async function invokeRefineTagsOnce(track, includeQuick) {
    const res = await invoke("refine_discover_tags", {
      seedTitle: String(track?.title || ""),
      seedArtist: String(track?.artist || ""),
      includeQuick: Boolean(includeQuick),
    });
    const tags = Array.isArray(res) ? res : Array.isArray(res?.tags) ? res.tags : [];
    const rateLimited = Boolean(res && res.rate_limited);
    return { tags, rateLimited };
  }

  async function refineDiscoverTagsInBackground(seedTrack, mySeq) {
    if (!invoke || !seedTrack) return;
    try {
      // 1. Deep refinement for track #1 (seed, skipping quick since Phase 1 already tried it)
      const first = await invokeRefineTagsOnce(seedTrack, false);
      if (mySeq !== state.discoverTagSeq || first.rateLimited) return;
      if (first.tags.length > 0) {
        applyAutoDiscoverTags(first.tags, first.tags.length >= 2, true);
        return;
      }

      // 2. If track #1 still missed, probe Discover tracks #2 and #3 sequentially (up to 3 attempts each)
      for (let wait = 0; wait < 10; wait++) {
        if (mySeq !== state.discoverTagSeq) return;
        const discPl = state.playlists.find(
          (p) => p.isDiscover || p.id === DISCOVER_PLAYLIST_ID
        );
        if ((discPl?.tracks?.length || 0) >= 3 || !state.discoverFeeding) break;
        await new Promise((r) => setTimeout(r, 500));
      }
      if (mySeq !== state.discoverTagSeq) return;

      const discPl = state.playlists.find(
        (p) => p.isDiscover || p.id === DISCOVER_PLAYLIST_ID
      );
      const followUps = (discPl?.tracks || []).slice(1, 3);
      for (const probeTrack of followUps) {
        if (mySeq !== state.discoverTagSeq) return;
        const attempt = await invokeRefineTagsOnce(probeTrack, true);
        if (mySeq !== state.discoverTagSeq || attempt.rateLimited) return;
        if (attempt.tags.length > 0) {
          applyAutoDiscoverTags(attempt.tags, attempt.tags.length >= 2, true);
          return;
        }
      }
    } catch (_) {
      // Silent no-op: Phase 2 YouTube tags remain active untouched
    }
  }

  async function loadDiscoverTagsForSeed(seedTrack) {
    if (!invoke || !seedTrack || !seedTrack.target) return;
    const seedId = extractYoutubeVideoId(seedTrack.target) || seedTrack.id;
    if (!seedId) return;
    const mySeq = ++state.discoverTagSeq;
    state.discoverTagsLoading = true;
    renderDiscoverBar();
    let shouldRefine = false;
    try {
      const res = await invoke("extract_discover_tags", {
        seedVideoId: seedId,
        seedTitle: String(seedTrack.title || ""),
        seedArtist: String(seedTrack.artist || ""),
      });
      if (mySeq !== state.discoverTagSeq) return;
      const tags = Array.isArray(res) ? res : Array.isArray(res?.tags) ? res.tags : [];
      const source = typeof res?.source === "string" ? res.source : "youtube";
      const rateLimited = Boolean(res && res.rate_limited);
      if (tags.length > 0) {
        applyAutoDiscoverTags(tags, false);
      }
      shouldRefine = source !== "musicbrainz" && !rateLimited;
    } catch (_) {
      // Non-fatal: Discover continues cleanly even without tags
    } finally {
      if (mySeq === state.discoverTagSeq) {
        state.discoverTagsLoading = false;
        renderDiscoverBar();
      }
    }
    if (shouldRefine && mySeq === state.discoverTagSeq) {
      // Phase 3: fire-and-forget silent MusicBrainz refinement while initial tracks play
      refineDiscoverTagsInBackground(seedTrack, mySeq);
    }
  }

  function openDiscoverModal() {
    if (!el.discoverModal) return;
    hideContextMenu();
    minimizeSearchPanel();
    el.discoverTitle.textContent = t("discover.title");
    el.discoverSubtitle.textContent = t("discover.subtitle");
    el.discoverInput.placeholder = t("discover.ph");
    el.discoverHint.textContent = t("discover.hint");
    el.discoverCancel.textContent = t("confirm.cancel");
    syncDiscoverModeButtons();
    el.discoverInput.value = "";
    el.discoverResults.textContent = "";
    el.discoverResults.classList.add("hidden");
    el.discoverEmpty.textContent = "";
    el.discoverEmpty.classList.add("hidden");
    el.discoverModal.classList.remove("hidden");
    el.discoverModal.setAttribute("aria-hidden", "false");
    requestAnimationFrame(() => el.discoverInput.focus());
  }

  function renderDiscoverModalMessage(msg) {
    el.discoverResults.textContent = "";
    el.discoverResults.classList.add("hidden");
    el.discoverEmpty.textContent = msg;
    el.discoverEmpty.classList.remove("hidden");
  }

  function renderDiscoverSeedChoices(items) {
    el.discoverResults.textContent = "";
    if (!items || items.length === 0) {
      renderDiscoverModalMessage(t("discover.empty"));
      return;
    }
    el.discoverEmpty.classList.add("hidden");
    el.discoverResults.classList.remove("hidden");

    for (const item of items) {
      const li = document.createElement("li");
      li.className = "discover-pick-item" + (item.is_official_audio ? " is-official" : "");

      const info = document.createElement("div");
      info.className = "search-result-info";

      const head = document.createElement("div");
      head.className = "search-result-head";

      const titleEl = document.createElement("span");
      titleEl.className = "search-result-title";
      titleEl.textContent = item.title || t("pl.imported_track");
      titleEl.title = titleEl.textContent;
      head.appendChild(titleEl);

      if (item.is_official_audio) {
        const badge = document.createElement("span");
        badge.className = "search-badge-official";
        badge.textContent = t("search.official_audio");
        head.appendChild(badge);
      }

      const meta = document.createElement("div");
      meta.className = "search-result-meta";
      meta.textContent = item.artist || t("pl.unknown_artist");

      info.append(head, meta);

      const dur = document.createElement("span");
      dur.className = "search-result-dur" + (item.is_live ? " is-live" : "");
      dur.textContent = item.is_live
        ? t("search.live")
        : Number.isFinite(item.duration) && item.duration > 0
          ? formatTime(item.duration)
          : "--:--";

      li.append(info, dur);
      li.addEventListener("click", () => {
        closeDiscoverModal();
        startDiscoverSession({
          id: item.id || `disc-${Date.now()}`,
          title: item.title || t("pl.imported_track"),
          artist: item.artist || t("pl.unknown_artist"),
          duration: Number.isFinite(item.duration) && item.duration > 0 ? item.duration : null,
          bitrate: null,
          unavailable: false,
          source: "remote",
          target: item.target,
        });
      });

      el.discoverResults.appendChild(li);
    }
  }

  function composeDiscoverDedupLabel(title, artist) {
    const t = String(title || "").trim();
    const low = t.toLowerCase();
    const hasSep =
      low.includes(" - ") || low.includes(" — ") || low.includes(" – ") || low.includes(" by ");
    const cleanArtist = String(artist || "")
      .trim()
      .replace(/\s*-\s*(topic|tema)$/i, "")
      .trim();
    if (
      !hasSep &&
      cleanArtist &&
      cleanArtist.toLowerCase() !== "youtube" &&
      !low.includes(cleanArtist.toLowerCase())
    ) {
      return `${cleanArtist} - ${t}`;
    }
    return t;
  }

  function canonicalDiscoverTokenSet(rawTitle, rawArtist = "") {
    const label = composeDiscoverDedupLabel(rawTitle, rawArtist);
    const noise = new Set([
      "official", "oficial", "mv", "music", "video", "videoclip", "visualizer", "visualiser",
      "debut", "audio", "lyric", "lyrics", "letra", "letras", "lirik", "terjemahan", "paroles",
      "testo", "testi", "songtext", "traduccion", "traducción", "traducao", "tradução",
      "legendado", "acoustic", "acustico", "acústico", "unplugged", "session", "sessions",
      "choreography", "performance", "dance", "practice", "ver", "version", "versión", "hd",
      "hq", "4k", "live", "teaser", "clip", "short", "full", "sub", "subs", "espanol", "español",
      "spanish", "english", "feat", "ft", "featuring", "prod", "remastered", "remaster", "the",
      "a", "an", "el", "la", "los", "las", "de", "del", "of", "by", "x", "y", "and",
    ]);
    const tokens = label
      .toLowerCase()
      .match(/[a-z0-9\u00c0-\u024f]+%?/g) || [];
    const set = new Set();
    for (const tok of tokens) {
      const bare = tok.replace(/%+$/, "");
      if (!bare) continue;
      const hasDigit = /\d/.test(bare);
      if (!hasDigit && bare.length < 2) continue;
      if (noise.has(bare)) continue;
      set.add(tok);
    }
    return set;
  }

  function areDuplicateDiscoverTokenSets(setA, setB) {
    if (!setA || !setB || setA.size === 0 || setB.size === 0) return false;
    let inter = 0;
    for (const tok of setA) {
      if (setB.has(tok)) inter++;
    }
    if (inter === setA.size && inter === setB.size) return true;
    const minLen = Math.min(setA.size, setB.size);
    return minLen >= 3 && inter === minLen;
  }

  function getDiscoverMixSeedId(track) {
    if (!track) return null;
    const vid = extractYoutubeVideoId(track.target) || track.id || null;
    if (!vid) return null;
    return state.discoverMixSeeds.get(vid) || vid;
  }

  async function resolveCleanDiscoverCandidate(candidate) {
    if (!invoke || !candidate || !candidate.target) {
      return { item: candidate, didLookup: false, mixSeedId: null, rejectedKaraoke: false };
    }
    if (candidate.is_official_audio) {
      return { item: candidate, didLookup: false, mixSeedId: null, rejectedKaraoke: false };
    }
    const origVid = extractYoutubeVideoId(candidate.target) || candidate.id;
    if (!origVid) {
      return { item: candidate, didLookup: false, mixSeedId: null, rejectedKaraoke: false };
    }
    try {
      const res = await invoke("resolve_clean_audio_track", {
        videoId: origVid,
        title: String(candidate.title || ""),
        artist: String(candidate.artist || ""),
        duration: Number.isFinite(candidate.duration) ? candidate.duration : null,
        isOfficialAudio: false,
      });
      if (res && res.rejected_karaoke) {
        return { item: null, didLookup: true, mixSeedId: null, rejectedKaraoke: true };
      }
      if (res && res.upgraded && res.item && res.item.target) {
        return {
          item: res.item,
          didLookup: true,
          mixSeedId: res.keep_original_mix_seed ? origVid : null,
          rejectedKaraoke: false,
        };
      }
      return { item: candidate, didLookup: true, mixSeedId: null, rejectedKaraoke: false };
    } catch (_) {
      return { item: candidate, didLookup: true, mixSeedId: null, rejectedKaraoke: false };
    }
  }

  async function appendFromDiscoverPool(pl, wantedCount, sessionSeq) {
    if (!pl || wantedCount <= 0 || state.discoverPool.length === 0) return 0;
    const plId = pl.id;
    const existingKeys = new Set(pl.tracks.map((tr) => canonicalTrackKey(tr.source, tr.target)));
    const existingTokenSets = pl.tracks
      .map((tr) => canonicalDiscoverTokenSet(tr.title, tr.artist))
      .filter((s) => s.size > 0);
    let added = 0;
    let prevDidLookup = false;

    while (added < wantedCount && state.discoverPool.length > 0) {
      if (sessionSeq !== state.discoverSessionSeq) break;
      const next = state.discoverPool.shift();
      if (!next || !next.target) continue;
      const origKey = canonicalTrackKey(next.source || "remote", next.target);
      const tSet = canonicalDiscoverTokenSet(next.title, next.artist);
      if (
        existingKeys.has(origKey) ||
        (tSet.size > 0 && existingTokenSets.some((ex) => areDuplicateDiscoverTokenSets(tSet, ex)))
      ) {
        continue;
      }

      // Gentle pacing between consecutive clean-audio lookups so YouTube never sees bursts
      if (prevDidLookup && !next.is_official_audio) {
        await new Promise((r) => setTimeout(r, 250));
        if (sessionSeq !== state.discoverSessionSeq) break;
      }

      const resolved = await resolveCleanDiscoverCandidate(next);
      prevDidLookup = resolved.didLookup;

      if (resolved.rejectedKaraoke) {
        existingKeys.add(origKey);
        continue;
      }

      if (sessionSeq !== state.discoverSessionSeq) break;
      const livePl = state.playlists.find((p) => p.id === plId && p.isDiscover);
      if (!livePl) break;

      const finalItem = resolved.item || next;
      const finalKey = canonicalTrackKey(finalItem.source || "remote", finalItem.target);
      const chosen = existingKeys.has(finalKey) ? next : finalItem;
      const chosenKey = canonicalTrackKey(chosen.source || "remote", chosen.target);

      existingKeys.add(origKey);
      existingKeys.add(chosenKey);
      if (tSet.size > 0) existingTokenSets.push(tSet);
      const chosenTSet = canonicalDiscoverTokenSet(chosen.title, chosen.artist);
      if (chosenTSet.size > 0) existingTokenSets.push(chosenTSet);

      const chosenVid = extractYoutubeVideoId(chosen.target) || chosen.id;
      if (chosen === finalItem && resolved.mixSeedId && chosenVid && chosenVid !== resolved.mixSeedId) {
        state.discoverMixSeeds.set(chosenVid, resolved.mixSeedId);
      }

      const insertIdx = livePl.tracks.length;
      livePl.tracks.push({
        id: chosen.id || `disc-${Date.now()}-${added}`,
        title: String(chosen.title || t("pl.imported_track")),
        artist: String(chosen.artist || t("pl.unknown_artist")),
        duration: Number.isFinite(chosen.duration) && chosen.duration > 0 ? chosen.duration : null,
        bitrate: null,
        unavailable: false,
        source: "remote",
        target: String(chosen.target),
      });
      added++;

      insertIntoShufflePending(livePl, insertIdx, 1);
      renderPlaylistTabs();
      renderTrackList();
      if (
        livePl.id === state.activePlaylistId &&
        livePl.id === state.playingPlaylistId &&
        state.currentTrackIndex >= Math.max(0, insertIdx - 3)
      ) {
        scrollActiveTrackIntoView({ smooth: true, preferTail: true });
      }
      scheduleSave();
      if (livePl.id === state.playingPlaylistId && !el.audio.paused && el.audio.src) {
        schedulePrefetchNext(state.currentTrackIndex, state.playSeq, livePl.id, 300);
      }
    }

    return added;
  }

  async function feedDiscoverTracks(pl, seedTrack, wantedCount = 2) {
    if (!invoke || !pl || !seedTrack || state.discoverFeeding) return;
    const sessionSeq = state.discoverSessionSeq;
    state.discoverFeeding = true;
    try {
      const alreadyAdded = await appendFromDiscoverPool(pl, wantedCount, sessionSeq);
      if (sessionSeq !== state.discoverSessionSeq) return;
      const stillNeeded = wantedCount - alreadyAdded;
      if (stillNeeded <= 0) return;

      const seedId = getDiscoverMixSeedId(seedTrack);
      if (!seedId) return;

      const excludeIds = [];
      const excludeTitles = [];
      for (const tr of pl.tracks) {
        const vid = extractYoutubeVideoId(tr.target);
        if (vid) {
          excludeIds.push(vid);
          const origMix = state.discoverMixSeeds.get(vid);
          if (origMix && origMix !== vid) excludeIds.push(origMix);
        }
        if (tr.title) excludeTitles.push(composeDiscoverDedupLabel(tr.title, tr.artist));
      }
      const recentArtists = pl.tracks
        .slice(-2)
        .map((tr) => `${tr.artist || ""}||${tr.title || ""}`)
        .filter((s) => s !== "||");

      const originalSeed = pl.tracks[0] || seedTrack;
      const anchorId = getDiscoverMixSeedId(originalSeed);
      const strict = Boolean(state.discoverStrict);
      const activeTags = strict ? state.discoverTags.slice(0, 8) : [];
      const avoidArtists = state.discoverSkippedArtists.slice(-10);

      // In Strict mode, keep original seed (`tracks[0]`) as anchor AND pair it in parallel
      // with a rotating peer artist already discovered in this session (or a `♪+` saved track).
      // That prevents exhausting the ~6 non-seed artists inside a single RD<seed> Mix while
      // staying tightly anchored to the original genre (no random-walk drift!).
      let effectiveSeedId = seedId;
      let effectiveSeedDuration = Number.isFinite(seedTrack.duration) ? seedTrack.duration : null;
      let mutSeedId = effectiveSeedId;
      let mutSeedDuration = effectiveSeedDuration;
      if (strict && anchorId) {
        const likedIds = state.discoverLikedTrackIds
          .map((id) => state.discoverMixSeeds.get(id) || id)
          .filter((id) => id && id !== anchorId);
        const seedArtistLow = String(originalSeed?.artist || "").trim().toLowerCase();
        const peerCandidates = [];
        const seenPeerArtists = new Set();
        // Keep Strict peer rotation anchored to the first ~8 closest peer artists discovered
        // directly around the seed (plus any `♪+` saved tracks) so long sessions never drift away.
        for (let i = 1; i < pl.tracks.length && peerCandidates.length < 8; i++) {
          const tr = pl.tracks[i];
          const vid = getDiscoverMixSeedId(tr);
          if (!vid || vid === anchorId) continue;
          const artLow = String(tr.artist || "").trim().toLowerCase();
          if (seedArtistLow && artLow && (artLow === seedArtistLow || artLow.includes(seedArtistLow))) {
            continue;
          }
          const sig = `${tr.artist || ""}||${tr.title || ""}`;
          if (state.discoverSkippedArtists.includes(sig)) continue;
          const artKey = artLow || vid;
          if (!seenPeerArtists.has(artKey)) {
            seenPeerArtists.add(artKey);
            peerCandidates.push({ id: vid, duration: tr.duration });
          }
        }

        if (likedIds.length > 0 && pl.tracks.length >= 4 && state.discoverPeerCursor % 2 === 0) {
          mutSeedId = likedIds[likedIds.length - 1];
          state.discoverPeerCursor++;
        } else if (peerCandidates.length > 0 && pl.tracks.length >= 4) {
          const picked = peerCandidates[state.discoverPeerCursor % peerCandidates.length];
          state.discoverPeerCursor++;
          mutSeedId = picked.id;
          if (Number.isFinite(picked.duration)) mutSeedDuration = picked.duration;
        } else {
          mutSeedId = anchorId;
          mutSeedDuration = Number.isFinite(originalSeed.duration)
            ? originalSeed.duration
            : effectiveSeedDuration;
        }
      }

      let items = await invoke("discover_related", {
        seedVideoId: mutSeedId,
        anchorVideoId: strict ? anchorId || null : null,
        seedDuration: mutSeedDuration,
        seedTitle: originalSeed ? String(originalSeed.title || "") : null,
        seedArtist: originalSeed ? String(originalSeed.artist || "") : null,
        strictMode: strict,
        tags: activeTags,
        avoidArtists,
        recentArtists,
        excludeIds,
        excludeTitles,
        limit: 12,
      });

      // Fallback to original session seed if the tail track yielded no fresh related tracks
      if ((!Array.isArray(items) || items.length === 0) && pl.tracks.length > 1) {
        const firstId = anchorId;
        if (firstId && firstId !== mutSeedId) {
          items = await invoke("discover_related", {
            seedVideoId: firstId,
            anchorVideoId: null,
            seedDuration: Number.isFinite(originalSeed.duration) ? originalSeed.duration : null,
            seedTitle: originalSeed ? String(originalSeed.title || "") : null,
            seedArtist: originalSeed ? String(originalSeed.artist || "") : null,
            strictMode: strict,
            tags: activeTags,
            avoidArtists,
            recentArtists,
            excludeIds,
            excludeTitles,
            limit: 12,
          });
        }
      }

      if (sessionSeq !== state.discoverSessionSeq) return;
      // Ensure this Discover playlist is still the active Discover instance
      const currentDiscover = state.playlists.find((p) => p.id === pl.id && p.isDiscover);
      if (!currentDiscover) return;

      if (Array.isArray(items) && items.length > 0) {
        state.discoverPool.push(...items);
        const addedNow = await appendFromDiscoverPool(currentDiscover, stillNeeded, sessionSeq);
        if (sessionSeq !== state.discoverSessionSeq) return;
        if (addedNow > 0) {
          setStatus(
            t("status.discover_added", { count: alreadyAdded + addedNow }),
            !el.audio.paused && el.audio.src ? "playing" : ""
          );
        }
      } else if (alreadyAdded === 0) {
        setStatus(t("status.discover_empty"), !el.audio.paused && el.audio.src ? "playing" : "");
      }
    } catch (_) {
      // Non-fatal: seed track keeps playing cleanly
    } finally {
      if (sessionSeq === state.discoverSessionSeq) {
        state.discoverFeeding = false;
        if (state.discoverPoolStale) {
          state.discoverPool = [];
          state.discoverPoolStale = false;
        }
      }
    }
  }

  const DISCOVER_LOOKAHEAD = 2;

  function maybeTopUpDiscover(pl, currentIdx) {
    if (!pl || !pl.isDiscover || state.discoverFeeding) return;
    const remainingAhead = Math.max(0, pl.tracks.length - 1 - currentIdx);
    const needed = DISCOVER_LOOKAHEAD - remainingAhead;

    if (needed > 0) {
      const seed = pl.tracks[currentIdx] || pl.tracks[pl.tracks.length - 1];
      if (seed && seed.source === "remote") {
        feedDiscoverTracks(pl, seed, needed);
      }
    }
  }

  function startDiscoverSession(seedTrack) {
    if (!seedTrack || !seedTrack.target) return;
    state.discoverPool = [];
    state.discoverPoolStale = false;
    state.discoverFeeding = false;
    state.discoverTags = [];
    state.discoverManualTags = new Set();
    state.discoverDismissedTags = new Set();
    state.discoverTagsLoading = false;
    cancelDiscoverTagsSwap();
    state.discoverTagSeq++;
    state.discoverSessionSeq++;
    state.discoverPeerCursor = 0;
    state.discoverLikedTrackIds = [];
    state.discoverSkippedArtists = [];
    state.discoverMixSeeds = new Map();

    const oldDiscover = state.playlists.find(
      (p) => p.isDiscover || p.id === DISCOVER_PLAYLIST_ID
    );
    if (oldDiscover) {
      if (state.shufflePlaylistId === oldDiscover.id) {
        clearShuffleQueue();
      }
      state.playlists = state.playlists.filter((p) => p.id !== oldDiscover.id);
    }

    const discoverPl = {
      id: DISCOVER_PLAYLIST_ID,
      name: t("discover.tab_name"),
      isDiscover: true,
      tracks: [seedTrack],
    };
    state.playlists.push(discoverPl);
    state.activePlaylistId = DISCOVER_PLAYLIST_ID;
    state.filterQuery = "";
    el.filterInput.value = "";
    renderPlaylistTabs();
    renderTrackList();
    updateModeButtons();
    scheduleSave();
    setStatus(t("status.discover_started", { title: seedTrack.title }), "loading");

    // Start playing the chosen seed immediately, queue 2 curated related tracks,
    // and extract consensus genre/era tags in the background (0ms playback delay)
    playTrackAt(0, DISCOVER_PLAYLIST_ID);
    feedDiscoverTracks(discoverPl, seedTrack, 2);
    loadDiscoverTagsForSeed(seedTrack);
  }

  async function launchDiscoverPicker() {
    if (!invoke) return;
    const ok = await confirmReplaceDiscoverIfNeeded();
    if (!ok) return;
    openDiscoverModal();
  }

  async function launchDiscoverFromTrack(track) {
    if (!invoke || !track || track.source !== "remote") return;
    const ok = await confirmReplaceDiscoverIfNeeded();
    if (!ok) return;
    startDiscoverSession({
      ...track,
      id: track.id || `disc-${Date.now()}`,
      unavailable: false,
    });
  }

  if (el.btnDiscover) {
    el.btnDiscover.addEventListener("click", launchDiscoverPicker);
  }
  if (el.discoverModeStrict) {
    el.discoverModeStrict.addEventListener("click", () => setDiscoverStrictMode(true));
  }
  if (el.discoverModeFree) {
    el.discoverModeFree.addEventListener("click", () => setDiscoverStrictMode(false));
  }
  if (el.discoverModalStrict) {
    el.discoverModalStrict.addEventListener("click", () => setDiscoverStrictMode(true));
  }
  if (el.discoverModalFree) {
    el.discoverModalFree.addEventListener("click", () => setDiscoverStrictMode(false));
  }
  if (el.btnDiscoverTagsMore) {
    el.btnDiscoverTagsMore.addEventListener("click", (ev) => {
      ev.stopPropagation();
      openDiscoverTagsPopover();
    });
  }
  if (el.discoverTagsBackdrop) {
    el.discoverTagsBackdrop.addEventListener("pointerdown", (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      closeDiscoverTagsPopover();
      armCtxDismissSwallow();
    });
  }
  if (el.discoverBar && typeof ResizeObserver !== "undefined") {
    const discoverBarResizeObserver = new ResizeObserver(() => {
      if (!el.discoverBar.classList.contains("hidden")) {
        layoutDiscoverTagChips();
      }
    });
    discoverBarResizeObserver.observe(el.discoverBar);
  }
  if (el.btnDiscoverAddTag && el.discoverTagInput) {
    const closeTagInput = () => {
      el.discoverTagInput.value = "";
      el.discoverTagInput.classList.add("hidden");
      layoutDiscoverTagChips();
    };
    el.btnDiscoverAddTag.addEventListener("click", () => {
      closeDiscoverTagsPopover();
      el.discoverTagInput.classList.remove("hidden");
      layoutDiscoverTagChips();
      el.discoverTagInput.focus();
    });
    el.discoverTagInput.addEventListener("keydown", (ev) => {
      if (ev.key === "Enter") {
        ev.preventDefault();
        addDiscoverTag(el.discoverTagInput.value);
        closeTagInput();
      } else if (ev.key === "Escape") {
        ev.preventDefault();
        ev.stopPropagation();
        closeTagInput();
      }
    });
    el.discoverTagInput.addEventListener("blur", () => {
      if (el.discoverTagInput.value.trim()) {
        addDiscoverTag(el.discoverTagInput.value);
      }
      closeTagInput();
    });
  }
  if (el.discoverX) el.discoverX.addEventListener("click", closeDiscoverModal);
  if (el.discoverCancel) el.discoverCancel.addEventListener("click", closeDiscoverModal);
  if (el.discoverModal) {
    el.discoverModal.addEventListener("click", (ev) => {
      if (ev.target === el.discoverModal) closeDiscoverModal();
    });
  }
  if (el.discoverForm) {
    el.discoverForm.addEventListener("submit", async (ev) => {
      ev.preventDefault();
      if (!invoke) return;
      const raw = el.discoverInput.value.trim();
      if (!raw) return;
      const mySeq = ++state.discoverSearchSeq;
      el.discoverGo.disabled = true;

      try {
        if (looksLikeUrl(raw)) {
          renderDiscoverModalMessage(t("discover.resolving"));
          const res = await invoke("resolve_playlist", { url: normalizeUrlInput(raw) });
          if (mySeq !== state.discoverSearchSeq) return;
          const first = res?.tracks?.[0];
          if (!first) {
            renderDiscoverModalMessage(t("discover.empty"));
            return;
          }
          closeDiscoverModal();
          startDiscoverSession(first);
          return;
        }

        renderDiscoverModalMessage(t("discover.searching"));
        const items = await invoke("search_youtube", { query: raw });
        if (mySeq !== state.discoverSearchSeq) return;
        renderDiscoverSeedChoices(items);
      } catch (err) {
        if (mySeq !== state.discoverSearchSeq) return;
        renderDiscoverModalMessage(String(err || t("discover.empty")));
      } finally {
        if (mySeq === state.discoverSearchSeq) {
          el.discoverGo.disabled = false;
        }
      }
    });
  }

  el.btnRenamePl.addEventListener("click", () => startRenamePlaylist());

  el.btnDelPl.addEventListener("click", () => {
    deletePlaylistById(state.activePlaylistId);
  });

  // Skin-matched confirmation modal
  let activeConfirmResolve = null;

  function closeConfirmModal(accepted) {
    if (!el.confirmModal || el.confirmModal.classList.contains("hidden")) return;
    el.confirmModal.classList.add("hidden");
    el.confirmModal.setAttribute("aria-hidden", "true");
    const resolve = activeConfirmResolve;
    activeConfirmResolve = null;
    if (resolve) resolve(Boolean(accepted));
  }

  function askConfirm({
    title,
    message,
    okLabel,
    cancelLabel,
    diagText = null,
    danger = true,
    variant = null,
  }) {
    if (!el.confirmModal) return Promise.resolve(false);
    hideContextMenu();
    const resolvedVariant = variant || (danger ? "danger" : "info");
    if (el.confirmCard) {
      el.confirmCard.classList.toggle("is-danger", resolvedVariant === "danger");
      el.confirmCard.classList.toggle("is-discover", resolvedVariant === "discover");
      el.confirmCard.classList.toggle("is-info", resolvedVariant === "info");
    }
    el.confirmTitle.textContent = title;
    el.confirmMessage.textContent = message;
    if (el.confirmDiag) {
      if (diagText) {
        el.confirmDiag.textContent = diagText;
        el.confirmDiag.classList.remove("hidden");
      } else {
        el.confirmDiag.textContent = "";
        el.confirmDiag.classList.add("hidden");
      }
    }
    el.confirmOk.textContent = okLabel;
    el.confirmOk.classList.toggle("confirm-btn-danger", resolvedVariant === "danger");
    el.confirmOk.classList.toggle("confirm-btn-discover", resolvedVariant === "discover");
    el.confirmOk.classList.toggle("confirm-btn-info", resolvedVariant === "info");
    if (cancelLabel === null) {
      el.confirmCancel.classList.add("hidden");
      el.confirmCancel.textContent = "";
    } else {
      el.confirmCancel.classList.remove("hidden");
      el.confirmCancel.textContent = cancelLabel;
    }
    el.confirmModal.classList.remove("hidden");
    el.confirmModal.setAttribute("aria-hidden", "false");
    return new Promise((resolve) => {
      activeConfirmResolve = resolve;
    });
  }

  function showInfoModal({ title, message, okLabel = "OK" }) {
    return askConfirm({
      title,
      message,
      okLabel,
      cancelLabel: null,
      danger: false,
    });
  }

  async function handleBackendPlaybackError(err, isPlayingNow) {
    const raw = String(err || "");
    if (raw.startsWith("SOURCE_UNAVAILABLE::")) {
      const detail = raw.split("::").slice(2).join("::") || raw;
      setStatus(t("status.source_unavailable", { title: detail }), isPlayingNow ? "playing" : "error");
      return;
    }
    if (raw.startsWith("POLICY_ALERT::")) {
      state.ytdlpAlertFlag = true;
      renderEngineBadge();
      const parts = raw.split("::");
      const diag = parts[1] || "WenVox | policy_alert";
      const detail = parts.slice(2).join("::") || raw;
      setStatus(`${t("alert.yt_title")} — ${detail}`, isPlayingNow ? "playing" : "error");
      const shouldCopy = await askConfirm({
        title: t("alert.yt_title"),
        message: t("alert.yt_msg"),
        diagText: diag,
        okLabel: t("alert.copy_diag"),
        cancelLabel: t("help.close"),
        danger: false,
      });
      if (shouldCopy) {
        navigator.clipboard
          ?.writeText(diag)
          .then(() => setStatus(t("alert.diag_copied")))
          .catch(() => setStatus(t("status.copy_failed"), "error"));
      }
      return;
    }
    setStatus(`Error: ${raw}`, isPlayingNow ? "playing" : "error");
  }

  el.confirmCancel.addEventListener("click", () => closeConfirmModal(false));
  el.confirmOk.addEventListener("click", () => closeConfirmModal(true));
  el.confirmModal.addEventListener("click", (ev) => {
    if (ev.target === el.confirmModal) closeConfirmModal(false);
  });

  // Keyboard Shortcuts & Tips Modal (click on WenVox logo)
  function isShortcutsOpen() {
    return el.shortcutsModal && !el.shortcutsModal.classList.contains("hidden");
  }

  function closeShortcutsModal() {
    if (!isShortcutsOpen()) return;
    el.shortcutsModal.classList.add("hidden");
    el.shortcutsModal.setAttribute("aria-hidden", "true");
  }

  function openShortcutsModal() {
    if (!el.shortcutsModal) return;
    hideContextMenu();
    el.shortcutsTitle.textContent = t("help.title");
    el.shortcutsTagline.textContent = t("help.tagline");
    el.shortcutsClose.textContent = t("help.close");
    el.shortcutsList.textContent = "";

    const rows = [
      ["help.k_play", "help.d_play"],
      ["help.k_nav", "help.d_nav"],
      ["help.k_paste", "help.d_paste"],
      ["help.k_search", "help.d_search"],
      ["help.k_autocomplete", "help.d_autocomplete"],
      ["help.k_esc", "help.d_esc"],
      ["help.k_filter", "help.d_filter"],
      ["help.k_scale", "help.d_scale"],
      ["help.k_wheel", "help.d_wheel"],
      ["help.k_rename", "help.d_rename"],
      ["help.k_reset", "help.d_reset"],
      ["help.k_lcd", "help.d_lcd"],
      ["help.k_ctx", "help.d_ctx"],
    ];

    for (const [kKey, dKey] of rows) {
      const row = document.createElement("div");
      row.className = "shortcut-row";

      const desc = document.createElement("span");
      desc.className = "shortcut-desc";
      desc.textContent = t(dKey);

      const keysWrap = document.createElement("span");
      keysWrap.className = "shortcut-keys";
      const kbd = document.createElement("kbd");
      kbd.className = "shortcut-kbd";
      const rawShortcut = t(kKey);
      kbd.textContent = isMacOS ? rawShortcut.replace(/\bCtrl\b/g, "⌘") : rawShortcut;
      keysWrap.appendChild(kbd);

      row.append(desc, keysWrap);
      el.shortcutsList.appendChild(row);
    }

    el.shortcutsModal.classList.remove("hidden");
    el.shortcutsModal.setAttribute("aria-hidden", "false");
    requestAnimationFrame(() => el.shortcutsClose.focus());
  }

  if (el.btnBrandHelp) {
    el.btnBrandHelp.addEventListener("click", openShortcutsModal);
  }
  el.shortcutsClose.addEventListener("click", closeShortcutsModal);
  el.shortcutsX.addEventListener("click", closeShortcutsModal);
  el.shortcutsModal.addEventListener("click", (ev) => {
    if (ev.target === el.shortcutsModal) closeShortcutsModal();
  });

  el.btnClearPl.addEventListener("click", async () => {
    const pl = getActivePlaylist();
    if (pl.isDiscover) return;
    if (pl.tracks.length === 0) {
      setStatus(t("status.already_empty"), "");
      return;
    }
    const countText =
      pl.tracks.length === 1 ? t("pl.track_one") : t("pl.track_many", { count: pl.tracks.length });
    const confirmed = await askConfirm({
      title: t("confirm.clear_title"),
      message: t("confirm.clear_msg", { name: pl.name, count: countText }),
      okLabel: t("confirm.clear_ok"),
      cancelLabel: t("confirm.cancel"),
    });
    if (!confirmed) return;

    pl.tracks = [];
    if (pl.id === state.playingPlaylistId) {
      stopPlayback();
    } else if (pl.id === state.loadingPlaylistId) {
      state.playSeq++;
      state.loadingPlaylistId = null;
      state.loadingTrackIndex = -1;
      syncLoadingIndicators();
    }
    renderTrackList();
    scheduleSave();
    setStatus(t("status.cleared"), "");
  });

  // Export & Import shareable playlists (.wenvox.json; also accepts legacy .wenamp.json & .buenamp.json)
  function isSafeRemoteUrl(raw) {
    if (typeof raw !== "string" || raw.length === 0 || raw.length > 2048) return false;
    try {
      const u = new URL(raw);
      if (u.protocol !== "https:") return false;
      if (u.username || u.password) return false;
      const host = u.hostname.toLowerCase();
      if (
        !host ||
        host === "localhost" ||
        host.endsWith(".localhost") ||
        host.endsWith(".local") ||
        host.endsWith(".internal") ||
        /^(127\.|10\.|192\.168\.|169\.254\.|0\.)/.test(host) ||
        /^172\.(1[6-9]|2\d|3[0-1])\./.test(host)
      ) {
        return false;
      }
      return true;
    } catch (_) {
      return false;
    }
  }

  function sanitizeFilenameStem(name) {
    const clean = (name || "playlist")
      .normalize("NFD")
      .replace(/[\u0300-\u036f]/g, "")
      .replace(/[^a-zA-Z0-9_-]+/g, "_")
      .replace(/^_+|_+$/g, "")
      .slice(0, 48);
    return clean || "playlist";
  }

  el.btnExportPl.addEventListener("click", async () => {
    const pl = getActivePlaylist();
    const remoteTracks = pl.tracks
      .filter((t) => t.source === "remote" && isSafeRemoteUrl(t.target))
      .map((t) => ({
        title: String(t.title || "Sin título").slice(0, 200),
        artist: String(t.artist || "Desconocido").slice(0, 120),
        duration: Number.isFinite(t.duration) && t.duration > 0 ? t.duration : null,
        url: t.target,
      }));

    if (remoteTracks.length === 0) {
      setStatus(t("status.export_empty"), "");
      return;
    }

    const skippedLocal = pl.tracks.length - remoteTracks.length;
    const payload = {
      format: "wenvox-playlist",
      version: 1,
      name: pl.name,
      exported_at: new Date().toISOString(),
      tracks: remoteTracks,
    };
    const jsonContent = JSON.stringify(payload, null, 2);
    const suggestedName = `${sanitizeFilenameStem(pl.name)}.wenvox.json`;

    try {
      if (typeof window.showSaveFilePicker === "function") {
        const handle = await window.showSaveFilePicker({
          suggestedName,
          types: [
            {
              description: "Playlist de WenVox",
              accept: { "application/json": [".wenvox.json", ".wenamp.json", ".json"] },
            },
          ],
        });
        const writable = await handle.createWritable();
        await writable.write(jsonContent);
        await writable.close();
        const extra = skippedLocal > 0 ? t("status.export_skipped", { count: skippedLocal }) : "";
        setStatus(t("status.export_ok", { name: pl.name, count: remoteTracks.length, extra }));
        return;
      }

      if (invoke) {
        const savedPath = await invoke("export_playlist_file", {
          name: pl.name,
          jsonContent,
        });
        setStatus(t("status.export_saved", { path: savedPath }));
      }
    } catch (err) {
      if (err && err.name === "AbortError") return;
      // Fallback to confined data/exports/ if picker is unavailable
      if (invoke) {
        try {
          const savedPath = await invoke("export_playlist_file", {
            name: pl.name,
            jsonContent,
          });
          setStatus(t("status.export_saved", { path: savedPath }));
          return;
        } catch (_) {}
      }
      setStatus(t("status.export_err", { err: String(err) }), "error");
    }
  });

  el.btnImportPl.addEventListener("click", () => {
    el.importFileInput.value = "";
    el.importFileInput.click();
  });

  el.importFileInput.addEventListener("change", async () => {
    const file = el.importFileInput.files?.[0];
    if (!file) return;
    if (file.size > 1024 * 1024) {
      setStatus(t("status.import_too_big"), "error");
      return;
    }

    try {
      const text = await file.text();
      const parsed = JSON.parse(text);
      if (!parsed || typeof parsed !== "object" || !Array.isArray(parsed.tracks)) {
        setStatus(t("status.import_invalid"), "error");
        return;
      }

      const importedTracks = [];
      for (const raw of parsed.tracks.slice(0, 500)) {
        if (!raw || typeof raw !== "object") continue;
        const url = typeof raw.url === "string" ? raw.url.trim() : typeof raw.target === "string" ? raw.target.trim() : "";
        if (!isSafeRemoteUrl(url)) continue;
        const title = String(raw.title || t("pl.imported_track")).replace(/[\x00-\x1f]/g, " ").trim().slice(0, 200);
        const artist = String(raw.artist || t("pl.unknown_artist")).replace(/[\x00-\x1f]/g, " ").trim().slice(0, 120);
        const duration =
          typeof raw.duration === "number" && Number.isFinite(raw.duration) && raw.duration > 0
            ? raw.duration
            : null;
        importedTracks.push({
          id: `imp-${Date.now()}-${importedTracks.length}`,
          title: title || t("pl.imported_track"),
          artist: artist || t("pl.unknown_artist"),
          duration,
          bitrate: null,
          source: "remote",
          target: url,
        });
      }

      if (importedTracks.length === 0) {
        setStatus(t("status.import_no_tracks"), "error");
        return;
      }

      const rawName =
        typeof parsed.name === "string" && parsed.name.trim()
          ? parsed.name.replace(/[\x00-\x1f]/g, " ").trim().slice(0, 48)
          : file.name.replace(/\.(wenvox|wenamp|buenamp)\.json$/i, "").replace(/\.json$/i, "").slice(0, 48) || t("pl.imported_name");

      const newId = `pl-${Date.now()}`;
      const importedPl = { id: newId, name: rawName, isDiscover: false, lastAddedAt: 0, tracks: importedTracks };
      touchPlaylistAdded(importedPl);
      state.playlists.push(importedPl);
      closePlaylistPicker();
      state.lastNormalPlaylistId = newId;
      state.activePlaylistId = newId;
      state.filterQuery = "";
      el.filterInput.value = "";
      renderPlaylistTabs();
      renderTrackList();
      updateModeButtons();
      scheduleSave();
      setStatus(t("status.import_ok", { name: rawName, count: importedTracks.length }));
    } catch (_) {
      setStatus(t("status.import_read_err"), "error");
    }
  });

  // Skin selector (re-scans skins/ live on open so newly dropped .css files appear immediately)
  el.skinSelect.addEventListener("pointerdown", () => {
    refreshSkinsDropdown().catch(() => {});
  });
  el.skinSelect.addEventListener("focus", () => {
    refreshSkinsDropdown().catch(() => {});
  });
  el.skinSelect.addEventListener("change", () => {
    loadSkin(el.skinSelect.value);
  });

  // Window controls
  el.btnMin.addEventListener("click", () => {
    currentWindow?.minimize().catch(() => {});
  });

  el.btnClose.addEventListener("click", () => {
    currentWindow?.close().catch(() => {});
  });

  async function togglePin() {
    state.isPinned = !state.isPinned;
    el.btnPin.classList.toggle("active", state.isPinned);
    try {
      if (invoke) {
        await invoke("set_window_pinned", { pinned: state.isPinned });
      } else {
        await currentWindow?.setAlwaysOnTop(state.isPinned);
      }
    } catch (_) {}
  }

  el.btnPin.addEventListener("click", togglePin);

  // Custom Context Menu (blocks WebView2 browser menu outside text inputs)
  function isContextMenuOpen() {
    return el.ctxMenu && !el.ctxMenu.classList.contains("hidden");
  }

  function hideContextMenu() {
    if (el.ctxBackdrop) {
      el.ctxBackdrop.classList.add("hidden");
    }
    if (!el.ctxMenu) return;
    el.ctxMenu.classList.add("hidden");
    el.ctxMenu.setAttribute("aria-hidden", "true");
    el.ctxMenu.textContent = "";
  }

  const CTX_ICON_PATHS = {
    play: "M4 2.8L12.5 8L4 13.2Z",
    top: "M3 3h10M8 13V5.5M5 8.5L8 5.5l3 3",
    bottom: "M3 13h10M8 3v7.5M5 7.5L8 10.5l3-3",
    send: "M5 12.2a1.7 1.7 0 1 1-3.4 0 1.7 1.7 0 0 1 3.4 0ZM5 12.2V4.5l6.5-1.5v3.8M11.5 9.2v4.6M9.2 11.5h4.6",
    discover: "M8.3 1.8C8.3 1.8 11.4 4.5 11.4 7.3c0 .8-.2 1.4-.5 1.9.8-.6 1.3-1.6 1.4-2.8 1.2 1.2 1.9 2.7 1.9 4.2 0 2.8-2.4 4.4-5.4 4.4S3.4 13.4 3.4 10.6c0-1.9 1.2-3.4 2.1-4.6.2 1 .6 1.7 1.2 2.1-.3-1.8.6-4.4 1.6-6.3Z",
    link: "M6.5 9.5l3-3M5.3 11.8l-1.1 1.1a2.4 2.4 0 0 1-3.4-3.4l2.1-2.1a2.4 2.4 0 0 1 3.4 0M10.7 4.2l1.1-1.1a2.4 2.4 0 0 1 3.4 3.4l-2.1 2.1a2.4 2.4 0 0 1-3.4 0",
    trash: "M2.8 4.2h10.4M6 4.2V2.7h4v1.5M4.5 4.2l.6 9h5.8l.6-9",
    mini: "M2.2 5.2h11.6v5.6H2.2Z M4.6 8h2.6M10.8 8h.8",
    pin: "M9.5 2.5l4 4-1.5 1.5-1.2-.3-2.6 2.6.4 1.8-1 1-2.7-2.7-2.4 2.4L2.5 13.5l2.4-2.4-2.7-2.7 1-1 1.8.4 2.6-2.6-.3-1.2Z",
    eq: "M3.5 3v10M8 3v10M12.5 3v10M2.2 6h2.6M6.7 10.2h2.6M11.2 5.2h2.6",
    list: "M2.8 4.2h10.4M2.8 8h10.4M2.8 11.8h6.8",
    search: "M7 11.4a4.4 4.4 0 1 0 0-8.8 4.4 4.4 0 0 0 0 8.8ZM10.4 10.4L13.5 13.5",
    scale: "M2.8 6V2.8H6M13.2 10v3.2H10M2.8 2.8l4 4M13.2 13.2l-4-4",
    globe: "M8 2a6 6 0 1 0 0 12 6 6 0 0 0 0-12ZM2.3 6.2h11.4M2.3 9.8h11.4M8 2c1.7 1.6 2.6 3.7 2.6 6S9.7 12.4 8 14c-1.7-1.6-2.6-3.7-2.6-6S6.3 3.6 8 2Z",
    update: "M13.2 8a5.2 5.2 0 1 1-1.3-3.4M13.2 2.5v2.7h-2.7",
    back: "M10.5 3.5L5.8 8l4.7 4.5",
    edit: "M10.8 2.5l2.7 2.7-7.8 7.8H3v-2.7l7.8-7.8Z",
    copy: "M5.4 5.4h7.8v7.8H5.4Z M2.8 10.6V2.8h7.8",
    export: "M8 10V2.8M5 5.6L8 2.8l3 2.8M3 10.5v2.7h10v-2.7",
    plus: "M8 3.2v9.6M3.2 8h9.6",
    minus: "M3.2 8h9.6",
    music: "M5.5 12.2a1.8 1.8 0 1 1-3.6 0 1.8 1.8 0 0 1 3.6 0ZM13.2 10.8a1.8 1.8 0 1 1-3.6 0 1.8 1.8 0 0 1 3.6 0ZM5.5 12.2V4.4l7.7-1.6v8",
  };

  function createCtxIconSvg(iconName) {
    const d = CTX_ICON_PATHS[iconName];
    if (!d) return null;
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "0 0 16 16");
    svg.setAttribute("fill", "none");
    svg.setAttribute("stroke", "currentColor");
    svg.setAttribute("stroke-width", "1.55");
    svg.setAttribute("stroke-linecap", "round");
    svg.setAttribute("stroke-linejoin", "round");
    svg.setAttribute("aria-hidden", "true");
    const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
    path.setAttribute("d", d);
    svg.appendChild(path);
    return svg;
  }

  function showContextMenu(x, y, items) {
    if (!el.ctxMenu || !items || items.length === 0) return;
    el.ctxMenu.textContent = "";
    const anyIcons = items.some((it) => !it.sep && it.icon);

    for (const item of items) {
      if (item.sep) {
        const sep = document.createElement("div");
        sep.className = "ctx-sep";
        sep.setAttribute("role", "separator");
        el.ctxMenu.appendChild(sep);
        continue;
      }
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className =
        "ctx-item" +
        (item.danger ? " danger" : "") +
        (item.discoverHighlight ? " discover-highlight" : "");
      btn.setAttribute("role", "menuitem");
      if (item.disabled) btn.disabled = true;

      if (anyIcons) {
        const iconSlot = document.createElement("span");
        iconSlot.className = "ctx-item-icon";
        const svg = item.icon ? createCtxIconSvg(item.icon) : null;
        if (svg) iconSlot.appendChild(svg);
        btn.appendChild(iconSlot);
      }

      const rawLabel = String(item.label || "");
      const hasArrowSuffix = /[\s\u00a0]*[▸›]\s*$/.test(rawLabel);
      const cleanLabel = rawLabel.replace(/[\s\u00a0]*[▸›]\s*$/, "").replace(/^[\s]*[◂‹]\s*/, "");

      const label = document.createElement("span");
      label.className = "ctx-item-label";
      label.textContent = cleanLabel || rawLabel;
      btn.appendChild(label);

      if (item.checked) {
        const chk = document.createElement("span");
        chk.className = "ctx-item-check";
        chk.textContent = "✓";
        btn.appendChild(chk);
      } else if (item.shortcut) {
        const sc = document.createElement("span");
        sc.className = "ctx-item-kbd";
        sc.textContent = item.shortcut;
        btn.appendChild(sc);
      } else if (item.hasSubmenu || hasArrowSuffix) {
        const arr = document.createElement("span");
        arr.className = "ctx-item-arrow";
        arr.textContent = "›";
        btn.appendChild(arr);
      }

      btn.addEventListener("click", (ev) => {
        ev.stopPropagation();
        if (!item.keepOpen) hideContextMenu();
        if (!item.disabled && typeof item.action === "function") {
          item.action();
        }
      });
      el.ctxMenu.appendChild(btn);
    }

    if (el.ctxBackdrop) {
      el.ctxBackdrop.classList.remove("hidden");
    }
    el.ctxMenu.classList.remove("hidden");
    el.ctxMenu.setAttribute("aria-hidden", "false");

    const rect = el.ctxMenu.getBoundingClientRect();
    const margin = 6;
    const clampedX = Math.max(margin, Math.min(x, window.innerWidth - rect.width - margin));
    const clampedY = Math.max(margin, Math.min(y, window.innerHeight - rect.height - margin));
    el.ctxMenu.style.left = `${Math.round(clampedX)}px`;
    el.ctxMenu.style.top = `${Math.round(clampedY)}px`;
  }

  function applyLanguage(pref, notify = false) {
    state.language = pref || "auto";
    if (i18n) {
      i18n.setPreference(state.language);
    }
    syncEqUI();
    renderPlaylistTabs();
    renderTrackList();
    updateTimeDisplay();
    renderEngineBadge();
    const pl = getPlayingPlaylist();
    const active = pl && state.currentTrackIndex >= 0 ? pl.tracks[state.currentTrackIndex] : null;
    updateMarquee(formatLcdTitle(active), active ? active.title : "WenVox");
    if (notify && i18n) {
      setStatus(t("status.lang_changed", { label: i18n.getLanguageLabel(state.language) }));
      scheduleSave();
    }
  }

  function showLanguageMenu(x, y) {
    if (!i18n) return;
    const items = [
      {
        label: t("ctx.back"),
        icon: "back",
        keepOpen: true,
        action: () => showDeckContextMenu(x, y),
      },
      { sep: true },
    ];
    for (const lang of i18n.LANGUAGES) {
      const label = lang.id === "auto" ? i18n.getLanguageLabel("auto") : lang.label;
      items.push({
        label,
        checked: state.language === lang.id,
        action: () => applyLanguage(lang.id, true),
      });
    }
    showContextMenu(x, y, items);
  }

  function showScaleMenu(x, y) {
    const curPct = Math.round(state.uiScale * 100);
    const items = [
      {
        label: t("ctx.back"),
        icon: "back",
        keepOpen: true,
        action: () => showDeckContextMenu(x, y),
      },
      { sep: true },
      {
        label: t("ctx.scale_up"),
        icon: "plus",
        shortcut: isMacOS ? "⌘+" : "Ctrl++",
        disabled: state.uiScale >= MAX_UI_SCALE - 0.001,
        action: () => applyUiScale(state.uiScale + UI_SCALE_STEP, true),
      },
      {
        label: t("ctx.scale_down"),
        icon: "minus",
        shortcut: isMacOS ? "⌘-" : "Ctrl+-",
        disabled: state.uiScale <= DEFAULT_UI_SCALE + 0.001,
        action: () => applyUiScale(state.uiScale - UI_SCALE_STEP, true),
      },
      { sep: true },
    ];
    for (const preset of UI_SCALE_PRESETS) {
      const pct = Math.round(preset * 100);
      const isDefault = Math.abs(preset - DEFAULT_UI_SCALE) < 0.001;
      items.push({
        label: isDefault ? t("ctx.scale_default", { pct }) : `${pct}%`,
        checked: curPct === pct,
        action: () => applyUiScale(preset, true),
      });
    }
    showContextMenu(x, y, items);
  }

  // Official yt-dlp Updater (strictly github.com/yt-dlp/yt-dlp + SHA-256 verified)
  function renderEngineBadge() {
    if (!el.engineBadge) return;
    const base = state.ytdlpVersion ? `yt-dlp ${state.ytdlpVersion}` : "yt-dlp";
    el.engineBadge.classList.remove("is-update", "is-alert");
    if (state.ytdlpAlertFlag) {
      el.engineBadge.textContent = `! ${base}`;
      el.engineBadge.classList.add("is-alert");
      el.engineBadge.title = t("tip.engine_alert");
    } else if (state.ytdlpUpdateAvailable && state.ytdlpLatestVersion) {
      el.engineBadge.textContent = `${base} \u2191`;
      el.engineBadge.classList.add("is-update");
      el.engineBadge.title = t("tip.engine_available", { ver: state.ytdlpLatestVersion });
    } else {
      el.engineBadge.textContent = base;
      el.engineBadge.title = t("tip.engine_update");
    }
  }

  function scheduleSilentYtdlpUpdateCheck() {
    if (!invoke) return;
    setTimeout(async () => {
      if (state.isUpdatingYtdlp) return;
      try {
        const info = await invoke("check_ytdlp_update");
        if (info && info.update_available && info.latest_version) {
          state.ytdlpUpdateAvailable = true;
          state.ytdlpLatestVersion = info.latest_version;
          renderEngineBadge();
        }
      } catch (_) {
        // Silent on offline / rate-limit
      }
    }, 3000);
  }

  async function runOfficialYtdlpUpdateFlow() {
    if (!invoke || state.isUpdatingYtdlp) return;
    const wasPlaying = !el.audio.paused && Boolean(el.audio.src);
    state.isUpdatingYtdlp = true;
    syncLoadingIndicators();
    setStatus(t("updater.checking"), "loading");

    try {
      const info = await invoke("check_ytdlp_update");
      state.isUpdatingYtdlp = false;
      syncLoadingIndicators();

      if (!info.update_available) {
        state.ytdlpUpdateAvailable = false;
        state.ytdlpLatestVersion = null;
        state.ytdlpAlertFlag = false;
        renderEngineBadge();
        const msg = t("updater.up_to_date", { ver: info.latest_version });
        setStatus(msg, wasPlaying ? "playing" : "");
        await showInfoModal({
          title: t("updater.title"),
          message: msg,
          okLabel: t("dup.ok"),
        });
        return;
      }

      state.ytdlpUpdateAvailable = true;
      state.ytdlpLatestVersion = info.latest_version;
      renderEngineBadge();

      const confirmed = await askConfirm({
        title: t("updater.title"),
        message: t("updater.confirm_msg", {
          source: info.official_source,
          current: info.current_version,
          latest: info.latest_version,
        }),
        okLabel: t("updater.confirm_ok"),
        cancelLabel: t("confirm.cancel"),
        danger: false,
      });
      if (!confirmed) {
        setStatus(t("status.ready"), wasPlaying ? "playing" : "");
        return;
      }

      state.isUpdatingYtdlp = true;
      syncLoadingIndicators();
      setStatus(t("updater.downloading"), "loading");

      const res = await invoke("update_ytdlp");
      state.ytdlpVersion = res.version;
      state.ytdlpUpdateAvailable = false;
      state.ytdlpLatestVersion = null;
      state.ytdlpAlertFlag = false;
      renderEngineBadge();
      state.streamCache.clear();
      setStatus(
        t("updater.success", { ver: res.version, sha: res.sha256_short }),
        !el.audio.paused && el.audio.src ? "playing" : ""
      );
    } catch (err) {
      setStatus(
        t("updater.error", { err: String(err || "") }),
        !el.audio.paused && el.audio.src ? "playing" : "error"
      );
    } finally {
      state.isUpdatingYtdlp = false;
      syncLoadingIndicators();
    }
  }

  if (el.engineBadge) {
    el.engineBadge.addEventListener("click", runOfficialYtdlpUpdateFlow);
  }

  function showDeckContextMenu(x, y) {
    const eqOpen = !el.eqPanel.classList.contains("hidden");
    const langShort = i18n ? i18n.getActiveLang().toUpperCase() : "ES";
    const scalePct = Math.round(state.uiScale * 100);
    showContextMenu(x, y, [
      { label: t("ctx.mini_mode"), icon: "mini", action: () => toggleMiniMode(true) },
      { label: t("ctx.pin"), icon: "pin", checked: state.isPinned, action: () => togglePin() },
      { sep: true },
      { label: t("ctx.eq"), icon: "eq", checked: eqOpen, action: () => toggleEqPanel() },
      { label: t("ctx.pl"), icon: "list", checked: !state.isShaded, action: () => togglePlaylistShade() },
      { sep: true },
      { label: t("ctx.filter"), icon: "search", shortcut: "J", action: () => toggleFilterBar(true) },
      {
        label: t("ctx.scale", { pct: scalePct }),
        icon: "scale",
        hasSubmenu: true,
        keepOpen: true,
        action: () => showScaleMenu(x, y),
      },
      {
        label: t("ctx.language", { label: langShort }),
        icon: "globe",
        hasSubmenu: true,
        keepOpen: true,
        action: () => showLanguageMenu(x, y),
      },
      { sep: true },
      {
        label: t("ctx.update_ytdlp"),
        icon: "update",
        disabled: state.isUpdatingYtdlp,
        action: () => runOfficialYtdlpUpdateFlow(),
      },
    ]);
  }

  function duplicatePlaylist(playlistId) {
    const src = state.playlists.find((p) => p.id === playlistId);
    if (!src) return;
    const copyId = `pl-${Date.now()}`;
    const copyName = `${src.name} ${t("pl.copy_suffix")}`.slice(0, 48);
    const copyTracks = src.tracks.map((tItem, i) => ({
      ...tItem,
      id: `dup-${Date.now()}-${i}`,
    }));
    const dupPl = {
      id: copyId,
      name: copyName,
      isDiscover: false,
      lastAddedAt: 0,
      tracks: copyTracks,
    };
    if (copyTracks.length > 0) {
      touchPlaylistAdded(dupPl);
    }
    state.playlists.push(dupPl);
    closePlaylistPicker();
    state.lastNormalPlaylistId = copyId;
    state.activePlaylistId = copyId;
    state.filterQuery = "";
    el.filterInput.value = "";
    renderPlaylistTabs();
    renderTrackList();
    updateModeButtons();
    scheduleSave();
    setStatus(t("status.duplicated", { name: src.name, count: copyTracks.length }));
  }

  function sendTrackToPlaylist(track, targetPlaylistId, sourceRowEl = null) {
    const dest = state.playlists.find((p) => p.id === targetPlaylistId);
    if (!dest || !track) return;
    const key = canonicalTrackKey(track.source, track.target);
    const alreadyExists = dest.tracks.some((item) => canonicalTrackKey(item.source, item.target) === key);
    if (alreadyExists) {
      setStatus(t("status.already_in_pl", { name: dest.name }));
      return;
    }
    const startIdx = dest.tracks.length;
    dest.tracks.push({
      ...track,
      id: `cp-${Date.now()}-${Math.floor(Math.random() * 10000)}`,
    });
    touchPlaylistAdded(dest);
    insertIntoShufflePending(dest, startIdx, 1);
    renderPlaylistTabs();
    scheduleSave();
    setStatus(t("status.sent_to_pl", { name: dest.name }));

    const activePl = getActivePlaylist();
    if (activePl && activePl.isDiscover) {
      // Positive human reinforcement only when saved during Strict mode (Free-mode saves never taint Strict anchor)
      const likedVid = extractYoutubeVideoId(track.target);
      if (likedVid && state.discoverStrict) {
        state.discoverLikedTrackIds = state.discoverLikedTrackIds.filter((id) => id !== likedVid);
        state.discoverLikedTrackIds.push(likedVid);
        if (state.discoverLikedTrackIds.length > 5) {
          state.discoverLikedTrackIds.shift();
        }
        const likedSig = `${track.artist || ""}||${track.title || ""}`;
        state.discoverSkippedArtists = state.discoverSkippedArtists.filter((s) => s !== likedSig);
      }
      const targetRow =
        sourceRowEl ||
        (() => {
          const foundIdx = activePl.tracks.findIndex(
            (item) => canonicalTrackKey(item.source, item.target) === key
          );
          return foundIdx >= 0
            ? el.trackList?.querySelector(`.track-item[data-index="${foundIdx}"]`)
            : null;
        })();
      if (targetRow) {
        spawnDiscoverEmberSweep(targetRow);
      }
    }
  }

  function showTrackContextMenu(x, y, idx) {
    const pl = getActivePlaylist();
    const track = Number.isInteger(idx) ? pl.tracks[idx] : null;
    if (!track) return;

    const items = [
      { label: t("ctx.play_now"), icon: "play", action: () => playTrackAt(idx, pl.id) },
      { sep: true },
      {
        label: t("ctx.move_top"),
        icon: "top",
        disabled: idx <= 0,
        action: () => reorderTrack(idx, 0),
      },
      {
        label: t("ctx.move_bottom"),
        icon: "bottom",
        disabled: idx >= pl.tracks.length - 1,
        action: () => reorderTrack(idx, pl.tracks.length - 1),
      },
    ];

    const otherPlaylists = state.playlists.filter((p) => p.id !== pl.id);
    if (otherPlaylists.length > 0) {
      items.push({ sep: true });
      items.push({
        label: t("ctx.send_to_pl"),
        icon: "send",
        hasSubmenu: true,
        keepOpen: true,
        discoverHighlight: Boolean(pl.isDiscover),
        action: () => showSendToPlaylistMenu(x, y, idx, track),
      });
    }

    if (track.source === "remote" && track.target) {
      items.push({ sep: true });
      items.push({
        label: t("ctx.discover_from"),
        icon: "discover",
        action: () => launchDiscoverFromTrack(track),
      });
      items.push({
        label: t("ctx.copy_link"),
        icon: "link",
        action: () => {
          navigator.clipboard
            ?.writeText(track.target)
            .then(() => setStatus(t("status.copied_url")))
            .catch(() => setStatus(t("status.copy_failed"), "error"));
        },
      });
    }

    items.push({ sep: true });
    items.push({
      label: t("ctx.remove_track"),
      icon: "trash",
      danger: true,
      action: () => removeTrack(idx),
    });

    showContextMenu(x, y, items);
  }

  function showSendToPlaylistMenu(x, y, idx, track) {
    const activePl = getActivePlaylist();
    const key = canonicalTrackKey(track.source, track.target);
    const items = [
      {
        label: t("ctx.back"),
        icon: "back",
        keepOpen: true,
        action: () => showTrackContextMenu(x, y, idx),
      },
      { sep: true },
    ];
    const destinations = sortPlaylistsByRecentAdded(
      state.playlists.filter((dest) => dest.id !== activePl.id)
    );
    for (const dest of destinations) {
      const exists = dest.tracks.some((item) => canonicalTrackKey(item.source, item.target) === key);
      items.push({
        label: dest.name,
        icon: dest.isDiscover ? "discover" : "music",
        checked: exists,
        action: () => {
          const rowEl = el.trackList?.querySelector(`.track-item[data-index="${idx}"]`);
          sendTrackToPlaylist(track, dest.id, rowEl);
        },
      });
    }
    showContextMenu(x, y, items);
  }

  document.addEventListener("contextmenu", (ev) => {
    // Allow native right-click Paste/Copy inside text inputs
    if (ev.target.closest("input, textarea")) {
      hideContextMenu();
      return;
    }

    ev.preventDefault();

    // Suppress menu in ultra-compact Mini-Pill mode (52px tall window)
    if (state.isMiniMode) {
      hideContextMenu();
      return;
    }

    const trackRow = ev.target.closest(".track-item");
    if (trackRow) {
      const idx = Number(trackRow.dataset.index);
      showTrackContextMenu(ev.clientX, ev.clientY, idx);
      return;
    }

    const tabEl = ev.target.closest(".pl-tab");
    if (tabEl) {
      const plId = tabEl.dataset.playlistId;
      if (!plId) return;
      const targetPl = state.playlists.find((p) => p.id === plId);
      const isDisc = Boolean(targetPl && (targetPl.isDiscover || targetPl.id === DISCOVER_PLAYLIST_ID));
      showContextMenu(ev.clientX, ev.clientY, [
        {
          label: t("ctx.rename_pl"),
          icon: "edit",
          shortcut: "F2",
          disabled: isDisc,
          action: () => startRenamePlaylist(plId),
        },
        {
          label: t("ctx.duplicate_pl"),
          icon: "copy",
          action: () => duplicatePlaylist(plId),
        },
        {
          label: t("ctx.export_pl"),
          icon: "export",
          action: () => {
            if (plId !== state.activePlaylistId) switchPlaylist(plId);
            el.btnExportPl.click();
          },
        },
        { sep: true },
        {
          label: t("ctx.delete_pl"),
          icon: "trash",
          danger: true,
          disabled: !isDisc && getNormalPlaylists().length <= 1,
          action: () => deletePlaylistById(plId),
        },
      ]);
      return;
    }

    // General WenVox deck/chrome context menu
    showDeckContextMenu(ev.clientX, ev.clientY);
  });

  let swallowAfterCtxDismiss = false;
  let swallowCtxTimer = null;

  function armCtxDismissSwallow() {
    swallowAfterCtxDismiss = true;
    clearTimeout(swallowCtxTimer);
    swallowCtxTimer = setTimeout(() => {
      swallowAfterCtxDismiss = false;
    }, 320);
  }

  if (el.ctxBackdrop) {
    el.ctxBackdrop.addEventListener("pointerdown", (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      hideContextMenu();
      armCtxDismissSwallow();
    });
    el.ctxBackdrop.addEventListener("contextmenu", (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      hideContextMenu();
    });
  }

  for (const evtName of ["mousedown", "pointerup", "mouseup", "click", "dblclick"]) {
    document.addEventListener(
      evtName,
      (ev) => {
        if (!swallowAfterCtxDismiss) return;
        if (ev.target.closest("#ctx-menu")) return;
        ev.preventDefault();
        ev.stopPropagation();
        if (evtName === "click") {
          swallowAfterCtxDismiss = false;
          clearTimeout(swallowCtxTimer);
        }
      },
      true
    );
  }

  document.addEventListener("pointerdown", (ev) => {
    if (isContextMenuOpen() && !ev.target.closest("#ctx-menu")) {
      ev.preventDefault();
      ev.stopPropagation();
      hideContextMenu();
      armCtxDismissSwallow();
      return;
    }
    if (state.searchOpen && !ev.target.closest(".url-bar-anchor")) {
      minimizeSearchPanel();
    }
  });
  window.addEventListener("blur", hideContextMenu);
  window.addEventListener("resize", () => {
    hideContextMenu();
    closePlaylistPicker();
    closeTrackPlPopover();
  });
  el.trackList.addEventListener("scroll", () => {
    hideContextMenu();
    closeTrackPlPopover();
  });

  // Keyboard shortcuts (Winamp-inspired)
  window.addEventListener("keydown", (ev) => {
    if (state.discoverTagsPopoverOpen && ev.key === "Escape") {
      ev.preventDefault();
      closeDiscoverTagsPopover();
      return;
    }
    if (state.trackPlPopoverOpen && ev.key === "Escape") {
      ev.preventDefault();
      closeTrackPlPopover();
      return;
    }
    if (state.plPickerOpen) {
      const normals = getNormalPlaylists();
      if (ev.key === "Escape") {
        ev.preventDefault();
        closePlaylistPicker();
        return;
      }
      if (ev.key === "ArrowDown" && normals.length > 0) {
        ev.preventDefault();
        state.plPickerFocusIdx = (state.plPickerFocusIdx + 1) % normals.length;
        renderPlaylistPickerMenu();
        el.plPickerMenu?.querySelector(".pl-picker-item.is-focused")?.scrollIntoView({
          block: "nearest",
        });
        return;
      }
      if (ev.key === "ArrowUp" && normals.length > 0) {
        ev.preventDefault();
        state.plPickerFocusIdx = (state.plPickerFocusIdx - 1 + normals.length) % normals.length;
        renderPlaylistPickerMenu();
        el.plPickerMenu?.querySelector(".pl-picker-item.is-focused")?.scrollIntoView({
          block: "nearest",
        });
        return;
      }
      if (ev.key === "Enter" && normals.length > 0) {
        ev.preventDefault();
        const picked = normals[state.plPickerFocusIdx] || normals[0];
        closePlaylistPicker();
        if (picked && picked.id !== state.activePlaylistId) {
          switchPlaylist(picked.id);
        }
        return;
      }
    }
    if (ev.key === "Escape") {
      if (activeConfirmResolve) {
        ev.preventDefault();
        closeConfirmModal(false);
        return;
      }
      if (isDiscoverModalOpen()) {
        ev.preventDefault();
        closeDiscoverModal();
        return;
      }
      if (isShortcutsOpen()) {
        ev.preventDefault();
        closeShortcutsModal();
        return;
      }
      if (isContextMenuOpen()) {
        ev.preventDefault();
        hideContextMenu();
        return;
      }
      if (state.searchOpen) {
        ev.preventDefault();
        resetAndCloseSearch();
        return;
      }
      if (!el.filterBar.classList.contains("hidden")) {
        ev.preventDefault();
        toggleFilterBar(false);
        return;
      }
      if (el.urlInput && (el.urlInput.value !== "" || state.searchResults.length > 0)) {
        ev.preventDefault();
        clearSearchState();
        el.urlInput.value = "";
        return;
      }
      hideContextMenu();
    }
    if (activeConfirmResolve || isShortcutsOpen() || isDiscoverModalOpen()) return;
    const mod = isPrimaryMod(ev);
    if (mod && (ev.key.toLowerCase() === "p" || ev.key.toLowerCase() === "s")) {
      ev.preventDefault();
      return;
    }
    if (mod && (ev.key === "+" || ev.key === "=" || ev.code === "NumpadAdd")) {
      ev.preventDefault();
      applyUiScale(state.uiScale + UI_SCALE_STEP, true);
      return;
    }
    if (mod && (ev.key === "-" || ev.code === "NumpadSubtract")) {
      ev.preventDefault();
      applyUiScale(state.uiScale - UI_SCALE_STEP, true);
      return;
    }
    if (mod && (ev.key === "0" || ev.code === "Numpad0")) {
      ev.preventDefault();
      applyUiScale(DEFAULT_UI_SCALE, true);
      return;
    }
    const activeTag = document.activeElement?.tagName;
    const isTyping = activeTag === "INPUT" || activeTag === "TEXTAREA";

    if ((mod && ev.key.toLowerCase() === "f") || (!isTyping && ev.key.toLowerCase() === "j")) {
      ev.preventDefault();
      toggleFilterBar(true);
      return;
    }
    if (isTyping) return;

    if (ev.code === "Space") {
      ev.preventDefault();
      if (!el.audio.src) {
        el.btnPlay.click();
      } else {
        el.btnPause.click();
      }
    } else if (ev.code === "ArrowRight" && mod) {
      el.btnNext.click();
    } else if (ev.code === "ArrowLeft" && mod) {
      el.btnPrev.click();
    }
  });

  // Bootstrap
  async function init() {
    buildEqUI();
    startVisualizerLoop();
    initMediaSessionHandlers();
    if (i18n) i18n.setPreference("auto");

    if (!invoke) {
      setStatus(t("status.outside_tauri"), "error");
      return;
    }

    try {
      const saved = await invoke("load_saved_state");
      if (saved) {
        const rawSkin = saved.active_skin || "classic";
        const legacySkinMap = {
          "winamp-classic": "classic",
          "winamp-amber": "retro-amber",
        };
        state.activeSkin = legacySkinMap[rawSkin] || rawSkin;
        state.volume = typeof saved.volume === "number" ? saved.volume : 0.85;
        state.balance = typeof saved.balance === "number" ? saved.balance : 0.0;
        state.shuffle = Boolean(saved.shuffle);
        state.repeatMode = saved.repeat_mode || "all";
        if (typeof saved.eq_enabled === "boolean") state.eqEnabled = saved.eq_enabled;
        if (typeof saved.eq_limiter === "boolean") state.eqLimiter = saved.eq_limiter;
        if (typeof saved.eq_preamp === "number") state.eqPreamp = saved.eq_preamp;
        if (Array.isArray(saved.eq_bands) && saved.eq_bands.length === 10) {
          state.eqBands = saved.eq_bands.map((v) => (Number.isFinite(v) ? v : 0));
        }
        if (typeof saved.eq_preset === "string") state.eqPreset = saved.eq_preset;
        if (typeof saved.language === "string") state.language = saved.language;
        if (typeof saved.ui_scale === "number" && Number.isFinite(saved.ui_scale)) {
          state.uiScale = Math.max(DEFAULT_UI_SCALE, Math.min(MAX_UI_SCALE, saved.ui_scale));
        }
        if (typeof saved.last_track_playlist_id === "string") {
          state.lastTrackPlaylistId = saved.last_track_playlist_id;
        }
        if (typeof saved.last_track_id === "string") {
          state.lastTrackId = saved.last_track_id;
        }
        if (
          Array.isArray(saved.mini_pos) &&
          saved.mini_pos.length === 2 &&
          Number.isFinite(saved.mini_pos[0]) &&
          Number.isFinite(saved.mini_pos[1])
        ) {
          state.miniWindowPos = [Math.round(saved.mini_pos[0]), Math.round(saved.mini_pos[1])];
        }
        if (Array.isArray(saved.search_history)) {
          state.searchHistory = saved.search_history
            .filter((s) => typeof s === "string" && s.trim().length >= 2)
            .slice(0, MAX_SEARCH_HISTORY);
        }
        if (typeof saved.discover_strict === "boolean") {
          state.discoverStrict = saved.discover_strict;
        }
        if (Array.isArray(saved.discover_tags)) {
          state.discoverTags = saved.discover_tags
            .filter((tg) => typeof tg === "string" && tg.trim().length >= 2)
            .map((tg) => tg.trim().toLowerCase())
            .slice(0, 8);
        }
        if (Array.isArray(saved.playlists) && saved.playlists.length > 0) {
          state.playlists = saved.playlists.map((p) => ({
            ...p,
            isDiscover: Boolean(p.is_discover || p.id === DISCOVER_PLAYLIST_ID),
            lastAddedAt: Number(p.last_added_at) || 0,
          }));
        }
        state.activePlaylistId = saved.active_playlist_id || state.playlists[0].id;
        const initNormal =
          state.playlists.find(
            (p) => p.id === state.activePlaylistId && !p.isDiscover && p.id !== DISCOVER_PLAYLIST_ID
          ) || getNormalPlaylists()[0];
        if (initNormal) {
          state.lastNormalPlaylistId = initNormal.id;
        }

        // Restore last played track selection (ready for Play, never auto-plays on startup)
        if (state.lastTrackPlaylistId && state.lastTrackId) {
          const rememberedPl = state.playlists.find((p) => p.id === state.lastTrackPlaylistId);
          if (rememberedPl) {
            const rememberedIdx = rememberedPl.tracks.findIndex(
              (tr) => tr.id === state.lastTrackId
            );
            if (rememberedIdx >= 0) {
              state.playingPlaylistId = rememberedPl.id;
              state.currentTrackIndex = rememberedIdx;
            }
          }
        }
      }
    } catch (_) {}

    el.volSlider.value = String(Math.round(state.volume * 100));
    el.balSlider.value = String(Math.round(state.balance * 100));
    syncBalanceVisual();
    el.audio.volume = state.volume;
    applyLanguage(state.language, false);
    const restoredDiscover = state.playlists.find(
      (p) => (p.isDiscover || p.id === DISCOVER_PLAYLIST_ID) && p.tracks.length > 0
    );
    if (restoredDiscover && state.discoverStrict && state.discoverTags.length === 0) {
      loadDiscoverTagsForSeed(restoredDiscover.tracks[0]);
    }
    const rememberedRow = el.trackList?.querySelector(".track-item.active");
    if (rememberedRow) {
      rememberedRow.scrollIntoView({ block: "nearest" });
    }
    if (Math.abs(state.uiScale - DEFAULT_UI_SCALE) > 0.001) {
      const targetScale = state.uiScale;
      state.uiScale = DEFAULT_UI_SCALE;
      await applyUiScale(targetScale, false);
    }
    updateModeButtons();
    await initSkins();

    try {
      const ver = await invoke("check_ytdlp");
      state.ytdlpVersion = ver;
      renderEngineBadge();
      setStatus(t("status.ready"), "");
      scheduleSilentYtdlpUpdateCheck();
    } catch (err) {
      state.ytdlpVersion = "?";
      state.ytdlpAlertFlag = true;
      renderEngineBadge();
      setStatus(String(err), "error");
    }
  }

  init();
})();
