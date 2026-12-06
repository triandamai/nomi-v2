/* Nomi's video runtime. It mounts each scene (data-composition-src), shows timed elements only
 * inside their data-start / data-duration, seeks CSS and WAAPI animations relative to their scene,
 * and plays, pauses and seeks on Video Maker Studio's messages ({type:'nomi-video', action, ms}),
 * answering with {type:'nomi-video-state', ...}. The renderer calls window.__nomiSeek(ms) for each
 * frame after awaiting window.__nomiVideoReady. */
(function () {
  'use strict';
  if (window.__nomiVideoRuntime) return;
  window.__nomiVideoRuntime = true;
  window.__timelines = window.__timelines || {};

  var IMAGE_SECONDS = 3;
  var REPORT_EVERY_MS = 100;

  var root = null;
  var length = 0;
  var clips = [];
  var scenes = [];
  var now = 0;
  var playing = false;
  var controlled = false;
  var clock = { from: 0, at: 0 };
  var lastReport = 0;

  function num(el, attr, fallback) {
    var v = Number(el.getAttribute(attr));
    return isFinite(v) && v > 0 ? v : fallback;
  }

  function titleOf(id) {
    var words = String(id || '').replace(/[-_]+/g, ' ').trim();
    return words ? words.charAt(0).toUpperCase() + words.slice(1) : '';
  }

  function hideNotes() {
    var style = document.createElement('style');
    style.textContent = 'aside.notes{display:none!important}';
    document.head.appendChild(style);
  }

  function sceneSource(src) {
    var clean = String(src || '').trim().replace(/^\.\//, '');
    var inline = document.querySelector('template[data-nomi-scene="' + clean.replace(/"/g, '\\"') + '"]');
    if (inline) return Promise.resolve(inline.innerHTML);
    return fetch(clean)
      .then(function (r) { return r.ok ? r.text() : ''; })
      .then(function (text) {
        var doc = new DOMParser().parseFromString(text, 'text/html');
        var t = doc.querySelector('template');
        return t ? t.innerHTML : '';
      })
      .catch(function () { return ''; });
  }

  function scoped(text, id) {
    return text
      .replace(/#root(?![\w-])/g, '#' + id + '-root')
      .replace(/\bid=(["'])root\1/g, 'id="' + id + '-root"');
  }

  function runScripts(container) {
    var scripts = container.querySelectorAll('script');
    for (var i = 0; i < scripts.length; i++) {
      var old = scripts[i];
      var fresh = document.createElement('script');
      for (var a = 0; a < old.attributes.length; a++) fresh.setAttribute(old.attributes[a].name, old.attributes[a].value);
      fresh.textContent = old.textContent;
      try { old.parentNode.replaceChild(fresh, old); } catch (e) { /* a scene's script failing must not stop the video */ }
    }
  }

  function mount(host) {
    var id = host.getAttribute('data-composition-id') || host.id || 'scene';
    return sceneSource(host.getAttribute('data-composition-src')).then(function (html) {
      if (!html) return;
      var holder = document.createElement('div');
      holder.innerHTML = scoped(html, id);
      var sceneRoot = holder.querySelector('#' + id + '-root');
      if (sceneRoot) sceneRoot.setAttribute('data-nomi-scene-root', id);
      while (holder.firstChild) host.appendChild(holder.firstChild);
      if (getComputedStyle(host).position === 'static') {
        host.style.position = 'absolute';
        host.style.inset = '0';
      }
      runScripts(host);
    });
  }

  function hostOf(el) {
    var host = el.parentElement && el.parentElement.closest('[data-composition-src]');
    return host && root.contains(host) ? host : null;
  }

  function resolveStart(el, byId) {
    var raw = String(el.getAttribute('data-start') || '0').trim();
    var ref = raw.match(/^([\w-]+)\s+\+\s+([\d.]+)$/);
    if (ref && byId[ref[1]]) return byId[ref[1]].end + Number(ref[2]);
    var v = Number(raw);
    return isFinite(v) && v >= 0 ? v : 0;
  }

  function defaultLength(el, parentEnd, start) {
    var tag = el.tagName;
    if (tag === 'IMG') return IMAGE_SECONDS;
    if ((tag === 'VIDEO' || tag === 'AUDIO') && isFinite(el.duration) && el.duration > 0) {
      return el.duration / num(el, 'data-playback-rate', 1);
    }
    return Math.max(0, parentEnd - start);
  }

  function collect() {
    clips = [];
    scenes = [];
    var byId = {};
    var hosts = Array.prototype.slice.call(root.querySelectorAll('[data-start]')).filter(function (el) {
      return el !== root && !hostOf(el);
    });
    hosts.forEach(function (el) {
      var start = resolveStart(el, byId);
      var end = start + num(el, 'data-duration', defaultLength(el, length, start));
      var clip = { el: el, start: start, end: Math.min(end, length) };
      clips.push(clip);
      var id = el.getAttribute('data-composition-id') || el.id;
      if (id) byId[id] = clip;
      if (el.hasAttribute('data-composition-src') || el.hasAttribute('data-composition-id')) {
        var notesEl = el.querySelector('aside.notes');
        scenes.push({
          id: id || '',
          name: el.getAttribute('data-name') || el.getAttribute('data-label') || titleOf(id),
          start: Math.round(start * 1000),
          duration: Math.round((clip.end - start) * 1000),
          notes: el.getAttribute('data-notes') || (notesEl ? notesEl.textContent.trim() : '')
        });
      }
    });
    clips.slice().forEach(function (host) {
      if (!host.el.hasAttribute('data-composition-src')) return;
      host.el.querySelectorAll('[data-start]').forEach(function (el) {
        if (hostOf(el) !== host.el) return;
        var local = resolveStart(el, {});
        var start = host.start + local;
        var end = start + num(el, 'data-duration', defaultLength(el, host.end, start));
        clips.push({ el: el, start: start, end: Math.min(end, host.end) });
      });
    });
  }

  function owner(el) {
    var best = null;
    for (var i = 0; i < clips.length; i++) {
      var c = clips[i];
      if (c.el === el) return c;
      if (c.el.contains(el) && (!best || best.el.contains(c.el))) best = c;
    }
    return best;
  }

  function seekAnimations(t) {
    if (!document.getAnimations) return;
    var all = document.getAnimations();
    for (var i = 0; i < all.length; i++) {
      var a = all[i];
      var target = a.effect && a.effect.target;
      var c = target ? owner(target) : null;
      var base = c ? c.start : 0;
      try {
        a.pause();
        a.currentTime = Math.max(0, (t - base) * 1000);
      } catch (e) { /* an animation that can't be seeked keeps its frame */ }
    }
  }

  function seekTimelines(t) {
    var tls = window.__timelines || {};
    Object.keys(tls).forEach(function (key) {
      var tl = tls[key];
      if (!tl) return;
      var clip = null;
      for (var i = 0; i < clips.length; i++) {
        var id = clips[i].el.getAttribute('data-composition-id');
        if (id === key) { clip = clips[i]; break; }
      }
      var local = clip ? Math.max(0, t - clip.start) : t;
      try {
        if (typeof tl.seek === 'function') tl.seek(local, false);
        else if (typeof tl.time === 'function') tl.time(local);
      } catch (e) { /* a broken timeline keeps its frame */ }
    });
  }

  function seekMedia(t) {
    for (var i = 0; i < clips.length; i++) {
      var el = clips[i].el;
      if (el.tagName !== 'VIDEO' && el.tagName !== 'AUDIO') continue;
      var inside = t >= clips[i].start && t < clips[i].end;
      var at = (t - clips[i].start) * num(el, 'data-playback-rate', 1) + (Number(el.getAttribute('data-media-start')) || 0);
      try {
        el.playbackRate = num(el, 'data-playback-rate', 1);
        if (!inside) { el.pause(); continue; }
        if (Math.abs(el.currentTime - at) > 0.25 || !playing) el.currentTime = Math.max(0, at);
        if (playing && el.paused) { var p = el.play(); if (p && p.catch) p.catch(function () {}); }
        if (!playing && !el.paused) el.pause();
      } catch (e) { /* media that can't seek keeps playing as it is */ }
    }
  }

  function currentScene(t) {
    var found = scenes.length ? scenes[0] : null;
    for (var i = 0; i < scenes.length; i++) {
      if (t * 1000 >= scenes[i].start) found = scenes[i];
    }
    return found ? found.id : '';
  }

  function report(force) {
    if (window.parent === window) return;
    var stamp = performance.now();
    if (!force && stamp - lastReport < REPORT_EVERY_MS) return;
    lastReport = stamp;
    window.parent.postMessage({
      type: 'nomi-video-state',
      time: Math.round(now * 1000),
      duration: Math.round(length * 1000),
      playing: playing,
      scene: currentScene(now),
      scenes: scenes,
      width: root ? num(root, 'data-width', 1920) : 1920,
      height: root ? num(root, 'data-height', 1080) : 1080,
      fps: root ? num(root, 'data-fps', 30) : 30
    }, '*');
  }

  function seek(t) {
    now = Math.max(0, Math.min(t, length));
    for (var i = 0; i < clips.length; i++) {
      var c = clips[i];
      var shown = !c.el.hasAttribute('data-hidden') && now >= c.start && now < c.end;
      c.el.style.visibility = shown ? '' : 'hidden';
    }
    seekAnimations(now);
    seekTimelines(now);
    seekMedia(now);
    try {
      window.dispatchEvent(new CustomEvent('hf-seek', { detail: { time: now, waitUntil: function () {} } }));
    } catch (e) { /* a listener failing must not stop the video */ }
  }

  function tick() {
    if (!playing) return;
    var t = clock.at + (performance.now() - clock.from) / 1000;
    if (t >= length) {
      if (controlled) {
        seek(length);
        playing = false;
        seekMedia(now);
        report(true);
        return;
      }
      t = 0;
      clock = { from: performance.now(), at: 0 };
    }
    seek(t);
    report(false);
    requestAnimationFrame(tick);
  }

  function play() {
    if (playing || !root) return;
    if (now >= length) now = 0;
    playing = true;
    clock = { from: performance.now(), at: now };
    requestAnimationFrame(tick);
    report(true);
  }

  function pause() {
    playing = false;
    seekMedia(now);
    report(true);
  }

  function fit() {
    if (!root) return;
    var w = num(root, 'data-width', 1920);
    var h = num(root, 'data-height', 1080);
    var vw = window.innerWidth;
    var vh = window.innerHeight;
    var body = document.body;
    if (!vw || !vh || (Math.abs(vw - w) < 1 && Math.abs(vh - h) < 1)) {
      body.style.transform = '';
      return;
    }
    var s = Math.min(vw / w, vh / h);
    document.documentElement.style.overflow = 'hidden';
    document.documentElement.style.background = '#000';
    body.style.margin = '0';
    body.style.width = w + 'px';
    body.style.height = h + 'px';
    body.style.transformOrigin = '0 0';
    body.style.transform = 'translate(' + (vw - w * s) / 2 + 'px,' + (vh - h * s) / 2 + 'px) scale(' + s + ')';
  }

  function onMessage(e) {
    var d = e.data;
    if (!d || d.type !== 'nomi-video') return;
    controlled = true;
    if (d.action === 'play') play();
    else if (d.action === 'pause') pause();
    else if (d.action === 'seek') {
      var wasPlaying = playing;
      seek((Number(d.ms) || 0) / 1000);
      if (wasPlaying) clock = { from: performance.now(), at: now };
      report(true);
    } else if (d.action === 'state') report(true);
  }

  function start() {
    root = document.querySelector('[data-composition-id]');
    if (!root) return Promise.resolve();
    hideNotes();
    length = num(root, 'data-duration', 5);
    if (getComputedStyle(root).position === 'static') root.style.position = 'relative';
    root.style.width = num(root, 'data-width', 1920) + 'px';
    root.style.height = num(root, 'data-height', 1080) + 'px';
    root.style.overflow = 'hidden';
    var hosts = Array.prototype.slice.call(root.querySelectorAll('[data-composition-src]'));
    return Promise.all(hosts.map(mount)).then(function () {
      var fonts = document.fonts && document.fonts.ready ? document.fonts.ready : Promise.resolve();
      return fonts.catch(function () {});
    }).then(function () {
      collect();
      seek(0);
      fit();
      window.addEventListener('resize', fit);
      window.addEventListener('message', onMessage);
      report(true);
      if (!controlled) play();
    });
  }

  window.__nomiSeek = function (ms) {
    controlled = true;
    playing = false;
    fit();
    seek((Number(ms) || 0) / 1000);
  };

  window.__nomiVideoReady = new Promise(function (resolve) {
    var go = function () { start().then(resolve, resolve); };
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', go);
    else go();
  });
})();
