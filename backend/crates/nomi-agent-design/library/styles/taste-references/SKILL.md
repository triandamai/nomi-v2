---
name: taste-references
description: "Local Taste Library of 447 product Taste Cards (VoltAgent/awesome-design-md, Nomi Taste Dataset, Nomi measured references) plus 168 named Internet Aesthetics styles (internetaesthetics.com, CC BY 4.0) and MCP lookup guidance. Search via search:<vertical mood> before proposing directions."
license: "MIT + CC BY 4.0 (VoltAgent/awesome-design-md MIT, Nomi Taste Dataset MIT, Internet Aesthetics written entries CC BY 4.0)"
source: "Nomi Local Taste Library (VoltAgent/awesome-design-md, marioprasetyo/nomi-taste-dataset, ankushKun/internetaesthetics.com, Nomi measured references)"
---
# Local Taste Library (447 Product Systems + 168 Named Internet Aesthetics)

Always browse this Local Taste Library **before calling `propose_directions` or `save_preview`** so your palettes, font pairings, surface hierarchy, and component geometry are grounded in measured real-world craft instead of generic defaults.

**Learn the measured tokens, rhythm, and Avoid rules — never copy third-party brand names, logos, or copy.** Unless the user asks for a named aesthetic/era or an exact reference reconstruction, apply Taste 2.6 bans over any legacy card notes (drop `01/02` numbering, uppercase mono eyebrows/kickers, routine arrows, card trios, and unrequested serifs).

## How to Browse References (Workflow + MCP)
1. **Local Taste Search (0ms, always first):** Call `read_design_skill(topic: "search:<vertical mood>")` — e.g. `search:fintech dark`, `search:pos commerce`, `search:hospitality coral`, `search:devtools obsidian`, `search:wellness paper`, `search:frutiger aero`, `search:bauhaus`, `search:dark academia`.
2. **Read 1–2 matching Taste Cards:** Call `read_design_skill(topic: "taste-references", reference: "<slug>")` for exact `:root` hex tokens, open-license Google Font swaps, type scale, radii, and Do/Avoid rules.
3. **Live Design MCP Servers (`list_connected_tools` + `use_connected_tool`):**
   - **`internet-aesthetics` (`https://internetaesthetics.com/mcp`, built-in zero-auth):** When the user asks for a named aesthetic/era or needs live moodboard pictures, call `get_moodboard`, `get_references`, `search_aesthetics`, `compare_aesthetics`, or `match_palette` (read-only; never call `send_feedback`). **Named style beats generic anti-slop bans:** use the style's exact palette, materials, gloss/glow/bevel markers, and type while keeping WCAG 4.5:1 text contrast and modern chrome.
   - **`getdesign` (`https://getdesign.md/api/mcp`, if user-connected):** Optional live DESIGN.md lookup (`search_designs`, `get_design`); all 129 core systems are already distilled locally below.
4. **External URLs:** If the user shares a live URL/screenshot, combine `web_search` / `read_web_page` with `brand-extract` and pin the extracted contract via `post_crew_note`.

## Flagship Product Systems by Vertical (Use `search:<keywords>` for All Cards)

### Fintech & Commerce (13 cards)
| Reference Slug | Mode | Ground / Accent | Best For |
|---|---|---|---|
| `colossal-monochrome-checkout` | light | `#FFFFFF` / `#000000` | consumer payment apps, checkout flows, bold monochrome typography wi... |
| `dark-pro-orderbook` | dark | `#101114` / `#7132F5` | pro trading dashboards, dark data-dense fintech terminals, crisp tab... |
| `forest-lime-remittance` | light | `#FFFFFF` / `#9FE870` | cross-border transfers, currency converters, clear fee calculators w... |
| `gold-trading-exchange` | light | `#FFFFFF` / `#FCD535` | trading terminals, crypto/stock exchanges, dense dark orderbooks wit... |
- *More:* `indigo-treasury-banking`, `institutional-blue-wallet`, `institutional-retail-bank`, `light-weight-payment-infra`, `serif-commerce-pos`, `sleek-dark-neobank`, `spruce-green-finance-guide`, `stone-acid-lime-spend`, `warm-cream-payment-rail`

### Developer Tools & IDEs (18 cards)
| Reference Slug | Mode | Ground / Accent | Best For |
|---|---|---|---|
| `block-command-terminal` | dark | `#2B2622` / `#F7F5F0` | modern terminals, command block workspaces, dark developer productiv... |
| `charcoal-bone-internal-ops` | dark | `#151515` / `#E9EBDF` | internal tool builders, low-code admin consoles, hairline grid B2B S... |
| `cream-peach-code-bento` | light | `#FAF6F1` / `#FF3C00` | browser IDEs, friendly builder workspaces, warm cream canvas with or... |
| `document-ci-manual` | light | `#FFFFFF` / `#006CF6` | open-source documentation sites, classic technical manuals, clean re... |
- *More:* `drafting-sheet-css-grid`, `editorial-manual-framework`, `graph-paper-code-forge`, `graphite-code-ide`, `hairline-violet-bundler`, `mint-accent-framework`, `monochrome-edge-cloud`, `navy-component-workshop`, `obsidian-command-launcher`, `saturated-blue-git`, `square-band-devsecops`, `tight-dark-mobile-sdk`, `velvet-dark-inbox`, `warm-gradient-app-builder`

### Cloud & Data Infra (18 cards)
| Reference Slug | Mode | Ground / Accent | Best For |
|---|---|---|---|
| `ascii-monospace-manual` | light | `#FAFAFA` / `#F35815` | serverless databases, monospace technical manuals, ultra-clean plain... |
| `container-electric-blue` | light | `#FFFDFA` / `#475BFF` | container platforms, cloud developer portals, warm off-white with cr... |
| `cool-grey-pipeline-ci` | light | `#F4F6F9` / `#00DB75` | CI/CD pipelines, DevOps status dashboards, cool-grey and deep-navy e... |
| `coral-dark-content-os` | dark | `#0B0B0B` / `#F36458` | headless CMS platforms, dark editorial marketing, massive display wi... |
- *More:* `cyan-stage-web-cloud`, `dark-integration-hub`, `dense-error-telemetry`, `emerald-postgres-studio`, `forest-document-database`, `midnight-search-engine`, `monochrome-infra-grid`, `paper-grain-orm-studio`, `playful-telemetry-workbench`, `prismatic-product-analytics`, `sky-blue-data-cloud`, `solar-yellow-analytics-db`, `warm-neutral-enterprise-db`, `warm-stone-lakehouse`

### AI & Agents (23 cards)
| Reference Slug | Mode | Ground / Accent | Best For |
|---|---|---|---|
| `blueprint-compute-cloud` | light | `#FFFFFF` / `#000000` | GPU inference clouds, technical architecture pages, precision bluepr... |
| `cinematic-voice-studio` | light | `#F5F5F5` / `#292524` | AI voice and audio tools, waveform editors, studio media consoles, c... |
| `code-forward-api-paper` | light | `#F9F7F3` / `#EA2804` | ML API catalogs, interactive playground cards, white code-first deve... |
| `dense-model-hub` | dark | `#0B0F19` / `#000000` | open-source model registries, dataset hubs, technical community mark... |
- *More:* `enterprise-prism-ai`, `festival-cinema-studio`, `ice-blue-agent-graph`, `ivory-serif-research`, `midnight-indigo-gallery`, `monochrome-local-terminal`, `paper-stage-intelligence`, `prompt-canvas-monochrome`, `signal-dark-multimodal`, `sky-glass-reasoning`, `sky-halo-assistant`, `spring-mint-career-ai`, `stark-void-lab`, `teal-ink-answer-engine`, `terminal-dark-coder`, `terracotta-editorial-assistant`, `void-emerald-agent-ops`, `warm-amber-frontier-lab`, `zinc-companion-chat`

### Productivity & SaaS (15 cards)
| Reference Slug | Mode | Ground / Accent | Best For |
|---|---|---|---|
| `aubergine-team-messaging` | light | `#FFFFFF` / `#4A154B` | team chat apps, enterprise collaboration hubs, clear channel navigat... |
| `conversational-support-blue` | light | `#F5F1EC` / `#111111` | customer support desks, inbox helpdesks, friendly conversational Saa... |
| `corporate-blue-erp-frame` | light | `#FFFFFF` / `#0057D2` | enterprise ERP software, finance/HR operations suites, structured wh... |
| `editorial-letter-browser` | light | `#FFFFFF` / `#0B0B0B` | personal manifestos, launch letters, consumer software storytelling ... |
- *More:* `emerald-reading-docs`, `minimal-dark-email-api`, `neutral-scheduling-grid`, `obsidian-issue-tracker`, `paper-docs-orange-ink`, `pastel-canvas-project-doc`, `tactile-red-task-list`, `twilight-deck-studio`, `vermilion-workflow-automation`, `vibrant-work-os-board`, `warm-paper-wiki-blocks`

### Design & Creative (8 cards)
| Reference Slug | Mode | Ground / Accent | Best For |
|---|---|---|---|
| `cobalt-visual-web-studio` | light | `#FFFFFF` / `#080808` | visual web platforms, agency marketing sites, dark canvas with bold ... |
| `gallery-white-showcase` | light | `#FFFFFF` / `#0D0C22` | creative marketplaces, portfolio directories, image-first white grid... |
| `motion-black-cobalt-builder` | dark | `#090909` / `#FFFFFF` | website builders, interactive landing studios, stark black with vivi... |
| `multi-color-canvas-tool` | light | `#FFFFFF` / `#000000` | collaborative design tools, multiplayer editors, crisp geometric UI ... |
- *More:* `organic-studio-showcase`, `serif-halo-mac-craft`, `structured-color-database`, `yellow-infinite-whiteboard`

### Retail & Hospitality (7 cards)
| Reference Slug | Mode | Ground / Accent | Best For |
|---|---|---|---|
| `binary-hardware-retail` | light | `#24E400` / `#0064E0` | consumer tech storefronts, photography-first product pages, crisp li... |
| `cinematic-merchant-commerce` | dark | `#000000` / `#000000` | e-commerce platforms, merchant storefronts, cinematic dark heroes wi... |
| `coral-hospitality-stays` | light | `#FFFFFF` / `#FF385C` | hospitality booking, travel marketplaces, rental listings, warm cora... |
| `dense-deals-community` | light | `#F3F5F7` / `#30A83C` | deal aggregators, coupon marketplaces, dense white deal cards with h... |
- *More:* `earth-green-coffee-retail`, `monochrome-athletic-flagship`, `severe-monochrome-couture`

### Media & Consumer (17 cards)
| Reference Slug | Mode | Ground / Accent | Best For |
|---|---|---|---|
| `acid-mint-tech-magazine` | dark | `#131313` / `#FFFFFF` | tech magazines, editorial blogs, punchy display typography with bold... |
| `broadsheet-serif-journal` | light | `#FFFFFF` / `#000000` | editorial magazines, long-form journalism, paper-white broadsheet de... |
| `carbon-enterprise-grid` | light | `#FFFFFF` / `#0F62FE` | enterprise software systems, structured 16-column grids, technical p... |
| `console-tri-surface-store` | light | `#D63D00` / `#0070D1` | gaming storefronts, entertainment hubs, deep console dark bands and ... |
- *More:* `dark-listening-room-serif`, `flat-paper-global-news`, `gallery-white-hardware`, `masonry-visual-discovery`, `monochrome-hairline-feed`, `monumental-red-telecom`, `nocturne-audio-stage`, `signal-blue-pc-store`, `signal-green-gpu-compute`, `stark-aerospace-cinema`, `studio-tile-camera-tech`, `urban-monochrome-mobility`, `warm-paper-biometric-wellness`

### Enterprise & Automotive (10 cards)
| Reference Slug | Mode | Ground / Accent | Best For |
|---|---|---|---|
| `aurora-geometric-auto` | light | `#FFFFFF` / `#FFED00` | modern EV & mobility showcases, crisp zero-radius buttons and vivid ... |
| `charcoal-teal-advisory` | light | `#FFFFFF` / `#007CB0` | consulting & advisory portals, B2B executive reports, charcoal navig... |
| `chiaroscuro-crimson-editorial` | dark | `#181818` / `#DA291C` | luxury automotive & heritage brands, high-contrast black-white edito... |
| `cinema-black-hypercar` | dark | `#000000` / `#FFFFFF` | ultra-luxury showcases, cinema-black austerity, monumental display t... |
- *More:* `german-precision-auto`, `industrial-defense-console`, `minimal-ev-configurator`, `motorsport-contrast-auto`, `obsidian-gold-supercar`, `zero-radius-executive-report`

### Measured References (298 cards, found by search)
Colours, type sizes and page order measured from real pages. A value that wasn't measured is left out: choose it yourself from the brief. Search by business and mood, e.g. `search:coffee chain menu`, `search:e-wallet consumer`, `search:furniture catalogue`, `search:indonesian payment`, `search:doctor clinic indonesia`, `search:boarding house students`, `search:online school coding`, `search:cashier small shop`.

### Named Internet Aesthetics (168 Styles Across 13 Family Sheets — CC BY 4.0, internetaesthetics.com)
- `aesthetics-early-internet-and-y2k-p1`, `aesthetics-early-internet-and-y2k-p2`, `aesthetics-corporate-and-tech`, `aesthetics-nostalgia-and-dream`, `aesthetics-futures-and-sci-fi`, `aesthetics-nature-and-soft-life`, `aesthetics-dark-and-gothic`, `aesthetics-club-rave-and-music`, `aesthetics-games-and-3d`, `aesthetics-craft-and-print`, `aesthetics-art-and-design-history`, `aesthetics-kid-and-teen-pop`, `aesthetics-fashion-led`.

### Curated Landing & Consumer Cards (20 Nomi Taste Dataset Cards)
- `cobalt-native-utility`, `cobalt-gloss-studio`, `cobalt-schematic`, `crisp-pastel-bento`, `crisp-tactile-workspace`, `bookshop-colorblock`, `nocturne-command`, `editorial-obsidian`, `alabaster-light-grotesk`, `mint-charcoal-editorial`, `scholarly-serif-indigo`, `warm-paper-vermilion`, `clinical-olive-minimal`, `periwinkle-yield`, `cobalt-pill-stage`, `cyan-studio-canvas`, `meadow-compound`, `pebble-acid-lime`, `warm-stone-pine`, `warm-bauhaus-grid`.
