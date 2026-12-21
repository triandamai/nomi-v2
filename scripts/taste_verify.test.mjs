import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

import {
  deltaE2000,
  penToBrandSystem,
  verifySpecs,
} from './taste_verify.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const CLI_PATH = path.join(__dirname, 'taste_verify.mjs');

function makePickleReference() {
  return {
    meta: { name: 'pickle-ref', source: 'https://pickle.com' },
    colours: {
      palette: [
        { name: 'ground', hex: '#FAF8F5', role: 'ground' },
        { name: 'surface', hex: '#FFFFFF', role: 'surface' },
        { name: 'ink', hex: '#141413', role: 'ink' },
        { name: 'ink-soft', hex: '#6E6B65', role: 'ink-soft' },
        { name: 'accent', hex: '#635BFF', role: 'accent' },
        { name: 'line', hex: '#E6E2DC', role: 'line' },
      ],
    },
    typography: {
      fonts: [
        { family: 'Instrument Serif', role: 'display', weights: [400, 600] },
        { family: 'Inter', role: 'body', weights: [400, 500, 600] },
      ],
      scale: [
        { fontSize: 56, lineHeight: 1.05, fontWeight: 600, role: 'display' },
        { fontSize: 28, lineHeight: 1.2, fontWeight: 600, role: 'heading' },
        { fontSize: 16, lineHeight: 1.5, fontWeight: 400, role: 'body' },
        { fontSize: 13, lineHeight: 1.4, fontWeight: 500, role: 'caption' },
      ],
      scaleRatio: 3.5,
    },
    layout: {
      widths: [1280, 390],
      gaps: [8, 16, 24, 32],
      paddings: [16, 24, 32],
      directions: ['vertical', 'horizontal'],
    },
    surfaces: {
      radii: [8, 12, 16, 999],
      borders: [{ thickness: 1, fill: '#E6E2DC' }],
      gradients: [],
    },
    elevation: {
      shadows: [
        { offset: { x: 0, y: 8 }, blur: 24, spread: 0, color: '#00000012' },
      ],
    },
    components: {
      buttons: [{ height: 44, cornerRadius: 999, paddingX: 20 }],
      cards: [{ cornerRadius: 16, padding: 24 }],
    },
  };
}

function makeNomiInspiredPen() {
  return {
    version: '1.0',
    themes: { theme: ['light'] },
    variables: {
      'color-ground': { type: 'color', value: '#FAF8F5' },
      'color-surface': { type: 'color', value: '#FFFFFF' },
      'color-ink': { type: 'color', value: '#141413' },
      'color-accent': { type: 'color', value: '#008E58' },
      'color-line': { type: 'color', value: '#E6E2DC' },
      'font-display': { type: 'string', value: 'Geist' },
      'font-body': { type: 'string', value: 'Geist' },
      'space-4': { type: 'number', value: 16 },
      'radius-card': { type: 'number', value: 16 },
    },
    children: [
      {
        id: 'desktop-home',
        type: 'frame',
        name: 'Desktop Home',
        width: 1280,
        height: 800,
        layout: 'vertical',
        padding: 32,
        gap: 24,
        fill: '$color-ground',
        children: [
          {
            id: 'hero-title',
            type: 'text',
            content: 'Manage daily cashflow cleanly',
            fontFamily: '$font-display',
            fontSize: 56,
            lineHeight: 1.05,
            fontWeight: 600,
            fill: '$color-ink',
          },
          {
            id: 'hero-body',
            type: 'text',
            content: 'Track income and expenses without spreadsheets.',
            fontFamily: '$font-body',
            fontSize: 16,
            lineHeight: 1.5,
            fontWeight: 400,
            fill: '$color-ink',
          },
          {
            id: 'feature-card',
            type: 'frame',
            name: 'Feature Card',
            reusable: true,
            layout: 'vertical',
            padding: 24,
            gap: 16,
            fill: '$color-surface',
            cornerRadius: '$radius-card',
            stroke: { align: 'inside', thickness: 1, fill: '$color-line' },
            effect: { type: 'shadow', offset: { x: 0, y: 8 }, blur: 24, spread: 0, color: '#00000012' },
            children: [
              {
                id: 'cta-button',
                type: 'frame',
                name: 'Primary Button',
                layout: 'horizontal',
                height: 44,
                padding: [10, 20],
                cornerRadius: 999,
                fill: '$color-accent',
                children: [
                  {
                    id: 'cta-label',
                    type: 'text',
                    content: 'Start free',
                    fontFamily: '$font-body',
                    fontSize: 14,
                    fontWeight: 600,
                    fill: '#FFFFFF',
                  },
                ],
              },
            ],
          },
        ],
      },
      {
        id: 'mobile-home',
        type: 'frame',
        name: 'Mobile Home',
        width: 390,
        height: 844,
        layout: 'vertical',
        padding: 16,
        gap: 16,
        fill: '$color-ground',
        children: [],
      },
    ],
  };
}

test('deltaE2000 returns 0 for identical colors and > 12 for distant hues', () => {
  assert.equal(deltaE2000('#008E58', '#008E58'), 0);
  assert.equal(deltaE2000('#fff', '#FFFFFF'), 0);
  const near = deltaE2000('#FAF8F5', '#FAF7F4');
  assert.ok(near > 0 && near < 3, `expected small dE, got ${near}`);
  const far = deltaE2000('#008E58', '#635BFF');
  assert.ok(far > 20, `expected large dE between emerald and violet, got ${far}`);
});

test('penToBrandSystem extracts variables, typography, layout, surfaces, and elevation from .pen', () => {
  const pen = makeNomiInspiredPen();
  const sys = penToBrandSystem([{ path: 'canvas.pen', content: JSON.stringify(pen) }], 'nomi-worktree');

  assert.equal(sys.meta.name, 'nomi-worktree');
  const hexes = sys.colours.palette.map((c) => c.hex);
  assert.ok(hexes.includes('#008E58'), `missing emerald in ${hexes}`);
  assert.ok(hexes.includes('#FAF8F5'), `missing ground in ${hexes}`);

  const families = sys.typography.fonts.map((f) => f.family);
  assert.ok(families.includes('Geist'), `missing Geist in ${families}`);
  assert.ok(Math.abs(sys.typography.scaleRatio - 3.5) < 0.1, `unexpected ratio ${sys.typography.scaleRatio}`);

  assert.ok(sys.layout.widths.includes(1280));
  assert.ok(sys.layout.widths.includes(390));
  assert.ok(sys.layout.gaps.includes(16));
  assert.ok(sys.surfaces.radii.includes(16));
  assert.ok(sys.surfaces.radii.includes(999));
  assert.equal(sys.elevation.shadows.length, 1);
  assert.equal(sys.components.reusable.length, 1);
});

test('verifySpecs in clone mode strictly penalizes color, font, and extra surface/elevation drift', () => {
  const ref = makePickleReference();
  const candPen = makeNomiInspiredPen();
  candPen.children[0].children[2].fill = {
    type: 'linear',
    angle: 135,
    stops: [
      { offset: 0, color: '#008E58' },
      { offset: 1, color: '#004D30' },
    ],
  };
  candPen.children[0].children[2].effect = [
    { type: 'shadow', offset: { x: 0, y: 8 }, blur: 24, spread: 0, color: '#00000012' },
    { type: 'shadow', offset: { x: 0, y: 20 }, blur: 48, spread: 4, color: '#008E5840' },
  ];
  const cand = penToBrandSystem([{ path: 'canvas.pen', content: JSON.stringify(candPen) }], 'nomi');

  const report = verifySpecs(ref, cand, { mode: 'clone' });
  assert.equal(report.mode, 'clone');
  assert.ok(report.dimensions.colours.aligned_pct < 90, `expected colour penalty in clone mode: ${report.dimensions.colours.aligned_pct}`);
  assert.ok(report.dimensions.typography.aligned_pct < 85, `expected typography font penalty in clone mode: ${report.dimensions.typography.aligned_pct}`);
  assert.ok(report.dimensions.surfaces.aligned_pct < 95, `expected extra gradient penalty in clone mode: ${report.dimensions.surfaces.aligned_pct}`);
  assert.ok(report.dimensions.elevation.aligned_pct < 95, `expected extra shadow penalty in clone mode: ${report.dimensions.elevation.aligned_pct}`);

  const emeraldToken = report.dimensions.colours.tokens.find((t) => t.right === '#008E58');
  assert.ok(emeraldToken, 'expected #008E58 token entry');
  assert.equal(emeraldToken.not_in_reference, true);
  assert.equal(emeraldToken.intentional_brand_override, false);
  assert.ok(emeraldToken.delta_e > 12);

  assert.ok(Array.isArray(report.visual_identity) && report.visual_identity.length >= 2);
  for (const finding of report.visual_identity) {
    assert.ok(['Typography', 'Palette', 'Components', 'Imagery'].includes(finding.category));
    assert.ok(finding.region_hint && finding.summary && finding.forensic_rationale);
  }
  assert.ok(typeof report.fix_patch_prompt === 'string' && report.fix_patch_prompt.length > 20);
});

test('verifySpecs in inspired_layout mode whitelists Nomi emerald & Geist while strictly grading geometry and scale', () => {
  const ref = makePickleReference();
  const cand = penToBrandSystem([{ path: 'canvas.pen', content: JSON.stringify(makeNomiInspiredPen()) }], 'nomi-inspired');

  const report = verifySpecs(ref, cand, { mode: 'inspired_layout' });
  assert.equal(report.mode, 'inspired_layout');
  assert.ok(report.dimensions.colours.aligned_pct >= 90, `emerald should be whitelisted, got ${report.dimensions.colours.aligned_pct}`);
  assert.ok(report.dimensions.typography.aligned_pct >= 90, `Geist with matching 3.5 scale ratio should pass, got ${report.dimensions.typography.aligned_pct}`);
  assert.ok(report.dimensions.layout.aligned_pct >= 85);
  assert.ok(report.dimensions.surfaces.aligned_pct >= 85);
  assert.ok(report.dimensions.elevation.aligned_pct >= 85);

  const emeraldToken = report.dimensions.colours.tokens.find((t) => t.right === '#008E58');
  assert.ok(emeraldToken);
  assert.equal(emeraldToken.intentional_brand_override, true);
  assert.ok(emeraldToken.delta_e > 12);

  const geistToken = report.dimensions.typography.tokens.find((t) => t.right === 'Geist');
  assert.ok(geistToken);
  assert.equal(geistToken.intentional_brand_override, true);

  // Now break layout, surfaces, elevation, and typography scale ratio in inspired_layout mode
  const brokenPen = makeNomiInspiredPen();
  brokenPen.children[0].width = 960;
  brokenPen.children[0].gap = 64;
  brokenPen.children[0].children[0].fontSize = 18; // breaks 3.5 scale ratio -> 18/16 = 1.125
  brokenPen.children[0].children[2].cornerRadius = 2; // breaks card geometry
  brokenPen.children[0].children[2].effect = [
    { type: 'shadow', offset: { x: 0, y: 24 }, blur: 60, spread: 8, color: '#00000060' },
    { type: 'shadow', offset: { x: 0, y: 4 }, blur: 10, spread: 0, color: '#00000030' },
  ];
  const brokenCand = penToBrandSystem([{ path: 'canvas.pen', content: JSON.stringify(brokenPen) }], 'nomi-broken');
  const brokenReport = verifySpecs(ref, brokenCand, { mode: 'inspired_layout' });
  assert.ok(brokenReport.dimensions.layout.aligned_pct < 80, `layout should fail strictly: ${brokenReport.dimensions.layout.aligned_pct}`);
  assert.ok(brokenReport.dimensions.typography.aligned_pct < 80, `scale ratio should fail strictly: ${brokenReport.dimensions.typography.aligned_pct}`);
  assert.ok(brokenReport.dimensions.surfaces.aligned_pct < 85, `surface radius drift should fail strictly: ${brokenReport.dimensions.surfaces.aligned_pct}`);
  assert.ok(brokenReport.dimensions.elevation.aligned_pct < 85, `elevation drift should fail strictly: ${brokenReport.dimensions.elevation.aligned_pct}`);
});

test('CLI verifies --reference JSON against --candidate .pen directory and writes --out report', () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'taste-verify-cli-'));
  try {
    const refPath = path.join(tmp, 'ref.json');
    const penDir = path.join(tmp, 'pen');
    const outPath = path.join(tmp, 'report.json');
    fs.mkdirSync(penDir);
    fs.writeFileSync(refPath, JSON.stringify(makePickleReference()));
    fs.writeFileSync(path.join(penDir, 'canvas.pen'), JSON.stringify(makeNomiInspiredPen()));

    const stdout = execFileSync(process.execPath, [
      CLI_PATH,
      '--reference', refPath,
      '--candidate', penDir,
      '--mode', 'inspired_layout',
      '--out', outPath,
    ], { encoding: 'utf8' });

    const parsed = JSON.parse(stdout);
    const saved = JSON.parse(fs.readFileSync(outPath, 'utf8'));
    assert.deepEqual(parsed, saved);
    assert.equal(parsed.mode, 'inspired_layout');
    assert.ok(parsed.dimensions.colours.aligned_pct >= 90);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

test('handles rgb() normalization, identical clone 100% parity, invalid mode, and local URL guard', () => {
  assert.equal(deltaE2000('rgb(0, 142, 88)', '#008E58'), 0);
  assert.equal(deltaE2000('not-a-color', '#008E58'), null);

  const ref = makePickleReference();
  const exact = verifySpecs(ref, ref, { mode: 'clone' });
  assert.equal(exact.overall_aligned_pct, 100);
  assert.equal(exact.visual_identity.length, 0);

  assert.throws(() => verifySpecs(ref, ref, { mode: 'bogus' }), /Unsupported verify mode/);

  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'taste-verify-guard-'));
  try {
    const refPath = path.join(tmp, 'ref.json');
    fs.writeFileSync(refPath, JSON.stringify(ref));
    assert.throws(
      () => execFileSync(process.execPath, [CLI_PATH, '--reference', refPath, '--candidate', 'http://localhost:3000'], { stdio: 'pipe' }),
      /allow-local/,
    );
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

test('supports 13-module brand-system.json schema with baseline/secondary colours, string shadows, and titles', () => {
  const synthRef = {
    overview: { slug: 'synth-ref', title: 'Synth Ref' },
    colours: {
      baseline: { ground: '#ffffff', surface: '#f5f5f5', ink: '#000000', accent: '#3c90ff' },
      secondary: [{ hex: '#1d1d1f', role: 'ink' }],
    },
    typography: {
      titles: [{ tag: 'h1', font_family: 'Inter', font_size: '48px', font_weight: '600' }],
      paragraphs: [{ tag: 'body', font_family: 'Inter', font_size: '16px', font_weight: '400' }],
    },
    layout: { grid: { max_columns: 12, container_max_width: '1280px' } },
    surfaces: { gradients: ['linear-gradient(180deg, #fff, #f5f5f5)'] },
    elevation: {
      shadows: ['rgba(0, 0, 0, 0.1) 0px 4px 12px'],
      borders: ['1px solid #e5e5e5'],
    },
    interactions: {
      buttons: [{ label: 'CTA', default: { borderRadius: '9999px' } }],
    },
  };
  const synthCand = {
    overview: { slug: 'synth-cand', title: 'Synth Cand' },
    colours: {
      baseline: { ground: '#faf8f5', surface: '#f0f0ed', ink: '#0e1114', accent: '#008e58' },
      secondary: [{ hex: '#17171a', role: 'ink' }],
    },
    typography: {
      titles: [{ tag: 'h1', font_family: 'Geist', font_size: '44px', font_weight: '600' }],
      paragraphs: [{ tag: 'body', font_family: 'Geist', font_size: '16px', font_weight: '400' }],
    },
    layout: { grid: { max_columns: 12, container_max_width: '1280px' } },
    surfaces: { gradients: [] },
    elevation: {
      shadows: ['rgba(0, 0, 0, 0.18) 0px 8px 24px'],
      borders: ['1px solid #ebebeb'],
    },
    interactions: {
      buttons: [{ label: 'CTA', default: { borderRadius: '10px' } }],
    },
  };

  const cloneReport = verifySpecs(synthRef, synthCand, { mode: 'clone' });
  assert.ok(cloneReport.dimensions.colours.tokens.length >= 4);
  assert.ok(cloneReport.dimensions.elevation.tokens[0].right.includes('y:8,blur:24'));
  assert.ok(cloneReport.dimensions.typography.tokens.length >= 1);

  const inspiredReport = verifySpecs(synthRef, synthCand, { mode: 'inspired_layout' });
  assert.ok(inspiredReport.dimensions.colours.aligned_pct >= cloneReport.dimensions.colours.aligned_pct);
});

test('supports v2 16-module brand-system.json schema with families, highlights, gradient_cards, shadow_cards, and grid gutters', () => {
  const v2Ref = {
    schema_version: 2,
    colours: {
      baseline: { ground: '#fdfdfc', surface: '#f5f5f4', ink: '#1c1b1b', accent: '#f9ab95' },
      secondary_families: [
        { family: 'orange', shades: [{ hex: '#f5d188', role: 'accent' }] },
      ],
    },
    typography: {
      highlights: { display_font: 'Charter', body_font: 'Avenir Next', mono_font: 'Menlo' },
      titles: [{ tag: 'h1', font_family: 'Charter', font_size: '64px' }],
      paragraphs: [{ tag: 'p', font_family: 'Avenir Next', font_size: '16px' }],
    },
    layout: {
      grid: { max_columns: 3, gutter: '24px', container_max_width: '1280px' },
      breakpoints: [{ name: 'mobile', range: '>= 640px', gutter: '16px' }],
      raw_breakpoints: ['640px', '80rem', '1440px'],
    },
    surfaces: {
      gradient_cards: [
        { name: 'Hero', css: 'radial-gradient(#f7f8f4, #fdfdfc)' },
        { name: 'Noop', css: 'linear-gradient(currentcolor, currentcolor)' },
      ],
    },
    elevation: {
      shadow_cards: [
        { name: 'Elevation 1', css: '0px 8px 24px rgba(0, 0, 0, 0.12)' },
        { name: 'Unset', css: 'unset' },
      ],
      borders: ['1px solid #e5e5e5', 'unset'],
    },
    interactions: {
      button_variants: [{ name: 'CTA', default: { borderRadius: '6px' } }],
    },
  };
  const matchingPen = {
    variables: {
      ground: { value: '#fdfdfc' },
      accent: { value: '#f5d188' },
    },
    children: [
      {
        id: 'desktop',
        type: 'frame',
        width: 1440,
        height: 900,
        layout: 'vertical',
        gap: 24,
        fill: '$ground',
        cornerRadius: 6,
        stroke: { thickness: 1, fill: '#e5e5e5' },
        effect: { type: 'shadow', offset: { x: 0, y: 8 }, blur: 24, spread: 0 },
        children: [
          { id: 'h1', type: 'text', content: 'Hello', fontFamily: 'Charter', fontSize: 64, fill: '#1c1b1b' },
          { id: 'p', type: 'text', content: 'Body', fontFamily: 'Avenir Next', fontSize: 16, fill: '#1c1b1b' },
        ],
      },
    ],
  };
  const cand = penToBrandSystem([{ path: 'design.pen', content: JSON.stringify(matchingPen) }], 'v2-cand');
  const report = verifySpecs(v2Ref, cand, { mode: 'clone' });

  const goldToken = report.dimensions.colours.tokens.find((t) => t.right === '#F5D188');
  assert.ok(goldToken && !goldToken.not_in_reference, `expected secondary_families shade #F5D188 matched: ${JSON.stringify(goldToken)}`);
  assert.equal(report.dimensions.typography.aligned_pct, 100, `expected 100% typography parity, got ${JSON.stringify(report.dimensions.typography)}`);
  assert.ok(report.dimensions.layout.aligned_pct >= 80, `expected layout >= 80% with v2 raw_breakpoints & gutter, got ${report.dimensions.layout.aligned_pct}`);
  assert.equal(report.dimensions.surfaces.aligned_pct, 100, `expected 100% surfaces parity, got ${JSON.stringify(report.dimensions.surfaces)}`);
  assert.equal(report.dimensions.elevation.aligned_pct, 100, `expected 100% elevation parity, got ${JSON.stringify(report.dimensions.elevation)}`);
});
