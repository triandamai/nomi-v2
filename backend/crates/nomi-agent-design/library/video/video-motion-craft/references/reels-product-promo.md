# Gold Video Archetype: 12s 9:16 Reels Product Promo (`window.__nomiSeek` + WAAPI)

Key traits: `1080x1920`, top/bottom Reels safe zones (`padding: 260px 72px 360px 72px`), instant 0s visual hook with `_images/` + scrim, crisp `cubic-bezier(0.16, 1, 0.3, 1)` type mask reveal, 100% deterministic `window.__nomiSeek(t_ms)`.

```html
<!doctype html>
<html lang="id">
<head>
  <meta charset="utf-8" />
  <title>Kopi Teduh - Es Kopi Gula Aren Oat</title>
  <style>
    * { box-sizing: border-box; margin: 0; padding: 0; }
    html, body { width: 1080px; height: 1920px; overflow: hidden; background: #141210; font-family: 'Plus Jakarta Sans', sans-serif; color: #faf7f2; }
    .stage { position: relative; width: 1080px; height: 1920px; overflow: hidden; }
    .scene { position: absolute; inset: 0; opacity: 0; pointer-events: none; }
    .bg-photo { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; will-change: transform; }
    .scrim { position: absolute; inset: 0; background: linear-gradient(180deg, rgba(20,18,16,0.2) 0%, rgba(20,18,16,0.82) 100%); }
    .safe { position: relative; z-index: 2; width: 100%; height: 100%; padding: 260px 72px 380px; display: flex; flex-direction: column; justify-content: flex-end; gap: 24px; }
    .kicker { font-size: 28px; font-weight: 600; letter-spacing: 0.12em; color: #e07a47; text-transform: uppercase; }
    .title { font-family: 'Fraunces', Georgia, serif; font-size: 96px; line-height: 1.04; letter-spacing: -0.025em; }
    .price { font-family: 'IBM Plex Mono', monospace; font-size: 56px; font-weight: 700; color: #faf7f2; }
    .sub { font-size: 36px; line-height: 1.4; color: #e5dccf; max-width: 24ch; }
  </style>
</head>
<body>
  <div class="stage" id="stage" data-composition-id="main" data-start="0" data-width="1080" data-height="1920" data-duration="12">
    <section class="scene" id="s1">
      <img class="bg-photo" id="s1-img" src="_images/kopi-gula-aren-pour.jpg" alt="" />
      <div class="scrim"></div>
      <div class="safe">
        <div class="kicker">MENU MUSIMAN · KOPI TEDUH</div>
        <h1 class="title" id="s1-title">Gula aren organik. Oat milk dingin.</h1>
      </div>
    </section>
    <section class="scene" id="s2">
      <img class="bg-photo" id="s2-img" src="_images/kopi-gula-aren-closeup.jpg" alt="" />
      <div class="scrim"></div>
      <div class="safe">
        <div class="kicker">DISAJIKAN SEGAR TIAP PAGI</div>
        <div class="title" id="s2-title">Es Kopi Gula Aren Oat</div>
        <div class="price">Rp 34.000</div>
      </div>
    </section>
    <section class="scene" id="s3" style="background:#faf7f2;color:#1c1612;">
      <div class="safe" style="justify-content:center;align-items:flex-start;">
        <div class="kicker" style="color:#9e471e;">GRAND OPENING BRAGA</div>
        <div class="title" id="s3-title" style="color:#1c1612;">Mampir ke Jl. Braga No. 42, Bandung.</div>
        <div class="sub" style="color:#57483d;">Buka setiap hari 07.00 - 22.00 WIB</div>
      </div>
    </section>
  </div>
  <script>
    const DURATION_MS = 12000;
    const easeOutExpo = (x) => (x >= 1 ? 1 : 1 - Math.pow(2, -10 * Math.max(0, x)));
    const clamp01 = (v) => Math.max(0, Math.min(1, v));
    const scenes = [
      { el: document.getElementById('s1'), img: document.getElementById('s1-img'), title: document.getElementById('s1-title'), start: 0, end: 4200 },
      { el: document.getElementById('s2'), img: document.getElementById('s2-img'), title: document.getElementById('s2-title'), start: 4000, end: 8400 },
      { el: document.getElementById('s3'), img: null, title: document.getElementById('s3-title'), start: 8200, end: 12000 }
    ];
    let externalSeek = false;
    function renderAt(t) {
      const ms = Math.max(0, Math.min(DURATION_MS, t));
      for (const s of scenes) {
        const active = ms >= s.start && ms <= s.end;
        const local = ms - s.start;
        const dur = s.end - s.start;
        const fadeIn = s.start === 0 ? 1 : clamp01(local / 320);
        const fadeOut = s.end === DURATION_MS ? 1 : clamp01((s.end - ms) / 280);
        s.el.style.opacity = active ? String(Math.min(fadeIn, fadeOut)) : '0';
        const p = easeOutExpo(clamp01(local / 650));
        s.title.style.transform = `translate3d(0, ${(1 - p) * 48}px, 0)`;
        s.title.style.opacity = String(p);
        if (s.img) {
          const z = 1 + 0.07 * clamp01(local / dur);
          s.img.style.transform = `scale(${z.toFixed(4)})`;
        }
      }
    }
    window.__nomiSeek = (tMs) => { externalSeek = true; renderAt(tMs); };
    renderAt(0);
    let t0 = null;
    function loop(now) {
      if (externalSeek) return;
      if (t0 === null) t0 = now;
      renderAt((now - t0) % DURATION_MS);
      requestAnimationFrame(loop);
    }
    requestAnimationFrame(loop);
  </script>
</body>
</html>
```
