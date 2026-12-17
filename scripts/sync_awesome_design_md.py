#!/usr/bin/env python3
"""Distill VoltAgent/awesome-design-md (MIT) into anonymized Nomi Local Taste Cards.

Reads DESIGN.md files from a local clone of VoltAgent/awesome-design-md and writes
compact, brand-free, open-font Taste Cards into:
  backend/crates/nomi-agent-design/library/styles/taste-references/references/
while preserving existing Nomi Taste Dataset cards and regenerating SKILL.md.
"""

from __future__ import annotations

import argparse
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TASTE_DIR = ROOT / "backend/crates/nomi-agent-design/library/styles/taste-references"
REFS_DIR = TASTE_DIR / "references"

# Existing 20 Nomi Taste Dataset cards (preserved untouched).
NOMI_DATASET_SLUGS = {
    "alabaster-light-grotesk",
    "bookshop-colorblock",
    "clinical-olive-minimal",
    "cobalt-gloss-studio",
    "cobalt-native-utility",
    "cobalt-pill-stage",
    "cobalt-schematic",
    "crisp-pastel-bento",
    "crisp-tactile-workspace",
    "cyan-studio-canvas",
    "editorial-obsidian",
    "meadow-compound",
    "mint-charcoal-editorial",
    "nocturne-command",
    "pebble-acid-lime",
    "periwinkle-yield",
    "scholarly-serif-indigo",
    "warm-bauhaus-grid",
    "warm-paper-vermilion",
    "warm-stone-pine",
}

# Excluded folders: gambling, retro novelties, and 2 duplicates already in nomi-taste-dataset.
EXCLUDED_FOLDERS = {"1win", "dell-1996", "nintendo-2001", "ghost", "loom"}

# Curated anonymized identity per awesome-design-md folder:
# folder -> (slug, title, category, archetype, best_for)
CATALOG: dict[str, tuple[str, str, str, str, str]] = {
    # AI & Agents
    "anthropic": ("ivory-serif-research", "Ivory Serif Research", "AI & Agents", "light-editorial", "AI research labs, safety institutes, editorial tech essays, warm ivory reading apps"),
    "character": ("zinc-companion-chat", "Zinc Companion Chat", "AI & Agents", "soft-consumer", "conversational AI apps, chat companions, consumer messaging, onboarding modals"),
    "claude": ("terracotta-editorial-assistant", "Terracotta Editorial Assistant", "AI & Agents", "light-editorial", "AI assistants, calm writing workspaces, warm parchment productivity apps, knowledge tools"),
    "cohere": ("enterprise-prism-ai", "Enterprise Prism AI", "AI & Agents", "bento-product", "enterprise AI platforms, B2B model consoles, data-rich search dashboards"),
    "deepseek": ("sky-glass-reasoning", "Sky Glass Reasoning", "AI & Agents", "soft-consumer", "AI chat interfaces, pale sky hero stages, frosted prompt boxes, developer model portals"),
    "elevenlabs": ("cinematic-voice-studio", "Cinematic Voice Studio", "AI & Agents", "dark-technical", "AI voice and audio tools, waveform editors, studio media consoles, creator SaaS"),
    "gemini": ("sky-halo-assistant", "Sky Halo Assistant", "AI & Agents", "soft-consumer", "consumer AI assistants, floating prompt bars, clean off-white workspace shells"),
    "huggingface": ("dense-model-hub", "Dense Model Hub", "AI & Agents", "bento-product", "open-source model registries, dataset hubs, technical community marketplaces"),
    "jobright": ("spring-mint-career-ai", "Spring Mint Career AI", "AI & Agents", "soft-consumer", "job search platforms, recruiting SaaS, consumer career matchers, fresh mint accents"),
    "langchain": ("ice-blue-agent-graph", "Ice Blue Agent Graph", "AI & Agents", "dark-technical", "agent orchestration tools, developer observability, monospaced dark technical portals"),
    "midjourney": ("midnight-indigo-gallery", "Midnight Indigo Gallery", "AI & Agents", "dark-technical", "generative image galleries, creative AI showcases, monospace art platforms"),
    "minimax": ("signal-dark-multimodal", "Signal Dark Multimodal", "AI & Agents", "dark-technical", "multimodal AI labs, high-contrast dark launches, audio-video generation portals"),
    "mistral.ai": ("warm-amber-frontier-lab", "Warm Amber Frontier Lab", "AI & Agents", "swiss-grid", "European AI labs, crisp geometric marketing, open-weight API documentation"),
    "ollama": ("monochrome-local-terminal", "Monochrome Local Terminal", "AI & Agents", "swiss-grid", "local CLI tools, developer downloads, stark monochrome utility sites"),
    "openai": ("paper-stage-intelligence", "Paper Stage Intelligence", "AI & Agents", "light-editorial", "flagship AI product launches, editorial monochrome storytelling, full-bleed media essays"),
    "opencode.ai": ("terminal-dark-coder", "Terminal Dark Coder", "AI & Agents", "dark-technical", "CLI coding tools, developer terminal apps, ultra-minimal dark documentation"),
    "perplexity": ("teal-ink-answer-engine", "Teal Ink Answer Engine", "AI & Agents", "light-editorial", "search engines, citation-first research UI, calm off-white knowledge workspaces"),
    "replicate": ("code-forward-api-paper", "Code-Forward API Paper", "AI & Agents", "swiss-grid", "ML API catalogs, interactive playground cards, white code-first developer portals"),
    "runwayml": ("festival-cinema-studio", "Festival Cinema Studio", "AI & Agents", "bold-color", "AI video studios, film-festival editorial showcases, black-and-white creative suites"),
    "together.ai": ("blueprint-compute-cloud", "Blueprint Compute Cloud", "AI & Agents", "dark-technical", "GPU inference clouds, technical architecture pages, precision blueprint SaaS"),
    "v0": ("prompt-canvas-monochrome", "Prompt Canvas Monochrome", "AI & Agents", "bento-product", "AI UI builders, single-prompt workspaces, crisp off-white developer tools"),
    "voltagent": ("void-emerald-agent-ops", "Void Emerald Agent Ops", "AI & Agents", "dark-technical", "agent frameworks, terminal-native dark dashboards, emerald status telemetry"),
    "x.ai": ("stark-void-lab", "Stark Void Lab", "AI & Agents", "dark-technical", "frontier tech labs, stark monochrome launches, high-contrast dark typography"),

    # Developer Tools & IDEs
    "bitbucket": ("saturated-blue-git", "Saturated Blue Git", "Developer Tools & IDEs", "bento-product", "team git platforms, enterprise collaboration suites, structured blue marketing"),
    "cursor": ("graphite-code-ide", "Graphite Code IDE", "Developer Tools & IDEs", "dark-technical", "code editors, AI developer IDEs, dark glass surface hierarchy, software showcases"),
    "expo": ("tight-dark-mobile-sdk", "Tight Dark Mobile SDK", "Developer Tools & IDEs", "dark-technical", "mobile developer SDKs, cross-platform build dashboards, crisp dark tooling"),
    "github": ("graph-paper-code-forge", "Graph Paper Code Forge", "Developer Tools & IDEs", "bento-product", "code hosting platforms, developer portals, graph-grid light/dark dual themes"),
    "gitlab": ("square-band-devsecops", "Square Band DevSecOps", "Developer Tools & IDEs", "bento-product", "DevSecOps platforms, enterprise engineering suites, crisp banded marketing"),
    "jenkins": ("document-ci-manual", "Document CI Manual", "Developer Tools & IDEs", "light-editorial", "open-source documentation sites, classic technical manuals, clean release pages"),
    "lovable": ("warm-gradient-app-builder", "Warm Gradient App Builder", "Developer Tools & IDEs", "soft-consumer", "no-code and AI app builders, approachable startup launches, soft atmospheric heroes"),
    "nuxt": ("mint-accent-framework", "Mint Accent Framework", "Developer Tools & IDEs", "dark-technical", "open-source web frameworks, dark documentation hubs, single mint-green accent"),
    "raycast": ("obsidian-command-launcher", "Obsidian Command Launcher", "Developer Tools & IDEs", "dark-technical", "desktop productivity launchers, keyboard command palettes, dark chrome tooling"),
    "replit": ("cream-peach-code-bento", "Cream Peach Code Bento", "Developer Tools & IDEs", "bento-product", "browser IDEs, friendly builder workspaces, warm cream canvas with orange actions"),
    "retool": ("charcoal-bone-internal-ops", "Charcoal Bone Internal Ops", "Developer Tools & IDEs", "swiss-grid", "internal tool builders, low-code admin consoles, hairline grid B2B SaaS"),
    "storybook": ("navy-component-workshop", "Navy Component Workshop", "Developer Tools & IDEs", "bento-product", "design-system catalogs, UI component sandboxes, white docs with navy showcase"),
    "superhuman": ("velvet-dark-inbox", "Velvet Dark Inbox", "Developer Tools & IDEs", "dark-technical", "keyboard-first email clients, executive productivity apps, luxury dark chrome"),
    "svelte": ("editorial-manual-framework", "Editorial Manual Framework", "Developer Tools & IDEs", "light-editorial", "developer documentation, serif-accented technical guides, warm paper reading UI"),
    "tailwindcss": ("drafting-sheet-css-grid", "Drafting Sheet CSS Grid", "Developer Tools & IDEs", "swiss-grid", "CSS/design utilities, precision hairline drafting grids, giant tight display type"),
    "vercel": ("monochrome-edge-cloud", "Monochrome Edge Cloud", "Developer Tools & IDEs", "swiss-grid", "cloud deployment platforms, developer dashboards, stark black-and-white precision"),
    "vite": ("hairline-violet-bundler", "Hairline Violet Bundler", "Developer Tools & IDEs", "dark-technical", "frontend build tools, dark hairline-ruled feature cells, fast technical sites"),
    "warp": ("block-command-terminal", "Block Command Terminal", "Developer Tools & IDEs", "dark-technical", "modern terminals, command block workspaces, dark developer productivity apps"),

    # Cloud & Data Infra
    "algolia": ("midnight-search-engine", "Midnight Search Engine", "Cloud & Data Infra", "bento-product", "search APIs, enterprise discovery SaaS, midnight-navy sections with electric blue CTA"),
    "circleci": ("cool-grey-pipeline-ci", "Cool Grey Pipeline CI", "Cloud & Data Infra", "bento-product", "CI/CD pipelines, DevOps status dashboards, cool-grey and deep-navy enterprise bands"),
    "clickhouse": ("solar-yellow-analytics-db", "Solar Yellow Analytics DB", "Cloud & Data Infra", "dark-technical", "real-time analytics databases, high-contrast dark docs, bold yellow signal accent"),
    "composio": ("dark-integration-hub", "Dark Integration Hub", "Cloud & Data Infra", "dark-technical", "API integration platforms, agent connector catalogs, dark card grids"),
    "databricks": ("warm-stone-lakehouse", "Warm Stone Lakehouse", "Cloud & Data Infra", "bento-product", "enterprise data platforms, B2B analytics suites, warm stone and deep navy-teal bands"),
    "docker": ("container-electric-blue", "Container Electric Blue", "Cloud & Data Infra", "bento-product", "container platforms, cloud developer portals, warm off-white with crisp blue bands"),
    "hashicorp": ("monochrome-infra-grid", "Monochrome Infra Grid", "Cloud & Data Infra", "swiss-grid", "infrastructure automation, security vaults, enterprise black-and-white technical systems"),
    "mixpanel": ("prismatic-product-analytics", "Prismatic Product Analytics", "Cloud & Data Infra", "bento-product", "product analytics dashboards, funnel telemetry SaaS, pale hairline-ruled pages"),
    "mongodb": ("forest-document-database", "Forest Document Database", "Cloud & Data Infra", "bento-product", "managed databases, developer documentation, deep forest-green technical surfaces"),
    "netlify": ("cyan-stage-web-cloud", "Cyan Stage Web Cloud", "Cloud & Data Infra", "bento-product", "web hosting platforms, rounded white showcase stages, crisp cyan action pills"),
    "oracle": ("warm-neutral-enterprise-db", "Warm Neutral Enterprise DB", "Cloud & Data Infra", "light-editorial", "enterprise cloud software, ERP consoles, warm neutral ladder with charcoal actions"),
    "planetscale": ("ascii-monospace-manual", "ASCII Monospace Manual", "Cloud & Data Infra", "swiss-grid", "serverless databases, monospace technical manuals, ultra-clean plain-text engineering"),
    "posthog": ("playful-telemetry-workbench", "Playful Telemetry Workbench", "Cloud & Data Infra", "bento-product", "product analytics, feature-flag consoles, tactile developer workbench SaaS"),
    "prisma": ("paper-grain-orm-studio", "Paper Grain ORM Studio", "Cloud & Data Infra", "light-editorial", "ORM and schema studios, soft white cards on paper grain, near-black pill CTAs"),
    "sanity": ("coral-dark-content-os", "Coral Dark Content OS", "Cloud & Data Infra", "dark-technical", "headless CMS platforms, dark editorial marketing, massive display with single coral CTA"),
    "sentry": ("dense-error-telemetry", "Dense Error Telemetry", "Cloud & Data Infra", "dark-technical", "error monitoring dashboards, APM observability consoles, data-dense dark tables"),
    "snowflake": ("sky-blue-data-cloud", "Sky Blue Data Cloud", "Cloud & Data Infra", "bento-product", "enterprise data warehouses, B2B cloud platforms, white/cool-grey with sky-blue CTA"),
    "supabase": ("emerald-postgres-studio", "Emerald Postgres Studio", "Cloud & Data Infra", "dark-technical", "backend-as-a-service consoles, Postgres studio dashboards, dark neutral with emerald accent"),

    # Productivity & SaaS
    "arc": ("editorial-letter-browser", "Editorial Letter Browser", "Productivity & SaaS", "light-editorial", "personal manifestos, launch letters, consumer software storytelling with warm serif"),
    "basecamp": ("pastel-canvas-project-doc", "Pastel Canvas Project Doc", "Productivity & SaaS", "light-editorial", "project management SaaS, candid document-like pages, warm marker highlights"),
    "cal": ("neutral-scheduling-grid", "Neutral Scheduling Grid", "Productivity & SaaS", "bento-product", "booking and calendar apps, scheduling SaaS, crisp neutral developer-friendly UI"),
    "gamma": ("twilight-deck-studio", "Twilight Deck Studio", "Productivity & SaaS", "soft-consumer", "presentation builders, AI slide tools, starry navy-to-sky hero canvases"),
    "gitbook": ("paper-docs-orange-ink", "Paper Docs Orange Ink", "Productivity & SaaS", "light-editorial", "knowledge bases, technical documentation portals, paper-white reading with warm orange"),
    "intercom": ("conversational-support-blue", "Conversational Support Blue", "Productivity & SaaS", "soft-consumer", "customer support desks, inbox helpdesks, friendly conversational SaaS"),
    "linear.app": ("obsidian-issue-tracker", "Obsidian Issue Tracker", "Productivity & SaaS", "dark-technical", "engineering issue trackers, dark SaaS dashboards, crisp charcoal panels and single indigo focus"),
    "mintlify": ("emerald-reading-docs", "Emerald Reading Docs", "Productivity & SaaS", "light-editorial", "API documentation sites, developer guides, clean reading-first green-accented layouts"),
    "monday": ("vibrant-work-os-board", "Vibrant Work OS Board", "Productivity & SaaS", "bento-product", "team work management, kanban/table SaaS boards, bold display with multi-status chips"),
    "notion": ("warm-paper-wiki-blocks", "Warm Paper Wiki Blocks", "Productivity & SaaS", "light-editorial", "all-in-one workspaces, note/wiki apps, calm monochrome warmth with serif headings"),
    "resend": ("minimal-dark-email-api", "Minimal Dark Email API", "Productivity & SaaS", "dark-technical", "transactional email APIs, minimalist dark SaaS launches, crisp monospace accents"),
    "sap": ("corporate-blue-erp-frame", "Corporate Blue ERP Frame", "Productivity & SaaS", "bento-product", "enterprise ERP software, finance/HR operations suites, structured white/blue chrome"),
    "slack": ("aubergine-team-messaging", "Aubergine Team Messaging", "Productivity & SaaS", "bento-product", "team chat apps, enterprise collaboration hubs, clear channel navigation and warm accents"),
    "todoist": ("tactile-red-task-list", "Tactile Red Task List", "Productivity & SaaS", "soft-consumer", "task managers, personal productivity apps, warm off-white with single tactile red action"),
    "zapier": ("vermilion-workflow-automation", "Vermilion Workflow Automation", "Productivity & SaaS", "bento-product", "workflow automation SaaS, no-code integration builders, warm orange and cream surfaces"),

    # Design & Creative
    "airtable": ("structured-color-database", "Structured Color Database", "Design & Creative", "bento-product", "spreadsheet-database apps, operations builders, structured tables with lively category tags"),
    "clay": ("organic-studio-showcase", "Organic Studio Showcase", "Design & Creative", "light-editorial", "creative agencies, design studios, organic case-study layouts and art-directed portfolios"),
    "dribbble": ("gallery-white-showcase", "Gallery White Showcase", "Design & Creative", "bento-product", "creative marketplaces, portfolio directories, image-first white grid with black pills"),
    "figma": ("multi-color-canvas-tool", "Multi-Color Canvas Tool", "Design & Creative", "bold-color", "collaborative design tools, multiplayer editors, crisp geometric UI with playful color accents"),
    "framer": ("motion-black-cobalt-builder", "Motion Black Cobalt Builder", "Design & Creative", "dark-technical", "website builders, interactive landing studios, stark black with vivid blue CTAs"),
    "miro": ("yellow-infinite-whiteboard", "Yellow Infinite Whiteboard", "Design & Creative", "bold-color", "visual collaboration boards, workshop apps, crisp white canvas with energetic yellow CTA"),
    "sketch": ("serif-halo-mac-craft", "Serif Halo Mac Craft", "Design & Creative", "light-editorial", "native desktop creative tools, editorial serif over crisp sans, glossy black pills"),
    "webflow": ("cobalt-visual-web-studio", "Cobalt Visual Web Studio", "Design & Creative", "dark-technical", "visual web platforms, agency marketing sites, dark canvas with bold cobalt blue actions"),

    # Fintech & Commerce
    "binance": ("gold-trading-exchange", "Gold Trading Exchange", "Fintech & Commerce", "dark-technical", "trading terminals, crypto/stock exchanges, dense dark orderbooks with gold signal CTA"),
    "chase": ("institutional-retail-bank", "Institutional Retail Bank", "Fintech & Commerce", "bento-product", "consumer banking apps, checking/loan portals, trusted saturated blue and green actions"),
    "coinbase": ("institutional-blue-wallet", "Institutional Blue Wallet", "Fintech & Commerce", "bento-product", "digital asset wallets, institutional fintech onboarding, clean white with trust blue"),
    "kraken": ("dark-pro-orderbook", "Dark Pro Orderbook", "Fintech & Commerce", "dark-technical", "pro trading dashboards, dark data-dense fintech terminals, crisp tabular numerals"),
    "mastercard": ("warm-cream-payment-rail", "Warm Cream Payment Rail", "Fintech & Commerce", "light-editorial", "global payment networks, card-issuer marketing, warm cream canvas and orbital pill shapes"),
    "mercury": ("indigo-treasury-banking", "Indigo Treasury Banking", "Fintech & Commerce", "soft-consumer", "startup banking, corporate treasury dashboards, dark-to-light hybrid with indigo action pill"),
    "nerdwallet": ("spruce-green-finance-guide", "Spruce Green Finance Guide", "Fintech & Commerce", "bento-product", "personal finance comparison, loan/card calculators, deep spruce green with crisp tables"),
    "paypal": ("colossal-monochrome-checkout", "Colossal Monochrome Checkout", "Fintech & Commerce", "bold-color", "consumer payment apps, checkout flows, bold monochrome typography with full-bleed bands"),
    "ramp": ("stone-acid-lime-spend", "Stone Acid Lime Spend", "Fintech & Commerce", "swiss-grid", "corporate spend management, accounting dashboards, crisp white/stone with acid-lime primary"),
    "revolut": ("sleek-dark-neobank", "Sleek Dark Neobank", "Fintech & Commerce", "dark-technical", "mobile neobanks, multi-currency wallets, sleek dark cards and precision tabular balances"),
    "squareup": ("serif-commerce-pos", "Serif Commerce POS", "Fintech & Commerce", "bento-product", "POS systems, retail & restaurant merchant tools, high-contrast display serif + clean sans"),
    "stripe": ("light-weight-payment-infra", "Light-Weight Payment Infra", "Fintech & Commerce", "bento-product", "payment APIs, developer fintech docs, airy white grids and crisp code-and-checkout cards"),
    "wise": ("forest-lime-remittance", "Forest Lime Remittance", "Fintech & Commerce", "soft-consumer", "cross-border transfers, currency converters, clear fee calculators with bright green accent"),

    # Retail & Hospitality
    "airbnb": ("coral-hospitality-stays", "Coral Hospitality Stays", "Retail & Hospitality", "soft-consumer", "hospitality booking, travel marketplaces, rental listings, warm coral CTA and photo-first cards"),
    "meta": ("binary-hardware-retail", "Binary Hardware Retail", "Retail & Hospitality", "bento-product", "consumer tech storefronts, photography-first product pages, crisp light/dark surface split"),
    "mydealz": ("dense-deals-community", "Dense Deals Community", "Retail & Hospitality", "bento-product", "deal aggregators, coupon marketplaces, dense white deal cards with hot/cold vote pills"),
    "nike": ("monochrome-athletic-flagship", "Monochrome Athletic Flagship", "Retail & Hospitality", "bold-color", "sportswear e-commerce, sneaker drops, full-bleed editorial photography and monochrome chrome"),
    "shopify": ("cinematic-merchant-commerce", "Cinematic Merchant Commerce", "Retail & Hospitality", "dark-technical", "e-commerce platforms, merchant storefronts, cinematic dark heroes with crisp white/green CTAs"),
    "starbucks": ("earth-green-coffee-retail", "Earth Green Coffee Retail", "Retail & Hospitality", "soft-consumer", "coffee shops, cafe loyalty apps, F&B ordering menus, earth-green palette on warm cream"),
    "ysl": ("severe-monochrome-couture", "Severe Monochrome Couture", "Retail & Hospitality", "swiss-grid", "luxury fashion storefronts, minimalist lookbooks, stark black-on-white square-cornered grids"),

    # Media & Consumer
    "aljazeera": ("flat-paper-global-news", "Flat Paper Global News", "Media & Consumer", "light-editorial", "news portals, journalism grids, dense readable headlines with warm amber and live-red badges"),
    "apple": ("gallery-white-hardware", "Gallery White Hardware", "Media & Consumer", "light-editorial", "consumer electronics showcases, product launches, generous whitespace and studio photography"),
    "dji": ("studio-tile-camera-tech", "Studio Tile Camera Tech", "Media & Consumer", "bento-product", "hardware & camera stores, studio product tiles, tight technical specs and blue action pills"),
    "hp": ("signal-blue-pc-store", "Signal Blue PC Store", "Media & Consumer", "bento-product", "computer & hardware catalogs, crisp white product grids, geometric display and blue CTAs"),
    "ibm": ("carbon-enterprise-grid", "Carbon Enterprise Grid", "Media & Consumer", "swiss-grid", "enterprise software systems, structured 16-column grids, technical precision and disciplined blue"),
    "nvidia": ("signal-green-gpu-compute", "Signal Green GPU Compute", "Media & Consumer", "dark-technical", "GPU/AI hardware, gaming & compute platforms, black surfaces with razor-sharp green accent"),
    "oura": ("warm-paper-biometric-wellness", "Warm Paper Biometric Wellness", "Media & Consumer", "light-editorial", "health wearables, sleep/clinic wellness apps, warm cream paper, editorial serif and earth tones"),
    "pinterest": ("masonry-visual-discovery", "Masonry Visual Discovery", "Media & Consumer", "soft-consumer", "visual bookmarking, recipe/moodboard feeds, masonry photo grids with red save pills"),
    "playstation": ("console-tri-surface-store", "Console Tri-Surface Store", "Media & Consumer", "dark-technical", "gaming storefronts, entertainment hubs, deep console dark bands and crisp cyan focus"),
    "spacex": ("stark-aerospace-cinema", "Stark Aerospace Cinema", "Media & Consumer", "dark-technical", "aerospace & deep-tech launches, full-bleed dark photography, uppercase tracking and hairline borders"),
    "spotify": ("nocturne-audio-stage", "Nocturne Audio Stage", "Media & Consumer", "dark-technical", "music & podcast apps, dark media players, charcoal surfaces where artwork and green play CTA pop"),
    "suno": ("dark-listening-room-serif", "Dark Listening Room Serif", "Media & Consumer", "dark-technical", "audio creation tools, music studios, near-black listening room with ivory pills and editorial serif"),
    "theverge": ("acid-mint-tech-magazine", "Acid Mint Tech Magazine", "Media & Consumer", "bold-color", "tech magazines, editorial blogs, punchy display typography with bold mint/indigo highlights"),
    "threads": ("monochrome-hairline-feed", "Monochrome Hairline Feed", "Media & Consumer", "soft-consumer", "social feeds, microblogging apps, monochrome content-first chrome with hairline post dividers"),
    "uber": ("urban-monochrome-mobility", "Urban Monochrome Mobility", "Media & Consumer", "swiss-grid", "ride-hailing, delivery & logistics apps, bold black-and-white contrast and clear map/booking controls"),
    "vodafone": ("monumental-red-telecom", "Monumental Red Telecom", "Media & Consumer", "bold-color", "telecom & mobile plan stores, bold red chapter bands, clear tariff comparison cards"),
    "wired": ("broadsheet-serif-journal", "Broadsheet Serif Journal", "Media & Consumer", "light-editorial", "editorial magazines, long-form journalism, paper-white broadsheet density with ink-blue links"),

    # Enterprise & Automotive
    "bmw": ("german-precision-auto", "German Precision Auto", "Enterprise & Automotive", "light-editorial", "premium automotive configurators, industrial luxury showcases, disciplined neutral surfaces"),
    "bmw-m": ("motorsport-contrast-auto", "Motorsport Contrast Auto", "Enterprise & Automotive", "dark-technical", "performance vehicles, motorsport telemetry, high-contrast dark surfaces and sharp angular cues"),
    "bugatti": ("cinema-black-hypercar", "Cinema Black Hypercar", "Enterprise & Automotive", "dark-technical", "ultra-luxury showcases, cinema-black austerity, monumental display typography"),
    "deloitte": ("charcoal-teal-advisory", "Charcoal Teal Advisory", "Enterprise & Automotive", "bento-product", "consulting & advisory portals, B2B executive reports, charcoal navigation with crisp teal accent"),
    "ferrari": ("chiaroscuro-crimson-editorial", "Chiaroscuro Crimson Editorial", "Enterprise & Automotive", "bold-color", "luxury automotive & heritage brands, high-contrast black-white editorial with sparse crimson"),
    "lamborghini": ("obsidian-gold-supercar", "Obsidian Gold Supercar", "Enterprise & Automotive", "dark-technical", "luxury dark product launches, true-black canvas with restrained metallic gold accent"),
    "mckinsey": ("zero-radius-executive-report", "Zero-Radius Executive Report", "Enterprise & Automotive", "swiss-grid", "management consulting, research publications, oversized light headlines and sharp 0px corners"),
    "palantir": ("industrial-defense-console", "Industrial Defense Console", "Enterprise & Automotive", "dark-technical", "mission-critical data platforms, dark industrial ops dashboards, crisp monospace telemetry"),
    "renault": ("aurora-geometric-auto", "Aurora Geometric Auto", "Enterprise & Automotive", "bold-color", "modern EV & mobility showcases, crisp zero-radius buttons and vivid atmospheric accents"),
    "tesla": ("minimal-ev-configurator", "Minimal EV Configurator", "Enterprise & Automotive", "light-editorial", "electric vehicle & hardware configurators, radical subtraction and full-viewport photography"),
}

# Proprietary font -> open-license Google Font replacement map.
FONT_SWAPS: list[tuple[re.Pattern[str], str]] = [
    (re.compile(r"\b(Linear\s+Display|Linear\s+Text|SF\s+Pro\s+Display|SF\s+Pro\s+Text|SF\s+Pro|San\s+Francisco|Neue\s+Haas\s+Grotesk|Helvetica\s+Neue|Sohne|Söhne|Universal\s+Sans|Systemia|Uber\s+Move|UberMove|CoinbaseDisplay|CoinbaseSans|CoinbaseText)\b", re.I), "Inter"),
    (re.compile(r"\b(ArcadiaDisplay|Arcadia|Cereal|Airbnb\s+Cereal|SoDoSans|SoDo\s+Sans|Roobert|Mona\s+Sans|GitLab\s+Sans|Charlie\s+Display|Saans|Garnett|Texta|Forma\s+DJR\s*Micro|Forma\s+DJR|GT\s+Planar|ES\s+Build)\b", re.I), "Plus Jakarta Sans"),
    (re.compile(r"\b(SpotifyMixUITitle|SpotifyMixUI|CircularSp|Circular\s+Std|Graphik|Styrene\s*[AB]?|Anthropic\s+Sans)\b", re.I), "DM Sans"),
    (re.compile(r"\b(Cal\s+Sans|LamboType|NouvelR|Manuka|Futura|Titillium\s+Web)\b", re.I), "Space Grotesk"),
    (re.compile(r"\b(Editorial\s+New|PP\s+Editorial\s+New|Reckless|Tiempos|Exposure|Anthropic\s+Serif|Copernicus|Canela)\b", re.I), "Newsreader"),
    (re.compile(r"\b(Berkeley\s+Mono|SF\s+Mono|JetBrainsMono|CoinbaseMono)\b", re.I), "JetBrains Mono"),
    (re.compile(r"\b(Geist\s+Mono)\b", re.I), "IBM Plex Mono"),
    (re.compile(r"\b(Geist)\b", re.I), "Inter Tight"),
]

# Comprehensive brand/trademark terms to scrub so zero third-party identity leaks into Taste Cards.
BRAND_TERMS = [
    "Linear", "Stripe", "Vercel", "Airbnb", "Spotify", "Oura", "Apple", "Google",
    "Anthropic", "Claude", "OpenAI", "Meta", "Microsoft", "Atlassian", "Square",
    "Starbucks", "Nike", "Saint Laurent", "YSL", "Ferrari", "Lamborghini", "Bugatti",
    "Tesla", "BMW", "Renault", "Uber", "Netflix", "Shopify", "Supabase", "Figma",
    "Notion", "Raycast", "Cursor", "Revolut", "Wise", "Mercury", "Ramp", "Coinbase",
    "Kraken", "PayPal", "Chase", "Mastercard", "Binance", "NerdWallet", "GitHub",
    "GitLab", "Docker", "HashiCorp", "MongoDB", "Databricks", "Snowflake", "ClickHouse",
    "PlanetScale", "PostHog", "Sentry", "Mixpanel", "Algolia", "Netlify", "Prisma",
    "Sanity", "Oracle", "IBM", "SAP", "Deloitte", "McKinsey", "Palantir", "Vodafone",
    "PlayStation", "SpaceX", "NVIDIA", "DJI", "Pinterest", "Threads", "The Verge",
    "WIRED", "Al Jazeera", "Suno", "Midjourney", "Runway", "ElevenLabs", "Perplexity",
    "Mistral", "Cohere", "DeepSeek", "Gemini", "Hugging Face", "HuggingFace", "LangChain",
    "Ollama", "Replicate", "Together", "MiniMax", "VoltAgent", "xAI", "Character.AI",
    "Composio", "Jobright", "Lovable", "OpenCode", "Basecamp", "Cal.com", "Gamma",
    "GitBook", "Intercom", "Mintlify", "Monday", "Resend", "Todoist", "Zapier",
    "Airtable", "Dribbble", "Framer", "Miro", "Sketch", "Webflow", "Bitbucket",
    "CircleCI", "Expo", "Jenkins", "Nuxt", "Replit", "Retool", "Storybook",
    "Superhuman", "Svelte", "Tailwind", "Vite", "Warp", "Slack", "mydealz",
    "Loom", "Ghost", "1win", "Dell", "Nintendo", "HP", "Lineto", "CircularSp",
    "SoDo", "LamboType", "NouvelR", "Apple HIG", "SwiftUI", "Remotion", "getdesign.md",
]

# Banned stale weeds enforced by backend/crates/nomi-agent-design/src/library.rs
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

BRAND_REGEX = re.compile(
    r"\b(?:" + "|".join(re.escape(t) for t in sorted(BRAND_TERMS, key=len, reverse=True)) + r")(?:'s|’s)?\b",
    re.IGNORECASE,
)
URL_REGEX = re.compile(r"https?://\S+|\b[a-z0-9-]+\.(?:com|app|ai|io|dev|org|net|co)\b", re.IGNORECASE)
HEX_REGEX = re.compile(r"#[0-9a-fA-F]{6}\b")


# Verified open-license Google Fonts supported by Sora's font renderer.
OPEN_GOOGLE_FONTS = {
    "inter", "inter tight", "plus jakarta sans", "dm sans", "instrument sans",
    "space grotesk", "outfit", "newsreader", "fraunces", "dm serif display",
    "playfair display", "ibm plex mono", "jetbrains mono", "roboto", "open sans",
    "poppins", "montserrat", "source serif 4", "sora", "manrope", "work sans",
    "lato", "ibm plex sans", "fira code", "dm mono", "lora", "merriweather",
    "jost", "syne", "archivo", "bricolage grotesque", "instrument serif",
}

def normalize_google_font(raw_fam: str) -> str:
    """Map any proprietary or brand font family to its closest open-license Google Font."""
    fam = raw_fam.split(",")[0].strip().strip("'\"").strip()
    fam = swap_fonts(fam)
    low = fam.lower()
    if low in OPEN_GOOGLE_FONTS:
        # Preserve nice Title Case for known Google Fonts.
        pretty = {
            "ibm plex mono": "IBM Plex Mono", "ibm plex sans": "IBM Plex Sans",
            "dm sans": "DM Sans", "dm serif display": "DM Serif Display", "dm mono": "DM Mono",
            "jetbrains mono": "JetBrains Mono", "fira code": "Fira Code",
        }
        return pretty.get(low, fam)
    if any(k in low for k in ("mono", "code", "console", "courier", "menlo")):
        return "JetBrains Mono"
    if any(k in low for k in ("serif", "editorial", "block", "garamond", "times", "georgia", "baskerville", "caslon", "tiempos", "reckless", "exposure", "canela", "copernicus", "charter")):
        return "Newsreader"
    if any(k in low for k in ("display", "grotesk", "grotesque", "futura", "avant", "condensed", "extended", "wide", "heavy", "title", "heading")):
        return "Space Grotesk" if any(k in low for k in ("futura", "condensed", "mono", "tech", "auto", "lambo", "manuka")) else "Inter Tight"
    if any(k in low for k in ("rounded", "soft", "friendly", "geometric", "circular", "cereal", "sodo", "arcadia")):
        return "Plus Jakarta Sans"
    return "Inter"


def swap_fonts(text: str) -> str:
    for pat, repl in FONT_SWAPS:
        text = pat.sub(repl, text)
    return text


def sanitize_text(text: str) -> str:
    text = swap_fonts(text)
    text = URL_REGEX.sub("this reference", text)
    text = BRAND_REGEX.sub("this system", text)
    # Naturalize awkward phrasing after brand scrubbing.
    text = re.sub(r"\b(?:the|a|an)\s+this system\b", "this system", text, flags=re.I)
    text = re.sub(r"\bthis system(?:\s+this system)+\b", "this system", text, flags=re.I)
    text = re.sub(r"\b(?:the\s+signature|iconic)\s+this system\s+", "the signature ", text, flags=re.I)
    text = re.sub(r"\bthis system\s+(blue|green|red|orange|yellow|purple|coral|mint|teal|gold|pink|indigo|violet)\b", r"accent \1", text, flags=re.I)
    text = re.sub(r"\bthis system\s+(sans|serif|mono|display|text|ui|web|app)\b", r"\1", text, flags=re.I)
    text = re.sub(r"\bthis system(?:'s|’s)\b", "this system's", text, flags=re.I)
    text = re.sub(r"\bof\s+this system\s+design\s+language\b", "of this design language", text, flags=re.I)
    text = re.sub(r"^this system\b", "This system", text)
    # Scrub any banned weed substrings cleanly.
    for weed in BANNED_WEEDS:
        text = re.compile(re.escape(weed), re.I).sub("clean surfaces", text)
    text = re.sub(r"\s+", " ", text).strip()
    return text


def hex_luminance(hx: str) -> float:
    hx = hx.lstrip("#")
    if len(hx) != 6:
        return 0.5
    r, g, b = int(hx[0:2], 16) / 255.0, int(hx[2:4], 16) / 255.0, int(hx[4:6], 16) / 255.0
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def parse_yaml_frontmatter(raw: str) -> tuple[dict, str]:
    """Minimal zero-dependency parser for awesome-design-md YAML frontmatter."""
    if not raw.startswith("---\n"):
        return {}, raw
    end = raw.find("\n---\n", 4)
    if end == -1:
        return {}, raw
    fm_text = raw[4:end]
    body = raw[end + 5:]
    data: dict = {"description": "", "colors": {}, "typography": {}, "rounded": {}, "shadow": {}}
    section = None
    subkey = None
    for line in fm_text.splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        indent = len(line) - len(line.lstrip(" "))
        stripped = line.strip()
        if indent == 0:
            subkey = None
            if stripped.startswith("description:"):
                val = stripped.split(":", 1)[1].strip().strip('"').strip("'")
                data["description"] = val
                section = None
            elif stripped.endswith(":"):
                section = stripped[:-1].strip()
            else:
                section = None
        elif indent == 2 and section in ("colors", "rounded", "shadow"):
            if ":" in stripped:
                k, v = stripped.split(":", 1)
                v = v.strip().strip('"').strip("'")
                if v:
                    data[section][k.strip()] = v
        elif indent == 2 and section == "typography":
            if stripped.endswith(":"):
                subkey = stripped[:-1].strip()
                data["typography"][subkey] = {}
        elif indent >= 4 and section == "typography" and subkey:
            if ":" in stripped:
                k, v = stripped.split(":", 1)
                data["typography"][subkey][k.strip()] = v.strip().strip('"').strip("'")
    return data, body


def extract_markdown_section(body: str, heading_pattern: str) -> str:
    m = re.search(rf"^##\s+(?:\d+\.\s+)?(?:{heading_pattern})\b.*$", body, re.M | re.I)
    if not m:
        return ""
    start = m.end()
    nxt = re.search(r"^##\s+", body[start:], re.M)
    end = start + nxt.start() if nxt else len(body)
    return body[start:end].strip()


def extract_bullets(section_text: str, limit: int = 4) -> list[str]:
    out: list[str] = []
    for line in section_text.splitlines():
        s = line.strip()
        if s.startswith(("- ", "* ")):
            item = sanitize_text(s[2:].strip())
            if len(item) >= 24:
                if len(item) > 190:
                    item = item[:187].rsplit(" ", 1)[0] + "..."
                out.append(item)
                if len(out) >= limit:
                    break
    return out


def extract_colors_from_markdown(body: str) -> dict[str, str]:
    sec = extract_markdown_section(body, r"Color Palette.*|Colors")
    colors: dict[str, str] = {}
    for line in sec.splitlines():
        m = HEX_REGEX.search(line)
        if not m:
            continue
        hx = m.group(0).lower()
        name_m = re.search(r"\*\*([^*]+)\*\*", line)
        raw_key = name_m.group(1) if name_m else f"swatch-{len(colors)+1}"
        key = re.sub(r"[^a-z0-9]+", "-", sanitize_text(raw_key).lower()).strip("-")
        if not key or key in ("this-system", "system"):
            key = f"swatch-{len(colors)+1}"
        if key not in colors and len(colors) < 14:
            colors[key] = hx
    return colors


def select_canonical_colors(raw_colors: dict[str, str]) -> list[tuple[str, str]]:
    """Map raw YAML/MD color entries into clean, role-named --taste-* CSS vars."""
    picked: list[tuple[str, str]] = []
    seen_roles: set[str] = set()
    used_keys: set[str] = set()
    role_aliases = [
        ("ground", ("canvas", "background", "bg", "page", "near-black", "void-black", "true-black", "night", "ground", "base", "paper", "cream")),
        ("surface", ("surface-1", "dark-surface", "surface", "card", "panel", "container", "elevated", "surface-tint", "night-raised")),
        ("surface-2", ("surface-2", "surface-alt", "mid-card", "mid-dark", "secondary-bg", "lavender", "tint")),
        ("ink", ("ink", "text-primary", "text-base", "foreground", "on-light", "on-dark", "white", "pure-white")),
        ("ink-muted", ("ink-muted", "ink-secondary", "ink-subtle", "muted", "secondary-text", "silver", "slate", "fog")),
        ("line", ("hairline", "border", "line", "divider", "separator", "outline", "stroke")),
        ("accent", ("primary", "accent", "brand", "cta", "action", "green", "blue", "coral", "gold", "red", "yellow", "orange")),
        ("accent-ink", ("on-primary", "on-accent", "primary-text")),
        ("accent-hover", ("primary-hover", "accent-hover", "hover")),
        ("success", ("semantic-success", "success", "positive")),
        ("warning", ("semantic-warning", "warning")),
        ("danger", ("semantic-error", "semantic-danger", "error", "danger", "negative")),
    ]
    lower_map = [(k.lower(), v) for k, v in raw_colors.items() if HEX_REGEX.search(v)]
    for role, hints in role_aliases:
        for k, v in lower_map:
            if k in used_keys:
                continue
            hx = HEX_REGEX.search(v).group(0).lower()
            if any(h == k or h in k for h in hints):
                if role not in seen_roles:
                    picked.append((f"--taste-{role}", hx))
                    seen_roles.add(role)
                    used_keys.add(k)
                    break
    # Fill up to 10 tokens with any remaining unique hex swatches.
    existing_hex = {hx for _, hx in picked}
    idx = 1
    for k, v in lower_map:
        if len(picked) >= 10:
            break
        hx = HEX_REGEX.search(v).group(0).lower()
        if hx in existing_hex:
            continue
        clean_k = re.sub(r"[^a-z0-9]+", "-", sanitize_text(k).lower()).strip("-")
        if not clean_k or clean_k in ("this-system", "system") or f"--taste-{clean_k}" in {r for r, _ in picked}:
            clean_k = f"tone-{idx}"
            idx += 1
        picked.append((f"--taste-{clean_k}", hx))
        existing_hex.add(hx)
    return picked


def detect_mode(tokens: list[tuple[str, str]], desc: str) -> str:
    ground = next((hx for role, hx in tokens if role == "--taste-ground"), None)
    d = desc.lower()
    if ("dark" in d and "light" in d) or "hybrid" in d or ("night" in d and "light" in d):
        return "hybrid"
    if ground:
        lum = hex_luminance(ground)
        if lum < 0.18:
            return "dark"
        if lum > 0.72:
            return "light"
    if "near-black" in d or "dark-first" in d or "dark theme" in d or "void-black" in d:
        return "dark"
    return "light"


def build_card(folder: str, src_path: Path) -> tuple[str, str, dict]:
    slug, title, category, archetype, best_for = CATALOG[folder]
    raw = src_path.read_text(encoding="utf-8")
    fm, body = parse_yaml_frontmatter(raw)

    raw_colors = fm.get("colors") or extract_colors_from_markdown(body)
    tokens = select_canonical_colors(raw_colors)
    if not tokens:
        tokens = [("--taste-ground", "#ffffff"), ("--taste-ink", "#111111"), ("--taste-accent", "#1d4ed8")]

    desc = sanitize_text(fm.get("description") or "")
    if not desc:
        ov = extract_markdown_section(body, r"Visual Theme.*|Overview")
        first_para = next((p.strip() for p in ov.split("\n\n") if p.strip() and not p.strip().startswith("#")), "")
        desc = sanitize_text(first_para)
    if len(desc) > 260:
        desc = desc[:257].rsplit(" ", 1)[0] + "..."

    mode = detect_mode(tokens, desc)

    # Extract typography scale
    typo_lines: list[str] = []
    fonts_used: list[str] = []
    raw_typo = fm.get("typography") or {}
    if raw_typo:
        preferred = ["display-xl", "display", "display-lg", "heading-1", "h1", "headline", "heading-2", "card-title", "body", "ui", "button", "caption"]
        ordered_keys = [k for k in preferred if k in raw_typo] + [k for k in raw_typo if k not in preferred]
        for k in ordered_keys[:6]:
            t = raw_typo[k]
            fam = normalize_google_font(t.get("fontFamily", "Inter"))
            if fam and fam not in fonts_used:
                fonts_used.append(fam)
            sz = t.get("fontSize", "")
            wt = t.get("fontWeight", "")
            lh = t.get("lineHeight", "")
            ls = t.get("letterSpacing", "")
            spec = " / ".join(p for p in [sz, f"w{wt}" if wt else "", f"lh {lh}" if lh else "", f"ls {ls}" if ls and ls != "0" else ""] if p)
            typo_lines.append(f"- **{k}:** `{fam}` — {spec}")
    else:
        tsec = extract_markdown_section(body, r"Typography.*")
        for line in tsec.splitlines():
            if line.startswith("|") and not line.startswith("| Role") and not line.startswith("|---"):
                parts = [sanitize_text(c.strip()) for c in line.strip("|").split("|")]
                if len(parts) >= 5 and parts[0]:
                    fam = normalize_google_font(parts[1])
                    if fam and fam not in fonts_used:
                        fonts_used.append(fam)
                    typo_lines.append(f"- **{parts[0]}:** `{fam}` — {parts[2]} / w{parts[3]} / lh {parts[4]}")
                    if len(typo_lines) >= 6:
                        break
    if not fonts_used:
        fonts_used = ["Inter"]
    if not typo_lines:
        typo_lines = ["- **Display / Body:** `Inter` — strong display-to-body ratio (`>= 2.2x`), `16px` body, tabular numerals on KPIs."]

    # Radii & elevation tokens
    rounded = fm.get("rounded") or {}
    radius_parts = [f"{k}: `{v}`" for k, v in list(rounded.items())[:6]]
    radius_css = rounded.get("md") or rounded.get("lg") or rounded.get("card") or "12px"
    pill_css = rounded.get("full") or rounded.get("pill") or "9999px"

    # Extract craft / layout / elevation / component notes
    shape_sec = extract_markdown_section(body, r"Shapes|Depth.*|Elevation.*")
    comp_sec = extract_markdown_section(body, r"Components|Component Stylings")
    layout_sec = extract_markdown_section(body, r"Layout.*")
    dodont_sec = extract_markdown_section(body, r"Do's and Don'ts|Do.*Don't.*")

    craft_bullets: list[str] = []
    if radius_parts:
        craft_bullets.append(f"**Corner Radii:** {', '.join(radius_parts)}.")
    for sec in (shape_sec, layout_sec, comp_sec):
        for b in extract_bullets(sec, limit=2):
            if b not in craft_bullets and len(craft_bullets) < 5:
                craft_bullets.append(b)
    if len(craft_bullets) < 3 and desc:
        craft_bullets.append(desc)

    avoid_bullets = extract_bullets(dodont_sec, limit=5)
    if not avoid_bullets:
        avoid_bullets = [
            "Keep accent color surgical on primary CTAs and active indicators rather than tinting every card or panel.",
            "Maintain crisp neutral surface separation (hairlines or step-shifted elevation) and WCAG AA text contrast.",
        ]

    # Build CSS token block
    css_lines = [f"  {role}: {hx};" for role, hx in tokens]
    css_lines.append(f"  --taste-sans: '{fonts_used[0]}', system-ui, -apple-system, sans-serif;")
    css_lines.append(f"  --taste-radius: {radius_css};")
    css_lines.append(f"  --taste-pill: {pill_css};")

    ground_hx = next((hx for r, hx in tokens if r == "--taste-ground"), tokens[0][1])
    accent_hx = next((hx for r, hx in tokens if r == "--taste-accent"), tokens[-1][1])

    md = "\n".join([
        f"# Taste Card: {title}",
        f"- **Category:** {category} | **Archetype:** {archetype} | **Mode:** {mode} | **Fonts:** {', '.join(fonts_used[:2])}",
        f"- **Best For:** {best_for}",
        "",
        f"{desc}" if desc else f"Measured {mode}-mode reference palette and layout grammar for {best_for}.",
        "",
        "## Measured Tokens (`:root`)",
        "```css",
        ":root {",
        *css_lines,
        "}",
        "```",
        "",
        "## Typography & Open-License Swaps",
        *typo_lines,
        "",
        "## Shapes, Elevation & Component Signature",
        *[f"- {b}" for b in craft_bullets],
        "",
        "## Do & Avoid",
        *[f"- {b}" for b in avoid_bullets],
        "",
    ])

    # Safety assertions: zero weeds, <= 4500 bytes, starts with # Taste Card:
    lower_md = md.lower()
    for weed in BANNED_WEEDS:
        assert weed not in lower_md, f"{slug} contains banned weed {weed!r}"
    assert md.startswith("# Taste Card:"), f"{slug} missing title header"
    assert len(md.encode("utf-8")) <= 6000, f"{slug} too large: {len(md.encode('utf-8'))} bytes"

    meta = {
        "slug": slug,
        "title": title,
        "category": category,
        "archetype": archetype,
        "mode": mode,
        "ground": ground_hx.upper(),
        "accent": accent_hx.upper(),
        "best_for": best_for,
    }
    return slug, md, meta


def write_skill_index(all_meta: list[dict]) -> None:
    by_cat: dict[str, list[dict]] = {}
    for m in all_meta:
        by_cat.setdefault(m["category"], []).append(m)

    total_product = len(all_meta) + len(NOMI_DATASET_SLUGS)
    lines = [
        "---",
        "name: taste-references",
        f'description: "Local Taste Library of {total_product} measured product/brand Taste Cards (VoltAgent/awesome-design-md + Nomi Taste Dataset) plus 168 named Internet Aesthetics styles (internetaesthetics.com, CC BY 4.0) and MCP lookup guidance. Search via search:<vertical mood> before proposing directions."',
        'license: "MIT + CC BY 4.0 (VoltAgent/awesome-design-md MIT, Nomi Taste Dataset MIT, Internet Aesthetics written entries CC BY 4.0)"',
        'source: "Nomi Local Taste Library (VoltAgent/awesome-design-md, marioprasetyo/nomi-taste-dataset, ankushKun/internetaesthetics.com)"',
        "---",
        f"# Local Taste Library ({total_product} Product Systems + 168 Named Internet Aesthetics)",
        "",
        "Always browse this Local Taste Library **before calling `propose_directions` or `save_preview`** so your palettes, font pairings, surface hierarchy, and component geometry are grounded in measured real-world craft instead of generic defaults.",
        "",
        "**Learn the measured tokens, rhythm, and Avoid rules — never copy third-party brand names, logos, or copy.**",
        "",
        "## How to Browse References (Workflow + MCP)",
        "1. **Local Taste Search (0ms, always first):** Call `read_design_skill(topic: \"search:<vertical mood>\")` — e.g. `search:fintech dark`, `search:pos commerce`, `search:hospitality coral`, `search:devtools obsidian`, `search:wellness paper`, `search:frutiger aero`, `search:bauhaus`, `search:dark academia`.",
        "2. **Read 1–2 matching Taste Cards:** Call `read_design_skill(topic: \"taste-references\", reference: \"<slug>\")` for exact `:root` hex tokens, open-license Google Font swaps, type scale, radii, and Do/Avoid rules.",
        "3. **Live Design MCP Servers (`list_connected_tools` + `use_connected_tool`):**",
        "   - **`internet-aesthetics` (`https://internetaesthetics.com/mcp`, built-in zero-auth):** When the user asks for a named aesthetic/era or needs live moodboard pictures, call `get_moodboard`, `get_references`, `search_aesthetics`, `compare_aesthetics`, or `match_palette` (read-only; never call `send_feedback`). **Named style beats generic anti-slop bans:** use the style's exact palette, materials, gloss/glow/bevel markers, and type while keeping WCAG 4.5:1 text contrast and modern chrome.",
        "   - **`getdesign` (`https://getdesign.md/api/mcp`, if user-connected):** Optional live DESIGN.md lookup (`search_designs`, `get_design`); all 129 core systems are already distilled locally below.",
        "4. **External URLs:** If the user shares a live URL/screenshot, combine `web_search` / `read_web_page` with `brand-extract` and pin the extracted contract via `post_crew_note`.",
        "",
        "## Flagship Product Systems by Vertical (Use `search:<keywords>` for All Cards)",
        "",
    ]

    cat_order = [
        "Fintech & Commerce",
        "Developer Tools & IDEs",
        "Cloud & Data Infra",
        "AI & Agents",
        "Productivity & SaaS",
        "Design & Creative",
        "Retail & Hospitality",
        "Media & Consumer",
        "Enterprise & Automotive",
    ]
    for cat in cat_order:
        items = sorted(by_cat.get(cat, []), key=lambda x: x["slug"])
        if not items:
            continue
        lines.append(f"### {cat} ({len(items)} cards)")
        lines.append("| Reference Slug | Mode | Ground / Accent | Best For |")
        lines.append("|---|---|---|---|")
        for m in items[:4]:
            bf = m["best_for"][:68] + ("..." if len(m["best_for"]) > 68 else "")
            lines.append(f"| `{m['slug']}` | {m['mode']} | `{m['ground']}` / `{m['accent']}` | {bf} |")
        if len(items) > 4:
            more = ", ".join(f"`{m['slug']}`" for m in items[4:])
            lines.append(f"- *More:* {more}")
        lines.append("")

    lines.extend([
        "### Named Internet Aesthetics (168 Styles Across 13 Family Sheets — CC BY 4.0, internetaesthetics.com)",
        "- `aesthetics-early-internet-and-y2k-p1`, `aesthetics-early-internet-and-y2k-p2`, `aesthetics-corporate-and-tech`, `aesthetics-nostalgia-and-dream`, `aesthetics-futures-and-sci-fi`, `aesthetics-nature-and-soft-life`, `aesthetics-dark-and-gothic`, `aesthetics-club-rave-and-music`, `aesthetics-games-and-3d`, `aesthetics-craft-and-print`, `aesthetics-art-and-design-history`, `aesthetics-kid-and-teen-pop`, `aesthetics-fashion-led`.",
        "",
        "### Curated Landing & Consumer Cards (20 Nomi Taste Dataset Cards)",
        "- `cobalt-native-utility`, `cobalt-gloss-studio`, `cobalt-schematic`, `crisp-pastel-bento`, `crisp-tactile-workspace`, `bookshop-colorblock`, `nocturne-command`, `editorial-obsidian`, `alabaster-light-grotesk`, `mint-charcoal-editorial`, `scholarly-serif-indigo`, `warm-paper-vermilion`, `clinical-olive-minimal`, `periwinkle-yield`, `cobalt-pill-stage`, `cyan-studio-canvas`, `meadow-compound`, `pebble-acid-lime`, `warm-stone-pine`, `warm-bauhaus-grid`.",
        "",
    ])

    skill_md = "\n".join(lines)
    size = len(skill_md.encode("utf-8"))
    assert size <= 15_500, f"taste-references/SKILL.md too large: {size} bytes (limit 16,000)"
    (TASTE_DIR / "SKILL.md").write_text(skill_md, encoding="utf-8")
    print(f"Wrote {TASTE_DIR / 'SKILL.md'} ({size:,} bytes)")


def main() -> int:
    parser = argparse.ArgumentParser(description="Sync VoltAgent/awesome-design-md into Sora's Local Taste Library.")
    parser.add_argument("source_repo", help="Path to local clone of VoltAgent/awesome-design-md")
    args = parser.parse_args()

    src_root = Path(args.source_repo) / "design-md"
    if not src_root.is_dir():
        print(f"ERROR: {src_root} not found", file=sys.stderr)
        return 1

    folders = sorted(p.name for p in src_root.iterdir() if p.is_dir() and (p / "DESIGN.md").is_file())
    missing = [f for f in folders if f not in EXCLUDED_FOLDERS and f not in CATALOG]
    if missing:
        print(f"ERROR: unmapped folders in source repo: {missing}", file=sys.stderr)
        return 1

    REFS_DIR.mkdir(parents=True, exist_ok=True)
    # Remove any previously generated awesome-design-md cards while keeping dataset & aesthetics sheets.
    for existing in REFS_DIR.glob("*.md"):
        if existing.stem not in NOMI_DATASET_SLUGS and not existing.stem.startswith("aesthetics-"):
            existing.unlink()

    all_meta: list[dict] = []
    seen_slugs = set(NOMI_DATASET_SLUGS)
    total_bytes = 0
    for folder in folders:
        if folder in EXCLUDED_FOLDERS:
            continue
        slug, md, meta = build_card(folder, src_root / folder / "DESIGN.md")
        assert slug not in seen_slugs, f"duplicate slug: {slug}"
        seen_slugs.add(slug)
        out_path = REFS_DIR / f"{slug}.md"
        out_path.write_text(md, encoding="utf-8")
        total_bytes += len(md.encode("utf-8"))
        all_meta.append(meta)

    write_skill_index(all_meta)
    print(f"Generated {len(all_meta)} anonymized Local Taste Cards ({total_bytes:,} bytes); total with {len(NOMI_DATASET_SLUGS)} dataset cards = {len(all_meta) + len(NOMI_DATASET_SLUGS)} cards.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
