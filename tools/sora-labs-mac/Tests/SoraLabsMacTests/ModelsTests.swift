import Foundation
import Testing
@testable import SoraLabsCore

@Suite("SoraLabsCore Models & LabAPIClient")
struct ModelsTests {
    @Test("Decodes HealthResponse JSON payload")
    func decodesHealthResponse() throws {
        let json = """
        {
          "status": "ok",
          "service": "sora-lab-daemon",
          "version": "1.2.0",
          "uptime_seconds": 87.5,
          "corpus_count": 18,
          "reference_count": 100,
          "vote_count": 42,
          "requires_pin": true,
          "generations": ["Gen-0", "Gen-1"]
        }
        """
        let data = Data(json.utf8)
        let decoded = try JSONDecoder().decode(HealthResponse.self, from: data)
        #expect(decoded.status == "ok")
        #expect(decoded.service == "sora-lab-daemon")
        #expect(decoded.referenceCount == 100)
        #expect(decoded.voteCount == 42)
        #expect(decoded.requiresPin == true)
        #expect(decoded.generations == ["Gen-0", "Gen-1"])
    }

    @Test("Decodes DeckResponse for both duel pairs and triage cards")
    func decodesDeckResponses() throws {
        let duelJSON = """
        {
          "mode": "duel",
          "total": 1,
          "remaining": 1,
          "pairs": [
            {
              "id": "pair-01",
              "scenario_id": "APP-01",
              "prompt": "Kopi Teduh POS",
              "modality": "design",
              "left": {
                "id": "cand-a",
                "title": "Candidate A",
                "ground_hex": "#FAF8F4",
                "accent_hex": "#B45309",
                "tags": ["warm-paper"],
                "diagnostics_count": 2,
                "adherence_score": 0.91
              },
              "right": {
                "id": "cand-b",
                "title": "Candidate B",
                "ground_hex": "#FFFFFF",
                "accent_hex": "#15803D",
                "diagnostics_count": 0,
                "adherence_score": 0.98
              }
            }
          ]
        }
        """
        let duel = try JSONDecoder().decode(DeckResponse.self, from: Data(duelJSON.utf8))
        #expect(duel.mode == "duel")
        #expect(duel.pairs.count == 1)
        #expect(duel.cards.isEmpty)
        #expect(duel.pairs[0].left.id == "cand-a")
        #expect(duel.pairs[0].right.diagnosticsCount == 0)

        let triageJSON = """
        {
          "mode": "triage",
          "total": 100,
          "remaining": 99,
          "cards": [
            {
              "id": "ref-01",
              "title": "Obsidian Issue Tracker",
              "slug": "obsidian-issue-tracker",
              "vertical": "Productivity & SaaS",
              "tier": "strong",
              "mode": "dark",
              "tags": ["hairline"]
            }
          ]
        }
        """
        let triage = try JSONDecoder().decode(DeckResponse.self, from: Data(triageJSON.utf8))
        #expect(triage.mode == "triage")
        #expect(triage.total == 100)
        #expect(triage.cards.count == 1)
        #expect(triage.cards[0].slug == "obsidian-issue-tracker")
    }

    @Test("Serializes VotePayload with snake_case contract keys")
    func serializesVotePayload() throws {
        let payload = VotePayload(
            mode: "duel",
            targetId: "pair-01",
            decision: .preferRight,
            winnerId: "cand-b",
            loserId: "cand-a",
            reasonTags: [VoteReasonTag.typographyScale.rawValue, VoteReasonTag.contrast.rawValue],
            expertId: "mario",
            expertRole: "design_lead",
            notes: "Cleaner hierarchy",
            timestamp: "2026-12-18T19:10:00Z"
        )
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        let data = try encoder.encode(payload)
        let jsonObject = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        #expect(jsonObject?["mode"] as? String == "duel")
        #expect(jsonObject?["target_id"] as? String == "pair-01")
        #expect(jsonObject?["decision"] as? String == "prefer_right")
        #expect(jsonObject?["winner_id"] as? String == "cand-b")
        #expect(jsonObject?["loser_id"] as? String == "cand-a")
        #expect(jsonObject?["expert_id"] as? String == "mario")
        #expect(jsonObject?["expert_role"] as? String == "design_lead")
        let tags = jsonObject?["reason_tags"] as? [String]
        #expect(tags == ["typography_scale", "contrast"])
    }

    @Test("Decodes LeaderboardResponse with Glicko-2 rankings, disagreements, and coach digest")
    func decodesLeaderboardResponse() throws {
        let json = """
        {
          "total_votes": 38,
          "rankings": [
            {
              "id": "gen-1",
              "name": "Gen-1 Curated",
              "vertical": "all",
              "tier": "strong",
              "mu": 1648.4,
              "phi": 42.1,
              "wins": 28,
              "losses": 6,
              "win_rate": 0.789,
              "super_likes": 9
            }
          ],
          "disagreements": [
            {
              "id": "d-1",
              "item_a": "Gen-1",
              "item_b": "Gen-0",
              "scenario_id": "APP-03",
              "expert_split": "3 vs 2",
              "entropy": 0.97,
              "top_reasons": ["typography_scale"]
            }
          ],
          "coach_digest": [
            {
              "tag": "color_slop",
              "count": 14,
              "share": 0.36,
              "target_gene": "sora-craft/SKILL.md",
              "recommendation": "Strip neon accents"
            }
          ]
        }
        """
        let decoded = try JSONDecoder().decode(LeaderboardResponse.self, from: Data(json.utf8))
        #expect(decoded.totalVotes == 38)
        #expect(decoded.rankings[0].tier == "strong")
        #expect(SoraFormatters.glickoSummary(mu: decoded.rankings[0].mu, phi: decoded.rankings[0].phi) == "1648 ± 42")
        #expect(SoraFormatters.winRatePercent(decoded.rankings[0].winRate) == "78.9%")
        #expect(decoded.disagreements[0].expertSplit == "3 vs 2")
        #expect(decoded.coachDigest[0].tag == "color_slop")
    }

    @Test("Decodes ReferencesResponse and BrandSystemResponse across all 14 inspector sections")
    func decodesReferencesAndBrandSystem() throws {
        let refData = try JSONEncoder().encode(SampleFixtures.references)
        let refs = try JSONDecoder().decode(ReferencesResponse.self, from: refData)
        #expect(refs.total == 6)
        #expect(refs.references.first?.slug == "obsidian-issue-tracker")

        let brandData = try JSONEncoder().encode(SampleFixtures.brandSystem)
        let brand = try JSONDecoder().decode(BrandSystemResponse.self, from: brandData)
        #expect(brand.sourceURL == "https://linear.app")
        #expect(brand.colours.tokens.count == 5)
        #expect(brand.pageSections.count == 4)
        #expect(brand.websiteAssets.count == 2)
        #expect(brand.tasteCard.accentHex == "#5E6AD2")
    }

    @Test("Decodes VerificationReport with 5 aligned scores, visual_identity, fix_patch_prompt, and modes")
    func decodesVerificationReport() throws {
        let json = """
        {
          "id": "ver-1",
          "mode": "clone",
          "reference_name": "Stripe",
          "reference_url": "https://stripe.com",
          "candidate_label": "REA-01 (.pen)",
          "overall_aligned_percent": 79,
          "dimensions": [
            { "dimension": "Palette", "aligned_percent": 90, "status": "emerald", "reference_value": "#0A2540", "candidate_value": "#0A2540" },
            { "dimension": "Typography", "aligned_percent": 85, "status": "emerald", "reference_value": "Sohne", "candidate_value": "Inter Tight" },
            { "dimension": "Spacing", "aligned_percent": 74, "status": "amber", "reference_value": "24px", "candidate_value": "16px" },
            { "dimension": "Surfaces", "aligned_percent": 80, "status": "amber", "reference_value": "1px hairline", "candidate_value": "shadow-md" },
            { "dimension": "Components", "aligned_percent": 66, "status": "amber", "reference_value": "Single pill CTA", "candidate_value": "Dual buttons" }
          ],
          "deviations": [
            { "category": "Badge", "label": "Beta Sparkle Chip", "detail": "Extra pill in hero", "not_in_reference": true }
          ],
          "visual_identity": [
            { "axis": "Restraint", "reference_observation": "Clean", "candidate_observation": "1 extra chip", "aligned_percent": 78, "verdict": "Trim" },
            { "axis": "Scale", "reference_observation": "3.4x", "candidate_observation": "3.0x", "aligned_percent": 88, "verdict": "Pass" },
            { "axis": "Color", "reference_observation": "Crisp", "candidate_observation": "Crisp", "aligned_percent": 92, "verdict": "Strong" },
            { "axis": "Rhythm", "reference_observation": "8px", "candidate_observation": "8px", "aligned_percent": 85, "verdict": "Strong" }
          ],
          "fix_patch_prompt": "Remove Beta Sparkle Chip and restore 24px card padding."
        }
        """
        let report = try JSONDecoder().decode(VerificationReport.self, from: Data(json.utf8))
        #expect(report.mode == .clone)
        #expect(report.dimensions.count == 5)
        #expect(report.visualIdentity.count == 4)
        #expect(report.deviations[0].notInReference == true)
        #expect(report.fixPatchPrompt.contains("Remove Beta Sparkle Chip"))
        #expect(AlignmentTone.forPercent(90) == .emerald)
        #expect(AlignmentTone.forPercent(74) == .amber)
        #expect(AlignmentTone.forPercent(45) == .red)
    }

    @Test("Decodes GenerationsResponse including Gen-0, Gen-1, and Tier-1 gate readiness")
    func decodesGenerationsResponse() throws {
        let data = try JSONEncoder().encode(SampleFixtures.generations)
        let decoded = try JSONDecoder().decode(GenerationsResponse.self, from: data)
        #expect(decoded.generations.count == 2)
        #expect(decoded.generations[1].genId == "Gen-1")
        #expect(decoded.generations[1].pass1DiagnosticsDelta == -11)
        #expect(decoded.gateReadiness.ready == true)
        #expect(decoded.gateReadiness.checks.count == 5)
    }

    @Test("Builds valid URLs, attaches LAN PIN & expert headers, and handles offline errors")
    @MainActor
    func labAPIClientURLAndRequestBuilding() async throws {
        actor RequestCapture {
            var lastRequest: URLRequest?
            func record(_ request: URLRequest) {
                lastRequest = request
            }
        }
        let capture = RequestCapture()

        let client = LabAPIClient(
            serverURL: "http://192.168.1.24:4310/",
            lanPin: "8844",
            expertId: "nadia",
            expertRole: "pd_reviewer",
            loader: { request in
                await capture.record(request)
                let body = try JSONEncoder().encode(SampleFixtures.health)
                let url = request.url ?? URL(fileURLWithPath: "/")
                guard let response = HTTPURLResponse(
                    url: url,
                    statusCode: 200,
                    httpVersion: nil,
                    headerFields: nil
                ) else {
                    throw LabAPIError.invalidResponse
                }
                return (body, response)
            }
        )

        let built = try client.buildURL(
            path: "/api/references",
            queryItems: [
                URLQueryItem(name: "q", value: "obsidian"),
                URLQueryItem(name: "empty", value: "")
            ]
        )
        #expect(built.absoluteString == "http://192.168.1.24:4310/api/references?q=obsidian")

        let health = await client.fetchHealth()
        #expect(health?.status == "ok")
        #expect(client.connectionState == .connected(SampleFixtures.health))

        let recorded = await capture.lastRequest
        #expect(recorded?.value(forHTTPHeaderField: "X-Sora-Pin") == "8844")
        #expect(recorded?.value(forHTTPHeaderField: "X-Expert-Id") == "nadia")
        #expect(recorded?.value(forHTTPHeaderField: "X-Expert-Role") == "pd_reviewer")
    }

    @Test("Rejects malformed server URLs without crashing")
    @MainActor
    func rejectsMalformedURL() async {
        let client = LabAPIClient(serverURL: "not a url")
        #expect(throws: LabAPIError.self) {
            _ = try client.buildURL(path: "/api/health")
        }
    }

    @Test("Parses hex RGB colors cleanly")
    func parsesHexRGB() {
        let parsed = SoraFormatters.parseHexRGB("#5E6AD2")
        #expect(parsed != nil)
        #expect(abs((parsed?.red ?? 0) - (94.0 / 255.0)) < 0.001)
        let parsedAlpha = SoraFormatters.parseHexRGB("FF385CCC")
        #expect(parsedAlpha != nil)
        #expect(SoraFormatters.parseHexRGB("invalid") == nil)
        #expect(SoraFormatters.signedDelta(3.2) == "+3.20")
        #expect(SoraFormatters.signedDelta(-0.15) == "-0.15")
        #expect(SoraFormatters.signedIntDelta(-11) == "-11")
        #expect(SoraFormatters.signedIntDelta(4) == "+4")
    }

    @Test("Round-trips all LabAPIClient endpoints and surfaces HTTP/offline errors cleanly")
    @MainActor
    func labAPIClientEndpointsAndErrors() async throws {
        actor Router {
            var paths: [String] = []
            func append(_ path: String) {
                paths.append(path)
            }
        }
        let router = Router()
        let encoder = JSONEncoder()

        let client = LabAPIClient(
            serverURL: "http://127.0.0.1:4310",
            loader: { request in
                let url = request.url ?? URL(fileURLWithPath: "/")
                let path = url.path
                await router.append("\(request.httpMethod ?? "GET") \(path)")
                let data: Data
                switch path {
                case "/api/deck":
                    data = try encoder.encode(SampleFixtures.duelDeck)
                case "/api/vote":
                    data = try encoder.encode(VoteResponse(ok: true, recordedId: "v-1", totalVotes: 39))
                case "/api/leaderboard":
                    data = try encoder.encode(SampleFixtures.leaderboard)
                case "/api/references":
                    data = try encoder.encode(SampleFixtures.references)
                case "/api/references/obsidian-issue-tracker":
                    data = try encoder.encode(SampleFixtures.brandSystem)
                case "/api/extract":
                    data = try encoder.encode(SampleFixtures.brandSystem)
                case "/api/verify":
                    data = try encoder.encode(SampleFixtures.verificationReport)
                case "/api/generations":
                    data = try encoder.encode(SampleFixtures.generations)
                default:
                    data = Data("{\"error\":\"Not found\"}".utf8)
                }
                let status = data == Data("{\"error\":\"Not found\"}".utf8) ? 404 : 200
                guard let response = HTTPURLResponse(
                    url: url,
                    statusCode: status,
                    httpVersion: nil,
                    headerFields: nil
                ) else {
                    throw LabAPIError.invalidResponse
                }
                return (data, response)
            }
        )

        let deck = try await client.fetchDeck(mode: .duel)
        #expect(deck.pairs.count == 2)

        let voteResp = try await client.submitVote(
            VotePayload(
                mode: "duel",
                targetId: "pair-app01",
                decision: .preferRight,
                expertId: "mario",
                expertRole: "design_lead"
            )
        )
        #expect(voteResp.ok)
        #expect(voteResp.totalVotes == 39)

        let lb = try await client.fetchLeaderboard()
        #expect(lb.rankings.count == 4)

        let refs = try await client.fetchReferences(query: "obsidian", vertical: "Productivity & SaaS", tier: "strong")
        #expect(refs.references.count == 6)

        let detail = try await client.fetchReferenceDetail(slug: "obsidian-issue-tracker")
        #expect(detail.slug == "obsidian-issue-tracker")

        let extracted = try await client.runExtract(url: "https://linear.app")
        #expect(extracted.sourceURL == "https://linear.app")

        let verified = try await client.runVerify(
            referenceSlug: "obsidian-issue-tracker",
            candidatePath: ".sora-lab/runs/Gen-1/APP-02/output.pen",
            mode: .inspiredLayout
        )
        #expect(verified.dimensions.count == 5)

        let gens = try await client.fetchGenerations()
        #expect(gens.generations.count == 2)

        await #expect(throws: LabAPIError.invalidInput("Enter a valid http(s) URL to extract.")) {
            _ = try await client.runExtract(url: "ftp://bad")
        }
        await #expect(throws: LabAPIError.invalidInput("Provide a built page URL or Sora .pen path to verify.")) {
            _ = try await client.runVerify(referenceSlug: "x", candidatePath: "   ", mode: .clone)
        }

        let recordedPaths = await router.paths
        #expect(recordedPaths.contains("POST /api/vote"))
        #expect(recordedPaths.contains("POST /api/extract"))
        #expect(recordedPaths.contains("POST /api/verify"))

        let offlineClient = LabAPIClient(
            serverURL: "http://127.0.0.1:4310",
            loader: { _ in
                throw URLError(.cannotConnectToHost)
            }
        )
        let failedHealth = await offlineClient.fetchHealth()
        #expect(failedHealth == nil)
        #expect(offlineClient.connectionState.isOffline)
    }
}
