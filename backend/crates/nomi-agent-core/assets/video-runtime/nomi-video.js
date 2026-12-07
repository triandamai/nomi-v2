/* Nomi Video Runtime :: deterministic seek controller + live Studio bridge */
(() => {
  if (window.__nomiVideoInitialized) return;
  window.__nomiVideoInitialized = true;

  const isRenderEnv = () =>
    window.__nomiRenderMode === true ||
    new URLSearchParams(window.location.search).get('render') === '1';

  let root = null;
  let width = 1280;
  let height = 720;
  let durationSec = 5;
  let fps = 30;
  let playing = false;
  let currentMs = 0;
  let rafId = null;
  let lastTickTs = 0;
  let lastNotifyTs = 0;

  function readMeta() {
    root = document.querySelector('[data-composition-id]') || document.body.firstElementChild || document.body;
    const num = (attr, fallback) => {
      const raw = root && root.getAttribute ? Number(root.getAttribute(attr)) : NaN;
      return Number.isFinite(raw) && raw > 0 ? raw : fallback;
    };
    width = Math.round(num('data-width', 1280));
    height = Math.round(num('data-height', 720));
    durationSec = num('data-duration', 5);
    fps = Math.round(num('data-fps', 30));
    if (root && root !== document.body) {
      root.style.width = `${width}px`;
      root.style.height = `${height}px`;
    }
    if (height > width) {
      document.documentElement.setAttribute('data-portrait', '1');
    } else {
      document.documentElement.removeAttribute('data-portrait');
    }
  }

  function updateScale() {
    if (!root) return;
    const vw = window.innerWidth || width;
    const vh = window.innerHeight || height;
    const scale = Math.min(vw / width, vh / height);
    document.documentElement.style.setProperty('--video-scale', String(scale > 0 ? scale : 1));
  }

  function ensureSafeZoneOverlay() {
    if (!root || root.querySelector('.nomi-safe-zone')) return;
    const overlay = document.createElement('div');
    overlay.className = 'nomi-safe-zone';
    overlay.setAttribute('aria-hidden', 'true');
    overlay.innerHTML =
      '<div class="nomi-safe-action"></div>' +
      '<div class="nomi-safe-title"></div>' +
      '<div class="nomi-safe-social-top"></div>' +
      '<div class="nomi-safe-social-bottom"></div>';
    root.appendChild(overlay);
  }

  function collectClips() {
    const scope = root || document;
    const nodes = [...scope.querySelectorAll('[data-start]')];
    return nodes
      .filter((el) => el !== root)
      .map((el) => {
        const startRaw = Number(el.getAttribute('data-start'));
        const start = Number.isFinite(startRaw) && startRaw >= 0 ? startRaw : 0;
        const durRaw = el.hasAttribute('data-duration') ? Number(el.getAttribute('data-duration')) : NaN;
        const dur = Number.isFinite(durRaw) && durRaw > 0 ? durRaw : Math.max(0.05, durationSec - start);
        const id = el.getAttribute('id') || el.getAttribute('data-title') || '';
        const label = el.getAttribute('data-title') || id || 'Scene';
        return { el, id, label, start, duration: dur };
      });
  }

  function seek(tMs) {
    if (!root) readMeta();
    const totalMs = Math.max(1, durationSec * 1000);
    const clampedMs = Math.max(0, Math.min(Number.isFinite(tMs) ? tMs : 0, totalMs));
    currentMs = clampedMs;
    const tSec = clampedMs / 1000;
    document.documentElement.style.setProperty('--video-time', tSec.toFixed(4));

    const clips = collectClips();
    for (const clip of clips) {
      const end = clip.start + clip.duration;
      const keepsFinal = end >= durationSec - 0.001 && Math.abs(tSec - durationSec) < 0.002;
      const active = (tSec >= clip.start - 0.0005 && tSec < end) || keepsFinal;
      if (active) {
        if (clip.el.hasAttribute('data-nomi-hidden')) clip.el.removeAttribute('data-nomi-hidden');
        const prog = Math.max(0, Math.min(1, (tSec - clip.start) / Math.max(0.001, clip.duration)));
        clip.el.style.setProperty('--clip-progress', prog.toFixed(4));
      } else {
        clip.el.setAttribute('data-nomi-hidden', '1');
        clip.el.style.setProperty('--clip-progress', '0');
      }
    }

    if (typeof document.getAnimations === 'function') {
      for (const anim of document.getAnimations()) {
        try {
          if (anim.playState !== 'paused') anim.pause();
          const target = anim.effect && anim.effect.target;
          const clipHost = target && target.closest ? target.closest('[data-start]') : null;
          const hostStartSec =
            clipHost && clipHost !== root ? Number(clipHost.getAttribute('data-start')) : 0;
          const hostStartMs = Number.isFinite(hostStartSec) && hostStartSec > 0 ? hostStartSec * 1000 : 0;
          const timing = anim.effect && anim.effect.getComputedTiming ? anim.effect.getComputedTiming() : null;
          const delayMs = timing && Number.isFinite(timing.delay) ? Number(timing.delay) : 0;
          if (hostStartMs > 0 && (clipHost !== target || delayMs < hostStartMs)) {
            anim.currentTime = Math.max(0, clampedMs - hostStartMs);
          } else {
            anim.currentTime = clampedMs;
          }
        } catch (_) {
          // Ignore finished or non-seekable animations
        }
      }
    }

    if (typeof window.__nomiRenderFrame === 'function') {
      window.__nomiRenderFrame(clampedMs, tSec);
    }
  }

  function postToParent(payload) {
    if (window.parent && window.parent !== window) {
      window.parent.postMessage({ source: 'nomi-video-runtime', ...payload }, '*');
    }
  }

  function emitMeta() {
    const scenes = collectClips().map((c) => ({
      id: c.id,
      label: c.label,
      start: c.start,
      duration: c.duration,
    }));
    postToParent({
      type: 'video-meta',
      width,
      height,
      duration: durationSec,
      fps,
      scenes,
    });
  }

  function step(ts) {
    if (!playing) return;
    if (!lastTickTs) lastTickTs = ts;
    const delta = Math.max(0, ts - lastTickTs);
    lastTickTs = ts;
    const totalMs = Math.max(1, durationSec * 1000);
    let nextMs = currentMs + delta;
    if (nextMs >= totalMs) nextMs = nextMs % totalMs;
    seek(nextMs);
    if (ts - lastNotifyTs >= 50) {
      lastNotifyTs = ts;
      postToParent({ type: 'video-time', timeMs: currentMs, playing: true });
    }
    rafId = requestAnimationFrame(step);
  }

  function play() {
    if (playing || isRenderEnv()) return;
    playing = true;
    lastTickTs = 0;
    rafId = requestAnimationFrame(step);
    postToParent({ type: 'video-time', timeMs: currentMs, playing: true });
  }

  function pause() {
    playing = false;
    if (rafId !== null) {
      cancelAnimationFrame(rafId);
      rafId = null;
    }
    lastTickTs = 0;
    postToParent({ type: 'video-time', timeMs: currentMs, playing: false });
  }

  window.__nomiSeek = (tMs) => {
    pause();
    seek(tMs);
  };

  window.addEventListener('message', (event) => {
    const data = event.data;
    if (!data || typeof data !== 'object') return;
    if (data.type === 'video-play') play();
    else if (data.type === 'video-pause') pause();
    else if (data.type === 'video-seek' && typeof data.timeMs === 'number') {
      pause();
      seek(data.timeMs);
      postToParent({ type: 'video-time', timeMs: currentMs, playing: false });
    } else if (data.type === 'video-safe-zone') {
      ensureSafeZoneOverlay();
      if (data.enabled) document.documentElement.setAttribute('data-safe-zone', '1');
      else document.documentElement.removeAttribute('data-safe-zone');
    } else if (data.type === 'video-meta-request') {
      emitMeta();
    }
  });

  function init() {
    readMeta();
    updateScale();
    seek(0);
    emitMeta();
    if (!isRenderEnv()) {
      play();
    }
  }

  window.addEventListener('resize', updateScale);
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
