# Where Sora's design library comes from

The library holds only the guides that say how her formats work. This file isn't served to Sora
(`read_design_skill` reads only `<area>/<skill>/SKILL.md`); it records each source and its licence.
Keep it up to date when a guide is added or changed.

| Folder / topic | Source | Version read | Licence | How we use it |
|---|---|---|---|---|
| `canvas/pen-format` | `@open-pencil/pen` 0.16 (what the Design Studio parses) and Nomi's own `design_artifact.rs` | 0.16.0 | Written for Nomi | The canvas format |
| `decks/decks-html-ppt` | [lewislulu/html-ppt-skill](https://github.com/lewislulu/html-ppt-skill) | `fd16290` | MIT, Copyright (c) 2026 lewis | Adapted; runtime notes consolidated into `decks-html-ppt`, and runtime assets served with this notice |
| Deck runtime (`backend/crates/nomi-agent-core/assets/deck-runtime/html-ppt/`: runtime.js, base.css, animations.css, 10 curated themes) | [lewislulu/html-ppt-skill](https://github.com/lewislulu/html-ppt-skill) `fd16290` | `fd16290` | MIT, Copyright (c) 2026 lewis; its LICENSE is served and published with every deck | Runtime copied unchanged, plus Nomi's `nomi-bridge.css` and 10 curated studio themes; served beside each preview under `_runtime/html-ppt/` |
| `video/video-composition` | Nomi's own renderer, `backend/crates/nomi-render/src/video.rs` | Dec 2026 | Written for Nomi | How a video composition is played and exported |

## The MIT notice

The MIT-licensed sources above are used under this licence, with their copyright lines as listed in
the table:

> Permission is hereby granted, free of charge, to any person obtaining a copy of this software
> and associated documentation files (the "Software"), to deal in the Software without
> restriction, including without limitation the rights to use, copy, modify, merge, publish,
> distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the
> Software is furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all copies or
> substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING
> BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
> NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
> DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
