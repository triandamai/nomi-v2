import Foundation

/// Connection and daemon health status from `/api/health`.
public struct HealthResponse: Codable, Sendable, Equatable {
    public let status: String
    public let service: String?
    public let version: String?
    public let uptimeSeconds: Double?
    public let corpusCount: Int?
    public let referenceCount: Int?
    public let voteCount: Int?
    public let requiresPin: Bool?
    public let generations: [String]?

    public enum CodingKeys: String, CodingKey {
        case status
        case service
        case version
        case uptimeSeconds = "uptime_seconds"
        case corpusCount = "corpus_count"
        case referenceCount = "reference_count"
        case voteCount = "vote_count"
        case requiresPin = "requires_pin"
        case generations
    }

    public init(
        status: String,
        service: String? = nil,
        version: String? = nil,
        uptimeSeconds: Double? = nil,
        corpusCount: Int? = nil,
        referenceCount: Int? = nil,
        voteCount: Int? = nil,
        requiresPin: Bool? = nil,
        generations: [String]? = nil
    ) {
        self.status = status
        self.service = service
        self.version = version
        self.uptimeSeconds = uptimeSeconds
        self.corpusCount = corpusCount
        self.referenceCount = referenceCount
        self.voteCount = voteCount
        self.requiresPin = requiresPin
        self.generations = generations
    }
}

/// Active swipe arena deck mode.
public enum DeckMode: String, Codable, Sendable, CaseIterable, Identifiable {
    case duel
    case triage

    public var id: String { rawValue }

    public var title: String {
        switch self {
        case .duel:
            return "Pairwise Gen Duel"
        case .triage:
            return "Reference Triage"
        }
    }
}

/// Payload returned by `/api/deck`.
public struct DeckResponse: Codable, Sendable, Equatable {
    public let mode: String
    public let total: Int?
    public let remaining: Int?
    public let pairs: [DeckPair]
    public let cards: [DeckCard]

    public enum CodingKeys: String, CodingKey {
        case mode
        case total
        case remaining
        case pairs
        case cards
    }

    public init(
        mode: String,
        total: Int? = nil,
        remaining: Int? = nil,
        pairs: [DeckPair] = [],
        cards: [DeckCard] = []
    ) {
        self.mode = mode
        self.total = total
        self.remaining = remaining
        self.pairs = pairs
        self.cards = cards
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        self.mode = try container.decodeIfPresent(String.self, forKey: .mode) ?? "triage"
        self.total = try container.decodeIfPresent(Int.self, forKey: .total)
        self.remaining = try container.decodeIfPresent(Int.self, forKey: .remaining)
        self.pairs = try container.decodeIfPresent([DeckPair].self, forKey: .pairs) ?? []
        self.cards = try container.decodeIfPresent([DeckCard].self, forKey: .cards) ?? []
    }
}

/// Pair of candidate renders compared head-to-head in Pairwise Gen Duel mode.
public struct DeckPair: Codable, Sendable, Equatable, Identifiable {
    public let id: String
    public let scenarioId: String?
    public let prompt: String?
    public let modality: String?
    public let left: DeckCard
    public let right: DeckCard

    public enum CodingKeys: String, CodingKey {
        case id
        case scenarioId = "scenario_id"
        case prompt
        case modality
        case left
        case right
    }

    public init(
        id: String,
        scenarioId: String? = nil,
        prompt: String? = nil,
        modality: String? = nil,
        left: DeckCard,
        right: DeckCard
    ) {
        self.id = id
        self.scenarioId = scenarioId
        self.prompt = prompt
        self.modality = modality
        self.left = left
        self.right = right
    }
}

/// Single render or reference card shown in the Swipe Arena.
public struct DeckCard: Codable, Sendable, Equatable, Identifiable {
    public let id: String
    public let title: String
    public let subtitle: String?
    public let slug: String?
    public let scenarioId: String?
    public let generationId: String?
    public let vertical: String?
    public let modality: String?
    public let tier: String?
    public let imageURL: String?
    public let imageBase64: String?
    public let prompt: String?
    public let groundHex: String?
    public let accentHex: String?
    public let mode: String?
    public let tags: [String]
    public let diagnosticsCount: Int?
    public let adherenceScore: Double?

    public enum CodingKeys: String, CodingKey {
        case id
        case title
        case subtitle
        case slug
        case scenarioId = "scenario_id"
        case generationId = "generation_id"
        case vertical
        case modality
        case tier
        case imageURL = "image_url"
        case imageBase64 = "image_base64"
        case prompt
        case groundHex = "ground_hex"
        case accentHex = "accent_hex"
        case mode
        case tags
        case diagnosticsCount = "diagnostics_count"
        case adherenceScore = "adherence_score"
    }

    public init(
        id: String,
        title: String,
        subtitle: String? = nil,
        slug: String? = nil,
        scenarioId: String? = nil,
        generationId: String? = nil,
        vertical: String? = nil,
        modality: String? = nil,
        tier: String? = nil,
        imageURL: String? = nil,
        imageBase64: String? = nil,
        prompt: String? = nil,
        groundHex: String? = nil,
        accentHex: String? = nil,
        mode: String? = nil,
        tags: [String] = [],
        diagnosticsCount: Int? = nil,
        adherenceScore: Double? = nil
    ) {
        self.id = id
        self.title = title
        self.subtitle = subtitle
        self.slug = slug
        self.scenarioId = scenarioId
        self.generationId = generationId
        self.vertical = vertical
        self.modality = modality
        self.tier = tier
        self.imageURL = imageURL
        self.imageBase64 = imageBase64
        self.prompt = prompt
        self.groundHex = groundHex
        self.accentHex = accentHex
        self.mode = mode
        self.tags = tags
        self.diagnosticsCount = diagnosticsCount
        self.adherenceScore = adherenceScore
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        self.id = try container.decode(String.self, forKey: .id)
        self.title = try container.decode(String.self, forKey: .title)
        self.subtitle = try container.decodeIfPresent(String.self, forKey: .subtitle)
        self.slug = try container.decodeIfPresent(String.self, forKey: .slug)
        self.scenarioId = try container.decodeIfPresent(String.self, forKey: .scenarioId)
        self.generationId = try container.decodeIfPresent(String.self, forKey: .generationId)
        self.vertical = try container.decodeIfPresent(String.self, forKey: .vertical)
        self.modality = try container.decodeIfPresent(String.self, forKey: .modality)
        self.tier = try container.decodeIfPresent(String.self, forKey: .tier)
        self.imageURL = try container.decodeIfPresent(String.self, forKey: .imageURL)
        self.imageBase64 = try container.decodeIfPresent(String.self, forKey: .imageBase64)
        self.prompt = try container.decodeIfPresent(String.self, forKey: .prompt)
        self.groundHex = try container.decodeIfPresent(String.self, forKey: .groundHex)
        self.accentHex = try container.decodeIfPresent(String.self, forKey: .accentHex)
        self.mode = try container.decodeIfPresent(String.self, forKey: .mode)
        self.tags = try container.decodeIfPresent([String].self, forKey: .tags) ?? []
        self.diagnosticsCount = try container.decodeIfPresent(Int.self, forKey: .diagnosticsCount)
        self.adherenceScore = try container.decodeIfPresent(Double.self, forKey: .adherenceScore)
    }
}

/// Structured critique reason tags attached to swipe votes.
public enum VoteReasonTag: String, Codable, Sendable, CaseIterable, Identifiable {
    case typographyScale = "typography_scale"
    case spacingRhythm = "spacing_rhythm"
    case colorSlop = "color_slop"
    case contrast = "contrast"
    case layoutOverflow = "layout_overflow"
    case hierarchy = "hierarchy"

    public var id: String { rawValue }

    public var label: String {
        switch self {
        case .typographyScale:
            return "Typography Scale"
        case .spacingRhythm:
            return "Spacing Rhythm"
        case .colorSlop:
            return "Color Slop"
        case .contrast:
            return "Contrast"
        case .layoutOverflow:
            return "Layout Overflow"
        case .hierarchy:
            return "Hierarchy"
        }
    }
}

/// Supported swipe vote outcomes.
public enum VoteDecision: String, Codable, Sendable, CaseIterable {
    case approve
    case reject
    case superLike = "super_like"
    case preferLeft = "prefer_left"
    case preferRight = "prefer_right"
    case tie
}

/// Vote request body sent to `POST /api/vote`.
public struct VotePayload: Codable, Sendable, Equatable {
    public let mode: String
    public let targetId: String
    public let decision: VoteDecision
    public let winnerId: String?
    public let loserId: String?
    public let reasonTags: [String]
    public let expertId: String
    public let expertRole: String
    public let notes: String?
    public let timestamp: String?

    public enum CodingKeys: String, CodingKey {
        case mode
        case targetId = "target_id"
        case decision
        case winnerId = "winner_id"
        case loserId = "loser_id"
        case reasonTags = "reason_tags"
        case expertId = "expert_id"
        case expertRole = "expert_role"
        case notes
        case timestamp
    }

    public init(
        mode: String,
        targetId: String,
        decision: VoteDecision,
        winnerId: String? = nil,
        loserId: String? = nil,
        reasonTags: [String] = [],
        expertId: String,
        expertRole: String,
        notes: String? = nil,
        timestamp: String? = nil
    ) {
        self.mode = mode
        self.targetId = targetId
        self.decision = decision
        self.winnerId = winnerId
        self.loserId = loserId
        self.reasonTags = reasonTags
        self.expertId = expertId
        self.expertRole = expertRole
        self.notes = notes
        self.timestamp = timestamp
    }
}

/// Response returned after recording a vote.
public struct VoteResponse: Codable, Sendable, Equatable {
    public let ok: Bool
    public let recordedId: String?
    public let totalVotes: Int?

    public enum CodingKeys: String, CodingKey {
        case ok
        case recordedId = "recorded_id"
        case totalVotes = "total_votes"
    }

    public init(ok: Bool, recordedId: String? = nil, totalVotes: Int? = nil) {
        self.ok = ok
        self.recordedId = recordedId
        self.totalVotes = totalVotes
    }
}

/// Response returned by `/api/leaderboard`.
public struct LeaderboardResponse: Codable, Sendable, Equatable {
    public let rankings: [LeaderboardRanking]
    public let disagreements: [DisagreementItem]
    public let coachDigest: [CoachDigestItem]
    public let totalVotes: Int?

    public enum CodingKeys: String, CodingKey {
        case rankings
        case disagreements
        case coachDigest = "coach_digest"
        case totalVotes = "total_votes"
    }

    public init(
        rankings: [LeaderboardRanking] = [],
        disagreements: [DisagreementItem] = [],
        coachDigest: [CoachDigestItem] = [],
        totalVotes: Int? = nil
    ) {
        self.rankings = rankings
        self.disagreements = disagreements
        self.coachDigest = coachDigest
        self.totalVotes = totalVotes
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        self.rankings = try container.decodeIfPresent([LeaderboardRanking].self, forKey: .rankings) ?? []
        self.disagreements = try container.decodeIfPresent([DisagreementItem].self, forKey: .disagreements) ?? []
        self.coachDigest = try container.decodeIfPresent([CoachDigestItem].self, forKey: .coachDigest) ?? []
        self.totalVotes = try container.decodeIfPresent(Int.self, forKey: .totalVotes)
    }
}

/// Confidence tier assigned to a ranked candidate or taste reference.
public enum ConfidenceTier: String, Codable, Sendable, CaseIterable, Identifiable {
    case strong
    case good
    case related
    case discovery

    public var id: String { rawValue }
}

/// Single Glicko-2 leaderboard entry.
public struct LeaderboardRanking: Codable, Sendable, Equatable, Identifiable {
    public let id: String
    public let name: String
    public let vertical: String?
    public let tier: String
    public let mu: Double
    public let phi: Double
    public let sigma: Double?
    public let wins: Int
    public let losses: Int
    public let ties: Int?
    public let matches: Int?
    public let winRate: Double
    public let superLikes: Int?

    public enum CodingKeys: String, CodingKey {
        case id
        case name
        case vertical
        case tier
        case mu
        case phi
        case sigma
        case wins
        case losses
        case ties
        case matches
        case winRate = "win_rate"
        case superLikes = "super_likes"
    }

    public init(
        id: String,
        name: String,
        vertical: String? = nil,
        tier: String,
        mu: Double,
        phi: Double,
        sigma: Double? = nil,
        wins: Int,
        losses: Int,
        ties: Int? = nil,
        matches: Int? = nil,
        winRate: Double,
        superLikes: Int? = nil
    ) {
        self.id = id
        self.name = name
        self.vertical = vertical
        self.tier = tier
        self.mu = mu
        self.phi = phi
        self.sigma = sigma
        self.wins = wins
        self.losses = losses
        self.ties = ties
        self.matches = matches
        self.winRate = winRate
        self.superLikes = superLikes
    }
}

/// Pairwise expert disagreement spotlight item.
public struct DisagreementItem: Codable, Sendable, Equatable, Identifiable {
    public let id: String
    public let itemA: String
    public let itemB: String
    public let scenarioId: String?
    public let expertSplit: String
    public let entropy: Double?
    public let topReasons: [String]
    public let summary: String?

    public enum CodingKeys: String, CodingKey {
        case id
        case itemA = "item_a"
        case itemB = "item_b"
        case scenarioId = "scenario_id"
        case expertSplit = "expert_split"
        case entropy
        case topReasons = "top_reasons"
        case summary
    }

    public init(
        id: String,
        itemA: String,
        itemB: String,
        scenarioId: String? = nil,
        expertSplit: String,
        entropy: Double? = nil,
        topReasons: [String] = [],
        summary: String? = nil
    ) {
        self.id = id
        self.itemA = itemA
        self.itemB = itemB
        self.scenarioId = scenarioId
        self.expertSplit = expertSplit
        self.entropy = entropy
        self.topReasons = topReasons
        self.summary = summary
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        self.id = try container.decode(String.self, forKey: .id)
        self.itemA = try container.decode(String.self, forKey: .itemA)
        self.itemB = try container.decode(String.self, forKey: .itemB)
        self.scenarioId = try container.decodeIfPresent(String.self, forKey: .scenarioId)
        self.expertSplit = try container.decode(String.self, forKey: .expertSplit)
        self.entropy = try container.decodeIfPresent(Double.self, forKey: .entropy)
        self.topReasons = try container.decodeIfPresent([String].self, forKey: .topReasons) ?? []
        self.summary = try container.decodeIfPresent(String.self, forKey: .summary)
    }
}

/// Pareto bar item summarizing rejection tags for the Mutation Coach.
public struct CoachDigestItem: Codable, Sendable, Equatable, Identifiable {
    public var id: String { tag }
    public let tag: String
    public let count: Int
    public let share: Double
    public let targetGene: String?
    public let recommendation: String

    public enum CodingKeys: String, CodingKey {
        case tag
        case count
        case share
        case targetGene = "target_gene"
        case recommendation
    }

    public init(
        tag: String,
        count: Int,
        share: Double,
        targetGene: String? = nil,
        recommendation: String
    ) {
        self.tag = tag
        self.count = count
        self.share = share
        self.targetGene = targetGene
        self.recommendation = recommendation
    }
}

/// Catalog payload returned by `/api/references`.
public struct ReferencesResponse: Codable, Sendable, Equatable {
    public let total: Int
    public let verticals: [String]
    public let tiers: [String]
    public let references: [ReferenceSummary]

    public init(
        total: Int,
        verticals: [String] = [],
        tiers: [String] = [],
        references: [ReferenceSummary] = []
    ) {
        self.total = total
        self.verticals = verticals
        self.tiers = tiers
        self.references = references
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        self.references = try container.decodeIfPresent([ReferenceSummary].self, forKey: .references) ?? []
        self.total = try container.decodeIfPresent(Int.self, forKey: .total) ?? references.count
        self.verticals = try container.decodeIfPresent([String].self, forKey: .verticals) ?? []
        self.tiers = try container.decodeIfPresent([String].self, forKey: .tiers) ?? []
    }
}

/// Summary card for one curated taste reference.
public struct ReferenceSummary: Codable, Sendable, Equatable, Identifiable {
    public var id: String { slug }
    public let slug: String
    public let name: String
    public let vertical: String
    public let mode: String
    public let tier: String
    public let confidence: Double?
    public let groundHex: String
    public let surfaceHex: String?
    public let accentHex: String
    public let inkHex: String?
    public let displayFont: String?
    public let bodyFont: String?
    public let bestFor: String?
    public let sourceURL: String?
    public let previewImageURL: String?
    public let tags: [String]

    public enum CodingKeys: String, CodingKey {
        case slug
        case name
        case vertical
        case mode
        case tier
        case confidence
        case groundHex = "ground_hex"
        case surfaceHex = "surface_hex"
        case accentHex = "accent_hex"
        case inkHex = "ink_hex"
        case displayFont = "display_font"
        case bodyFont = "body_font"
        case bestFor = "best_for"
        case sourceURL = "source_url"
        case previewImageURL = "preview_image_url"
        case tags
    }

    public init(
        slug: String,
        name: String,
        vertical: String,
        mode: String,
        tier: String,
        confidence: Double? = nil,
        groundHex: String,
        surfaceHex: String? = nil,
        accentHex: String,
        inkHex: String? = nil,
        displayFont: String? = nil,
        bodyFont: String? = nil,
        bestFor: String? = nil,
        sourceURL: String? = nil,
        previewImageURL: String? = nil,
        tags: [String] = []
    ) {
        self.slug = slug
        self.name = name
        self.vertical = vertical
        self.mode = mode
        self.tier = tier
        self.confidence = confidence
        self.groundHex = groundHex
        self.surfaceHex = surfaceHex
        self.accentHex = accentHex
        self.inkHex = inkHex
        self.displayFont = displayFont
        self.bodyFont = bodyFont
        self.bestFor = bestFor
        self.sourceURL = sourceURL
        self.previewImageURL = previewImageURL
        self.tags = tags
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        self.slug = try container.decode(String.self, forKey: .slug)
        self.name = try container.decode(String.self, forKey: .name)
        self.vertical = try container.decodeIfPresent(String.self, forKey: .vertical) ?? "general"
        self.mode = try container.decodeIfPresent(String.self, forKey: .mode) ?? "dark"
        self.tier = try container.decodeIfPresent(String.self, forKey: .tier) ?? "related"
        self.confidence = try container.decodeIfPresent(Double.self, forKey: .confidence)
        self.groundHex = try container.decodeIfPresent(String.self, forKey: .groundHex) ?? "#0B0C0F"
        self.surfaceHex = try container.decodeIfPresent(String.self, forKey: .surfaceHex)
        self.accentHex = try container.decodeIfPresent(String.self, forKey: .accentHex) ?? "#3B82F6"
        self.inkHex = try container.decodeIfPresent(String.self, forKey: .inkHex)
        self.displayFont = try container.decodeIfPresent(String.self, forKey: .displayFont)
        self.bodyFont = try container.decodeIfPresent(String.self, forKey: .bodyFont)
        self.bestFor = try container.decodeIfPresent(String.self, forKey: .bestFor)
        self.sourceURL = try container.decodeIfPresent(String.self, forKey: .sourceURL)
        self.previewImageURL = try container.decodeIfPresent(String.self, forKey: .previewImageURL)
        self.tags = try container.decodeIfPresent([String].self, forKey: .tags) ?? []
    }
}

/// Complete brand extraction response powering the 14-section Extractor inspector.
public struct BrandSystemResponse: Codable, Sendable, Equatable {
    public let slug: String?
    public let sourceURL: String
    public let extractedAt: String?
    public let confidenceTier: String?
    public let overview: BrandOverview
    public let brandIdentity: BrandIdentity
    public let colours: BrandColours
    public let typography: BrandTypography
    public let surfaces: BrandSurfaces
    public let layout: BrandLayout
    public let elevation: BrandElevation
    public let interactions: BrandInteractions
    public let structure: BrandStructure
    public let motionDesign: BrandMotionDesign
    public let navigation: BrandNavigation
    public let icons: BrandIcons
    public let pageSections: [PageSectionItem]
    public let websiteAssets: [WebsiteAssetItem]
    public let tasteCard: TasteCardSummary

    public enum CodingKeys: String, CodingKey {
        case slug
        case sourceURL = "source_url"
        case extractedAt = "extracted_at"
        case confidenceTier = "confidence_tier"
        case overview
        case brandIdentity = "brand_identity"
        case colours
        case typography
        case surfaces
        case layout
        case elevation
        case interactions
        case structure
        case motionDesign = "motion_design"
        case navigation
        case icons
        case pageSections = "page_sections"
        case websiteAssets = "website_assets"
        case tasteCard = "taste_card"
    }

    public init(
        slug: String? = nil,
        sourceURL: String,
        extractedAt: String? = nil,
        confidenceTier: String? = nil,
        overview: BrandOverview = BrandOverview(),
        brandIdentity: BrandIdentity = BrandIdentity(),
        colours: BrandColours = BrandColours(),
        typography: BrandTypography = BrandTypography(),
        surfaces: BrandSurfaces = BrandSurfaces(),
        layout: BrandLayout = BrandLayout(),
        elevation: BrandElevation = BrandElevation(),
        interactions: BrandInteractions = BrandInteractions(),
        structure: BrandStructure = BrandStructure(),
        motionDesign: BrandMotionDesign = BrandMotionDesign(),
        navigation: BrandNavigation = BrandNavigation(),
        icons: BrandIcons = BrandIcons(),
        pageSections: [PageSectionItem] = [],
        websiteAssets: [WebsiteAssetItem] = [],
        tasteCard: TasteCardSummary = TasteCardSummary()
    ) {
        self.slug = slug
        self.sourceURL = sourceURL
        self.extractedAt = extractedAt
        self.confidenceTier = confidenceTier
        self.overview = overview
        self.brandIdentity = brandIdentity
        self.colours = colours
        self.typography = typography
        self.surfaces = surfaces
        self.layout = layout
        self.elevation = elevation
        self.interactions = interactions
        self.structure = structure
        self.motionDesign = motionDesign
        self.navigation = navigation
        self.icons = icons
        self.pageSections = pageSections
        self.websiteAssets = websiteAssets
        self.tasteCard = tasteCard
    }
}

public struct BrandOverview: Codable, Sendable, Equatable {
    public let title: String
    public let summary: String
    public let aestheticMode: String
    public let vertical: String
    public let evidenceNotes: [String]

    public enum CodingKeys: String, CodingKey {
        case title
        case summary
        case aestheticMode = "aesthetic_mode"
        case vertical
        case evidenceNotes = "evidence_notes"
    }

    public init(
        title: String = "",
        summary: String = "",
        aestheticMode: String = "dark",
        vertical: String = "general",
        evidenceNotes: [String] = []
    ) {
        self.title = title
        self.summary = summary
        self.aestheticMode = aestheticMode
        self.vertical = vertical
        self.evidenceNotes = evidenceNotes
    }
}

public struct BrandIdentity: Codable, Sendable, Equatable {
    public let brandName: String
    public let voiceTone: String
    public let visualArchetype: String
    public let avoidRules: [String]

    public enum CodingKeys: String, CodingKey {
        case brandName = "brand_name"
        case voiceTone = "voice_tone"
        case visualArchetype = "visual_archetype"
        case avoidRules = "avoid_rules"
    }

    public init(
        brandName: String = "",
        voiceTone: String = "",
        visualArchetype: String = "",
        avoidRules: [String] = []
    ) {
        self.brandName = brandName
        self.voiceTone = voiceTone
        self.visualArchetype = visualArchetype
        self.avoidRules = avoidRules
    }
}

public struct BrandColorToken: Codable, Sendable, Equatable, Identifiable {
    public var id: String { "\(role)-\(hex)" }
    public let role: String
    public let hex: String
    public let evidence: String?
    public let contrastNote: String?

    public enum CodingKeys: String, CodingKey {
        case role
        case hex
        case evidence
        case contrastNote = "contrast_note"
    }

    public init(role: String, hex: String, evidence: String? = nil, contrastNote: String? = nil) {
        self.role = role
        self.hex = hex
        self.evidence = evidence
        self.contrastNote = contrastNote
    }
}

public struct BrandColours: Codable, Sendable, Equatable {
    public let tokens: [BrandColorToken]
    public let ratioRule: String

    public enum CodingKeys: String, CodingKey {
        case tokens
        case ratioRule = "ratio_rule"
    }

    public init(tokens: [BrandColorToken] = [], ratioRule: String = "") {
        self.tokens = tokens
        self.ratioRule = ratioRule
    }
}

public struct BrandTypography: Codable, Sendable, Equatable {
    public let displayFont: String
    public let bodyFont: String
    public let monoFont: String
    public let openLicenseSwap: String?
    public let scaleSteps: [String]

    public enum CodingKeys: String, CodingKey {
        case displayFont = "display_font"
        case bodyFont = "body_font"
        case monoFont = "mono_font"
        case openLicenseSwap = "open_license_swap"
        case scaleSteps = "scale_steps"
    }

    public init(
        displayFont: String = "",
        bodyFont: String = "",
        monoFont: String = "",
        openLicenseSwap: String? = nil,
        scaleSteps: [String] = []
    ) {
        self.displayFont = displayFont
        self.bodyFont = bodyFont
        self.monoFont = monoFont
        self.openLicenseSwap = openLicenseSwap
        self.scaleSteps = scaleSteps
    }
}

public struct BrandSurfaces: Codable, Sendable, Equatable {
    public let radiusScale: [String]
    public let borderStyle: String
    public let materialNotes: String

    public enum CodingKeys: String, CodingKey {
        case radiusScale = "radius_scale"
        case borderStyle = "border_style"
        case materialNotes = "material_notes"
    }

    public init(radiusScale: [String] = [], borderStyle: String = "", materialNotes: String = "") {
        self.radiusScale = radiusScale
        self.borderStyle = borderStyle
        self.materialNotes = materialNotes
    }
}

public struct BrandLayout: Codable, Sendable, Equatable {
    public let containerMaxWidth: String
    public let gridSystem: String
    public let spacingRhythm: String
    public let columnProportions: String

    public enum CodingKeys: String, CodingKey {
        case containerMaxWidth = "container_max_width"
        case gridSystem = "grid_system"
        case spacingRhythm = "spacing_rhythm"
        case columnProportions = "column_proportions"
    }

    public init(
        containerMaxWidth: String = "",
        gridSystem: String = "",
        spacingRhythm: String = "",
        columnProportions: String = ""
    ) {
        self.containerMaxWidth = containerMaxWidth
        self.gridSystem = gridSystem
        self.spacingRhythm = spacingRhythm
        self.columnProportions = columnProportions
    }
}

public struct BrandElevation: Codable, Sendable, Equatable {
    public let shadowStrategy: String
    public let layeringStack: [String]

    public enum CodingKeys: String, CodingKey {
        case shadowStrategy = "shadow_strategy"
        case layeringStack = "layering_stack"
    }

    public init(shadowStrategy: String = "", layeringStack: [String] = []) {
        self.shadowStrategy = shadowStrategy
        self.layeringStack = layeringStack
    }
}

public struct BrandInteractions: Codable, Sendable, Equatable {
    public let workingWidgets: [String]
    public let staticMedia: [String]
    public let focusStyle: String

    public enum CodingKeys: String, CodingKey {
        case workingWidgets = "working_widgets"
        case staticMedia = "static_media"
        case focusStyle = "focus_style"
    }

    public init(workingWidgets: [String] = [], staticMedia: [String] = [], focusStyle: String = "") {
        self.workingWidgets = workingWidgets
        self.staticMedia = staticMedia
        self.focusStyle = focusStyle
    }
}

public struct BrandStructure: Codable, Sendable, Equatable {
    public let landmarks: [String]
    public let headingHierarchy: [String]

    public enum CodingKeys: String, CodingKey {
        case landmarks
        case headingHierarchy = "heading_hierarchy"
    }

    public init(landmarks: [String] = [], headingHierarchy: [String] = []) {
        self.landmarks = landmarks
        self.headingHierarchy = headingHierarchy
    }
}

public struct BrandMotionDesign: Codable, Sendable, Equatable {
    public let onLoad: String
    public let hover: String
    public let press: String
    public let scrollReveal: String
    public let easingCurve: String

    public enum CodingKeys: String, CodingKey {
        case onLoad = "on_load"
        case hover
        case press
        case scrollReveal = "scroll_reveal"
        case easingCurve = "easing_curve"
    }

    public init(
        onLoad: String = "",
        hover: String = "",
        press: String = "",
        scrollReveal: String = "",
        easingCurve: String = ""
    ) {
        self.onLoad = onLoad
        self.hover = hover
        self.press = press
        self.scrollReveal = scrollReveal
        self.easingCurve = easingCurve
    }
}

public struct BrandNavigation: Codable, Sendable, Equatable {
    public let pattern: String
    public let items: [String]
    public let mobilePattern: String

    public enum CodingKeys: String, CodingKey {
        case pattern
        case items
        case mobilePattern = "mobile_pattern"
    }

    public init(pattern: String = "", items: [String] = [], mobilePattern: String = "") {
        self.pattern = pattern
        self.items = items
        self.mobilePattern = mobilePattern
    }
}

public struct BrandIcons: Codable, Sendable, Equatable {
    public let library: String
    public let strokeWeight: String
    public let sizingRule: String

    public enum CodingKeys: String, CodingKey {
        case library
        case strokeWeight = "stroke_weight"
        case sizingRule = "sizing_rule"
    }

    public init(library: String = "", strokeWeight: String = "", sizingRule: String = "") {
        self.library = library
        self.strokeWeight = strokeWeight
        self.sizingRule = sizingRule
    }
}

public struct PageSectionItem: Codable, Sendable, Equatable, Identifiable {
    public var id: String { "\(order)-\(name)" }
    public let order: Int
    public let name: String
    public let role: String
    public let notes: String

    public init(order: Int, name: String, role: String, notes: String = "") {
        self.order = order
        self.name = name
        self.role = role
        self.notes = notes
    }
}

public struct WebsiteAssetItem: Codable, Sendable, Equatable, Identifiable {
    public var id: String { "\(kind)-\(label)" }
    public let kind: String
    public let label: String
    public let url: String?
    public let dimensions: String?
    public let licenseAction: String

    public enum CodingKeys: String, CodingKey {
        case kind
        case label
        case url
        case dimensions
        case licenseAction = "license_action"
    }

    public init(
        kind: String,
        label: String,
        url: String? = nil,
        dimensions: String? = nil,
        licenseAction: String
    ) {
        self.kind = kind
        self.label = label
        self.url = url
        self.dimensions = dimensions
        self.licenseAction = licenseAction
    }
}

public struct TasteCardSummary: Codable, Sendable, Equatable {
    public let title: String
    public let groundHex: String
    public let surfaceHex: String
    public let inkHex: String
    public let accentHex: String
    public let numericRules: [String]

    public enum CodingKeys: String, CodingKey {
        case title
        case groundHex = "ground_hex"
        case surfaceHex = "surface_hex"
        case inkHex = "ink_hex"
        case accentHex = "accent_hex"
        case numericRules = "numeric_rules"
    }

    public init(
        title: String = "",
        groundHex: String = "#0B0C0F",
        surfaceHex: String = "#14171F",
        inkHex: String = "#F4F5F7",
        accentHex: String = "#3B82F6",
        numericRules: [String] = []
    ) {
        self.title = title
        self.groundHex = groundHex
        self.surfaceHex = surfaceHex
        self.inkHex = inkHex
        self.accentHex = accentHex
        self.numericRules = numericRules
    }
}

/// Comparison mode in the Taste Verifier workspace.
public enum VerificationMode: String, Codable, Sendable, CaseIterable, Identifiable {
    case clone
    case inspiredLayout = "inspired_layout"

    public var id: String { rawValue }

    public var label: String {
        switch self {
        case .clone:
            return "Clone Fidelity"
        case .inspiredLayout:
            return "Inspired Layout"
        }
    }
}

/// Single scored alignment dimension (5 dimensions per VerificationReport).
public struct VerificationDimensionScore: Codable, Sendable, Equatable, Identifiable {
    public var id: String { dimension }
    public let dimension: String
    public let alignedPercent: Int
    public let status: String
    public let referenceValue: String
    public let candidateValue: String

    public enum CodingKeys: String, CodingKey {
        case dimension
        case alignedPercent = "aligned_percent"
        case status
        case referenceValue = "reference_value"
        case candidateValue = "candidate_value"
    }

    public init(
        dimension: String,
        alignedPercent: Int,
        status: String,
        referenceValue: String,
        candidateValue: String
    ) {
        self.dimension = dimension
        self.alignedPercent = alignedPercent
        self.status = status
        self.referenceValue = referenceValue
        self.candidateValue = candidateValue
    }
}

/// Specific token or layout deviation flagged in a VerificationReport.
public struct VerificationDeviation: Codable, Sendable, Equatable, Identifiable {
    public var id: String { "\(category)-\(label)" }
    public let category: String
    public let label: String
    public let detail: String
    public let notInReference: Bool

    public enum CodingKeys: String, CodingKey {
        case category
        case label
        case detail
        case notInReference = "not_in_reference"
    }

    public init(category: String, label: String, detail: String, notInReference: Bool) {
        self.category = category
        self.label = label
        self.detail = detail
        self.notInReference = notInReference
    }
}

/// One axis of the 4-axis Visual Identity critique table.
public struct VisualIdentityAxis: Codable, Sendable, Equatable, Identifiable {
    public var id: String { axis }
    public let axis: String
    public let referenceObservation: String
    public let candidateObservation: String
    public let alignedPercent: Int
    public let verdict: String

    public enum CodingKeys: String, CodingKey {
        case axis
        case referenceObservation = "reference_observation"
        case candidateObservation = "candidate_observation"
        case alignedPercent = "aligned_percent"
        case verdict
    }

    public init(
        axis: String,
        referenceObservation: String,
        candidateObservation: String,
        alignedPercent: Int,
        verdict: String
    ) {
        self.axis = axis
        self.referenceObservation = referenceObservation
        self.candidateObservation = candidateObservation
        self.alignedPercent = alignedPercent
        self.verdict = verdict
    }
}

/// Verification report returned by `POST /api/verify`.
public struct VerificationReport: Codable, Sendable, Equatable {
    public let id: String?
    public let mode: VerificationMode
    public let referenceName: String
    public let referenceURL: String?
    public let candidateLabel: String
    public let overallAlignedPercent: Int
    public let dimensions: [VerificationDimensionScore]
    public let deviations: [VerificationDeviation]
    public let visualIdentity: [VisualIdentityAxis]
    public let fixPatchPrompt: String
    public let referencePreviewURL: String?
    public let candidatePreviewURL: String?

    public enum CodingKeys: String, CodingKey {
        case id
        case mode
        case referenceName = "reference_name"
        case referenceURL = "reference_url"
        case candidateLabel = "candidate_label"
        case overallAlignedPercent = "overall_aligned_percent"
        case dimensions
        case deviations
        case visualIdentity = "visual_identity"
        case fixPatchPrompt = "fix_patch_prompt"
        case referencePreviewURL = "reference_preview_url"
        case candidatePreviewURL = "candidate_preview_url"
    }

    public init(
        id: String? = nil,
        mode: VerificationMode,
        referenceName: String,
        referenceURL: String? = nil,
        candidateLabel: String,
        overallAlignedPercent: Int,
        dimensions: [VerificationDimensionScore],
        deviations: [VerificationDeviation] = [],
        visualIdentity: [VisualIdentityAxis],
        fixPatchPrompt: String,
        referencePreviewURL: String? = nil,
        candidatePreviewURL: String? = nil
    ) {
        self.id = id
        self.mode = mode
        self.referenceName = referenceName
        self.referenceURL = referenceURL
        self.candidateLabel = candidateLabel
        self.overallAlignedPercent = overallAlignedPercent
        self.dimensions = dimensions
        self.deviations = deviations
        self.visualIdentity = visualIdentity
        self.fixPatchPrompt = fixPatchPrompt
        self.referencePreviewURL = referencePreviewURL
        self.candidatePreviewURL = candidatePreviewURL
    }
}

/// Evolution summary response returned by `/api/generations`.
public struct GenerationsResponse: Codable, Sendable, Equatable {
    public let generations: [GenerationSummary]
    public let gateReadiness: GateReadinessStatus
    public let cliHelpers: [CliHelperCommand]

    public enum CodingKeys: String, CodingKey {
        case generations
        case gateReadiness = "gate_readiness"
        case cliHelpers = "cli_helpers"
    }

    public init(
        generations: [GenerationSummary] = [],
        gateReadiness: GateReadinessStatus = GateReadinessStatus(),
        cliHelpers: [CliHelperCommand] = []
    ) {
        self.generations = generations
        self.gateReadiness = gateReadiness
        self.cliHelpers = cliHelpers
    }
}

/// Metrics summary for a single evolution generation (e.g. `Gen-0`, `Gen-1`).
public struct GenerationSummary: Codable, Sendable, Equatable, Identifiable {
    public var id: String { genId }
    public let genId: String
    public let label: String
    public let status: String
    public let trainMean: Double
    public let holdoutMean: Double
    public let trainDelta: Double?
    public let holdoutDelta: Double?
    public let pass1Diagnostics: Int
    public let pass1DiagnosticsDelta: Int?
    public let zeroWeedPassed: Bool
    public let tokenRatio: Double?
    public let notes: String?

    public enum CodingKeys: String, CodingKey {
        case genId = "gen_id"
        case label
        case status
        case trainMean = "train_mean"
        case holdoutMean = "holdout_mean"
        case trainDelta = "train_delta"
        case holdoutDelta = "holdout_delta"
        case pass1Diagnostics = "pass1_diagnostics"
        case pass1DiagnosticsDelta = "pass1_diagnostics_delta"
        case zeroWeedPassed = "zero_weed_passed"
        case tokenRatio = "token_ratio"
        case notes
    }

    public init(
        genId: String,
        label: String,
        status: String,
        trainMean: Double,
        holdoutMean: Double,
        trainDelta: Double? = nil,
        holdoutDelta: Double? = nil,
        pass1Diagnostics: Int,
        pass1DiagnosticsDelta: Int? = nil,
        zeroWeedPassed: Bool,
        tokenRatio: Double? = nil,
        notes: String? = nil
    ) {
        self.genId = genId
        self.label = label
        self.status = status
        self.trainMean = trainMean
        self.holdoutMean = holdoutMean
        self.trainDelta = trainDelta
        self.holdoutDelta = holdoutDelta
        self.pass1Diagnostics = pass1Diagnostics
        self.pass1DiagnosticsDelta = pass1DiagnosticsDelta
        self.zeroWeedPassed = zeroWeedPassed
        self.tokenRatio = tokenRatio
        self.notes = notes
    }
}

/// Readiness checklist for Tier-1 Expert promotion gate.
public struct GateReadinessStatus: Codable, Sendable, Equatable {
    public let ready: Bool
    public let tier1ExpertsActive: Int
    public let minimumVotesRequired: Int
    public let recordedVotes: Int
    public let checks: [GateCheckItem]

    public enum CodingKeys: String, CodingKey {
        case ready
        case tier1ExpertsActive = "tier1_experts_active"
        case minimumVotesRequired = "minimum_votes_required"
        case recordedVotes = "recorded_votes"
        case checks
    }

    public init(
        ready: Bool = false,
        tier1ExpertsActive: Int = 0,
        minimumVotesRequired: Int = 20,
        recordedVotes: Int = 0,
        checks: [GateCheckItem] = []
    ) {
        self.ready = ready
        self.tier1ExpertsActive = tier1ExpertsActive
        self.minimumVotesRequired = minimumVotesRequired
        self.recordedVotes = recordedVotes
        self.checks = checks
    }
}

public struct GateCheckItem: Codable, Sendable, Equatable, Identifiable {
    public var id: String { name }
    public let name: String
    public let passed: Bool
    public let detail: String

    public init(name: String, passed: Bool, detail: String) {
        self.name = name
        self.passed = passed
        self.detail = detail
    }
}

public struct CliHelperCommand: Codable, Sendable, Equatable, Identifiable {
    public var id: String { title }
    public let title: String
    public let command: String
    public let description: String

    public init(title: String, command: String, description: String) {
        self.title = title
        self.command = command
        self.description = description
    }
}
