# Gold Video Archetype: 12s 9:16 Reels Product Promo (`window.__nomiSeek`)

Key traits:
- `1080x1920` with strict Reels safe zones (`padding: 260px 140px 380px 72px`) and `max-width: 100%; overflow-wrap: break-word;` so headlines NEVER clip at the right edge.
- **Zero blank frames:** Scene 1 is already readable at `t = 0ms` (`opacity: 0.85 -> 1` in `280ms`), scenes overlap by `240ms` so every timestamp (`10%`, `30%`, `50%`, `70%`, `90%`) shows full product imagery + commercial copy (`Rp 34.000`, brand, location), and the closing CTA card holds clearly for the last `3.8s`.
- 100% deterministic `window.__nomiSeek(t_ms)` with live Ken Burns photo motion + smooth `easeOutExpo` type transitions.

```html
<!doctype html>
<html lang="id">
<head>
  <meta charset="utf-8" />
  <title>Kopi Teduh - Es Kopi Gula Aren Oat</title>
  <style>
    * { box-sizing: border-box; margin: 0; padding: 0; }
    html, body { width: 1080px; height: 1920px; overflow: hidden; background: #141210; font-family: 'Plus Jakarta Sans', system-ui, sans-serif; color: #faf7f2; }
    .stage { position: relative; width: 1080px; height: 1920px; overflow: hidden; }
    .scene { position: absolute; inset: 0; opacity: 0; pointer-events: none; }
    .bg-photo { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; will-change: transform; }
    .scrim { position: absolute; inset: 0; background: linear-gradient(180deg, rgba(20,18,16,0.28) 0%, rgba(20,18,16,0.45) 48%, rgba(20,18,16,0.88) 100%); }
    /* Strict 9:16 Reels safe padding: 140px right clears TikTok/IG action rail, 380px bottom clears caption */
    .safe { position: relative; z-index: 2; width: 100%; height: 100%; padding: 260px 140px 380px 72px; display: flex; flex-direction: column; justify-content: space-between; }
    .brand-bar { display: flex; align-items: center; justify-content: space-between; font-family: 'IBM Plex Mono', monospace; font-size: 26px; font-weight: 600; letter-spacing: 0.08em; color: #f4d96c; }
    .payload { display: flex; flex-direction: column; gap: 22px; max-width: 100%; }
    .title { font-family: 'Fraunces', Georgia, serif; font-size: 84px; line-height: 1.06; letter-spacing: -0.025em; max-width: 100%; overflow-wrap: break-word; }
    .price-row { display: inline-flex; align-items: baseline; gap: 18px; }
    .price { font-family: 'IBM Plex Mono', monospace; font-variant-numeric: tabular-nums; font-size: 56px; font-weight: 700; color: #f4d96c; }
    .meta { font-size: 30px; font-weight: 500; color: #e5dccf; }
    .sub { font-size: 36px; line-height: 1.38; color: #e5dccf; max-width: 100%; overflow-wrap: break-word; }
    .cta-pill { align-self: flex-start; margin-top: 8px; padding: 20px 36px; border-radius: 999px; background: #1c1612; color: #faf7f2; font-size: 32px; font-weight: 600; }
  </style>
</head>
<body>
  <div class="stage" id="stage" data-composition-id="main" data-start="0" data-width="1080" data-height="1920" data-duration="12">
    <section class="scene" id="s1">
      <img class="bg-photo" id="s1-img" src="_images/kopi-gula-aren-pour.jpg" alt="" />
      <div class="scrim"></div>
      <div class="safe">
        <div class="brand-bar"><span>KOPI TEDUH</span><span>BANDUNG</span></div>
        <div class="payload" id="s1-body">
          <h1 class="title">Gula aren organik. Oat milk dingin.</h1>
          <div class="sub">Es Kopi Gula Aren Oat — racikan pagi di Jl. Braga.</div>
        </div>
      </div>
    </section>
    <section class="scene" id="s2">
      <img class="bg-photo" id="s2-img" src="_images/kopi-gula-aren-closeup.jpg" alt="" />
      <div class="scrim"></div>
      <div class="safe">
        <div class="brand-bar"><span>MENU MUSIMAN</span><span>07.00 - 22.00</span></div>
        <div class="payload" id="s2-body">
          <div class="title">Es Kopi Gula Aren Oat</div>
          <div class="price-row"><span class="price">Rp 34.000</span><span class="meta">Regular 240ml</span></div>
          <div class="sub">Espresso house blend, gula aren Priangan, oat milk barista.</div>
        </div>
      </div>
    </section>
    <section class="scene" id="s3" style="background:#faf7f2;color:#1c1612;">
      <div class="safe">
        <div class="brand-bar" style="color:#9e471e;"><span>KOPI TEDUH</span><span>GRAND OPENING</span></div>
        <div class="payload" id="s3-body">
          <div class="title" style="color:#1c1612;">Mampir ke Jl. Braga No. 42, Bandung.</div>
          <div class="price" style="color:#9e471e;">Rp 34.000</div>
          <div class="sub" style="color:#57483d;">Buka setiap hari 07.00 - 22.00 WIB</div>
          <div class="cta-pill">Pesan di kasir · QRIS &amp; Tunai</div>
        </div>
      </div>
    </section>
  </div>
  <script>
    const DURATION_MS = 12000;
    const easeOutExpo = (x) => (x >= 1 ? 1 : 1 - Math.pow(2, -10 * Math.max(0, x)));
    const clamp01 = (v) => Math.max(0, Math.min(1, v));
    const scenes = [
      { el: document.getElementById('s1'), img: document.getElementById('s1-img'), body: document.getElementById('s1-body'), start: 0, end: 4240 },
      { el: document.getElementById('s2'), img: document.getElementById('s2-img'), body: document.getElementById('s2-body'), start: 4000, end: 8440 },
      { el: document.getElementById('s3'), img: null, body: document.getElementById('s3-body'), start: 8200, end: 12000 }
    ];
    let externalSeek = false;
    function renderAt(t) {
      const ms = Math.max(0, Math.min(DURATION_MS, t));
      for (const s of scenes) {
        const active = ms >= s.start && ms <= s.end;
        const local = Math.max(0, ms - s.start);
        const dur = s.end - s.start;
        const fadeIn = s.start === 0 ? 1 : clamp01(local / 240);
        const fadeOut = s.end === DURATION_MS ? 1 : clamp01((s.end - ms) / 240);
        s.el.style.opacity = active ? String(Math.min(fadeIn, fadeOut)) : '0';
        const p = s.start === 0 ? 0.85 + 0.15 * easeOutExpo(clamp01(local / 280)) : easeOutExpo(clamp01(local / 420));
        s.body.style.transform = `translate3d(0, ${(1 - p) * 44}px, 0)`;
        s.body.style.opacity = String(p);
        if (s.img) {
          const z = 1 + 0.08 * clamp01(local / dur);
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
