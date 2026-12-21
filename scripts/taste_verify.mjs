#!/usr/bin/env node
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const DEFAULT_BRAND_HEX_WHITELIST = new Set([
  '#008E58', '#007A4B', '#00A86B', '#059669', '#10B981',
  '#1C1917', '#09090B', '#FAF8F5', '#FAF7F2', '#FFFFFF', '#000000',
]);

const DEFAULT_BRAND_FONT_WHITELIST = new Set([
  'geist', 'geist mono', 'inter', 'plus jakarta sans', 'instrument sans', 'jetbrains mono',
]);

function normalizeHex(input) {
  if (typeof input !== 'string') return null;
  const trimmed = input.trim();
  const rgbMatch = /^rgba?\(\s*(\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})(?:\s*,\s*[\d.]+)?\s*\)$/i.exec(trimmed);
  if (rgbMatch) {
    const parts = [rgbMatch[1], rgbMatch[2], rgbMatch[3]].map((n) =>
      Math.max(0, Math.min(255, Number.parseInt(n, 10))).toString(16).padStart(2, '0').toUpperCase(),
    );
    return `#${parts.join('')}`;
  }
  const hexMatch = /^#([0-9a-f]{3}|[0-9a-f]{4}|[0-9a-f]{6}|[0-9a-f]{8})$/i.exec(trimmed);
  if (!hexMatch) return null;
  let hex = hexMatch[1].toUpperCase();
  if (hex.length === 3 || hex.length === 4) {
    hex = hex.slice(0, 3).split('').map((c) => c + c).join('');
  } else if (hex.length === 8) {
    hex = hex.slice(0, 6);
  }
  return `#${hex}`;
}

function hexToRgb(hex) {
  const norm = normalizeHex(hex);
  if (!norm) return null;
  return {
    r: Number.parseInt(norm.slice(1, 3), 16),
    g: Number.parseInt(norm.slice(3, 5), 16),
    b: Number.parseInt(norm.slice(5, 7), 16),
  };
}

function srgbToLab(rgb) {
  const linearize = (v) => {
    const s = v / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  const r = linearize(rgb.r);
  const g = linearize(rgb.g);
  const b = linearize(rgb.b);

  const x = (r * 0.4124564 + g * 0.3575761 + b * 0.1804375) / 0.95047;
  const y = (r * 0.2126729 + g * 0.7151522 + b * 0.0721750) / 1.0;
  const z = (r * 0.0193339 + g * 0.1191920 + b * 0.9503041) / 1.08883;

  const f = (t) => (t > 0.008856 ? Math.cbrt(t) : 7.787 * t + 16 / 116);
  const fx = f(x);
  const fy = f(y);
  const fz = f(z);

  return {
    L: 116 * fy - 16,
    a: 500 * (fx - fy),
    b: 200 * (fy - fz),
  };
}

/**
 * Computes CIEDE2000 perceptual color difference between two hex or rgb() strings.
 */
export function deltaE2000(hexA, hexB) {
  const rgbA = hexToRgb(hexA);
  const rgbB = hexToRgb(hexB);
  if (!rgbA || !rgbB) return null;
  if (rgbA.r === rgbB.r && rgbA.g === rgbB.g && rgbA.b === rgbB.b) return 0;

  const lab1 = srgbToLab(rgbA);
  const lab2 = srgbToLab(rgbB);

  const deg2rad = (deg) => (deg * Math.PI) / 180;
  const rad2deg = (rad) => (rad * 180) / Math.PI;

  const C1 = Math.hypot(lab1.a, lab1.b);
  const C2 = Math.hypot(lab2.a, lab2.b);
  const Cbar = (C1 + C2) / 2;
  const Cbar7 = Cbar ** 7;
  const G = 0.5 * (1 - Math.sqrt(Cbar7 / (Cbar7 + 25 ** 7)));

  const a1p = (1 + G) * lab1.a;
  const a2p = (1 + G) * lab2.a;
  const C1p = Math.hypot(a1p, lab1.b);
  const C2p = Math.hypot(a2p, lab2.b);

  const hPrime = (ap, b) => {
    if (ap === 0 && b === 0) return 0;
    const angle = rad2deg(Math.atan2(b, ap));
    return angle >= 0 ? angle : angle + 360;
  };
  const h1p = hPrime(a1p, lab1.b);
  const h2p = hPrime(a2p, lab2.b);

  const dLp = lab2.L - lab1.L;
  const dCp = C2p - C1p;

  let dhp = 0;
  if (C1p * C2p !== 0) {
    const diff = h2p - h1p;
    if (Math.abs(diff) <= 180) dhp = diff;
    else if (diff > 180) dhp = diff - 360;
    else dhp = diff + 360;
  }
  const dHp = 2 * Math.sqrt(C1p * C2p) * Math.sin(deg2rad(dhp / 2));

  const Lbarp = (lab1.L + lab2.L) / 2;
  const Cbarp = (C1p + C2p) / 2;
  let Hbarp = h1p + h2p;
  if (C1p * C2p !== 0) {
    if (Math.abs(h1p - h2p) <= 180) Hbarp = (h1p + h2p) / 2;
    else if (h1p + h2p < 360) Hbarp = (h1p + h2p + 360) / 2;
    else Hbarp = (h1p + h2p - 360) / 2;
  }

  const T = 1
    - 0.17 * Math.cos(deg2rad(Hbarp - 30))
    + 0.24 * Math.cos(deg2rad(2 * Hbarp))
    + 0.32 * Math.cos(deg2rad(3 * Hbarp + 6))
    - 0.20 * Math.cos(deg2rad(4 * Hbarp - 63));

  const dTheta = 30 * Math.exp(-(((Hbarp - 275) / 25) ** 2));
  const Cbarp7 = Cbarp ** 7;
  const RC = 2 * Math.sqrt(Cbarp7 / (Cbarp7 + 25 ** 7));
  const Lbarp50Sq = (Lbarp - 50) ** 2;
  const SL = 1 + (0.015 * Lbarp50Sq) / Math.sqrt(20 + Lbarp50Sq);
  const SC = 1 + 0.045 * Cbarp;
  const SH = 1 + 0.015 * Cbarp * T;
  const RT = -Math.sin(deg2rad(2 * dTheta)) * RC;

  const dE = Math.sqrt(
    (dLp / SL) ** 2
    + (dCp / SC) ** 2
    + (dHp / SH) ** 2
    + RT * (dCp / SC) * (dHp / SH),
  );
  return Math.round(dE * 100) / 100;
}

function resolveVar(value, variables) {
  if (typeof value === 'string' && value.startsWith('$')) {
    const key = value.slice(1);
    const entry = variables[key];
    if (entry === undefined) return value;
    if (Array.isArray(entry.value)) {
      const first = entry.value.find((v) => v && v.value !== undefined);
      return first ? first.value : value;
    }
    if (entry && typeof entry === 'object' && 'value' in entry) {
      return entry.value;
    }
    return entry;
  }
  return value;
}

function addNumber(set, val) {
  if (typeof val === 'number' && Number.isFinite(val)) {
    set.add(Math.round(val * 100) / 100);
  }
}

function collectPadding(set, raw, variables) {
  const val = resolveVar(raw, variables);
  if (typeof val === 'number') {
    addNumber(set, val);
  } else if (Array.isArray(val)) {
    for (const item of val) addNumber(set, resolveVar(item, variables));
  }
}

function parseShadow(effect, variables) {
  if (!effect || typeof effect !== 'object') return null;
  if (effect.type && effect.type !== 'shadow') return null;
  const ox = Number(effect.offset?.x ?? effect.x ?? 0);
  const oy = Number(effect.offset?.y ?? effect.y ?? 0);
  const blur = Number(effect.blur ?? 0);
  const spread = Number(effect.spread ?? 0);
  const color = String(resolveVar(effect.color ?? '#00000018', variables));
  return {
    offset: { x: ox, y: oy },
    blur,
    spread,
    color,
    shadowType: effect.shadowType ?? 'drop',
  };
}

function addColorRecord(colorMap, rawHex, role, name) {
  const norm = normalizeHex(rawHex);
  if (!norm) return;
  const existing = colorMap.get(norm);
  if (existing) {
    existing.count += 1;
    if (!existing.role && role) existing.role = role;
    if (!existing.name && name) existing.name = name;
  } else {
    colorMap.set(norm, {
      name: name || role || norm,
      hex: norm,
      role: role || 'token',
      count: 1,
    });
  }
}

function inferRoleFromName(name) {
  const lower = String(name || '').toLowerCase();
  if (lower.includes('ground') || lower.includes('bg') || lower.includes('background')) return 'ground';
  if (lower.includes('surface') || lower.includes('card') || lower.includes('panel')) return 'surface';
  if (lower.includes('ink') || lower.includes('text') || lower.includes('foreground')) return 'ink';
  if (lower.includes('accent') || lower.includes('primary') || lower.includes('brand')) return 'accent';
  if (lower.includes('border') || lower.includes('line') || lower.includes('stroke')) return 'line';
  return 'token';
}

function extractPenFilesList(penFiles) {
  if (typeof penFiles === 'string') {
    return [{ path: 'canvas.pen', content: penFiles }];
  }
  if (!Array.isArray(penFiles)) {
    if (penFiles && typeof penFiles === 'object') {
      return [{ path: 'canvas.pen', content: JSON.stringify(penFiles) }];
    }
    throw new Error('penFiles must be an array, object, or JSON string');
  }
  return penFiles.map((item, idx) => {
    if (typeof item === 'string') return { path: `file-${idx}.pen`, content: item };
    if (item && typeof item === 'object' && 'content' in item) {
      return { path: item.path || `file-${idx}.pen`, content: item.content };
    }
    return { path: `file-${idx}.pen`, content: JSON.stringify(item) };
  });
}

/**
 * Converts OpenPencil (.pen) document(s) into a normalized brand-system.json structure.
 */
export function penToBrandSystem(penFiles, worktreeName = 'pen-candidate') {
  const files = extractPenFilesList(penFiles);
  const variables = {};
  const docs = [];

  for (const file of files) {
    const parsed = typeof file.content === 'string' ? JSON.parse(file.content) : file.content;
    if (parsed && typeof parsed === 'object') {
      Object.assign(variables, parsed.variables || {});
      docs.push(parsed);
    }
  }

  const colorMap = new Map();
  const fontMap = new Map();
  const scaleList = [];
  const widths = new Set();
  const heights = new Set();
  const gaps = new Set();
  const paddings = new Set();
  const directions = new Set();
  const radii = new Set();
  const borderMap = new Map();
  const gradients = [];
  const shadows = [];
  const reusable = [];
  const buttons = [];
  const cards = [];

  for (const [varName, entry] of Object.entries(variables)) {
    const vals = Array.isArray(entry?.value) ? entry.value : [{ value: entry?.value ?? entry }];
    for (const item of vals) {
      const v = item?.value ?? item;
      if (typeof v === 'string') {
        if (normalizeHex(v)) {
          addColorRecord(colorMap, v, inferRoleFromName(varName), varName);
        } else if (varName.toLowerCase().includes('font') && v.trim()) {
          const fam = v.trim();
          if (!fontMap.has(fam)) fontMap.set(fam, { family: fam, role: varName.includes('display') ? 'display' : 'body', weights: new Set() });
        }
      }
    }
  }

  const visitFill = (fill, roleHint) => {
    if (!fill) return;
    if (Array.isArray(fill)) {
      for (const f of fill) visitFill(f, roleHint);
      return;
    }
    if (typeof fill === 'string') {
      const resolved = resolveVar(fill, variables);
      if (typeof resolved === 'string' && normalizeHex(resolved)) {
        addColorRecord(colorMap, resolved, roleHint, null);
      }
      return;
    }
    if (typeof fill === 'object' && (fill.type === 'linear' || fill.type === 'radial')) {
      const stops = Array.isArray(fill.stops)
        ? fill.stops.map((s) => ({
            offset: s.offset ?? 0,
            color: String(resolveVar(s.color ?? '#000000', variables)),
          }))
        : [];
      for (const s of stops) addColorRecord(colorMap, s.color, 'gradient', null);
      gradients.push({ type: fill.type, angle: fill.angle ?? 180, stops });
    }
  };

  const visitNode = (node, depth) => {
    if (!node || typeof node !== 'object') return;
    if (depth === 1) {
      if (typeof node.width === 'number') widths.add(node.width);
      if (typeof node.height === 'number') heights.add(node.height);
    }

    if (typeof node.layout === 'string' && node.layout !== 'none') {
      directions.add(node.layout);
    }
    addNumber(gaps, resolveVar(node.gap, variables));
    collectPadding(paddings, node.padding, variables);

    const resolvedRadius = resolveVar(node.cornerRadius, variables);
    if (typeof resolvedRadius === 'number') addNumber(radii, resolvedRadius);
    else if (Array.isArray(resolvedRadius)) {
      for (const r of resolvedRadius) addNumber(radii, r);
    }

    visitFill(node.fill, node.type === 'text' ? 'ink' : depth === 1 ? 'ground' : 'surface');

    if (node.stroke && typeof node.stroke === 'object') {
      const strokeFill = String(resolveVar(node.stroke.fill || '', variables));
      if (normalizeHex(strokeFill)) addColorRecord(colorMap, strokeFill, 'line', null);
      const thickness = typeof node.stroke.thickness === 'number' ? node.stroke.thickness : 1;
      const key = `${thickness}:${normalizeHex(strokeFill) || strokeFill}`;
      if (!borderMap.has(key)) {
        borderMap.set(key, { thickness, fill: normalizeHex(strokeFill) || strokeFill });
      }
    }

    if (node.effect) {
      const effects = Array.isArray(node.effect) ? node.effect : [node.effect];
      for (const eff of effects) {
        const parsed = parseShadow(eff, variables);
        if (parsed) shadows.push(parsed);
      }
    }

    if (node.type === 'text') {
      const fontFamily = resolveVar(node.fontFamily, variables);
      const weight = typeof node.fontWeight === 'number' ? node.fontWeight : 400;
      if (typeof fontFamily === 'string' && fontFamily.trim() && !fontFamily.startsWith('$')) {
        const fam = fontFamily.trim();
        if (!fontMap.has(fam)) fontMap.set(fam, { family: fam, role: (node.fontSize || 16) >= 28 ? 'display' : 'body', weights: new Set() });
        fontMap.get(fam).weights.add(weight);
      }
      if (typeof node.fontSize === 'number') {
        scaleList.push({
          fontSize: node.fontSize,
          lineHeight: typeof node.lineHeight === 'number' ? node.lineHeight : 1.4,
          fontWeight: weight,
          role: node.fontSize >= 36 ? 'display' : node.fontSize >= 20 ? 'heading' : node.fontSize >= 15 ? 'body' : 'caption',
        });
      }
    }

    const lowerName = String(node.name || node.id || '').toLowerCase();
    if (node.reusable === true) {
      reusable.push({
        id: node.id,
        name: node.name || node.id,
        cornerRadius: typeof resolvedRadius === 'number' ? resolvedRadius : null,
        height: typeof node.height === 'number' ? node.height : null,
      });
    }
    if (lowerName.includes('button') || lowerName.includes('btn') || lowerName.includes('cta')) {
      buttons.push({
        id: node.id,
        height: typeof node.height === 'number' ? node.height : null,
        cornerRadius: typeof resolvedRadius === 'number' ? resolvedRadius : null,
      });
    } else if (lowerName.includes('card') && node.type === 'frame') {
      cards.push({
        id: node.id,
        cornerRadius: typeof resolvedRadius === 'number' ? resolvedRadius : null,
        padding: typeof resolveVar(node.padding, variables) === 'number' ? resolveVar(node.padding, variables) : null,
      });
    }

    if (Array.isArray(node.children)) {
      for (const child of node.children) visitNode(child, depth + 1);
    }
  };

  for (const doc of docs) {
    if (Array.isArray(doc.children)) {
      for (const child of doc.children) visitNode(child, 1);
    }
  }

  const sizes = [...new Set(scaleList.map((s) => s.fontSize))].sort((a, b) => b - a);
  const bodyCandidate = scaleList.find((s) => s.fontSize >= 14 && s.fontSize <= 18)?.fontSize
    || sizes[sizes.length - 1]
    || 16;
  const displaySize = sizes[0] || bodyCandidate;
  const scaleRatio = Math.round((displaySize / Math.max(bodyCandidate, 1)) * 100) / 100;

  return {
    meta: {
      name: worktreeName || 'pen-candidate',
      source: 'pen',
      files: files.map((f) => f.path),
    },
    colours: {
      palette: [...colorMap.values()],
    },
    typography: {
      fonts: [...fontMap.values()].map((f) => ({
        family: f.family,
        role: f.role,
        weights: [...f.weights].sort((a, b) => a - b),
      })),
      scale: scaleList,
      scaleRatio,
    },
    layout: {
      widths: [...widths].sort((a, b) => b - a),
      heights: [...heights].sort((a, b) => b - a),
      gaps: [...gaps].sort((a, b) => a - b),
      paddings: [...paddings].sort((a, b) => a - b),
      directions: [...directions].sort(),
    },
    surfaces: {
      radii: [...radii].sort((a, b) => a - b),
      borders: [...borderMap.values()],
      gradients,
    },
    elevation: {
      shadows,
    },
    components: {
      reusable,
      buttons,
      cards,
    },
  };
}

function isCssNoise(raw) {
  const s = String(raw ?? '').trim().toLowerCase();
  return !s || s === 'none' || s === 'unset' || s === 'initial' || s === 'inherit' || s === 'normal';
}

function isDegenerateGradient(raw) {
  if (raw && typeof raw === 'object' && typeof raw.css !== 'string' && typeof raw.value !== 'string') {
    return false;
  }
  const css = typeof raw === 'string' ? raw : (raw?.css ?? raw?.value ?? '');
  const compact = String(css).toLowerCase().replace(/\s+/g, '');
  return !compact || compact.includes('gradient(currentcolor,currentcolor)');
}

function parseCssShadow(raw) {
  if (raw && typeof raw === 'object') {
    if (typeof raw.css === 'string' || typeof raw.value === 'string' || typeof raw.box_shadow === 'string') {
      return parseCssShadow(raw.css ?? raw.value ?? raw.box_shadow);
    }
    const ox = Number(raw.offset?.x ?? raw.x ?? 0);
    const oy = Number(raw.offset?.y ?? raw.y ?? 0);
    const blur = Number(raw.blur ?? 0);
    return {
      offset: { x: Number.isFinite(ox) ? ox : 0, y: Number.isFinite(oy) ? oy : 0 },
      blur: Number.isFinite(blur) ? blur : 0,
      spread: Number(raw.spread ?? 0) || 0,
      color: String(raw.color ?? '#00000018'),
      raw: raw.raw ?? null,
    };
  }
  const str = String(raw ?? '').trim();
  if (isCssNoise(str)) return null;
  const nums = [...str.replace(/var\([^)]+\)/g, '').matchAll(/(-?\d+(?:\.\d+)?)px/g)].map((m) => Number(m[1]));
  return {
    offset: { x: nums[0] ?? 0, y: nums[1] ?? 0 },
    blur: nums[2] ?? 0,
    spread: nums[3] ?? 0,
    color: '#00000018',
    raw: str,
  };
}

function parseCssBorder(raw) {
  if (raw && typeof raw === 'object') {
    if (typeof raw.css === 'string' || typeof raw.value === 'string') {
      return parseCssBorder(raw.css ?? raw.value);
    }
    return {
      thickness: Number(raw.thickness ?? 1) || 1,
      fill: normalizeHex(raw.fill) || String(raw.fill ?? '#0000001a'),
    };
  }
  const str = String(raw ?? '').trim();
  if (isCssNoise(str)) return null;
  const widthMatch = str.match(/(\d+(?:\.\d+)?)px/);
  const hexMatch = str.match(/#[0-9a-fA-F]{3,8}/);
  return {
    thickness: widthMatch ? Number(widthMatch[1]) : 1,
    fill: hexMatch ? (normalizeHex(hexMatch[0]) || hexMatch[0]) : str,
  };
}

function parsePxNumber(raw) {
  if (typeof raw === 'number' && Number.isFinite(raw)) return raw;
  const str = String(raw ?? '');
  const pxMatch = str.match(/(-?\d+(?:\.\d+)?)px/i);
  if (pxMatch) return Math.round(Number(pxMatch[1]));
  const remMatch = str.match(/(-?\d+(?:\.\d+)?)r?em\b/i);
  if (remMatch) return Math.round(Number(remMatch[1]) * 16);
  return null;
}

function normalizeSpec(rawSpec, fallbackName = 'spec') {
  if (!rawSpec || typeof rawSpec !== 'object') {
    throw new Error('Design spec must be an object');
  }
  if (Array.isArray(rawSpec.children) || (rawSpec.variables && !rawSpec.colours && !rawSpec.colors)) {
    return penToBrandSystem([{ path: `${fallbackName}.pen`, content: JSON.stringify(rawSpec) }], fallbackName);
  }

  const rawColors = rawSpec.colours || rawSpec.colors || {};
  let paletteRaw = [];
  if (Array.isArray(rawColors)) {
    paletteRaw = rawColors;
  } else {
    if (Array.isArray(rawColors.palette)) paletteRaw.push(...rawColors.palette);
    if (Array.isArray(rawColors.tokens)) paletteRaw.push(...rawColors.tokens);
    if (rawColors.baseline && typeof rawColors.baseline === 'object') {
      for (const [role, val] of Object.entries(rawColors.baseline)) {
        if (typeof val === 'string') {
          paletteRaw.push({ name: role, hex: val, role });
        }
      }
    }
    if (Array.isArray(rawColors.secondary)) {
      paletteRaw.push(...rawColors.secondary);
    }
    for (const famKey of ['baseline_families', 'secondary_families', 'families']) {
      if (!Array.isArray(rawColors[famKey])) continue;
      for (const fam of rawColors[famKey]) {
        if (!fam || typeof fam !== 'object') continue;
        const famName = fam.family || fam.name || 'token';
        if (typeof fam.hex === 'string' || typeof fam.base_hex === 'string') {
          paletteRaw.push({ name: famName, hex: fam.hex || fam.base_hex, role: fam.role || 'token' });
        }
        const shades = Array.isArray(fam.shades) ? fam.shades : Array.isArray(fam.sub_shades) ? fam.sub_shades : [];
        for (const sh of shades) {
          if (typeof sh === 'string') paletteRaw.push({ name: famName, hex: sh, role: 'token' });
          else if (sh && typeof sh === 'object' && (sh.hex || sh.value)) {
            paletteRaw.push({ name: famName, hex: sh.hex || sh.value, role: sh.role || 'token' });
          }
        }
      }
    }
    if (paletteRaw.length === 0) {
      paletteRaw = Object.entries(rawColors.tokens || rawColors).map(([name, val]) =>
        typeof val === 'string' ? { name, hex: val, role: inferRoleFromName(name) } : { name, ...val },
      );
    }
  }
  const seenHex = new Set();
  const palette = paletteRaw
    .map((c) => {
      if (typeof c === 'string') {
        const hex = normalizeHex(c);
        return hex ? { name: hex, hex, role: 'token' } : null;
      }
      const hex = normalizeHex(c?.hex || c?.value || '');
      return hex ? { name: c.name || c.role || hex, hex, role: c.role || inferRoleFromName(c.name) } : null;
    })
    .filter((c) => {
      if (!c || seenHex.has(c.hex)) return false;
      seenHex.add(c.hex);
      return true;
    });

  const rawTypo = rawSpec.typography || {};
  const fontBuckets = [
    ...(Array.isArray(rawTypo.titles) ? rawTypo.titles.map((t) => ({ ...t, bucketRole: 'display' })) : []),
    ...(Array.isArray(rawTypo.paragraphs) ? rawTypo.paragraphs.map((t) => ({ ...t, bucketRole: 'body' })) : []),
    ...(Array.isArray(rawTypo.labels) ? rawTypo.labels.map((t) => ({ ...t, bucketRole: 'label' })) : []),
    ...(Array.isArray(rawTypo.other) ? rawTypo.other.map((t) => ({ ...t, bucketRole: 'other' })) : []),
  ];
  const highlightFonts = [];
  if (rawTypo.highlights && typeof rawTypo.highlights === 'object') {
    for (const [key, role] of [
      ['display_font', 'display'],
      ['body_font', 'body'],
      ['mono_font', 'mono'],
      ['serif_font', 'serif'],
    ]) {
      const val = rawTypo.highlights[key];
      if (typeof val === 'string' && val.trim()) {
        highlightFonts.push({ family: val.split(',')[0].replace(/['"]/g, '').trim(), role, weights: [] });
      }
    }
  }
  const fontsRaw = [
    ...(Array.isArray(rawTypo.fonts) ? rawTypo.fonts : []),
    ...(Array.isArray(rawTypo.families) ? rawTypo.families : []),
    ...highlightFonts,
    ...fontBuckets.map((entry) => ({
      family: String(entry.font_family || '').split(',')[0].replace(/['"]/g, '').trim(),
      role: entry.bucketRole || 'body',
      weights: entry.font_weight ? [Number(entry.font_weight) || 400] : [],
    })),
  ];
  const seenFonts = new Set();
  const fonts = fontsRaw
    .map((f) => (typeof f === 'string' ? { family: f, role: 'body', weights: [] } : f))
    .filter((f) => {
      if (!f || !f.family) return false;
      const key = `${f.family.toLowerCase()}:${f.role || 'body'}`;
      if (seenFonts.has(key)) return false;
      seenFonts.add(key);
      return true;
    });

  const scale = Array.isArray(rawTypo.scale)
    ? rawTypo.scale
    : [...new Set(fontBuckets.map((e) => parsePxNumber(e.font_size)).filter((n) => n !== null))].sort((a, b) => a - b);
  const sizes = scale.map((s) => (typeof s === 'number' ? s : s.fontSize)).filter((n) => typeof n === 'number');
  const maxFont = sizes.length ? Math.max(...sizes) : 16;
  const bodyFont = sizes.find((n) => n >= 14 && n <= 18) || (sizes.length ? Math.min(...sizes) : 16);
  const scaleRatio = typeof rawTypo.scaleRatio === 'number'
    ? rawTypo.scaleRatio
    : Math.round((maxFont / Math.max(bodyFont, 1)) * 100) / 100;

  const rawWidths = Array.isArray(rawSpec.layout?.widths) ? [...rawSpec.layout.widths] : [];
  const addWidth = (n) => {
    if (n !== null && n >= 320 && n <= 2560 && !rawWidths.includes(n)) rawWidths.push(n);
  };
  addWidth(parsePxNumber(rawSpec.layout?.grid?.container_max_width));
  if (Array.isArray(rawSpec.layout?.raw_breakpoints)) {
    for (const bp of rawSpec.layout.raw_breakpoints) addWidth(parsePxNumber(bp));
  }
  const rawGaps = Array.isArray(rawSpec.layout?.gaps) ? [...rawSpec.layout.gaps] : [];
  const addGap = (n) => {
    if (n !== null && n >= 0 && n <= 200 && !rawGaps.includes(n)) rawGaps.push(n);
  };
  addGap(parsePxNumber(rawSpec.layout?.grid?.gutter));
  if (Array.isArray(rawSpec.layout?.breakpoints)) {
    for (const bp of rawSpec.layout.breakpoints) {
      addWidth(parsePxNumber(bp?.range ?? bp?.width));
      addGap(parsePxNumber(bp?.gutter));
    }
  }
  const rawDirections = Array.isArray(rawSpec.layout?.directions) ? [...rawSpec.layout.directions] : [];
  if (rawDirections.length === 0 && (rawSpec.layout?.grid || Array.isArray(rawSpec.page_sections))) {
    rawDirections.push('vertical');
    if (
      Number(rawSpec.layout?.grid?.max_columns ?? 1) >= 2 ||
      (Array.isArray(rawSpec.page_sections) && rawSpec.page_sections.some((s) => Number(s?.columns ?? 1) >= 2))
    ) {
      rawDirections.push('horizontal');
    }
  }

  const rawButtons = [
    ...(Array.isArray(rawSpec.components?.buttons) ? rawSpec.components.buttons : []),
    ...(Array.isArray(rawSpec.interactions?.buttons) ? rawSpec.interactions.buttons : []),
    ...(Array.isArray(rawSpec.interactions?.button_variants) ? rawSpec.interactions.button_variants : []),
  ];
  const derivedRadii = [...(Array.isArray(rawSpec.surfaces?.radii) ? rawSpec.surfaces.radii : [])];
  if (Array.isArray(rawSpec.surfaces?.radius_scale)) {
    for (const r of rawSpec.surfaces.radius_scale) {
      const n = parsePxNumber(r);
      if (n !== null && !derivedRadii.includes(n)) derivedRadii.push(n);
    }
  }
  for (const btn of rawButtons) {
    const r = parsePxNumber(btn?.default?.borderRadius ?? btn?.default_state?.borderRadius ?? btn?.radius ?? btn?.radius_label);
    if (r !== null && !derivedRadii.includes(r)) derivedRadii.push(r);
  }

  const rawBorders = Array.isArray(rawSpec.surfaces?.borders)
    ? rawSpec.surfaces.borders
    : Array.isArray(rawSpec.elevation?.borders)
      ? rawSpec.elevation.borders
      : [];
  const rawGradients = Array.isArray(rawSpec.surfaces?.gradients) && rawSpec.surfaces.gradients.length > 0
    ? rawSpec.surfaces.gradients
    : Array.isArray(rawSpec.surfaces?.gradient_cards)
      ? rawSpec.surfaces.gradient_cards
      : [];
  const rawShadows = Array.isArray(rawSpec.elevation?.shadows) && rawSpec.elevation.shadows.length > 0
    ? rawSpec.elevation.shadows
    : Array.isArray(rawSpec.elevation?.shadow_cards)
      ? rawSpec.elevation.shadow_cards
      : [];

  return {
    meta: rawSpec.meta || rawSpec.overview || { name: fallbackName },
    colours: { palette },
    typography: { fonts, scale, scaleRatio },
    layout: {
      widths: rawWidths,
      gaps: rawGaps,
      paddings: Array.isArray(rawSpec.layout?.paddings) ? rawSpec.layout.paddings : [],
      directions: rawDirections,
    },
    surfaces: {
      radii: derivedRadii.sort((a, b) => a - b),
      borders: rawBorders.map(parseCssBorder).filter(Boolean),
      gradients: rawGradients.filter((g) => !isDegenerateGradient(g)),
    },
    elevation: {
      shadows: rawShadows.map(parseCssShadow).filter(Boolean),
    },
    components: {
      reusable: Array.isArray(rawSpec.components?.reusable) ? rawSpec.components.reusable : [],
      buttons: rawButtons,
      cards: Array.isArray(rawSpec.components?.cards) ? rawSpec.components.cards : [],
    },
  };
}

function clampPct(val) {
  return Math.max(0, Math.min(100, Math.round(val)));
}

function scoreColours(ref, cand, mode, brandWhitelist) {
  const refPalette = ref.colours.palette;
  const candPalette = cand.colours.palette;
  const tokens = [];
  let penalty = 0;

  for (const c of candPalette) {
    let best = null;
    let bestDe = Infinity;
    for (const r of refPalette) {
      const de = deltaE2000(c.hex, r.hex);
      if (de !== null && de < bestDe) {
        bestDe = de;
        best = r;
      }
    }
    const notInRef = best === null || bestDe > 12;
    const isBrandWhitelisted = mode === 'inspired_layout'
      && (brandWhitelist.has(c.hex) || c.role === 'accent' || c.role === 'brand' || notInRef);

    if (notInRef) {
      if (mode === 'clone') {
        penalty += Math.min(28, 12 + (bestDe - 12) * 0.45);
      } else if (!isBrandWhitelisted) {
        penalty += 10;
      }
    } else if (bestDe > 3 && mode === 'clone') {
      penalty += (bestDe - 3) * 0.8;
    }

    tokens.push({
      token: c.name || c.hex,
      role: c.role || 'token',
      left: best ? best.hex : null,
      right: c.hex,
      not_in_reference: notInRef,
      delta_e: Number.isFinite(bestDe) ? Math.round(bestDe * 100) / 100 : null,
      intentional_brand_override: notInRef && isBrandWhitelisted,
      status: !notInRef ? (bestDe <= 3 ? 'matched' : 'shifted') : (isBrandWhitelisted ? 'override' : 'extra'),
    });
  }

  if (mode === 'clone') {
    for (const r of refPalette) {
      const matched = candPalette.some((c) => {
        const de = deltaE2000(c.hex, r.hex);
        return de !== null && de <= 12;
      });
      if (!matched) {
        penalty += 8;
        tokens.push({
          token: r.name || r.hex,
          role: r.role || 'token',
          left: r.hex,
          right: null,
          not_in_reference: false,
          delta_e: null,
          intentional_brand_override: false,
          status: 'missing',
        });
      }
    }
  }

  return {
    aligned_pct: candPalette.length === 0 && refPalette.length > 0 ? 0 : clampPct(100 - penalty),
    tokens,
  };
}

function scoreTypography(ref, cand, mode, fontWhitelist) {
  const refFonts = ref.typography.fonts;
  const candFonts = cand.typography.fonts;
  const refNames = new Set(refFonts.map((f) => f.family.toLowerCase()));
  const tokens = [];
  let penalty = 0;

  for (const cf of candFonts) {
    const inRef = refNames.has(cf.family.toLowerCase());
    const whitelisted = mode === 'inspired_layout'
      && (fontWhitelist.has(cf.family.toLowerCase()) || !inRef);
    if (!inRef) {
      if (mode === 'clone') penalty += 22;
      else if (!whitelisted) penalty += 12;
    }
    tokens.push({
      token: `font:${cf.role || 'body'}`,
      role: cf.role || 'body',
      left: refFonts.find((rf) => rf.role === cf.role)?.family || refFonts[0]?.family || null,
      right: cf.family,
      not_in_reference: !inRef,
      delta_e: null,
      intentional_brand_override: !inRef && whitelisted,
      status: inRef ? 'matched' : whitelisted ? 'override' : 'extra',
    });
  }

  const refRatio = ref.typography.scaleRatio || 1;
  const candRatio = cand.typography.scaleRatio || 1;
  const ratioDiff = Math.abs(refRatio - candRatio) / Math.max(refRatio, 1);
  if (ratioDiff > 0.15) {
    penalty += Math.min(45, Math.round(ratioDiff * 60));
  }
  tokens.push({
    token: 'typography.scaleRatio',
    role: 'scale',
    left: refRatio,
    right: candRatio,
    not_in_reference: ratioDiff > 0.15,
    delta_e: null,
    intentional_brand_override: false,
    status: ratioDiff <= 0.15 ? 'matched' : 'shifted',
  });

  return {
    aligned_pct: clampPct(100 - penalty),
    tokens,
  };
}

function overlapRatio(refArr, candArr) {
  if (refArr.length === 0 && candArr.length === 0) return 1;
  if (refArr.length === 0 || candArr.length === 0) return 0;
  const refSet = new Set(refArr);
  const candSet = new Set(candArr);
  let matches = 0;
  for (const item of candSet) {
    if (refSet.has(item)) matches += 1;
  }
  return matches / candSet.size;
}

function scoreLayout(ref, cand) {
  const tokens = [];
  let penalty = 0;

  const widthOverlap = overlapRatio(ref.layout.widths, cand.layout.widths);
  if (widthOverlap < 1) penalty += Math.round((1 - widthOverlap) * 35);
  for (const w of cand.layout.widths) {
    const matched = ref.layout.widths.includes(w);
    tokens.push({
      token: `width:${w}`,
      role: 'viewport',
      left: matched ? w : ref.layout.widths[0] ?? null,
      right: w,
      not_in_reference: !matched,
      delta_e: null,
      intentional_brand_override: false,
      status: matched ? 'matched' : 'extra',
    });
  }

  const gapOverlap = overlapRatio(ref.layout.gaps, cand.layout.gaps);
  if (gapOverlap < 1) penalty += Math.round((1 - gapOverlap) * 30);
  for (const g of cand.layout.gaps) {
    const matched = ref.layout.gaps.includes(g);
    tokens.push({
      token: `gap:${g}`,
      role: 'spacing',
      left: matched ? g : null,
      right: g,
      not_in_reference: !matched,
      delta_e: null,
      intentional_brand_override: false,
      status: matched ? 'matched' : 'extra',
    });
  }

  const dirOverlap = overlapRatio(ref.layout.directions, cand.layout.directions);
  if (dirOverlap < 1) penalty += Math.round((1 - dirOverlap) * 20);

  return {
    aligned_pct: clampPct(100 - penalty),
    tokens,
  };
}

function scoreSurfaces(ref, cand) {
  const tokens = [];
  let penalty = 0;

  const refRadii = ref.surfaces.radii;
  const candRadii = cand.surfaces.radii;
  for (const r of candRadii) {
    const matched = refRadii.some((rr) => Math.abs(rr - r) <= 2);
    if (!matched) penalty += 22;
    tokens.push({
      token: `radius:${r}`,
      role: 'radius',
      left: matched ? r : refRadii[0] ?? null,
      right: r,
      not_in_reference: !matched,
      delta_e: null,
      intentional_brand_override: false,
      status: matched ? 'matched' : 'extra',
    });
  }

  const extraGradients = Math.max(0, cand.surfaces.gradients.length - ref.surfaces.gradients.length);
  if (extraGradients > 0) {
    penalty += extraGradients * 20;
    tokens.push({
      token: 'surfaces.gradients',
      role: 'gradient',
      left: ref.surfaces.gradients.length,
      right: cand.surfaces.gradients.length,
      not_in_reference: true,
      delta_e: null,
      intentional_brand_override: false,
      status: 'extra',
    });
  }

  const extraBorders = Math.max(0, cand.surfaces.borders.length - ref.surfaces.borders.length);
  if (extraBorders > 0) {
    penalty += extraBorders * 15;
    tokens.push({
      token: 'surfaces.borders',
      role: 'border',
      left: ref.surfaces.borders.length,
      right: cand.surfaces.borders.length,
      not_in_reference: true,
      delta_e: null,
      intentional_brand_override: false,
      status: 'extra',
    });
  }

  return {
    aligned_pct: clampPct(100 - penalty),
    tokens,
  };
}

function shadowSignatureMatch(a, b) {
  return Math.abs((a.offset?.y ?? 0) - (b.offset?.y ?? 0)) <= 4
    && Math.abs((a.blur ?? 0) - (b.blur ?? 0)) <= 6;
}

function scoreElevation(ref, cand) {
  const tokens = [];
  let penalty = 0;

  const refShadows = ref.elevation.shadows;
  const candShadows = cand.elevation.shadows;

  for (let i = 0; i < candShadows.length; i += 1) {
    const cs = candShadows[i];
    const matched = refShadows.find((rs) => shadowSignatureMatch(rs, cs));
    if (!matched) penalty += 20;
    tokens.push({
      token: `shadow[${i}]`,
      role: 'elevation',
      left: matched ? `y:${matched.offset?.y ?? matched.y ?? 0},blur:${matched.blur ?? 0}` : null,
      right: `y:${cs.offset?.y ?? cs.y ?? 0},blur:${cs.blur ?? 0}`,
      not_in_reference: !matched,
      delta_e: null,
      intentional_brand_override: false,
      status: matched ? 'matched' : 'extra',
    });
  }

  if (candShadows.length > refShadows.length) {
    penalty += (candShadows.length - refShadows.length) * 10;
  } else if (refShadows.length > candShadows.length) {
    penalty += (refShadows.length - candShadows.length) * 10;
  }

  return {
    aligned_pct: clampPct(100 - penalty),
    tokens,
  };
}

function scoreComponentGeometry(ref, cand) {
  const comparisons = [];
  let penalty = 0;

  const refBtn = ref.components?.buttons?.[0];
  const candBtn = cand.components?.buttons?.[0];
  if (refBtn && candBtn) {
    const radiusDiff = Math.abs((refBtn.cornerRadius ?? 0) - (candBtn.cornerRadius ?? 0));
    const heightDiff = Math.abs((refBtn.height ?? 0) - (candBtn.height ?? 0));
    const drifted = radiusDiff > 4 || heightDiff > 6;
    if (drifted) penalty += 20;
    comparisons.push({
      component: 'button',
      left: refBtn,
      right: candBtn,
      drifted,
    });
  }

  const refCard = ref.components?.cards?.[0];
  const candCard = cand.components?.cards?.[0];
  if (refCard && candCard) {
    const radiusDiff = Math.abs((refCard.cornerRadius ?? 0) - (candCard.cornerRadius ?? 0));
    const drifted = radiusDiff > 4;
    if (drifted) penalty += 20;
    comparisons.push({
      component: 'card',
      left: refCard,
      right: candCard,
      drifted,
    });
  }

  return {
    aligned_pct: clampPct(100 - penalty),
    comparisons,
  };
}

function buildVisualIdentityFindings(dimensions, componentGeometry, mode) {
  const findings = [];

  const nonOverrideColorDrifts = dimensions.colours.tokens.filter(
    (t) => t.not_in_reference && !t.intentional_brand_override,
  );
  if (nonOverrideColorDrifts.length > 0) {
    findings.push({
      category: 'Palette',
      region_hint: 'Global color variables & surface fills',
      summary: `${nonOverrideColorDrifts.length} candidate color token(s) drift from reference (dE > 12).`,
      forensic_rationale: nonOverrideColorDrifts
        .slice(0, 4)
        .map((t) => `${t.right} vs ${t.left ?? 'none'} (dE=${t.delta_e ?? 'n/a'})`)
        .join('; '),
    });
  }

  const typoDrifts = dimensions.typography.tokens.filter(
    (t) => t.not_in_reference && !t.intentional_brand_override,
  );
  if (typoDrifts.length > 0) {
    findings.push({
      category: 'Typography',
      region_hint: 'Display & body type hierarchy',
      summary: `Typography mismatch detected (${typoDrifts.map((t) => t.token).join(', ')}).`,
      forensic_rationale: typoDrifts
        .map((t) => `${t.token}: candidate=${t.right} vs reference=${t.left}`)
        .join('; '),
    });
  }

  const componentDrifts = [
    ...dimensions.surfaces.tokens.filter((t) => t.not_in_reference),
    ...dimensions.elevation.tokens.filter((t) => t.not_in_reference),
    ...componentGeometry.comparisons.filter((c) => c.drifted),
  ];
  if (componentDrifts.length > 0 || dimensions.layout.aligned_pct < 85) {
    findings.push({
      category: 'Components',
      region_hint: 'Cards, buttons, spacing & elevation stack',
      summary: `Structural/surface drift in ${mode} mode (layout=${dimensions.layout.aligned_pct}%, surfaces=${dimensions.surfaces.aligned_pct}%, elevation=${dimensions.elevation.aligned_pct}%).`,
      forensic_rationale: componentDrifts
        .slice(0, 4)
        .map((d) => d.token || d.component)
        .join(', ') || 'Viewport widths or spacing rhythm diverge from reference.',
    });
  }

  if (dimensions.surfaces.tokens.some((t) => t.token === 'surfaces.gradients' && t.not_in_reference)) {
    findings.push({
      category: 'Imagery',
      region_hint: 'Hero & card surface treatments',
      summary: 'Candidate introduces unreferenced gradient fills on surfaces.',
      forensic_rationale: 'Reference uses flat solid surfaces without gradient overlays.',
    });
  }

  return findings;
}

function buildFixPatchPrompt(findings, dimensions, mode) {
  if (findings.length === 0) {
    return `All 5 dimensions pass ${mode} parity checks. No visual patch required.`;
  }
  const bullets = findings.map((f) => `- [${f.category} @ ${f.region_hint}] ${f.summary} (${f.forensic_rationale})`);
  return [
    `Apply surgical .pen or $lib/ui/ token updates for ${mode} parity:`,
    ...bullets,
    `Current scores: colours=${dimensions.colours.aligned_pct}%, typography=${dimensions.typography.aligned_pct}%, layout=${dimensions.layout.aligned_pct}%, surfaces=${dimensions.surfaces.aligned_pct}%, elevation=${dimensions.elevation.aligned_pct}%.`,
  ].join('\n');
}

/**
 * Verifies a candidate brand system or .pen design against a reference brand-system spec.
 */
export function verifySpecs(referenceSpec, candidateSpec, options = {}) {
  const mode = options.mode || 'clone';
  if (mode !== 'clone' && mode !== 'inspired_layout') {
    throw new Error(`Unsupported verify mode "${mode}" (expected "clone" or "inspired_layout")`);
  }

  const ref = normalizeSpec(referenceSpec, 'reference');
  const cand = normalizeSpec(candidateSpec, 'candidate');

  const brandWhitelist = new Set(DEFAULT_BRAND_HEX_WHITELIST);
  if (Array.isArray(options.brandPaletteWhitelist)) {
    for (const hex of options.brandPaletteWhitelist) {
      const norm = normalizeHex(hex);
      if (norm) brandWhitelist.add(norm);
    }
  }
  const fontWhitelist = new Set(DEFAULT_BRAND_FONT_WHITELIST);
  if (Array.isArray(options.brandFontWhitelist)) {
    for (const fam of options.brandFontWhitelist) {
      fontWhitelist.add(String(fam).trim().toLowerCase());
    }
  }

  const colours = scoreColours(ref, cand, mode, brandWhitelist);
  const typography = scoreTypography(ref, cand, mode, fontWhitelist);
  const layout = scoreLayout(ref, cand);
  const surfaces = scoreSurfaces(ref, cand);
  const elevation = scoreElevation(ref, cand);
  const component_geometry = scoreComponentGeometry(ref, cand);

  const dimensions = { colours, typography, layout, surfaces, elevation };
  const overall_aligned_pct = clampPct(
    (colours.aligned_pct + typography.aligned_pct + layout.aligned_pct + surfaces.aligned_pct + elevation.aligned_pct) / 5,
  );
  const visual_identity = buildVisualIdentityFindings(dimensions, component_geometry, mode);
  const fix_patch_prompt = buildFixPatchPrompt(visual_identity, dimensions, mode);

  return {
    mode,
    overall_aligned_pct,
    dimensions,
    component_geometry,
    visual_identity,
    fix_patch_prompt,
  };
}

function isLocalUrl(rawUrl) {
  try {
    const u = new URL(rawUrl);
    const host = u.hostname.toLowerCase();
    return host === 'localhost' || host === '127.0.0.1' || host === '::1' || host.endsWith('.local');
  } catch {
    return false;
  }
}

function loadSpecFromInput(inputArg, { allowLocal = false, label = 'input' } = {}) {
  if (!inputArg) throw new Error(`Missing required ${label} argument`);
  if (/^https?:\/\//i.test(inputArg)) {
    if (isLocalUrl(inputArg) && !allowLocal) {
      throw new Error(`Refusing local URL "${inputArg}" without --allow-local`);
    }
    const crawler = path.join(__dirname, 'taste_extract_crawl.mjs');
    if (!fs.existsSync(crawler)) {
      throw new Error(`URL extraction requires ${crawler}, which does not exist`);
    }
    const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'taste-verify-crawl-'));
    try {
      execFileSync(process.execPath, [crawler, '--url', inputArg, '--out', tmpDir, '--synth'], {
        stdio: 'pipe',
      });
      const outJson = path.join(tmpDir, 'brand-system.json');
      if (!fs.existsSync(outJson)) {
        throw new Error(`Crawler did not produce ${outJson}`);
      }
      return JSON.parse(fs.readFileSync(outJson, 'utf8'));
    } finally {
      fs.rmSync(tmpDir, { recursive: true, force: true });
    }
  }

  const stat = fs.statSync(inputArg);
  if (stat.isDirectory()) {
    const penFiles = fs.readdirSync(inputArg)
      .filter((name) => name.endsWith('.pen'))
      .sort()
      .map((name) => ({
        path: name,
        content: fs.readFileSync(path.join(inputArg, name), 'utf8'),
      }));
    if (penFiles.length === 0) {
      const jsonPath = path.join(inputArg, 'brand-system.json');
      if (fs.existsSync(jsonPath)) {
        return JSON.parse(fs.readFileSync(jsonPath, 'utf8'));
      }
      throw new Error(`No .pen or brand-system.json files found in ${inputArg}`);
    }
    return penToBrandSystem(penFiles, path.basename(inputArg));
  }

  const rawText = fs.readFileSync(inputArg, 'utf8');
  if (inputArg.endsWith('.pen')) {
    return penToBrandSystem([{ path: path.basename(inputArg), content: rawText }], path.basename(inputArg, '.pen'));
  }
  return JSON.parse(rawText);
}

function parseCliArgs(argv) {
  const args = {};
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--allow-local') {
      args.allowLocal = true;
    } else if (arg.startsWith('--')) {
      const key = arg.slice(2);
      const val = argv[i + 1];
      if (!val || val.startsWith('--')) {
        throw new Error(`Missing value for --${key}`);
      }
      args[key] = val;
      i += 1;
    }
  }
  return args;
}

async function maybeEnrichWithLlm(report, llmUrl) {
  if (!llmUrl) return report;
  try {
    const res = await fetch(llmUrl, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({
        mode: report.mode,
        overall_aligned_pct: report.overall_aligned_pct,
        visual_identity: report.visual_identity,
        fix_patch_prompt: report.fix_patch_prompt,
      }),
      signal: AbortSignal.timeout(4000),
    });
    if (res.ok) {
      const data = await res.json();
      if (typeof data?.fix_patch_prompt === 'string' && data.fix_patch_prompt.trim()) {
        report.fix_patch_prompt = data.fix_patch_prompt.trim();
      }
    }
  } catch {
    // Keep deterministic report when optional LLM endpoint is unreachable.
  }
  return report;
}

async function runCli() {
  const opts = parseCliArgs(process.argv.slice(2));
  const referenceSpec = loadSpecFromInput(opts.reference, { allowLocal: Boolean(opts.allowLocal), label: '--reference' });
  const candidateSpec = loadSpecFromInput(opts.candidate, { allowLocal: Boolean(opts.allowLocal), label: '--candidate' });
  const mode = opts.mode || 'clone';

  let report = verifySpecs(referenceSpec, candidateSpec, { mode });
  report = await maybeEnrichWithLlm(report, opts['llm-url']);
  const outputJson = JSON.stringify(report, null, 2);

  if (opts.out) {
    fs.mkdirSync(path.dirname(path.resolve(opts.out)), { recursive: true });
    fs.writeFileSync(opts.out, outputJson);
  }
  process.stdout.write(`${outputJson}\n`);
}

if (process.argv[1] && pathToFileURL(fs.realpathSync(process.argv[1])).href === import.meta.url) {
  runCli().catch((err) => {
    process.stderr.write(`taste_verify error: ${err.message}\n`);
    process.exit(1);
  });
}
