#!/usr/bin/env python3
"""Distill ankushKun/internetaesthetics.com (CC BY 4.0 data / MIT skill) into 12 compact
family Taste Sheets inside Sora's Local Taste Library.

Does NOT copy any third-party images from internetaesthetics-assets (whose makers retain
rights); live visual references and moodboards are served via the internet-aesthetics MCP
server (https://internetaesthetics.com/mcp).
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REFS_DIR = ROOT / "backend/crates/nomi-agent-design/library/styles/taste-references/references"

BANNED_WEEDS = [
    "fills are solid",
    "solid fills only",
    "no gradients",
    "tone-filled placeholder",
    "can't make the photo",
    "cannot make the photo",
    "doesn't draw images",
    "gen_image.py",
    "cannot run yourself",
    "npx hyperframes",
    "data-composition-src",
    "__timelines",
    "fx-runtime.js",
    "editable pptx",
    "swiftui",
    "apple hig",
    "remotion",
]


def clean(text: str) -> str:
    s = re.sub(r"\s+", " ", (text or "")).strip()
    for weed in BANNED_WEEDS:
        s = re.compile(re.escape(weed), re.I).sub("native guidelines", s)
    return s


def fmt_style(entry: dict) -> str:
    name = clean(entry.get("name", ""))
    sid = entry.get("id", "")
    era = clean(entry.get("era", ""))
    aliases = [clean(a) for a in (entry.get("aliases") or [])[:3] if a]
    palette = " ".join(f"`{c}`" for c in (entry.get("palette") or [])[:6])
    types = ", ".join(clean(t) for t in (entry.get("type") or [])[:2])
    markers = "; ".join(clean(m) for m in (entry.get("markers") or [])[:4])
    motifs = ", ".join(clean(m) for m in (entry.get("motifs") or [])[:4])
    lighting = clean(entry.get("lighting", ""))
    avoid = "; ".join(clean(a) for a in (entry.get("avoid") or [])[:3])
    summary = clean(entry.get("summary", ""))
    if len(summary) > 150:
        summary = summary[:147].rsplit(" ", 1)[0] + "..."
    alias_str = f" (aka {', '.join(aliases)})" if aliases else ""
    parts = [f"### {name} (`{sid}`){alias_str} — {era}"]
    if summary:
        parts.append(summary)
    if palette:
        parts.append(f"- **Palette:** {palette}")
    if types:
        parts.append(f"- **Type:** {types}")
    if markers:
        parts.append(f"- **Markers:** {markers}")
    if motifs or lighting:
        ml = " | ".join(x for x in [f"Motifs: {motifs}" if motifs else "", f"Light: {lighting}" if lighting else ""] if x)
        parts.append(f"- **{ml}**")
    if avoid:
        parts.append(f"- **Avoid:** {avoid}")
    return "\n".join(parts)


def main() -> int:
    parser = argparse.ArgumentParser(description="Distill internetaesthetics.com into Sora Local Taste Library family sheets.")
    parser.add_argument("source_repo", help="Path to local clone of ankushKun/internetaesthetics.com")
    args = parser.parse_args()

    data_dir = Path(args.source_repo) / "src/data"
    aesthetics = json.loads((data_dir / "aesthetics.json").read_text(encoding="utf-8"))
    families = json.loads((data_dir / "families.json").read_text(encoding="utf-8"))

    by_family: dict[str, list[dict]] = {}
    for entry in aesthetics:
        by_family.setdefault(entry.get("family", "other"), []).append(entry)

    REFS_DIR.mkdir(parents=True, exist_ok=True)
    for old in REFS_DIR.glob("aesthetics-*.md"):
        old.unlink()

    total_styles = 0
    total_bytes = 0
    family_summary: list[tuple[str, str, int, int]] = []
    for fam in families:
        fid = fam["id"]
        fname = clean(fam["name"])
        fnote = clean(fam.get("note", ""))
        entries = sorted(by_family.get(fid, []), key=lambda e: (-float(e.get("popularity") or 0), e["id"]))
        if not entries:
            continue

        # Split into 2 parts if a large family would exceed 14,500 bytes (MAX_SKILL_BYTES is 16,000).
        chunks: list[list[dict]] = [[]]
        header_budget = 650
        cur_bytes = header_budget
        for e in entries:
            block = fmt_style(e)
            b_len = len(block.encode("utf-8")) + 2
            if chunks[-1] and cur_bytes + b_len > 15_200:
                chunks.append([])
                cur_bytes = header_budget
            chunks[-1].append(e)
            cur_bytes += b_len

        for idx, chunk in enumerate(chunks):
            suffix = "" if len(chunks) == 1 else f"-p{idx + 1}"
            slug = f"aesthetics-{fid}{suffix}"
            part_label = "" if len(chunks) == 1 else f" (Part {idx + 1}/{len(chunks)})"
            names_preview = ", ".join(clean(e["name"]) for e in chunk[:8])
            lines = [
                f"# Taste Card: Internet Aesthetics — {fname}{part_label}",
                f"- **Category:** Internet Aesthetics ({fname}) | **Styles:** {len(chunk)} named styles | **MCP:** `internet-aesthetics` (`https://internetaesthetics.com/mcp`)",
                f"- **Best For:** {names_preview} — {fnote}",
                "",
                "When the user requests one of these named styles or eras, use its exact hex palette, signature type (or open Google Font stand-in), markers, and lighting — the named style wins over generic anti-slop bans while keeping WCAG 4.5:1 text contrast and modern chrome. Call `internet-aesthetics` MCP (`get_moodboard` / `get_references`) for live visual examples.",
                "",
                "## Measured Tokens & Style Entries",
                "",
            ]
            for e in chunk:
                lines.append(fmt_style(e))
                lines.append("")
            lines.append("---")
            lines.append("Source: Internet Aesthetics (https://internetaesthetics.com) — written entries licensed under CC BY 4.0.")
            lines.append("")

            md = "\n".join(lines)
            low = md.lower()
            for weed in BANNED_WEEDS:
                assert weed not in low, f"{slug} contains banned weed {weed!r}"
            sz = len(md.encode("utf-8"))
            assert sz <= 15_500, f"{slug} exceeded 15,500 bytes: {sz}"
            (REFS_DIR / f"{slug}.md").write_text(md, encoding="utf-8")
            total_styles += len(chunk)
            total_bytes += sz
            family_summary.append((slug, f"{fname}{part_label}", len(chunk), sz))

    print(f"Generated {len(family_summary)} Internet Aesthetics sheets covering {total_styles} styles ({total_bytes:,} bytes total):")
    for slug, label, cnt, sz in family_summary:
        print(f"  {slug:40s} {cnt:2d} styles  {sz:6,d} B  ({label})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
