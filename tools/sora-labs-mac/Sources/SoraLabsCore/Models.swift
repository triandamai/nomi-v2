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
        case ok
        case service
        case version
        case uptimeSeconds = "uptime_seconds"
        case corpusCount = "corpus_count"
        case referenceCount = "reference_count"
        case voteCount = "vote_count"
        case requiresPin = "requires_pin"
        case authRequired = "auth_required"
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

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let decodedStatus = try container.decodeIfPresent(String.self, forKey: .status)
        let ok = try container.decodeIfPresent(Bool.self, forKey: .ok)
        self.status = decodedStatus ?? ((ok ?? false) ? "ok" : "offline")
        self.service = try container.decodeIfPresent(String.self, forKey: .service)
        self.version = try container.decodeIfPresent(String.self, forKey: .version)
        self.uptimeSeconds = try container.decodeIfPresent(Double.self, forKey: .uptimeSeconds)
        self.corpusCount = try container.decodeIfPresent(Int.self, forKey: .corpusCount)
        self.referenceCount = try container.decodeIfPresent(Int.self, forKey: .referenceCount)
        self.voteCount = try container.decodeIfPresent(Int.self, forKey: .voteCount)
        self.requiresPin = try container.decodeIfPresent(Bool.self, forKey: .requiresPin)
            ?? container.decodeIfPresent(Bool.self, forKey: .authRequired)
        self.generations = try container.decodeIfPresent([String].self, forKey: .generations)
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(status, forKey: .status)
        try container.encodeIfPresent(service, forKey: .service)
        try container.encodeIfPresent(version, forKey: .version)
        try container.encodeIfPresent(uptimeSeconds, forKey: .uptimeSeconds)
        try container.encodeIfPresent(corpusCount, forKey: .corpusCount)
        try container.encodeIfPresent(referenceCount, forKey: .referenceCount)
        try container.encodeIfPresent(voteCount, forKey: .voteCount)
        try container.encodeIfPresent(requiresPin, forKey: .requiresPin)
        try container.encodeIfPresent(generations, forKey: .generations)
    }
}

/// Active swipe arena deck mode.
public enum DeckMode: String, Codable, Sendable, CaseIterable, Identifiable {
    case duel
    case triage
    case golden10

    public var id: String { rawValue }

    public var title: String {
        switch self {
        case .duel:
            return "Pairwise Gen Duel"
        case .triage:
            return "Reference Triage"
        case .golden10:
            return "Golden 10 Tournament"
        }
    }

    public var plainTitle: String {
        switch self {
        case .duel:
            return "Compare A vs B"
        case .triage:
            return "Review Library"
        case .golden10:
            return "Golden 10"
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
        case pairId = "pair_id"
        case scenarioId = "scenario_id"
        case prompt
        case scenarioTitle = "scenario_title"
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

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        self.left = try container.decode(DeckCard.self, forKey: .left)
        self.right = try container.decode(DeckCard.self, forKey: .right)
        let rawId = try container.decodeIfPresent(String.self, forKey: .id)
            ?? container.decodeIfPresent(String.self, forKey: .pairId)
        self.id = rawId ?? "pair-\(left.id)-\(right.id)"
        self.scenarioId = try container.decodeIfPresent(String.self, forKey: .scenarioId)
        self.prompt = try container.decodeIfPresent(String.self, forKey: .prompt)
            ?? container.decodeIfPresent(String.self, forKey: .scenarioTitle)
        self.modality = try container.decodeIfPresent(String.self, forKey: .modality)
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(id, forKey: .id)
        try container.encodeIfPresent(scenarioId, forKey: .scenarioId)
        try container.encodeIfPresent(prompt, forKey: .prompt)
        try container.encodeIfPresent(modality, forKey: .modality)
        try container.encode(left, forKey: .left)
        try container.encode(right, forKey: .right)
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
        case label
        case subtitle
        case slug
        case scenarioId = "scenario_id"
        case generationId = "generation_id"
        case generation
        case vertical
        case modality
        case tier
        case imageURL = "image_url"
        case previewImageURL = "preview_image_url"
        case heroImageURL = "hero_image_url"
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
        self.title = try container.decodeIfPresent(String.self, forKey: .title)
            ?? container.decodeIfPresent(String.self, forKey: .label)
            ?? id
        self.subtitle = try container.decodeIfPresent(String.self, forKey: .subtitle)
        self.slug = try container.decodeIfPresent(String.self, forKey: .slug)
        self.scenarioId = try container.decodeIfPresent(String.self, forKey: .scenarioId)
        self.generationId = try container.decodeIfPresent(String.self, forKey: .generationId)
            ?? container.decodeIfPresent(String.self, forKey: .generation)
        self.vertical = try container.decodeIfPresent(String.self, forKey: .vertical)
        self.modality = try container.decodeIfPresent(String.self, forKey: .modality)
        self.tier = try container.decodeIfPresent(String.self, forKey: .tier)
        self.imageURL = try container.decodeIfPresent(String.self, forKey: .imageURL)
            ?? container.decodeIfPresent(String.self, forKey: .previewImageURL)
            ?? container.decodeIfPresent(String.self, forKey: .heroImageURL)
        self.imageBase64 = try container.decodeIfPresent(String.self, forKey: .imageBase64)
        self.prompt = try container.decodeIfPresent(String.self, forKey: .prompt)
        self.groundHex = try container.decodeIfPresent(String.self, forKey: .groundHex)
        self.accentHex = try container.decodeIfPresent(String.self, forKey: .accentHex)
        self.mode = try container.decodeIfPresent(String.self, forKey: .mode)
        self.tags = try container.decodeIfPresent([String].self, forKey: .tags) ?? []
        self.diagnosticsCount = try container.decodeIfPresent(Int.self, forKey: .diagnosticsCount)
        self.adherenceScore = try container.decodeIfPresent(Double.self, forKey: .adherenceScore)
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(id, forKey: .id)
        try container.encode(title, forKey: .title)
        try container.encodeIfPresent(subtitle, forKey: .subtitle)
        try container.encodeIfPresent(slug, forKey: .slug)
        try container.encodeIfPresent(scenarioId, forKey: .scenarioId)
        try container.encodeIfPresent(generationId, forKey: .generationId)
        try container.encodeIfPresent(vertical, forKey: .vertical)
        try container.encodeIfPresent(modality, forKey: .modality)
        try container.encodeIfPresent(tier, forKey: .tier)
        try container.encodeIfPresent(imageURL, forKey: .imageURL)
        try container.encodeIfPresent(imageBase64, forKey: .imageBase64)
        try container.encodeIfPresent(prompt, forKey: .prompt)
        try container.encodeIfPresent(groundHex, forKey: .groundHex)
        try container.encodeIfPresent(accentHex, forKey: .accentHex)
        try container.encodeIfPresent(mode, forKey: .mode)
        try container.encode(tags, forKey: .tags)
        try container.encodeIfPresent(diagnosticsCount, forKey: .diagnosticsCount)
        try container.encodeIfPresent(adherenceScore, forKey: .adherenceScore)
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

    public var plainLabel: String {
        switch self {
        case .typographyScale:
            return "Type scale"
        case .spacingRhythm:
            return "Spacing"
        case .colorSlop:
            return "Colors"
        case .contrast:
            return "Contrast"
        case .layoutOverflow:
            return "Overflow"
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
    public let subjectType: String?
    public let leftId: String?
    public let rightId: String?
    public let scenarioId: String?
    public let verdict: String?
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
        case subjectType = "subject_type"
        case leftId = "left_id"
        case rightId = "right_id"
        case scenarioId = "scenario_id"
        case verdict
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
        subjectType: String? = nil,
        leftId: String? = nil,
        rightId: String? = nil,
        scenarioId: String? = nil,
        verdict: String? = nil,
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
        self.subjectType = subjectType
        self.leftId = leftId
        self.rightId = rightId
        self.scenarioId = scenarioId
        self.verdict = verdict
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

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        self.id = try container.decode(String.self, forKey: .id)
        self.name = try container.decodeIfPresent(String.self, forKey: .name) ?? id
        self.vertical = try container.decodeIfPresent(String.self, forKey: .vertical)
        self.tier = try container.decodeIfPresent(String.self, forKey: .tier) ?? "good"
        self.mu = try container.decodeIfPresent(Double.self, forKey: .mu) ?? 1500
        self.phi = try container.decodeIfPresent(Double.self, forKey: .phi) ?? 350
        self.sigma = try container.decodeIfPresent(Double.self, forKey: .sigma)
        self.wins = try container.decodeIfPresent(Int.self, forKey: .wins) ?? 0
        self.losses = try container.decodeIfPresent(Int.self, forKey: .losses) ?? 0
        self.ties = try container.decodeIfPresent(Int.self, forKey: .ties)
        self.matches = try container.decodeIfPresent(Int.self, forKey: .matches)
        self.winRate = try container.decodeIfPresent(Double.self, forKey: .winRate) ?? 0
        self.superLikes = try container.decodeIfPresent(Int.self, forKey: .superLikes)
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
        case expertWinner = "expert_winner"
        case llmWinner = "llm_winner"
        case scenarioId = "scenario_id"
        case expertSplit = "expert_split"
        case entropy
        case topReasons = "top_reasons"
        case reasonTags = "reason_tags"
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
        let decodedItemA = try container.decodeIfPresent(String.self, forKey: .itemA)
            ?? container.decodeIfPresent(String.self, forKey: .expertWinner)
            ?? "Candidate A"
        let decodedItemB = try container.decodeIfPresent(String.self, forKey: .itemB)
            ?? container.decodeIfPresent(String.self, forKey: .llmWinner)
            ?? "Candidate B"
        let scenario = try container.decodeIfPresent(String.self, forKey: .scenarioId)
        self.id = try container.decodeIfPresent(String.self, forKey: .id)
            ?? "\(scenario ?? "pair")-\(decodedItemA)-\(decodedItemB)"
        self.itemA = decodedItemA
        self.itemB = decodedItemB
        self.scenarioId = scenario
        self.expertSplit = try container.decodeIfPresent(String.self, forKey: .expertSplit) ?? "Split"
        self.entropy = try container.decodeIfPresent(Double.self, forKey: .entropy)
        self.topReasons = try container.decodeIfPresent([String].self, forKey: .topReasons)
            ?? container.decodeIfPresent([String].self, forKey: .reasonTags)
            ?? []
        self.summary = try container.decodeIfPresent(String.self, forKey: .summary)
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(id, forKey: .id)
        try container.encode(itemA, forKey: .itemA)
        try container.encode(itemB, forKey: .itemB)
        try container.encodeIfPresent(scenarioId, forKey: .scenarioId)
        try container.encode(expertSplit, forKey: .expertSplit)
        try container.encodeIfPresent(entropy, forKey: .entropy)
        try container.encode(topReasons, forKey: .topReasons)
        try container.encodeIfPresent(summary, forKey: .summary)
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
        case hint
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

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        self.tag = try container.decode(String.self, forKey: .tag)
        self.count = try container.decodeIfPresent(Int.self, forKey: .count) ?? 0
        self.share = try container.decodeIfPresent(Double.self, forKey: .share) ?? 0.0
        self.targetGene = try container.decodeIfPresent(String.self, forKey: .targetGene)
        self.recommendation = try container.decodeIfPresent(String.self, forKey: .recommendation)
            ?? container.decodeIfPresent(String.self, forKey: .hint)
            ?? ""
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(tag, forKey: .tag)
        try container.encode(count, forKey: .count)
        try container.encode(share, forKey: .share)
        try container.encodeIfPresent(targetGene, forKey: .targetGene)
        try container.encode(recommendation, forKey: .recommendation)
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
        case title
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
        case url
        case previewImageURL = "preview_image_url"
        case heroImageURL = "hero_image_url"
        case imageURL = "image_url"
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
        self.name = try container.decodeIfPresent(String.self, forKey: .name)
            ?? container.decodeIfPresent(String.self, forKey: .title)
            ?? slug
        self.vertical = try container.decodeIfPresent(String.self, forKey: .vertical) ?? "general"
        self.mode = try container.decodeIfPresent(String.self, forKey: .mode) ?? "dark"
        self.tier = try container.decodeIfPresent(String.self, forKey: .tier) ?? "related"
        self.confidence = try container.decodeIfPresent(Double.self, forKey: .confidence)
        self.groundHex = try container.decodeIfPresent(String.self, forKey: .groundHex) ?? "#080A0C"
        self.surfaceHex = try container.decodeIfPresent(String.self, forKey: .surfaceHex)
        self.accentHex = try container.decodeIfPresent(String.self, forKey: .accentHex) ?? "#3FCF95"
        self.inkHex = try container.decodeIfPresent(String.self, forKey: .inkHex)
        self.displayFont = try container.decodeIfPresent(String.self, forKey: .displayFont)
        self.bodyFont = try container.decodeIfPresent(String.self, forKey: .bodyFont)
        self.bestFor = try container.decodeIfPresent(String.self, forKey: .bestFor)
        self.sourceURL = try container.decodeIfPresent(String.self, forKey: .sourceURL)
            ?? container.decodeIfPresent(String.self, forKey: .url)
        self.previewImageURL = try container.decodeIfPresent(String.self, forKey: .previewImageURL)
            ?? container.decodeIfPresent(String.self, forKey: .heroImageURL)
            ?? container.decodeIfPresent(String.self, forKey: .imageURL)
        self.tags = try container.decodeIfPresent([String].self, forKey: .tags) ?? []
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(slug, forKey: .slug)
        try container.encode(name, forKey: .name)
        try container.encode(vertical, forKey: .vertical)
        try container.encode(mode, forKey: .mode)
        try container.encode(tier, forKey: .tier)
        try container.encodeIfPresent(confidence, forKey: .confidence)
        try container.encode(groundHex, forKey: .groundHex)
        try container.encodeIfPresent(surfaceHex, forKey: .surfaceHex)
        try container.encode(accentHex, forKey: .accentHex)
        try container.encodeIfPresent(inkHex, forKey: .inkHex)
        try container.encodeIfPresent(displayFont, forKey: .displayFont)
        try container.encodeIfPresent(bodyFont, forKey: .bodyFont)
        try container.encodeIfPresent(bestFor, forKey: .bestFor)
        try container.encodeIfPresent(sourceURL, forKey: .sourceURL)
        try container.encodeIfPresent(previewImageURL, forKey: .previewImageURL)
        try container.encode(tags, forKey: .tags)
    }
}

/// Complete brand extraction response powering the 15-section Extractor inspector (v1 + v2).
public struct BrandSystemResponse: Codable, Sendable, Equatable {
    public let slug: String?
    public let sourceURL: String
    public let extractedAt: String?
    public let confidenceTier: String?
    public let heroImageURL: String?
    public let brandName: String?
    public let rawFontStack: String?
    public let contemporaryAesthetic: Bool?
    public let dataDisplay: [BrandDataDisplayItem]
    public let colourFamilies: [BrandColourFamily]
    public let gradientCards: [BrandGradientCard]
    public let shadowCards: [BrandShadowCard]
    public let buttonVariants: [BrandButtonVariant]
    public let announcementBar: BrandAnnouncementBar?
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
        case heroImageURL = "hero_image_url"
        case brandName = "brand_name"
        case rawFontStack = "raw_font_stack"
        case contemporaryAesthetic = "contemporary_aesthetic"
        case dataDisplay = "data_display"
        case colourFamilies = "colour_families"
        case gradientCards = "gradient_cards"
        case shadowCards = "shadow_cards"
        case buttonVariants = "button_variants"
        case announcementBar = "announcement_bar"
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

    private enum EnvelopeKeys: String, CodingKey {
        case slug
        case metadata
        case normalizedBrandSystem = "normalized_brand_system"
        case brandSystem = "brand_system"
        case images
    }

    private struct MetadataSnippet: Decodable {
        let slug: String?
        let name: String?
        let brandName: String?
        let title: String?
        let url: String?
        let sourceURL: String?
        let tier: String?
        let mode: String?
        let vertical: String?
        let groundHex: String?
        let surfaceHex: String?
        let inkHex: String?
        let accentHex: String?
        let previewImageURL: String?

        enum CodingKeys: String, CodingKey {
            case slug, name, title, url, tier, mode, vertical
            case brandName = "brand_name"
            case sourceURL = "source_url"
            case groundHex = "ground_hex"
            case surfaceHex = "surface_hex"
            case inkHex = "ink_hex"
            case accentHex = "accent_hex"
            case previewImageURL = "preview_image_url"
        }
    }

    private struct FlatBrandPayload: Decodable {
        let slug: String?
        let sourceURL: String?
        let extractedAt: String?
        let confidenceTier: String?
        let heroImageURL: String?
        let brandName: String?
        let rawFontStack: String?
        let contemporaryAesthetic: Bool?
        let dataDisplay: [BrandDataDisplayItem]?
        let colourFamilies: [BrandColourFamily]?
        let gradientCards: [BrandGradientCard]?
        let shadowCards: [BrandShadowCard]?
        let buttonVariants: [BrandButtonVariant]?
        let announcementBar: BrandAnnouncementBar?
        let overview: BrandOverview?
        let brandIdentity: BrandIdentity?
        let colours: BrandColours?
        let typography: BrandTypography?
        let surfaces: BrandSurfaces?
        let layout: BrandLayout?
        let elevation: BrandElevation?
        let interactions: BrandInteractions?
        let structure: BrandStructure?
        let motionDesign: BrandMotionDesign?
        let navigation: BrandNavigation?
        let icons: BrandIcons?
        let pageSections: [PageSectionItem]?
        let websiteAssets: [WebsiteAssetItem]?
        let tasteCard: TasteCardSummary?

        enum CodingKeys: String, CodingKey {
            case slug
            case sourceURL = "source_url"
            case extractedAt = "extracted_at"
            case confidenceTier = "confidence_tier"
            case heroImageURL = "hero_image_url"
            case brandName = "brand_name"
            case rawFontStack = "raw_font_stack"
            case contemporaryAesthetic = "contemporary_aesthetic"
            case dataDisplay = "data_display"
            case colourFamilies = "colour_families"
            case gradientCards = "gradient_cards"
            case shadowCards = "shadow_cards"
            case buttonVariants = "button_variants"
            case announcementBar = "announcement_bar"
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

        init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: CodingKeys.self)
            self.slug = try? c.decodeIfPresent(String.self, forKey: .slug)
            self.sourceURL = try? c.decodeIfPresent(String.self, forKey: .sourceURL)
            self.extractedAt = try? c.decodeIfPresent(String.self, forKey: .extractedAt)
            self.confidenceTier = try? c.decodeIfPresent(String.self, forKey: .confidenceTier)
            self.heroImageURL = try? c.decodeIfPresent(String.self, forKey: .heroImageURL)
            self.brandName = try? c.decodeIfPresent(String.self, forKey: .brandName)
            self.rawFontStack = try? c.decodeIfPresent(String.self, forKey: .rawFontStack)
            self.contemporaryAesthetic = try? c.decodeIfPresent(Bool.self, forKey: .contemporaryAesthetic)
            self.dataDisplay = try? c.decodeIfPresent([BrandDataDisplayItem].self, forKey: .dataDisplay)
            self.colourFamilies = try? c.decodeIfPresent([BrandColourFamily].self, forKey: .colourFamilies)
            self.gradientCards = try? c.decodeIfPresent([BrandGradientCard].self, forKey: .gradientCards)
            self.shadowCards = try? c.decodeIfPresent([BrandShadowCard].self, forKey: .shadowCards)
            self.buttonVariants = try? c.decodeIfPresent([BrandButtonVariant].self, forKey: .buttonVariants)
            self.announcementBar = try? c.decodeIfPresent(BrandAnnouncementBar.self, forKey: .announcementBar)
            self.overview = try? c.decodeIfPresent(BrandOverview.self, forKey: .overview)
            self.brandIdentity = try? c.decodeIfPresent(BrandIdentity.self, forKey: .brandIdentity)
            self.colours = try? c.decodeIfPresent(BrandColours.self, forKey: .colours)
            self.typography = try? c.decodeIfPresent(BrandTypography.self, forKey: .typography)
            self.surfaces = try? c.decodeIfPresent(BrandSurfaces.self, forKey: .surfaces)
            self.layout = try? c.decodeIfPresent(BrandLayout.self, forKey: .layout)
            self.elevation = try? c.decodeIfPresent(BrandElevation.self, forKey: .elevation)
            self.interactions = try? c.decodeIfPresent(BrandInteractions.self, forKey: .interactions)
            self.structure = try? c.decodeIfPresent(BrandStructure.self, forKey: .structure)
            self.motionDesign = try? c.decodeIfPresent(BrandMotionDesign.self, forKey: .motionDesign)
            self.navigation = try? c.decodeIfPresent(BrandNavigation.self, forKey: .navigation)
            self.icons = try? c.decodeIfPresent(BrandIcons.self, forKey: .icons)
            self.pageSections = try? c.decodeIfPresent([PageSectionItem].self, forKey: .pageSections)
            self.websiteAssets = try? c.decodeIfPresent([WebsiteAssetItem].self, forKey: .websiteAssets)
            self.tasteCard = try? c.decodeIfPresent(TasteCardSummary.self, forKey: .tasteCard)
        }
    }

    public init(
        slug: String? = nil,
        sourceURL: String,
        extractedAt: String? = nil,
        confidenceTier: String? = nil,
        heroImageURL: String? = nil,
        brandName: String? = nil,
        rawFontStack: String? = nil,
        contemporaryAesthetic: Bool? = nil,
        dataDisplay: [BrandDataDisplayItem] = [],
        colourFamilies: [BrandColourFamily] = [],
        gradientCards: [BrandGradientCard] = [],
        shadowCards: [BrandShadowCard] = [],
        buttonVariants: [BrandButtonVariant] = [],
        announcementBar: BrandAnnouncementBar? = nil,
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
        self.heroImageURL = heroImageURL
        self.brandName = brandName
        self.rawFontStack = rawFontStack
        self.contemporaryAesthetic = contemporaryAesthetic
        self.dataDisplay = dataDisplay
        self.colourFamilies = colourFamilies
        self.gradientCards = gradientCards
        self.shadowCards = shadowCards
        self.buttonVariants = buttonVariants
        self.announcementBar = announcementBar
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

    public init(from decoder: Decoder) throws {
        let env = try decoder.container(keyedBy: EnvelopeKeys.self)
        let normalized = try? env.decodeIfPresent(FlatBrandPayload.self, forKey: .normalizedBrandSystem)
        let raw = try? env.decodeIfPresent(FlatBrandPayload.self, forKey: .brandSystem)
        let meta = try? env.decodeIfPresent(MetadataSnippet.self, forKey: .metadata)
        let images = (try? env.decodeIfPresent([String].self, forKey: .images)) ?? []

        let hasEnvelope = normalized != nil || raw != nil || meta != nil
        let sourcePayload: FlatBrandPayload?
        if hasEnvelope {
            sourcePayload = normalized ?? raw
        } else {
            sourcePayload = try FlatBrandPayload(from: decoder)
        }

        let resolvedSlug = sourcePayload?.slug
            ?? (try? env.decodeIfPresent(String.self, forKey: .slug))
            ?? meta?.slug
        let resolvedSourceURL = sourcePayload?.sourceURL
            ?? raw?.sourceURL
            ?? meta?.sourceURL
            ?? meta?.url
            ?? ""
        let resolvedHero = sourcePayload?.heroImageURL
            ?? meta?.previewImageURL
            ?? images.first
        let fallbackTitle = meta?.brandName ?? meta?.name ?? meta?.title ?? resolvedSlug ?? ""
        let resolvedOverview = sourcePayload?.overview ?? BrandOverview(
            title: fallbackTitle,
            aestheticMode: meta?.mode ?? "dark",
            vertical: meta?.vertical ?? "general"
        )
        let resolvedTasteCard = sourcePayload?.tasteCard ?? TasteCardSummary(
            title: fallbackTitle,
            groundHex: meta?.groundHex ?? "#080A0C",
            surfaceHex: meta?.surfaceHex ?? "#131519",
            inkHex: meta?.inkHex ?? "#EEF0F3",
            accentHex: meta?.accentHex ?? "#3FCF95"
        )

        self.slug = resolvedSlug
        self.sourceURL = resolvedSourceURL
        self.extractedAt = sourcePayload?.extractedAt ?? raw?.extractedAt
        self.confidenceTier = sourcePayload?.confidenceTier ?? meta?.tier
        self.heroImageURL = resolvedHero
        self.brandName = sourcePayload?.brandName
            ?? raw?.brandName
            ?? meta?.brandName
            ?? (sourcePayload?.brandIdentity?.brandName.isEmpty == false ? sourcePayload?.brandIdentity?.brandName : nil)
            ?? (raw?.brandIdentity?.brandName.isEmpty == false ? raw?.brandIdentity?.brandName : nil)
        self.rawFontStack = sourcePayload?.rawFontStack ?? raw?.rawFontStack
        self.contemporaryAesthetic = sourcePayload?.contemporaryAesthetic ?? raw?.contemporaryAesthetic
        self.dataDisplay = sourcePayload?.dataDisplay ?? raw?.dataDisplay ?? []
        self.colourFamilies = sourcePayload?.colourFamilies ?? raw?.colourFamilies ?? []
        self.gradientCards = sourcePayload?.gradientCards ?? raw?.gradientCards ?? []
        self.shadowCards = sourcePayload?.shadowCards ?? raw?.shadowCards ?? []
        self.buttonVariants = sourcePayload?.buttonVariants ?? raw?.buttonVariants ?? []
        self.announcementBar = sourcePayload?.announcementBar ?? raw?.announcementBar
        self.overview = resolvedOverview
        self.brandIdentity = sourcePayload?.brandIdentity ?? BrandIdentity()
        self.colours = sourcePayload?.colours ?? BrandColours()
        self.typography = sourcePayload?.typography ?? BrandTypography()
        self.surfaces = sourcePayload?.surfaces ?? BrandSurfaces()
        self.layout = sourcePayload?.layout ?? BrandLayout()
        self.elevation = sourcePayload?.elevation ?? BrandElevation()
        self.interactions = sourcePayload?.interactions ?? BrandInteractions()
        self.structure = sourcePayload?.structure ?? BrandStructure()
        self.motionDesign = sourcePayload?.motionDesign ?? BrandMotionDesign()
        self.navigation = sourcePayload?.navigation ?? BrandNavigation()
        self.icons = sourcePayload?.icons ?? BrandIcons()
        self.pageSections = sourcePayload?.pageSections ?? []
        self.websiteAssets = sourcePayload?.websiteAssets ?? []
        self.tasteCard = resolvedTasteCard
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encodeIfPresent(slug, forKey: .slug)
        try container.encode(sourceURL, forKey: .sourceURL)
        try container.encodeIfPresent(extractedAt, forKey: .extractedAt)
        try container.encodeIfPresent(confidenceTier, forKey: .confidenceTier)
        try container.encodeIfPresent(heroImageURL, forKey: .heroImageURL)
        try container.encodeIfPresent(brandName, forKey: .brandName)
        try container.encodeIfPresent(rawFontStack, forKey: .rawFontStack)
        try container.encodeIfPresent(contemporaryAesthetic, forKey: .contemporaryAesthetic)
        if !dataDisplay.isEmpty { try container.encode(dataDisplay, forKey: .dataDisplay) }
        if !colourFamilies.isEmpty { try container.encode(colourFamilies, forKey: .colourFamilies) }
        if !gradientCards.isEmpty { try container.encode(gradientCards, forKey: .gradientCards) }
        if !shadowCards.isEmpty { try container.encode(shadowCards, forKey: .shadowCards) }
        if !buttonVariants.isEmpty { try container.encode(buttonVariants, forKey: .buttonVariants) }
        try container.encodeIfPresent(announcementBar, forKey: .announcementBar)
        try container.encode(overview, forKey: .overview)
        try container.encode(brandIdentity, forKey: .brandIdentity)
        try container.encode(colours, forKey: .colours)
        try container.encode(typography, forKey: .typography)
        try container.encode(surfaces, forKey: .surfaces)
        try container.encode(layout, forKey: .layout)
        try container.encode(elevation, forKey: .elevation)
        try container.encode(interactions, forKey: .interactions)
        try container.encode(structure, forKey: .structure)
        try container.encode(motionDesign, forKey: .motionDesign)
        try container.encode(navigation, forKey: .navigation)
        try container.encode(icons, forKey: .icons)
        try container.encode(pageSections, forKey: .pageSections)
        try container.encode(websiteAssets, forKey: .websiteAssets)
        try container.encode(tasteCard, forKey: .tasteCard)
    }
}

/// Optional v2 Data Display tile pattern card.
public struct BrandDataDisplayItem: Codable, Sendable, Equatable, Identifiable {
    public var id: String { name }
    public let name: String
    public let description: String
    public let usageTags: [String]

    public enum CodingKeys: String, CodingKey {
        case name
        case title
        case description
        case notes
        case usageTags = "usage_tags"
        case tags
    }

    public init(name: String, description: String = "", usageTags: [String] = []) {
        self.name = name
        self.description = description
        self.usageTags = usageTags
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.name = (try? c.decodeIfPresent(String.self, forKey: .name))
            ?? (try? c.decodeIfPresent(String.self, forKey: .title))
            ?? "Pattern"
        self.description = (try? c.decodeIfPresent(String.self, forKey: .description))
            ?? (try? c.decodeIfPresent(String.self, forKey: .notes))
            ?? ""
        self.usageTags = (try? c.decodeIfPresent([String].self, forKey: .usageTags))
            ?? (try? c.decodeIfPresent([String].self, forKey: .tags))
            ?? []
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(name, forKey: .name)
        try c.encode(description, forKey: .description)
        try c.encode(usageTags, forKey: .usageTags)
    }
}

/// Optional v2 colour family swatch card with sub-shades and CSS variable aliases.
public struct BrandColourFamily: Codable, Sendable, Equatable, Identifiable {
    public var id: String { "\(name)-\(hex)" }
    public let name: String
    public let category: String
    public let hex: String
    public let usage: String
    public let shades: [String]
    public let cssVars: [String]

    public enum CodingKeys: String, CodingKey {
        case name
        case role
        case category
        case hex
        case usage
        case shades
        case cssVars = "css_vars"
    }

    public init(
        name: String,
        category: String = "baseline",
        hex: String,
        usage: String = "",
        shades: [String] = [],
        cssVars: [String] = []
    ) {
        self.name = name
        self.category = category
        self.hex = hex
        self.usage = usage
        self.shades = shades
        self.cssVars = cssVars
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.name = (try? c.decodeIfPresent(String.self, forKey: .name))
            ?? (try? c.decodeIfPresent(String.self, forKey: .role))
            ?? "Colour"
        self.category = (try? c.decodeIfPresent(String.self, forKey: .category)) ?? "baseline"
        self.hex = (try? c.decodeIfPresent(String.self, forKey: .hex)) ?? ""
        self.usage = (try? c.decodeIfPresent(String.self, forKey: .usage)) ?? ""
        self.shades = (try? c.decodeIfPresent([String].self, forKey: .shades)) ?? []
        self.cssVars = (try? c.decodeIfPresent([String].self, forKey: .cssVars)) ?? []
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(name, forKey: .name)
        try c.encode(category, forKey: .category)
        try c.encode(hex, forKey: .hex)
        try c.encode(usage, forKey: .usage)
        try c.encode(shades, forKey: .shades)
        try c.encode(cssVars, forKey: .cssVars)
    }
}

/// Optional v2 CSS gradient surface card.
public struct BrandGradientCard: Codable, Sendable, Equatable, Identifiable {
    public var id: String { "\(name)-\(css)" }
    public let name: String
    public let css: String
    public let usageTags: [String]

    public enum CodingKeys: String, CodingKey {
        case name
        case css
        case value
        case usageTags = "usage_tags"
    }

    public init(name: String, css: String, usageTags: [String] = []) {
        self.name = name
        self.css = css
        self.usageTags = usageTags
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.name = (try? c.decodeIfPresent(String.self, forKey: .name)) ?? "Gradient"
        self.css = (try? c.decodeIfPresent(String.self, forKey: .css))
            ?? (try? c.decodeIfPresent(String.self, forKey: .value))
            ?? ""
        self.usageTags = (try? c.decodeIfPresent([String].self, forKey: .usageTags)) ?? []
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(name, forKey: .name)
        try c.encode(css, forKey: .css)
        try c.encode(usageTags, forKey: .usageTags)
    }
}

/// Optional v2 box-shadow elevation card.
public struct BrandShadowCard: Codable, Sendable, Equatable, Identifiable {
    public var id: String { "\(name)-\(css)" }
    public let name: String
    public let kind: String
    public let css: String
    public let usageTags: [String]

    public enum CodingKeys: String, CodingKey {
        case name
        case kind
        case css
        case value
        case usageTags = "usage_tags"
    }

    public init(name: String, kind: String = "shadow", css: String, usageTags: [String] = []) {
        self.name = name
        self.kind = kind
        self.css = css
        self.usageTags = usageTags
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.name = (try? c.decodeIfPresent(String.self, forKey: .name)) ?? "Shadow"
        self.kind = (try? c.decodeIfPresent(String.self, forKey: .kind)) ?? "shadow"
        self.css = (try? c.decodeIfPresent(String.self, forKey: .css))
            ?? (try? c.decodeIfPresent(String.self, forKey: .value))
            ?? ""
        self.usageTags = (try? c.decodeIfPresent([String].self, forKey: .usageTags)) ?? []
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(name, forKey: .name)
        try c.encode(kind, forKey: .kind)
        try c.encode(css, forKey: .css)
        try c.encode(usageTags, forKey: .usageTags)
    }
}

/// Optional v2 button interaction variant card.
public struct BrandButtonVariant: Codable, Sendable, Equatable, Identifiable {
    public var id: String { name }
    public let name: String
    public let radius: String?
    public let description: String?
    public let sizes: String?

    public enum CodingKeys: String, CodingKey {
        case name
        case label
        case radius
        case description
        case sizes
    }

    public init(name: String, radius: String? = nil, description: String? = nil, sizes: String? = nil) {
        self.name = name
        self.radius = radius
        self.description = description
        self.sizes = sizes
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.name = (try? c.decodeIfPresent(String.self, forKey: .name))
            ?? (try? c.decodeIfPresent(String.self, forKey: .label))
            ?? "Button"
        self.radius = try? c.decodeIfPresent(String.self, forKey: .radius)
        self.description = try? c.decodeIfPresent(String.self, forKey: .description)
        if let strSize = try? c.decodeIfPresent(String.self, forKey: .sizes) {
            self.sizes = strSize
        } else if let listSize = try? c.decodeIfPresent([String].self, forKey: .sizes) {
            self.sizes = listSize.joined(separator: " · ")
        } else {
            self.sizes = nil
        }
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(name, forKey: .name)
        try c.encodeIfPresent(radius, forKey: .radius)
        try c.encodeIfPresent(description, forKey: .description)
        try c.encodeIfPresent(sizes, forKey: .sizes)
    }
}

/// Optional v2 navigation announcement bar metadata.
public struct BrandAnnouncementBar: Codable, Sendable, Equatable {
    public let text: String?
    public let background: String?
    public let color: String?

    public enum CodingKeys: String, CodingKey {
        case text
        case sample
        case background
        case bg
        case color
    }

    public init(text: String? = nil, background: String? = nil, color: String? = nil) {
        self.text = text
        self.background = background
        self.color = color
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.text = (try? c.decodeIfPresent(String.self, forKey: .text))
            ?? (try? c.decodeIfPresent(String.self, forKey: .sample))
        self.background = (try? c.decodeIfPresent(String.self, forKey: .background))
            ?? (try? c.decodeIfPresent(String.self, forKey: .bg))
        self.color = try? c.decodeIfPresent(String.self, forKey: .color)
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encodeIfPresent(text, forKey: .text)
        try c.encodeIfPresent(background, forKey: .background)
        try c.encodeIfPresent(color, forKey: .color)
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.title = try c.decodeIfPresent(String.self, forKey: .title) ?? ""
        self.summary = try c.decodeIfPresent(String.self, forKey: .summary) ?? ""
        self.aestheticMode = try c.decodeIfPresent(String.self, forKey: .aestheticMode) ?? "dark"
        self.vertical = try c.decodeIfPresent(String.self, forKey: .vertical) ?? "general"
        self.evidenceNotes = try c.decodeIfPresent([String].self, forKey: .evidenceNotes) ?? []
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.brandName = try c.decodeIfPresent(String.self, forKey: .brandName) ?? ""
        self.voiceTone = try c.decodeIfPresent(String.self, forKey: .voiceTone) ?? ""
        self.visualArchetype = try c.decodeIfPresent(String.self, forKey: .visualArchetype) ?? ""
        self.avoidRules = try c.decodeIfPresent([String].self, forKey: .avoidRules) ?? []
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.tokens = try c.decodeIfPresent([BrandColorToken].self, forKey: .tokens) ?? []
        self.ratioRule = try c.decodeIfPresent(String.self, forKey: .ratioRule) ?? ""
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.displayFont = try c.decodeIfPresent(String.self, forKey: .displayFont) ?? ""
        self.bodyFont = try c.decodeIfPresent(String.self, forKey: .bodyFont) ?? ""
        self.monoFont = try c.decodeIfPresent(String.self, forKey: .monoFont) ?? ""
        self.openLicenseSwap = try c.decodeIfPresent(String.self, forKey: .openLicenseSwap)
        self.scaleSteps = try c.decodeIfPresent([String].self, forKey: .scaleSteps) ?? []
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.radiusScale = try c.decodeIfPresent([String].self, forKey: .radiusScale) ?? []
        self.borderStyle = try c.decodeIfPresent(String.self, forKey: .borderStyle) ?? ""
        self.materialNotes = try c.decodeIfPresent(String.self, forKey: .materialNotes) ?? ""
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.containerMaxWidth = try c.decodeIfPresent(String.self, forKey: .containerMaxWidth) ?? ""
        self.gridSystem = try c.decodeIfPresent(String.self, forKey: .gridSystem) ?? ""
        self.spacingRhythm = try c.decodeIfPresent(String.self, forKey: .spacingRhythm) ?? ""
        self.columnProportions = try c.decodeIfPresent(String.self, forKey: .columnProportions) ?? ""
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.shadowStrategy = try c.decodeIfPresent(String.self, forKey: .shadowStrategy) ?? ""
        self.layeringStack = try c.decodeIfPresent([String].self, forKey: .layeringStack) ?? []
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.workingWidgets = try c.decodeIfPresent([String].self, forKey: .workingWidgets) ?? []
        self.staticMedia = try c.decodeIfPresent([String].self, forKey: .staticMedia) ?? []
        self.focusStyle = try c.decodeIfPresent(String.self, forKey: .focusStyle) ?? ""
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.landmarks = try c.decodeIfPresent([String].self, forKey: .landmarks) ?? []
        self.headingHierarchy = try c.decodeIfPresent([String].self, forKey: .headingHierarchy) ?? []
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.onLoad = try c.decodeIfPresent(String.self, forKey: .onLoad) ?? ""
        self.hover = try c.decodeIfPresent(String.self, forKey: .hover) ?? ""
        self.press = try c.decodeIfPresent(String.self, forKey: .press) ?? ""
        self.scrollReveal = try c.decodeIfPresent(String.self, forKey: .scrollReveal) ?? ""
        self.easingCurve = try c.decodeIfPresent(String.self, forKey: .easingCurve) ?? ""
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.pattern = try c.decodeIfPresent(String.self, forKey: .pattern) ?? ""
        self.items = try c.decodeIfPresent([String].self, forKey: .items) ?? []
        self.mobilePattern = try c.decodeIfPresent(String.self, forKey: .mobilePattern) ?? ""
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.library = try c.decodeIfPresent(String.self, forKey: .library) ?? ""
        self.strokeWeight = try c.decodeIfPresent(String.self, forKey: .strokeWeight) ?? ""
        self.sizingRule = try c.decodeIfPresent(String.self, forKey: .sizingRule) ?? ""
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
        groundHex: String = "#080A0C",
        surfaceHex: String = "#131519",
        inkHex: String = "#EEF0F3",
        accentHex: String = "#3FCF95",
        numericRules: [String] = []
    ) {
        self.title = title
        self.groundHex = groundHex
        self.surfaceHex = surfaceHex
        self.inkHex = inkHex
        self.accentHex = accentHex
        self.numericRules = numericRules
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.title = try c.decodeIfPresent(String.self, forKey: .title) ?? ""
        self.groundHex = try c.decodeIfPresent(String.self, forKey: .groundHex) ?? "#080A0C"
        self.surfaceHex = try c.decodeIfPresent(String.self, forKey: .surfaceHex) ?? "#131519"
        self.inkHex = try c.decodeIfPresent(String.self, forKey: .inkHex) ?? "#EEF0F3"
        self.accentHex = try c.decodeIfPresent(String.self, forKey: .accentHex) ?? "#3FCF95"
        self.numericRules = try c.decodeIfPresent([String].self, forKey: .numericRules) ?? []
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

    public var plainLabel: String {
        switch self {
        case .clone:
            return "Match reference brand"
        case .inspiredLayout:
            return "Keep Nomi brand"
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
        case reference
        case candidate
        case alignedPercent = "aligned_percent"
        case alignedPct = "aligned_pct"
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.axis = try c.decodeIfPresent(String.self, forKey: .axis) ?? "Visual"
        self.referenceObservation = try c.decodeIfPresent(String.self, forKey: .referenceObservation)
            ?? c.decodeIfPresent(String.self, forKey: .reference)
            ?? ""
        self.candidateObservation = try c.decodeIfPresent(String.self, forKey: .candidateObservation)
            ?? c.decodeIfPresent(String.self, forKey: .candidate)
            ?? ""
        self.alignedPercent = try c.decodeIfPresent(Int.self, forKey: .alignedPercent)
            ?? c.decodeIfPresent(Int.self, forKey: .alignedPct)
            ?? 0
        self.verdict = try c.decodeIfPresent(String.self, forKey: .verdict) ?? ""
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(axis, forKey: .axis)
        try c.encode(referenceObservation, forKey: .referenceObservation)
        try c.encode(candidateObservation, forKey: .candidateObservation)
        try c.encode(alignedPercent, forKey: .alignedPercent)
        try c.encode(verdict, forKey: .verdict)
    }
}

public struct VerificationsListResponse: Codable, Sendable, Equatable {
    public let total: Int
    public let verifications: [VerificationReport]

    public init(total: Int? = nil, verifications: [VerificationReport] = []) {
        self.verifications = verifications
        self.total = total ?? verifications.count
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        let items = try c.decodeIfPresent([VerificationReport].self, forKey: .verifications) ?? []
        self.verifications = items
        self.total = try c.decodeIfPresent(Int.self, forKey: .total) ?? items.count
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
        case overallAlignedPct = "overall_aligned_pct"
        case dimensions
        case deviations
        case visualIdentity = "visual_identity"
        case fixPatchPrompt = "fix_patch_prompt"
        case referencePreviewURL = "reference_preview_url"
        case candidatePreviewURL = "candidate_preview_url"
    }

    private enum EnvelopeKeys: String, CodingKey {
        case id
        case normalizedReport = "normalized_report"
    }

    private struct RawDimensionValue: Decodable {
        let alignedPercent: Int?
        let alignedPct: Int?
        let status: String?
        let referenceValue: String?
        let candidateValue: String?

        enum CodingKeys: String, CodingKey {
            case alignedPercent = "aligned_percent"
            case alignedPct = "aligned_pct"
            case status
            case referenceValue = "reference_value"
            case candidateValue = "candidate_value"
        }
    }

    private struct DynamicKey: CodingKey {
        var stringValue: String
        var intValue: Int?
        init?(stringValue: String) { self.stringValue = stringValue }
        init?(intValue: Int) { return nil }
    }

    private struct FlatReport: Decodable {
        let id: String?
        let mode: VerificationMode?
        let referenceName: String?
        let referenceURL: String?
        let candidateLabel: String?
        let overallAlignedPercent: Int?
        let dimensions: [VerificationDimensionScore]
        let deviations: [VerificationDeviation]
        let visualIdentity: [VisualIdentityAxis]
        let fixPatchPrompt: String?
        let referencePreviewURL: String?
        let candidatePreviewURL: String?

        init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: CodingKeys.self)
            self.id = try c.decodeIfPresent(String.self, forKey: .id)
            if let modeStr = try c.decodeIfPresent(String.self, forKey: .mode) {
                self.mode = VerificationMode(rawValue: modeStr) ?? .inspiredLayout
            } else {
                self.mode = .inspiredLayout
            }
            self.referenceName = try c.decodeIfPresent(String.self, forKey: .referenceName)
            self.referenceURL = try c.decodeIfPresent(String.self, forKey: .referenceURL)
            self.candidateLabel = try c.decodeIfPresent(String.self, forKey: .candidateLabel)
            self.overallAlignedPercent = try c.decodeIfPresent(Int.self, forKey: .overallAlignedPercent)
                ?? c.decodeIfPresent(Int.self, forKey: .overallAlignedPct)
            self.deviations = (try? c.decodeIfPresent([VerificationDeviation].self, forKey: .deviations)) ?? []
            self.visualIdentity = (try? c.decodeIfPresent([VisualIdentityAxis].self, forKey: .visualIdentity)) ?? []
            self.fixPatchPrompt = try c.decodeIfPresent(String.self, forKey: .fixPatchPrompt)
            self.referencePreviewURL = try c.decodeIfPresent(String.self, forKey: .referencePreviewURL)
            self.candidatePreviewURL = try c.decodeIfPresent(String.self, forKey: .candidatePreviewURL)

            if let arrayDims = try? c.decodeIfPresent([VerificationDimensionScore].self, forKey: .dimensions) {
                self.dimensions = arrayDims
            } else if let dictContainer = try? c.nestedContainer(keyedBy: DynamicKey.self, forKey: .dimensions) {
                var parsed: [VerificationDimensionScore] = []
                for key in dictContainer.allKeys.sorted(by: { $0.stringValue < $1.stringValue }) {
                    let label = key.stringValue.replacingOccurrences(of: "_", with: " ").capitalized
                    if let pct = try? dictContainer.decode(Int.self, forKey: key) {
                        let tone = AlignmentTone.forPercent(pct).rawValue
                        parsed.append(
                            VerificationDimensionScore(
                                dimension: label,
                                alignedPercent: pct,
                                status: tone,
                                referenceValue: "",
                                candidateValue: ""
                            )
                        )
                    } else if let obj = try? dictContainer.decode(RawDimensionValue.self, forKey: key) {
                        let pct = obj.alignedPercent ?? obj.alignedPct ?? 0
                        let tone = obj.status ?? AlignmentTone.forPercent(pct).rawValue
                        parsed.append(
                            VerificationDimensionScore(
                                dimension: label,
                                alignedPercent: pct,
                                status: tone,
                                referenceValue: obj.referenceValue ?? "",
                                candidateValue: obj.candidateValue ?? ""
                            )
                        )
                    }
                }
                self.dimensions = parsed
            } else {
                self.dimensions = []
            }
        }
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

    public init(from decoder: Decoder) throws {
        let env = try decoder.container(keyedBy: EnvelopeKeys.self)
        let envelopeId = try? env.decodeIfPresent(String.self, forKey: .id)
        let report: FlatReport
        if let wrapped = try? env.decodeIfPresent(FlatReport.self, forKey: .normalizedReport) {
            report = wrapped
        } else {
            report = try FlatReport(from: decoder)
        }
        let averagePercent = report.dimensions.isEmpty
            ? 0
            : report.dimensions.map(\.alignedPercent).reduce(0, +) / report.dimensions.count

        self.id = report.id ?? envelopeId
        self.mode = report.mode ?? .inspiredLayout
        self.referenceName = report.referenceName ?? "Reference"
        self.referenceURL = report.referenceURL
        self.candidateLabel = report.candidateLabel ?? "Candidate"
        self.overallAlignedPercent = report.overallAlignedPercent ?? averagePercent
        self.dimensions = report.dimensions
        self.deviations = report.deviations
        self.visualIdentity = report.visualIdentity
        self.fixPatchPrompt = report.fixPatchPrompt ?? ""
        self.referencePreviewURL = report.referencePreviewURL
        self.candidatePreviewURL = report.candidatePreviewURL
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encodeIfPresent(id, forKey: .id)
        try c.encode(mode, forKey: .mode)
        try c.encode(referenceName, forKey: .referenceName)
        try c.encodeIfPresent(referenceURL, forKey: .referenceURL)
        try c.encode(candidateLabel, forKey: .candidateLabel)
        try c.encode(overallAlignedPercent, forKey: .overallAlignedPercent)
        try c.encode(dimensions, forKey: .dimensions)
        try c.encode(deviations, forKey: .deviations)
        try c.encode(visualIdentity, forKey: .visualIdentity)
        try c.encode(fixPatchPrompt, forKey: .fixPatchPrompt)
        try c.encodeIfPresent(referencePreviewURL, forKey: .referencePreviewURL)
        try c.encodeIfPresent(candidatePreviewURL, forKey: .candidatePreviewURL)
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.generations = try c.decodeIfPresent([GenerationSummary].self, forKey: .generations) ?? []
        self.gateReadiness = try c.decodeIfPresent(GateReadinessStatus.self, forKey: .gateReadiness) ?? GateReadinessStatus()
        self.cliHelpers = try c.decodeIfPresent([CliHelperCommand].self, forKey: .cliHelpers) ?? []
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

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.genId = try c.decodeIfPresent(String.self, forKey: .genId) ?? "Gen-0"
        self.label = try c.decodeIfPresent(String.self, forKey: .label) ?? genId
        self.status = try c.decodeIfPresent(String.self, forKey: .status) ?? "baseline"
        self.trainMean = try c.decodeIfPresent(Double.self, forKey: .trainMean) ?? 0
        self.holdoutMean = try c.decodeIfPresent(Double.self, forKey: .holdoutMean) ?? 0
        self.trainDelta = try c.decodeIfPresent(Double.self, forKey: .trainDelta)
        self.holdoutDelta = try c.decodeIfPresent(Double.self, forKey: .holdoutDelta)
        self.pass1Diagnostics = try c.decodeIfPresent(Int.self, forKey: .pass1Diagnostics) ?? 0
        self.pass1DiagnosticsDelta = try c.decodeIfPresent(Int.self, forKey: .pass1DiagnosticsDelta)
        self.zeroWeedPassed = try c.decodeIfPresent(Bool.self, forKey: .zeroWeedPassed) ?? true
        self.tokenRatio = try c.decodeIfPresent(Double.self, forKey: .tokenRatio)
        self.notes = try c.decodeIfPresent(String.self, forKey: .notes)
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

/// Server connection mode used by `LabAPIClient`.
public enum ConnectionMode: String, Codable, Sendable, CaseIterable, Identifiable {
    case local
    case portal

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .local:
            return "Local"
        case .portal:
            return "Nomi Portal"
        }
    }
}

/// Authenticated Nomi Portal user returned by `/api/sora-labs/auth/login`.
public struct PortalUser: Codable, Sendable, Equatable {
    public let id: Int
    public let email: String
    public let name: String
    public let role: String?
    public let memberId: Int?

    public init(
        id: Int,
        email: String,
        name: String,
        role: String? = nil,
        memberId: Int? = nil
    ) {
        self.id = id
        self.email = email
        self.name = name
        self.role = role
        self.memberId = memberId
    }
}

/// Login response returned by `POST /api/sora-labs/auth/login`.
public struct PortalAuthResponse: Codable, Sendable, Equatable {
    public let ok: Bool
    public let token: String
    public let tokenId: Int?
    public let user: PortalUser

    public enum CodingKeys: String, CodingKey {
        case ok
        case token
        case tokenId = "token_id"
        case user
    }

    public init(ok: Bool, token: String, tokenId: Int? = nil, user: PortalUser) {
        self.ok = ok
        self.token = token
        self.tokenId = tokenId
        self.user = user
    }
}

/// Non-password session metadata persisted in Application Support with mode 0600.
public struct SavedLabSession: Codable, Sendable, Equatable {
    public let connectionMode: ConnectionMode
    public let serverURL: String
    public let portalToken: String
    public let portalEmail: String
    public let portalUserName: String
    public let expertRole: String

    public init(
        connectionMode: ConnectionMode,
        serverURL: String,
        portalToken: String,
        portalEmail: String,
        portalUserName: String,
        expertRole: String
    ) {
        self.connectionMode = connectionMode
        self.serverURL = serverURL
        self.portalToken = portalToken
        self.portalEmail = portalEmail
        self.portalUserName = portalUserName
        self.expertRole = expertRole
    }
}
