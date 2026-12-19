import Foundation

/// Curated sample payloads used for offline studio preview and deterministic unit tests.
public enum SampleFixtures {
    public static let health = HealthResponse(
        status: "ok",
        service: "sora-lab-daemon",
        version: "0.1.0",
        uptimeSeconds: 142.5,
        corpusCount: 18,
        referenceCount: 100,
        voteCount: 38,
        requiresPin: false,
        generations: ["Gen-0", "Gen-1"]
    )

    public static let duelDeck = DeckResponse(
        mode: "duel",
        total: 2,
        remaining: 2,
        pairs: [
            DeckPair(
                id: "pair-app01",
                scenarioId: "APP-01",
                prompt: "Desainin aplikasi kasir (POS) untuk kedai kopi kami 'Kopi Teduh' di Bandung. Light mode bersih dan cepat dipakai barista.",
                modality: "design",
                left: DeckCard(
                    id: "gen-0-app01",
                    title: "Candidate A · Warm Paper POS",
                    subtitle: "APP-01 · Light Mode · 1440px",
                    scenarioId: "APP-01",
                    generationId: "blind-a",
                    vertical: "indonesian-cafe-pos",
                    modality: "design",
                    tier: "good",
                    groundHex: "#FAF8F4",
                    accentHex: "#B45309",
                    mode: "light",
                    tags: ["warm-paper", "qris-ready"],
                    diagnosticsCount: 2,
                    adherenceScore: 0.91
                ),
                right: DeckCard(
                    id: "gen-1-app01",
                    title: "Candidate B · Crisp Alabaster Barista Grid",
                    subtitle: "APP-01 · Light Mode · 1440px",
                    scenarioId: "APP-01",
                    generationId: "blind-b",
                    vertical: "indonesian-cafe-pos",
                    modality: "design",
                    tier: "strong",
                    groundHex: "#FFFFFF",
                    accentHex: "#15803D",
                    mode: "light",
                    tags: ["tabular-rupiah", "single-cta"],
                    diagnosticsCount: 0,
                    adherenceScore: 0.98
                )
            ),
            DeckPair(
                id: "pair-app02",
                scenarioId: "APP-02",
                prompt: "Design a dark-mode observability & API billing dashboard for 'Layar', a Jakarta cloud infrastructure startup.",
                modality: "design",
                left: DeckCard(
                    id: "gen-0-app02",
                    title: "Candidate A · Obsidian Telemetry",
                    subtitle: "APP-02 · Dark Mode · 1440px",
                    scenarioId: "APP-02",
                    generationId: "blind-a",
                    vertical: "developer-saas-observability",
                    modality: "design",
                    tier: "strong",
                    groundHex: "#0B0C10",
                    accentHex: "#3B82F6",
                    mode: "dark",
                    tags: ["neutral-dark", "tabular-mono"],
                    diagnosticsCount: 0,
                    adherenceScore: 0.96
                ),
                right: DeckCard(
                    id: "gen-1-app02",
                    title: "Candidate B · Neon Glow Console",
                    subtitle: "APP-02 · Dark Mode · 1440px",
                    scenarioId: "APP-02",
                    generationId: "blind-b",
                    vertical: "developer-saas-observability",
                    modality: "design",
                    tier: "discovery",
                    groundHex: "#0F1021",
                    accentHex: "#C026D3",
                    mode: "dark",
                    tags: ["color_slop", "neon-halo"],
                    diagnosticsCount: 4,
                    adherenceScore: 0.74
                )
            )
        ]
    )

    public static let triageDeck = DeckResponse(
        mode: "triage",
        total: 3,
        remaining: 3,
        cards: [
            DeckCard(
                id: "ref-obsidian-issue-tracker",
                title: "Obsidian Issue Tracker",
                subtitle: "Productivity & SaaS · Dark",
                slug: "obsidian-issue-tracker",
                vertical: "Productivity & SaaS",
                modality: "design",
                tier: "strong",
                groundHex: "#09090B",
                accentHex: "#3FCF95",
                mode: "dark",
                tags: ["hairline-grid", "keyboard-first", "tabular-mono"],
                diagnosticsCount: 0,
                adherenceScore: 0.97
            ),
            DeckCard(
                id: "ref-forest-lime-remittance",
                title: "Forest Lime Remittance",
                subtitle: "Fintech & Commerce · Light",
                slug: "forest-lime-remittance",
                vertical: "Fintech & Commerce",
                modality: "design",
                tier: "good",
                groundHex: "#FFFFFF",
                accentHex: "#163300",
                mode: "light",
                tags: ["currency-calculator", "high-contrast"],
                diagnosticsCount: 0,
                adherenceScore: 0.93
            ),
            DeckCard(
                id: "ref-coral-hospitality-stays",
                title: "Coral Hospitality Stays",
                subtitle: "Retail & Hospitality · Light",
                slug: "coral-hospitality-stays",
                vertical: "Retail & Hospitality",
                modality: "design",
                tier: "strong",
                groundHex: "#FFFFFF",
                accentHex: "#FF385C",
                mode: "light",
                tags: ["photo-first", "pill-search"],
                diagnosticsCount: 0,
                adherenceScore: 0.95
            )
        ]
    )

    public static let golden10Deck = DeckResponse(
        mode: "golden10",
        total: 10,
        remaining: 10,
        cards: [
            DeckCard(
                id: "ref-obsidian-issue-tracker",
                title: "Obsidian Issue Tracker",
                subtitle: "Seed #1 · Productivity & SaaS",
                slug: "obsidian-issue-tracker",
                vertical: "Productivity & SaaS",
                modality: "design",
                tier: "strong",
                groundHex: "#09090B",
                accentHex: "#3FCF95",
                mode: "dark",
                tags: ["hairline-grid", "keyboard-first"],
                diagnosticsCount: 0,
                adherenceScore: 0.98
            ),
            DeckCard(
                id: "ref-forest-lime-remittance",
                title: "Forest Lime Remittance",
                subtitle: "Seed #2 · Fintech & Commerce",
                slug: "forest-lime-remittance",
                vertical: "Fintech & Commerce",
                modality: "design",
                tier: "strong",
                groundHex: "#FFFFFF",
                accentHex: "#163300",
                mode: "light",
                tags: ["currency-calculator", "high-contrast"],
                diagnosticsCount: 0,
                adherenceScore: 0.96
            ),
            DeckCard(
                id: "ref-coral-hospitality-stays",
                title: "Coral Hospitality Stays",
                subtitle: "Seed #3 · Retail & Hospitality",
                slug: "coral-hospitality-stays",
                vertical: "Retail & Hospitality",
                modality: "design",
                tier: "strong",
                groundHex: "#FFFFFF",
                accentHex: "#FF385C",
                mode: "light",
                tags: ["photo-first", "pill-search"],
                diagnosticsCount: 0,
                adherenceScore: 0.95
            ),
            DeckCard(
                id: "ref-block-command-terminal",
                title: "Block Command Terminal",
                subtitle: "Seed #4 · Developer Tools & IDEs",
                slug: "block-command-terminal",
                vertical: "Developer Tools & IDEs",
                modality: "design",
                tier: "good",
                groundHex: "#1B1917",
                accentHex: "#F7F5F0",
                mode: "dark",
                tags: ["monospace", "warm-charcoal"],
                diagnosticsCount: 0,
                adherenceScore: 0.94
            ),
            DeckCard(
                id: "ref-warm-cream-payment-rail",
                title: "Warm Cream Payment Rail",
                subtitle: "Seed #5 · Fintech & Commerce",
                slug: "warm-cream-payment-rail",
                vertical: "Fintech & Commerce",
                modality: "design",
                tier: "strong",
                groundHex: "#FAF6F1",
                accentHex: "#0A2540",
                mode: "light",
                tags: ["warm-paper", "checkout"],
                diagnosticsCount: 0,
                adherenceScore: 0.93
            ),
            DeckCard(
                id: "ref-alabaster-editorial-docs",
                title: "Alabaster Editorial Docs",
                subtitle: "Seed #6 · Productivity & SaaS",
                slug: "alabaster-editorial-docs",
                vertical: "Productivity & SaaS",
                modality: "design",
                tier: "good",
                groundHex: "#FAF9F6",
                accentHex: "#008E58",
                mode: "light",
                tags: ["editorial", "reading-rhythm"],
                diagnosticsCount: 0,
                adherenceScore: 0.92
            ),
            DeckCard(
                id: "ref-graphite-metrics-desk",
                title: "Graphite Metrics Desk",
                subtitle: "Seed #7 · Developer Tools & IDEs",
                slug: "graphite-metrics-desk",
                vertical: "Developer Tools & IDEs",
                modality: "design",
                tier: "good",
                groundHex: "#0E1014",
                accentHex: "#4DA3FF",
                mode: "dark",
                tags: ["tabular-mono", "dense-grid"],
                diagnosticsCount: 0,
                adherenceScore: 0.91
            ),
            DeckCard(
                id: "ref-porcelain-artisan-pos",
                title: "Porcelain Artisan POS",
                subtitle: "Seed #8 · Retail & Hospitality",
                slug: "porcelain-artisan-pos",
                vertical: "Retail & Hospitality",
                modality: "design",
                tier: "good",
                groundHex: "#FFFFFF",
                accentHex: "#B45309",
                mode: "light",
                tags: ["qris-ready", "touch-targets"],
                diagnosticsCount: 0,
                adherenceScore: 0.90
            ),
            DeckCard(
                id: "ref-slate-treasury-ledger",
                title: "Slate Treasury Ledger",
                subtitle: "Seed #9 · Fintech & Commerce",
                slug: "slate-treasury-ledger",
                vertical: "Fintech & Commerce",
                modality: "design",
                tier: "good",
                groundHex: "#0B0F14",
                accentHex: "#3FCF95",
                mode: "dark",
                tags: ["ledger", "hairline-rows"],
                diagnosticsCount: 0,
                adherenceScore: 0.89
            ),
            DeckCard(
                id: "ref-linen-calendar-studio",
                title: "Linen Calendar Studio",
                subtitle: "Seed #10 · Productivity & SaaS",
                slug: "linen-calendar-studio",
                vertical: "Productivity & SaaS",
                modality: "design",
                tier: "good",
                groundHex: "#F7F5F0",
                accentHex: "#1F2937",
                mode: "light",
                tags: ["minimal", "time-blocking"],
                diagnosticsCount: 0,
                adherenceScore: 0.88
            )
        ]
    )

    public static let leaderboard = LeaderboardResponse(
        rankings: [
            LeaderboardRanking(
                id: "gen-1-curated",
                name: "Gen-1 (Curated Craft + Anti-Slop)",
                vertical: "all-scenarios",
                tier: "strong",
                mu: 1648,
                phi: 42,
                sigma: 0.06,
                wins: 28,
                losses: 6,
                ties: 4,
                matches: 38,
                winRate: 0.789,
                superLikes: 9
            ),
            LeaderboardRanking(
                id: "ref-obsidian-issue-tracker",
                name: "Obsidian Issue Tracker",
                vertical: "Productivity & SaaS",
                tier: "strong",
                mu: 1612,
                phi: 51,
                sigma: 0.06,
                wins: 19,
                losses: 5,
                ties: 2,
                matches: 26,
                winRate: 0.731,
                superLikes: 7
            ),
            LeaderboardRanking(
                id: "gen-0-baseline",
                name: "Gen-0 (Baseline)",
                vertical: "all-scenarios",
                tier: "good",
                mu: 1478,
                phi: 44,
                sigma: 0.06,
                wins: 12,
                losses: 22,
                ties: 4,
                matches: 38,
                winRate: 0.368,
                superLikes: 1
            ),
            LeaderboardRanking(
                id: "ref-dense-deals-community",
                name: "Dense Deals Community",
                vertical: "Retail & Hospitality",
                tier: "related",
                mu: 1415,
                phi: 68,
                sigma: 0.06,
                wins: 6,
                losses: 11,
                ties: 1,
                matches: 18,
                winRate: 0.333,
                superLikes: 0
            )
        ],
        disagreements: [
            DisagreementItem(
                id: "disagree-1",
                itemA: "Gen-1 (Curated)",
                itemB: "Gen-0 (Baseline)",
                scenarioId: "APP-03",
                expertSplit: "3 vs 2",
                entropy: 0.97,
                topReasons: ["typography_scale", "hierarchy"],
                summary: "Design Lead favored editorial serif display scale; PD Reviewer flagged tight vertical rhythm on mobile."
            ),
            DisagreementItem(
                id: "disagree-2",
                itemA: "Coral Hospitality",
                itemB: "Warm Paper Wiki",
                scenarioId: "REF-41",
                expertSplit: "2 vs 2",
                entropy: 1.0,
                topReasons: ["contrast", "spacing_rhythm"],
                summary: "Split preference on warm paper tint vs pure white ground."
            )
        ],
        coachDigest: [
            CoachDigestItem(
                tag: "color_slop",
                count: 14,
                share: 0.36,
                targetGene: "backend/crates/nomi-agent-design/library/taste/sora-craft/SKILL.md",
                recommendation: "Enforce 90-95% neutral ground ratio and strip unrequested neon accents on dark SaaS surfaces."
            ),
            CoachDigestItem(
                tag: "typography_scale",
                count: 11,
                share: 0.28,
                targetGene: "backend/crates/nomi-soul/seed/agents/design.md",
                recommendation: "Require display >= 2.2x body ratio with negative tracking on hero titles."
            ),
            CoachDigestItem(
                tag: "spacing_rhythm",
                count: 8,
                share: 0.21,
                targetGene: "backend/crates/nomi-agent-design/src/adherence.rs",
                recommendation: "Flag nested 4-sided card wrappers where internal padding drops below 16px."
            ),
            CoachDigestItem(
                tag: "contrast",
                count: 6,
                share: 0.15,
                targetGene: "backend/crates/nomi-agent-design/src/adherence.rs",
                recommendation: "Reject muted ink below WCAG 4.5:1 on tinted badges."
            )
        ],
        totalVotes: 38
    )

    public static let references = ReferencesResponse(
        total: 6,
        verticals: ["Fintech & Commerce", "Developer Tools & IDEs", "Productivity & SaaS", "Retail & Hospitality"],
        tiers: ["strong", "good", "related", "discovery"],
        references: [
            ReferenceSummary(
                slug: "obsidian-issue-tracker",
                name: "Obsidian Issue Tracker",
                vertical: "Productivity & SaaS",
                mode: "dark",
                tier: "strong",
                confidence: 0.96,
                groundHex: "#09090B",
                surfaceHex: "#141418",
                accentHex: "#3FCF95",
                inkHex: "#F4F4F5",
                displayFont: "Inter Tight",
                bodyFont: "Inter",
                bestFor: "Keyboard-first SaaS workspaces and crisp dark issue trackers",
                sourceURL: "https://linear.app",
                tags: ["dark", "hairline", "tabular-mono"]
            ),
            ReferenceSummary(
                slug: "forest-lime-remittance",
                name: "Forest Lime Remittance",
                vertical: "Fintech & Commerce",
                mode: "light",
                tier: "strong",
                confidence: 0.94,
                groundHex: "#FFFFFF",
                surfaceHex: "#F2F5F7",
                accentHex: "#9FE870",
                inkHex: "#163300",
                displayFont: "Plus Jakarta Sans",
                bodyFont: "Inter",
                bestFor: "Cross-border transfers, currency calculators, transparent fees",
                sourceURL: "https://wise.com",
                tags: ["light", "fintech", "calculator"]
            ),
            ReferenceSummary(
                slug: "coral-hospitality-stays",
                name: "Coral Hospitality Stays",
                vertical: "Retail & Hospitality",
                mode: "light",
                tier: "good",
                confidence: 0.89,
                groundHex: "#FFFFFF",
                surfaceHex: "#F7F7F7",
                accentHex: "#FF385C",
                inkHex: "#222222",
                displayFont: "Plus Jakarta Sans",
                bodyFont: "DM Sans",
                bestFor: "Hospitality booking, editorial listings, photo-first cards",
                sourceURL: "https://airbnb.com",
                tags: ["light", "booking", "photography"]
            ),
            ReferenceSummary(
                slug: "block-command-terminal",
                name: "Block Command Terminal",
                vertical: "Developer Tools & IDEs",
                mode: "dark",
                tier: "good",
                confidence: 0.87,
                groundHex: "#1B1917",
                surfaceHex: "#262320",
                accentHex: "#F7F5F0",
                inkHex: "#F7F5F0",
                displayFont: "Space Grotesk",
                bodyFont: "JetBrains Mono",
                bestFor: "Modern developer terminals and command block workflows",
                tags: ["dark", "monospace", "warm-charcoal"]
            ),
            ReferenceSummary(
                slug: "warm-cream-payment-rail",
                name: "Warm Cream Payment Rail",
                vertical: "Fintech & Commerce",
                mode: "light",
                tier: "related",
                confidence: 0.81,
                groundHex: "#FAF6F1",
                surfaceHex: "#FFFFFF",
                accentHex: "#0A2540",
                inkHex: "#0A2540",
                displayFont: "Instrument Sans",
                bodyFont: "Inter",
                bestFor: "Payment checkouts, merchant dashboards, warm editorial commerce",
                tags: ["light", "warm-paper", "checkout"]
            ),
            ReferenceSummary(
                slug: "dense-deals-community",
                name: "Dense Deals Community",
                vertical: "Retail & Hospitality",
                mode: "discovery",
                tier: "discovery",
                confidence: 0.68,
                groundHex: "#F3F5F7",
                surfaceHex: "#FFFFFF",
                accentHex: "#30A83C",
                inkHex: "#111827",
                displayFont: "Inter",
                bodyFont: "Inter",
                bestFor: "High-density deal feeds and merchant coupon tables",
                tags: ["light", "dense", "discovery"]
            )
        ]
    )

    public static let brandSystem = BrandSystemResponse(
        slug: "obsidian-issue-tracker",
        sourceURL: "https://linear.app",
        extractedAt: "2026-12-18T19:00:00Z",
        confidenceTier: "strong",
        overview: BrandOverview(
            title: "Obsidian Issue Tracker",
            summary: "Low-glare neutral obsidian studio workspace with 1px hairline separation, restrained indigo accent, and tight optical typography.",
            aestheticMode: "dark",
            vertical: "Productivity & SaaS",
            evidenceNotes: [
                "Observed: #09090B ground, #141418 stage surface, 1px rgba(255,255,255,0.08) hairlines",
                "Substituted: Inter Tight + Inter for proprietary Sans",
                "Inferred: 180ms ease-out press micro-interactions"
            ]
        ),
        brandIdentity: BrandIdentity(
            brandName: "Obsidian Studio Reference",
            voiceTone: "Precise, calm, engineering-grade clarity with zero fluff.",
            visualArchetype: "Precision Monochrome Dark Instrument",
            avoidRules: [
                "No neon purple glow halos or multi-stop gradient text",
                "No nested 4-sided card boxes inside panels",
                "No decorative glassmorphism blobs"
            ]
        ),
        colours: BrandColours(
            tokens: [
                BrandColorToken(role: "--taste-ground", hex: "#09090B", evidence: "Observed", contrastNote: "Canvas base"),
                BrandColorToken(role: "--taste-surface", hex: "#141418", evidence: "Observed", contrastNote: "Elevated panel"),
                BrandColorToken(role: "--taste-ink", hex: "#F4F4F5", evidence: "Observed", contrastNote: "17.4:1 on ground"),
                BrandColorToken(role: "--taste-ink-soft", hex: "#9CA3AF", evidence: "Substituted", contrastNote: "7.2:1 WCAG AA"),
                BrandColorToken(role: "--taste-accent", hex: "#008E58", evidence: "Observed", contrastNote: "Single primary CTA")
            ],
            ratioRule: "93% neutral dark surfaces / 5% hairline ink / 2% single emerald accent"
        ),
        typography: BrandTypography(
            displayFont: "Inter Tight",
            bodyFont: "Inter",
            monoFont: "JetBrains Mono",
            openLicenseSwap: "Inter Tight (Substituted from proprietary display sans)",
            scaleSteps: ["56px / 1.02 (-0.03em)", "36px / 1.08 (-0.02em)", "24px / 1.2 (-0.01em)", "16px / 1.5", "13px / 1.4", "11px / 1.3 (+0.02em)"]
        ),
        surfaces: BrandSurfaces(
            radiusScale: ["6px (chips)", "10px (controls)", "14px (cards)", "20px (sheets)"],
            borderStyle: "1px solid rgba(255, 255, 255, 0.08)",
            materialNotes: "Matte obsidian planes with top-edge 1px light catch; zero drop shadows on resting cards."
        ),
        layout: BrandLayout(
            containerMaxWidth: "1200px",
            gridSystem: "12-column asymmetric split (42% prose / 58% interactive canvas)",
            spacingRhythm: "8px base unit; 24px card padding; 96px section gap",
            columnProportions: "Sidebar 240px fixed + fluid main pane"
        ),
        elevation: BrandElevation(
            shadowStrategy: "Border luminance separation over drop shadows",
            layeringStack: [
                "Layer 1 · Ground #09090B",
                "Layer 2 · Panel #141418 + 1px #FFFFFF14",
                "Layer 3 · Popover .ultraThinMaterial + 1px #FFFFFF1F",
                "Layer 4 · Primary CTA #FAFAFA / #3FCF95"
            ]
        ),
        interactions: BrandInteractions(
            workingWidgets: ["Keyboard command palette", "Sortable issue list", "Filter pill bar"],
            staticMedia: ["Product workspace preview frame"],
            focusStyle: "2px crisp #3FCF95 outer ring with 2px offset"
        ),
        structure: BrandStructure(
            landmarks: ["Top sticky translucent bar", "Hero asymmetric split", "Bento capability grid", "Footer 4-column index"],
            headingHierarchy: ["H1 56px", "H2 36px", "H3 20px"]
        ),
        motionDesign: BrandMotionDesign(
            onLoad: "Staggered opacity + 8px translateY settle (240ms)",
            hover: "Border tint shift 150ms ease-out",
            press: "Scale 0.97 in 100ms ease-out",
            scrollReveal: "Once-only opacity reveal without parallax jitter",
            easingCurve: "cubic-bezier(0.22, 1, 0.36, 1)"
        ),
        navigation: BrandNavigation(
            pattern: "Fixed 52px translucent top bar with 5 single-word links + single primary CTA",
            items: ["Product", "Method", "Customers", "Changelog", "Pricing"],
            mobilePattern: "Compact hamburger sheet with full-width primary CTA"
        ),
        icons: BrandIcons(
            library: "SF Symbols / Lucide",
            strokeWeight: "1.5px uniform",
            sizingRule: "16px inline, 20px toolbar, 24px empty-state emblem"
        ),
        pageSections: [
            PageSectionItem(order: 1, name: "Top Nav Bar", role: "Wayfinding", notes: "52px height, 1px bottom hairline"),
            PageSectionItem(order: 2, name: "Hero Statement", role: "Value Prop", notes: "Display 56px + single primary CTA"),
            PageSectionItem(order: 3, name: "Workspace Stage", role: "Proof", notes: "High-contrast product frame with zero fake badges"),
            PageSectionItem(order: 4, name: "Workflow Bento", role: "Capabilities", notes: "2-column asymmetric split")
        ],
        websiteAssets: [
            WebsiteAssetItem(kind: "image", label: "Hero Workspace Frame", dimensions: "1440x900", licenseAction: "Substituted via generated _images/workspace.png"),
            WebsiteAssetItem(kind: "font", label: "Inter Tight + JetBrains Mono", licenseAction: "Open-license Google Fonts")
        ],
        tasteCard: TasteCardSummary(
            title: "Precision Monochrome Dark Instrument",
            groundHex: "#09090B",
            surfaceHex: "#141418",
            inkHex: "#F4F4F5",
            accentHex: "#5E6AD2",
            numericRules: [
                "56px/1.02 -0.03em display headline",
                "1px rgba(255,255,255,0.08) panel hairline",
                "24px internal padding, 8px rhythm",
                "160ms press scale(0.97)"
            ]
        )
    )

    public static let verificationReport = VerificationReport(
        id: "verify-sample-01",
        mode: .inspiredLayout,
        referenceName: "Obsidian Issue Tracker",
        referenceURL: "https://linear.app",
        candidateLabel: "APP-02 · Layar Dark Dashboard (.pen)",
        overallAlignedPercent: 84,
        dimensions: [
            VerificationDimensionScore(
                dimension: "Palette & Contrast",
                alignedPercent: 91,
                status: "emerald",
                referenceValue: "#09090B / #141418 / #3FCF95",
                candidateValue: "#0B0C10 / #15171E / #008E58"
            ),
            VerificationDimensionScore(
                dimension: "Typography & Scale",
                alignedPercent: 86,
                status: "emerald",
                referenceValue: "56px / 16px (3.5x), -0.03em",
                candidateValue: "44px / 15px (2.9x), -0.02em"
            ),
            VerificationDimensionScore(
                dimension: "Layout & Spacing",
                alignedPercent: 78,
                status: "amber",
                referenceValue: "24px card padding, 1px hairline",
                candidateValue: "16px card padding, nested inner borders"
            ),
            VerificationDimensionScore(
                dimension: "Surface & Elevation",
                alignedPercent: 88,
                status: "emerald",
                referenceValue: "Border luminance separation",
                candidateValue: "1px #FFFFFF14 hairline planes"
            ),
            VerificationDimensionScore(
                dimension: "Component Fidelity",
                alignedPercent: 74,
                status: "amber",
                referenceValue: "Single primary CTA + tabular mono KPIs",
                candidateValue: "Extra secondary outline CTA + decorative pill"
            )
        ],
        deviations: [
            VerificationDeviation(
                category: "Chrome",
                label: "Glowing status beacon",
                detail: "Radial neon blur behind 'Live API' pill introduces unrequested glow.",
                notInReference: true
            ),
            VerificationDeviation(
                category: "Layout",
                label: "Nested 4-sided KPI boxes",
                detail: "KPI metrics wrapped inside double-bordered sub-cards.",
                notInReference: true
            ),
            VerificationDeviation(
                category: "Spacing",
                label: "Tight card padding",
                detail: "Deployment table uses 12px vertical padding instead of 20–24px breathing room.",
                notInReference: false
            )
        ],
        visualIdentity: [
            VisualIdentityAxis(
                axis: "Surface Restraint",
                referenceObservation: "Matte #09090B ground, zero glow",
                candidateObservation: "Clean #0B0C10 ground, 1 glowing pill",
                alignedPercent: 85,
                verdict: "Pass (remove beacon blur)"
            ),
            VisualIdentityAxis(
                axis: "Type Hierarchy",
                referenceObservation: "3.5x display/body, tabular numerals",
                candidateObservation: "2.9x display/body, tabular numerals",
                alignedPercent: 88,
                verdict: "Strong"
            ),
            VisualIdentityAxis(
                axis: "CTA Discipline",
                referenceObservation: "Single high-contrast primary action",
                candidateObservation: "Two competing header buttons",
                alignedPercent: 72,
                verdict: "Needs Trim"
            ),
            VisualIdentityAxis(
                axis: "Domain Authenticity",
                referenceObservation: "Dense engineering telemetry copy",
                candidateObservation: "Realistic Jakarta latency & Rp billing",
                alignedPercent: 94,
                verdict: "Strong"
            )
        ],
        fixPatchPrompt: """
        Patch APP-02 (.pen):
        1. Remove the radial blur behind the 'Live API' badge (not in reference).
        2. Flatten nested 4-sided borders on the KPI row into a single 1px hairline divider grid with 24px cell padding.
        3. Demote the secondary header button to a plain text link so only one primary CTA remains.
        """
    )

    public static let generations = GenerationsResponse(
        generations: [
            GenerationSummary(
                genId: "Gen-0",
                label: "Baseline Legacy Corpus",
                status: "baseline",
                trainMean: 18.4,
                holdoutMean: 17.9,
                trainDelta: 0.0,
                holdoutDelta: 0.0,
                pass1Diagnostics: 14,
                pass1DiagnosticsDelta: 0,
                zeroWeedPassed: true,
                tokenRatio: 1.0,
                notes: "Initial baseline across 18 scenarios (6 fast)."
            ),
            GenerationSummary(
                genId: "Gen-1",
                label: "Curated Craft + Anti-Slop Pass",
                status: "champion",
                trainMean: 21.6,
                holdoutMean: 20.8,
                trainDelta: 3.2,
                holdoutDelta: 2.9,
                pass1Diagnostics: 3,
                pass1DiagnosticsDelta: -11,
                zeroWeedPassed: true,
                tokenRatio: 0.84,
                notes: "Reduced Pass-1 taste diagnostics by 78.6% while lowering token cost 16%."
            )
        ],
        gateReadiness: GateReadinessStatus(
            ready: true,
            tier1ExpertsActive: 2,
            minimumVotesRequired: 20,
            recordedVotes: 38,
            checks: [
                GateCheckItem(name: "CI Static & Adherence Gates", passed: true, detail: "sora_benchmark_gate + eval.test.mjs green"),
                GateCheckItem(name: "Zero Deterministic Regression", passed: true, detail: "0 new Zero-Weed or .pen AST errors"),
                GateCheckItem(name: "Train Uplift (>= +0.5 or >= 65% Blind Win)", passed: true, detail: "+3.20 Train / 78.9% Glicko-2 win rate"),
                GateCheckItem(name: "Holdout Non-Regression (>= -0.2)", passed: true, detail: "+2.90 Holdout delta"),
                GateCheckItem(name: "Byte & Token Budget (<= 1.10x)", passed: true, detail: "0.84x token ratio, within 800KB library ceiling")
            ]
        ),
        cliHelpers: [
            CliHelperCommand(
                title: "Build sora-lab Binary",
                command: "cargo build --manifest-path backend/Cargo.toml --bin sora-lab",
                description: "Compiles the isolated Rust sora-lab runner."
            ),
            CliHelperCommand(
                title: "Start Sora Labs Local Server",
                command: "node eval/sora-lab/server.mjs --port 4310",
                description: "Launches the HTTP API daemon backing this macOS studio."
            ),
            CliHelperCommand(
                title: "Generate Blinded Pair Pack",
                command: "node eval/sora-lab/cli.mjs blind-pack --baseline .sora-lab/runs/Gen-0/summary.json --candidate .sora-lab/runs/Gen-1/summary.json --out .sora-lab/runs/Gen-1/blind-pack",
                description: "Creates anonymized A/B pairs and reveal key."
            ),
            CliHelperCommand(
                title: "Run Keep-or-Revert Gate",
                command: "node eval/sora-lab/cli.mjs decide --input .sora-lab/runs/Gen-1/gate-input.json",
                description: "Evaluates all 5 promotion rules before merging a worktree."
            ),
            CliHelperCommand(
                title: "Run Live Fast Benchmark",
                command: "node eval/cli.mjs --suite sora-fast --mode live",
                description: "Executes the 6 [FAST] scenarios end-to-end via agy-llm."
            )
        ]
    )
}
