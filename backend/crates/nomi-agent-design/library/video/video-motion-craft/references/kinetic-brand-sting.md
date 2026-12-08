# Gold Video Archetype: 5s 16:9 Kinetic Brand Sting (`window.__nomiSeek`)

Key traits: `1920x1080`, crisp monochrome `#FAF7F2` + `#111111`, 5000ms total, clean horizontal rule draw + typographic mask reveal + calm hold from 2.4s to 5.0s.

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <title>Atelier Nusa - Brand Sting</title>
  <style>
    * { box-sizing: border-box; margin: 0; padding: 0; }
    html, body { width: 1920px; height: 1080px; overflow: hidden; background: #faf7f2; color: #111111; font-family: 'Space Grotesk', sans-serif; }
    .stage { width: 1920px; height: 1080px; display: flex; flex-direction: column; justify-content: center; align-items: center; gap: 28px; }
    .mask { overflow: hidden; }
    .wordmark { font-size: 112px; font-weight: 600; letter-spacing: -0.04em; line-height: 1; }
    .rule { width: 420px; height: 2px; background: #111111; transform-origin: center; }
    .sub { font-family: 'IBM Plex Mono', monospace; font-size: 24px; letter-spacing: 0.16em; color: #525252; text-transform: uppercase; }
  </style>
</head>
<body>
  <div class="stage" data-composition-id="main" data-start="0" data-width="1920" data-height="1080" data-duration="5">
    <div class="mask"><div class="wordmark" id="wm">ATELIER NUSA</div></div>
    <div class="rule" id="rule"></div>
    <div class="mask"><div class="sub" id="sub">ARCHITECTURAL STUDIO · JAKARTA</div></div>
  </div>
  <script>
    const DURATION_MS = 5000;
    const ease = (x) => (x >= 1 ? 1 : 1 - Math.pow(2, -10 * Math.max(0, x)));
    const clamp = (v) => Math.max(0, Math.min(1, v));
    const wm = document.getElementById('wm'), rule = document.getElementById('rule'), sub = document.getElementById('sub');
    let externalSeek = false;
    function renderAt(t) {
      const ms = Math.max(0, Math.min(DURATION_MS, t));
      const pRule = ease(clamp(ms / 600));
      const pWm = ease(clamp((ms - 250) / 850));
      const pSub = ease(clamp((ms - 750) / 750));
      rule.style.transform = `scaleX(${pRule.toFixed(4)})`;
      wm.style.transform = `translate3d(0, ${(1 - pWm) * 120}px, 0)`;
      sub.style.transform = `translate3d(0, ${(1 - pSub) * 48}px, 0)`;
      sub.style.opacity = String(pSub);
    }
    window.__nomiSeek = (tMs) => { externalSeek = true; renderAt(tMs); };
    renderAt(0);
    let t0 = null;
    function tick(now) { if (externalSeek) return; if (t0 === null) t0 = now; renderAt((now - t0) % DURATION_MS); requestAnimationFrame(tick); }
    requestAnimationFrame(tick);
  </script>
</body>
</html>
```
