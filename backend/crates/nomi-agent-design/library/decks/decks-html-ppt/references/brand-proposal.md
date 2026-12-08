# Gold Deck Archetype: Brand / Hospitality Proposal (hospitality-warm / editorial-serif)

7-slide arc: (1) Full-bleed photography cover + scrim -> (2) Brand philosophy split -> (3) Signature menu visual showcase -> (4) Outlet concept & economics -> (5) Investment tier table (`Rp 350 jt`) -> (6) 14-month BEP timeline -> (7) Next steps & contact.

```html
<!doctype html>
<html lang="id">
<head>
  <meta charset="utf-8" />
  <title>Matcha Karsa - Proposal Kemitraan</title>
  <link rel="stylesheet" href="_runtime/html-ppt/base.css" />
  <link rel="stylesheet" href="_runtime/html-ppt/animations.css" />
  <link id="theme-link" rel="stylesheet" href="_runtime/html-ppt/themes/hospitality-warm.css" />
  <style>
    .slide { padding: 80px 104px; gap: 32px; }
    .cover-photo { position: relative; padding: 0; overflow: hidden; justify-content: flex-end; }
    .cover-photo img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
    .cover-scrim { position: absolute; inset: 0; background: linear-gradient(180deg, rgba(20,14,10,0.08) 0%, rgba(20,14,10,0.78) 100%); }
    .cover-copy { position: relative; z-index: 2; padding: 88px 104px; color: #fbf7f0; }
    .cover-copy h1 { font-family: var(--font-display); font-size: 80px; line-height: 1.04; margin: 0 0 18px; }
    .cover-copy p { font-size: 28px; opacity: 0.9; margin: 0; max-width: 44ch; }
    .split { display: grid; grid-template-columns: 1.1fr 0.9fr; gap: 64px; align-items: center; width: 100%; }
    .split img { width: 100%; height: 760px; object-fit: cover; border-radius: 14px; }
  </style>
</head>
<body>
  <div class="deck">
    <section class="slide cover-photo" data-design-id="slide-1-cover" data-title="Matcha Karsa">
      <img src="_images/matcha-karsa-hero.jpg" alt="Matcha Karsa bar" />
      <div class="cover-scrim"></div>
      <div class="cover-copy">
        <h1>Matcha Karsa</h1>
        <p>Proposal Kemitraan Gerai · Jakarta &amp; Bandung · 2026</p>
      </div>
      <aside class="notes">Introduce Matcha Karsa as an everyday ceremonial matcha bar built for modern Indonesian malls and neighborhoods.</aside>
    </section>

    <section class="slide" data-design-id="slide-2-concept" data-title="Konsep Gerai">
      <div class="split">
        <div>
          <h2 style="font-family:var(--font-display);font-size:52px;line-height:1.12;margin:0 0 24px;">Gerai 24 m2 yang cepat balik modal dan konsisten rasanya.</h2>
          <p style="font-size:28px;line-height:1.5;color:var(--text-2);margin:0;">Paket kemitraan Rp 350 juta mencakup peralatan seduh, pelatihan barista 14 hari, dan suplai bubuk uji-matcha langsung dari Kyoto.</p>
        </div>
        <img src="_images/matcha-bar-interior.jpg" alt="Interior gerai" />
      </div>
      <aside class="notes">Walk through why the compact 24 sqm footprint keeps mall rent under 15% of revenue.</aside>
    </section>
  </div>
  <script src="_runtime/html-ppt/runtime.js"></script>
</body>
</html>
```
