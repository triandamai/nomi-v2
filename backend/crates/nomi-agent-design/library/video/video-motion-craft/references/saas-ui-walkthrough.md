# Gold Video Archetype: 15s 16:9 Dark SaaS Feature Launch (`window.__nomiSeek`)

Key traits: `1920x1080`, true neutral obsidian `#09090B` + `#141416` UI card, 3 crisp beats (0-4s kinetic problem -> 4-11.5s live product UI spotlight + highlight row -> 11.5-15s clean end card), `cubic-bezier(0.16, 1, 0.3, 1)` motion via deterministic `window.__nomiSeek(t_ms)`.

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <title>Layar Logs - Launch</title>
  <style>
    * { box-sizing: border-box; margin: 0; padding: 0; }
    html, body { width: 1920px; height: 1080px; overflow: hidden; background: #09090b; color: #fafafa; font-family: 'Plus Jakarta Sans', sans-serif; }
    .stage { position: relative; width: 1920px; height: 1080px; }
    .scene { position: absolute; inset: 0; padding: 110px 140px; display: flex; flex-direction: column; justify-content: center; gap: 28px; opacity: 0; }
    .h1 { font-family: 'Space Grotesk', sans-serif; font-size: 96px; line-height: 1.03; letter-spacing: -0.035em; max-width: 15ch; }
    .mono { font-family: 'IBM Plex Mono', monospace; font-size: 24px; color: #a1a1aa; }
    .ui-frame { width: 1480px; background: #141416; border: 1px solid rgba(255,255,255,0.12); border-radius: 18px; padding: 36px; display: flex; flex-direction: column; gap: 18px; }
    .log-row { display: flex; justify-content: space-between; padding: 18px 22px; border-radius: 10px; background: #1c1c20; font-family: 'IBM Plex Mono', monospace; font-size: 24px; }
    .log-row.err { border-left: 4px solid #f87171; color: #fecaca; }
  </style>
</head>
<body>
  <div class="stage" data-composition-id="main" data-start="0" data-width="1920" data-height="1080" data-duration="15">
    <section class="scene" id="s1">
      <div class="mono">LAYAR LOGS · JKT-EDGE</div>
      <h1 class="h1" id="t1">Find the broken request in 200ms.</h1>
    </section>
    <section class="scene" id="s2">
      <div class="mono">LIVE STREAM · status:500</div>
      <div class="ui-frame" id="ui">
        <div class="log-row"><span>POST /api/qris/charge</span><span style="color:#4ade80;">200 · 38ms</span></div>
        <div class="log-row err" id="err-row"><span>POST /api/orders/sync</span><span style="color:#f87171;">500 · timeout</span></div>
        <div class="log-row"><span>GET /api/menu/braga</span><span style="color:#4ade80;">200 · 14ms</span></div>
      </div>
    </section>
    <section class="scene" id="s3">
      <h1 class="h1" id="t3">Layar Logs. Live today.</h1>
      <div class="mono">layar.id/logs</div>
    </section>
  </div>
  <script>
    const DURATION_MS = 15000;
    const ease = (x) => (x >= 1 ? 1 : 1 - Math.pow(2, -10 * Math.max(0, x)));
    const clamp = (v) => Math.max(0, Math.min(1, v));
    const s1 = document.getElementById('s1'), s2 = document.getElementById('s2'), s3 = document.getElementById('s3');
    const ui = document.getElementById('ui'), errRow = document.getElementById('err-row');
    let externalSeek = false;
    function renderAt(t) {
      const ms = Math.max(0, Math.min(DURATION_MS, t));
      s1.style.opacity = ms < 4000 ? String(clamp((4000 - ms) / 300)) : '0';
      const p1 = ease(clamp(ms / 600));
      document.getElementById('t1').style.transform = `translate3d(0, ${(1 - p1) * 44}px, 0)`;
      const in2 = ms >= 3800 && ms < 11600;
      s2.style.opacity = in2 ? String(Math.min(clamp((ms - 3800) / 320), clamp((11600 - ms) / 320))) : '0';
      const p2 = ease(clamp((ms - 3800) / 700));
      ui.style.transform = `translate3d(0, ${(1 - p2) * 56}px, 0) scale(${(0.96 + 0.04 * p2).toFixed(4)})`;
      const focus = ease(clamp((ms - 6200) / 500));
      errRow.style.transform = `scale(${(1 + 0.025 * focus).toFixed(4)})`;
      const in3 = ms >= 11400;
      s3.style.opacity = in3 ? String(clamp((ms - 11400) / 350)) : '0';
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
