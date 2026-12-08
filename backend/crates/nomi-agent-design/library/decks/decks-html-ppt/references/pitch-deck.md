# Gold Deck Archetype: Seed Investor Pitch (fintech-slate / swiss-grid)

8-slide arc: (1) Cover + 1-line thesis -> (2) Problem with hard number -> (3) Solution visual split -> (4) Traction KPI hero (`Rp 4,2 M/bln`) -> (5) Business model unit economics -> (6) Market & competitor matrix -> (7) Team & proof -> (8) Ask & fund allocation bar.

```html
<!doctype html>
<html lang="id">
<head>
  <meta charset="utf-8" />
  <title>KirimCepat - Seed Pitch</title>
  <link rel="stylesheet" href="_runtime/html-ppt/base.css" />
  <link rel="stylesheet" href="_runtime/html-ppt/animations.css" />
  <link id="theme-link" rel="stylesheet" href="_runtime/html-ppt/themes/fintech-slate.css" />
  <style>
    .slide { padding: 80px 104px; gap: 36px; }
    .kicker { font-size: 18px; font-weight: 600; letter-spacing: 0.08em; color: var(--accent); text-transform: uppercase; }
    .hero-title { font-size: 76px; line-height: 1.04; letter-spacing: -0.03em; max-width: 14ch; margin: 0; }
    .slide-h2 { font-size: 48px; line-height: 1.12; letter-spacing: -0.025em; margin: 0; }
    .lead { font-size: 28px; line-height: 1.45; color: var(--text-2); max-width: 46ch; margin: 0; }
    .kpi-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 32px; width: 100%; }
    .kpi-box { background: var(--surface); border-top: 3px solid var(--border-strong); padding: 32px; }
    .kpi-num { font-family: var(--font-mono); font-size: 68px; font-weight: 700; letter-spacing: -0.03em; color: var(--text-1); }
    .kpi-lbl { font-size: 22px; color: var(--text-2); margin-top: 8px; }
  </style>
</head>
<body>
  <div class="deck">
    <section class="slide" data-design-id="slide-1-cover" data-title="Cover">
      <div class="kicker">Seed Round · Q3 2026</div>
      <h1 class="hero-title">Cold-chain delivery built for Indonesian F&amp;B UMKM.</h1>
      <p class="lead">KirimCepat moves fresh ingredients and frozen food across Jabodetabek in under 3 hours.</p>
      <aside class="notes">Open strong: cold-chain logistics for small culinary brands is still run on WhatsApp and ice boxes.</aside>
    </section>

    <section class="slide" data-design-id="slide-4-traction" data-title="Traction">
      <div class="kicker">Traction · Jul 2026</div>
      <h2 class="slide-h2">380 culinary merchants ship daily with 98.4% on-time arrival.</h2>
      <div class="kpi-grid">
        <div class="kpi-box"><div class="kpi-num">Rp 4,2 M</div><div class="kpi-lbl">Monthly GMV (+28% MoM)</div></div>
        <div class="kpi-box"><div class="kpi-num">380</div><div class="kpi-lbl">Active paying UMKM merchants</div></div>
        <div class="kpi-box"><div class="kpi-num">0.4%</div><div class="kpi-lbl">Spoilage rate across 42k trips</div></div>
      </div>
      <aside class="notes">Emphasize retention: merchants stay because spoilage drops from 6% to 0.4%.</aside>
    </section>
  </div>
  <script src="_runtime/html-ppt/runtime.js"></script>
</body>
</html>
```
