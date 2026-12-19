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

    @Test("Decodes HealthResponse from live server ok payload without status")
    func decodesLiveHealthResponse() throws {
        let json = """
        {
          "ok": true,
          "version": "0.1.0",
          "auth_required": false,
          "reference_count": 101
        }
        """
        let decoded = try JSONDecoder().decode(HealthResponse.self, from: Data(json.utf8))
        #expect(decoded.status == "ok")
        #expect(decoded.version == "0.1.0")
        #expect(decoded.requiresPin == false)
        #expect(decoded.referenceCount == 101)

        let offlineJSON = """
        { "ok": false, "version": "0.1.0" }
        """
        let offline = try JSONDecoder().decode(HealthResponse.self, from: Data(offlineJSON.utf8))
        #expect(offline.status == "offline")
    }

    @Test("Decodes DeckResponse with pair_id, scenario_title, and relative media URLs")
    func decodesLiveDeckAliases() throws {
        let json = """
        {
          "mode": "pairwise",
          "total": 1,
          "pairs": [
            {
              "pair_id": "pair-APP-01-Gen-0-Gen-1",
              "scenario_id": "APP-01",
              "scenario_title": "Kopi Teduh POS",
              "left": {
                "id": "left-1",
                "label": "Candidate A",
                "generation": "Gen-0",
                "image_url": "/api/media/runs/Gen-0/APP-01/render.png"
              },
              "right": {
                "id": "right-1",
                "title": "Candidate B",
                "generation_id": "Gen-1",
                "preview_image_url": "/api/media/references/x/crawl/hero.png"
              }
            }
          ],
          "cards": [
            {
              "id": "card-1",
              "label": "Linear",
              "hero_image_url": "/api/media/references/linear/crawl/hero.png"
            }
          ]
        }
        """
        let decoded = try JSONDecoder().decode(DeckResponse.self, from: Data(json.utf8))
        #expect(decoded.pairs.count == 1)
        #expect(decoded.pairs[0].id == "pair-APP-01-Gen-0-Gen-1")
        #expect(decoded.pairs[0].prompt == "Kopi Teduh POS")
        #expect(decoded.pairs[0].left.title == "Candidate A")
        #expect(decoded.pairs[0].left.generationId == "Gen-0")
        #expect(decoded.pairs[0].left.imageURL == "/api/media/runs/Gen-0/APP-01/render.png")
        #expect(decoded.pairs[0].right.imageURL == "/api/media/references/x/crawl/hero.png")
        #expect(decoded.cards[0].imageURL == "/api/media/references/linear/crawl/hero.png")
    }

    @Test("Decodes BrandSystemResponse from live server envelope and raw fallback")
    func decodesBrandSystemEnvelope() throws {
        let normalizedEnvelope = """
        {
          "slug": "stripe",
          "metadata": {
            "slug": "stripe",
            "name": "Stripe",
            "url": "https://stripe.com",
            "tier": "strong",
            "vertical": "Fintech & Commerce",
            "preview_image_url": "/api/media/references/stripe/crawl/hero.png"
          },
          "normalized_brand_system": {
            "slug": "stripe",
            "source_url": "https://stripe.com",
            "confidence_tier": "strong",
            "hero_image_url": "/api/media/references/stripe/crawl/hero.png",
            "overview": {
              "title": "Stripe Design",
              "summary": "Crisp fintech palette.",
              "aesthetic_mode": "light",
              "vertical": "Fintech & Commerce",
              "evidence_notes": ["Observed"]
            },
            "colours": {
              "tokens": [
                { "role": "--ground", "hex": "#FFFFFF" }
              ],
              "ratio_rule": "95% neutral"
            },
            "taste_card": {
              "title": "Stripe Card",
              "ground_hex": "#FFFFFF",
              "surface_hex": "#F6F9FC",
              "ink_hex": "#0A2540",
              "accent_hex": "#008E58",
              "numeric_rules": ["8px grid"]
            }
          },
          "brand_system": {
            "source_url": "https://ignored.example"
          },
          "taste_card": "# Stripe\\nCrisp fintech",
          "images": ["/api/media/references/stripe/crawl/hero.png"]
        }
        """
        let decoded = try JSONDecoder().decode(BrandSystemResponse.self, from: Data(normalizedEnvelope.utf8))
        #expect(decoded.slug == "stripe")
        #expect(decoded.sourceURL == "https://stripe.com")
        #expect(decoded.heroImageURL == "/api/media/references/stripe/crawl/hero.png")
        #expect(decoded.overview.title == "Stripe Design")
        #expect(decoded.colours.tokens.first?.hex == "#FFFFFF")
        #expect(decoded.tasteCard.accentHex == "#008E58")

        let rawEnvelope = """
        {
          "slug": "calm-ref",
          "metadata": {
            "name": "Calm Ref",
            "url": "https://calm.example",
            "tier": "good",
            "mode": "dark",
            "vertical": "SaaS",
            "ground_hex": "#080A0C",
            "accent_hex": "#3FCF95"
          },
          "brand_system": {
            "colours": {
              "tokens": [
                { "role": "accent", "hex": "#3FCF95" }
              ]
            },
            "typography": {
              "display_font": "Inter Tight",
              "body_font": "Inter"
            }
          },
          "taste_card": "Raw markdown card",
          "images": ["/api/media/references/calm-ref/crawl/hero.png"]
        }
        """
        let rawDecoded = try JSONDecoder().decode(BrandSystemResponse.self, from: Data(rawEnvelope.utf8))
        #expect(rawDecoded.slug == "calm-ref")
        #expect(rawDecoded.sourceURL == "https://calm.example")
        #expect(rawDecoded.heroImageURL == "/api/media/references/calm-ref/crawl/hero.png")
        #expect(rawDecoded.overview.title == "Calm Ref")
        #expect(rawDecoded.typography.displayFont == "Inter Tight")
        #expect(rawDecoded.colours.tokens.first?.hex == "#3FCF95")
    }

    @Test("Decodes VerificationsListResponse and raw VerificationReport formats")
    func decodesVerificationEnvelopesAndRaw() throws {
        let json = """
        {
          "total": 2,
          "verifications": [
            {
              "id": "ver-raw-1",
              "mode": "inspired_layout",
              "reference_name": "Obsidian",
              "reference_url": "https://linear.app",
              "candidate_label": "Candidate A",
              "overall_aligned_pct": 82,
              "dimensions": {
                "palette": { "aligned_percent": 88, "reference_value": "#080A0C", "candidate_value": "#0D0F12" },
                "typography": 76
              },
              "visual_identity": [
                { "axis": "Restraint", "reference": "Calm", "candidate": "Clean", "aligned_pct": 84, "verdict": "Pass" }
              ],
              "fix_patch_prompt": "Tighten spacing."
            },
            {
              "id": "ver-env-2",
              "normalized_report": {
                "id": "ver-env-2",
                "mode": "clone",
                "reference_name": "Stripe",
                "candidate_label": "Candidate B",
                "overall_aligned_percent": 91,
                "dimensions": [
                  { "dimension": "Palette", "aligned_percent": 91, "status": "emerald", "reference_value": "#FFF", "candidate_value": "#FFF" }
                ],
                "visual_identity": [],
                "fix_patch_prompt": "Looks aligned."
              }
            }
          ]
        }
        """
        let list = try JSONDecoder().decode(VerificationsListResponse.self, from: Data(json.utf8))
        #expect(list.total == 2)
        #expect(list.verifications.count == 2)

        let raw = list.verifications[0]
        #expect(raw.id == "ver-raw-1")
        #expect(raw.overallAlignedPercent == 82)
        #expect(raw.dimensions.count == 2)
        #expect(raw.visualIdentity.count == 1)
        #expect(raw.visualIdentity[0].alignedPercent == 84)
        #expect(raw.visualIdentity[0].referenceObservation == "Calm")

        let env = list.verifications[1]
        #expect(env.id == "ver-env-2")
        #expect(env.mode == .clone)
        #expect(env.overallAlignedPercent == 91)
    }

    @Test("Decodes resilient leaderboard, reference, generation, and vote optional fields")
    func decodesResilientFallbacks() throws {
        let lbJSON = """
        {
          "rankings": [
            { "id": "gen-2" }
          ],
          "disagreements": [
            {
              "scenario_id": "APP-04",
              "expert_winner": "Gen-2",
              "llm_winner": "Gen-1",
              "reason_tags": ["contrast"]
            }
          ],
          "coach_digest": [
            { "tag": "spacing_rhythm", "count": 4, "hint": "Increase padding" }
          ]
        }
        """
        let lb = try JSONDecoder().decode(LeaderboardResponse.self, from: Data(lbJSON.utf8))
        #expect(lb.rankings[0].name == "gen-2")
        #expect(lb.rankings[0].tier == "good")
        #expect(lb.rankings[0].mu == 1500)
        #expect(lb.rankings[0].phi == 350)
        #expect(lb.disagreements[0].itemA == "Gen-2")
        #expect(lb.disagreements[0].itemB == "Gen-1")
        #expect(lb.disagreements[0].expertSplit == "Split")
        #expect(lb.disagreements[0].topReasons == ["contrast"])
        #expect(lb.coachDigest[0].recommendation == "Increase padding")
        #expect(lb.coachDigest[0].share == 0.0)

        let refJSON = """
        {
          "slug": "minimal-ref",
          "title": "Minimal Ref",
          "url": "https://minimal.example",
          "hero_image_url": "/api/media/references/minimal-ref/crawl/hero.png"
        }
        """
        let ref = try JSONDecoder().decode(ReferenceSummary.self, from: Data(refJSON.utf8))
        #expect(ref.name == "Minimal Ref")
        #expect(ref.sourceURL == "https://minimal.example")
        #expect(ref.previewImageURL == "/api/media/references/minimal-ref/crawl/hero.png")
        #expect(ref.accentHex != "#5E6AD2")

        let genJSON = """
        {
          "generations": [
            { "gen_id": "Gen-3" }
          ]
        }
        """
        let gens = try JSONDecoder().decode(GenerationsResponse.self, from: Data(genJSON.utf8))
        #expect(gens.generations[0].genId == "Gen-3")
        #expect(gens.cliHelpers.isEmpty)

        let vote = VotePayload(
            mode: "duel",
            targetId: "pair-1",
            decision: .preferLeft,
            subjectType: "sora_gen",
            leftId: "left-1",
            rightId: "right-1",
            expertId: "mario",
            expertRole: "design_lead"
        )
        let voteObj = try JSONSerialization.jsonObject(with: JSONEncoder().encode(vote)) as? [String: Any]
        #expect(voteObj?["subject_type"] as? String == "sora_gen")
        #expect(voteObj?["left_id"] as? String == "left-1")
        #expect(voteObj?["right_id"] as? String == "right-1")
    }

    @Test("Resolves relative media URLs, fetches image bytes, and strips raw errors")
    @MainActor
    func resolvesMediaAndFormatsFriendlyErrors() async throws {
        actor Capture {
            var request: URLRequest?
            func set(_ req: URLRequest) { request = req }
        }
        let capture = Capture()
        let sampleBytes = Data([0x89, 0x50, 0x4E, 0x47])

        let client = LabAPIClient(
            serverURL: "http://127.0.0.1:4310",
            lanPin: "1234",
            loader: { req in
                await capture.set(req)
                let url = req.url ?? URL(fileURLWithPath: "/")
                guard let response = HTTPURLResponse(url: url, statusCode: 200, httpVersion: nil, headerFields: nil) else {
                    throw LabAPIError.invalidResponse
                }
                if url.path == "/api/verifications" {
                    return (Data("{\"total\":0,\"verifications\":[]}".utf8), response)
                }
                if url.path == "/api/deck" {
                    return (Data("{\"mode\":\"duel\",\"pairs\":[]}".utf8), response)
                }
                return (sampleBytes, response)
            }
        )

        #expect(
            client.resolveMediaURL("/api/media/references/x/crawl/hero.png")?.absoluteString
                == "http://127.0.0.1:4310/api/media/references/x/crawl/hero.png"
        )
        #expect(
            client.resolveMediaURL("https://cdn.example.com/a.png")?.absoluteString
                == "https://cdn.example.com/a.png"
        )

        let data = try await client.fetchImageData(for: "/api/media/references/x/crawl/hero.png")
        #expect(data == sampleBytes)
        let imageReq = await capture.request
        #expect(imageReq?.value(forHTTPHeaderField: "X-Sora-Pin") == "1234")
        #expect(imageReq?.value(forHTTPHeaderField: "Accept") == "image/*")

        let deck = try await client.fetchDeck(mode: .duel, subject: "sora_gen", vertical: "SaaS")
        #expect(deck.pairs.isEmpty)
        let deckReq = await capture.request
        #expect(deckReq?.url?.query?.contains("subject=sora_gen") == true)

        let verifications = try await client.fetchVerifications()
        #expect(verifications.total == 0)

        let httpMsg = client.friendlyErrorMessage(for: LabAPIError.httpError(statusCode: 500, message: "boom"))
        #expect(!httpMsg.contains("500"))
        #expect(!httpMsg.contains("HTTP"))

        let decodeMsg = client.friendlyErrorMessage(for: LabAPIError.decodingFailed("keyNotFound(CodingKeys.foo)"))
        #expect(!decodeMsg.contains("CodingKey"))
        #expect(!decodeMsg.contains("keyNotFound"))
    }

    @Test("Provides calm plain-English labels for modes, reasons, tiers, and status")
    func plainEnglishLabels() {
        #expect(DeckMode.duel.plainTitle == "Compare A vs B")
        #expect(DeckMode.triage.plainTitle == "Review Library")
        #expect(DeckMode.golden10.plainTitle == "Golden 10")
        #expect(DeckMode.golden10.title == "Golden 10 Tournament")

        #expect(VoteReasonTag.typographyScale.plainLabel == "Type scale")
        #expect(VoteReasonTag.spacingRhythm.plainLabel == "Spacing")
        #expect(VoteReasonTag.colorSlop.plainLabel == "Colors")
        #expect(VoteReasonTag.contrast.plainLabel == "Contrast")
        #expect(VoteReasonTag.layoutOverflow.plainLabel == "Overflow")
        #expect(VoteReasonTag.hierarchy.plainLabel == "Hierarchy")

        #expect(VerificationMode.clone.plainLabel == "Match reference brand")
        #expect(VerificationMode.inspiredLayout.plainLabel == "Keep Nomi brand")

        #expect(SoraFormatters.plainTierLabel("s") == "Top Pick")
        #expect(SoraFormatters.plainTierLabel("gold") == "Top Pick")
        #expect(SoraFormatters.plainTierLabel("strong") == "Top Pick")
        #expect(SoraFormatters.plainTierLabel("a") == "Strong")
        #expect(SoraFormatters.plainTierLabel("silver") == "Strong")
        #expect(SoraFormatters.plainTierLabel("good") == "Strong")
        #expect(SoraFormatters.plainTierLabel("b") == "Good")
        #expect(SoraFormatters.plainTierLabel("standard") == "Good")
        #expect(SoraFormatters.plainTierLabel("related") == "Good")
        #expect(SoraFormatters.plainTierLabel("discovery") == "Explore")
        #expect(SoraFormatters.plainTierLabel("capture") == "Generated")
        #expect(SoraFormatters.plainTierLabel("sora_gen") == "Generated")
        #expect(SoraFormatters.plainTierLabel("experimental") == "Experimental")

        #expect(LabConnectionState.checking.statusLabel == "Checking…")
        #expect(LabConnectionState.connected(SampleFixtures.health).statusLabel == "Connected · 100 sites")
        #expect(LabConnectionState.offline("timeout").statusLabel == "Offline")
        #expect(LabConnectionState.offlinePreview.statusLabel == "Sample data")
    }

    @Test("Classifies light vs dark hex fills for readable contrast")
    func classifiesLightVsDarkHex() {
        #expect(SoraFormatters.isLightHex("#FFFFFF") == true)
        #expect(SoraFormatters.isLightHex("#F3F4F5") == true)
        #expect(SoraFormatters.isLightHex("#E5E7EB") == true)
        #expect(SoraFormatters.isLightHex("#000000") == false)
        #expect(SoraFormatters.isLightHex("#111827") == false)
        #expect(SoraFormatters.isLightHex("#059669") == false)
        #expect(SoraFormatters.isLightHex("#2563EB") == false)
        #expect(SoraFormatters.isLightHex("invalid") == false)
    }

    @Test("Rewrites /api/ prefix to /api/sora-labs/ in portal mode without double-prefixing")
    @MainActor
    func portalURLRewriting() throws {
        let client = LabAPIClient(serverURL: "https://portal.nomi.build")
        client.connectionMode = .portal

        let deckURL = try client.buildURL(
            path: "/api/deck",
            queryItems: [URLQueryItem(name: "mode", value: "duel")]
        )
        #expect(deckURL.absoluteString == "https://portal.nomi.build/api/sora-labs/deck?mode=duel")

        let healthURL = try client.buildURL(path: "/api/sora-labs/health")
        #expect(healthURL.absoluteString == "https://portal.nomi.build/api/sora-labs/health")

        let mediaURL = try client.buildURL(path: "/api/media/references/linear/crawl/hero.png")
        #expect(mediaURL.absoluteString == "https://portal.nomi.build/api/sora-labs/media/references/linear/crawl/hero.png")

        client.connectionMode = .local
        let localURL = try client.buildURL(path: "/api/deck")
        #expect(localURL.absoluteString == "https://portal.nomi.build/api/deck")
    }

    @Test("Attaches Bearer token only to Portal API requests and same-origin images")
    @MainActor
    func portalBearerHeaderOriginGuard() async throws {
        actor RequestLog {
            var requests: [URLRequest] = []
            func append(_ req: URLRequest) { requests.append(req) }
        }
        let log = RequestLog()
        let client = LabAPIClient(
            serverURL: "https://portal.nomi.build",
            loader: { req in
                await log.append(req)
                let url = req.url ?? URL(fileURLWithPath: "/")
                guard let response = HTTPURLResponse(
                    url: url,
                    statusCode: 200,
                    httpVersion: nil,
                    headerFields: nil
                ) else {
                    throw LabAPIError.invalidResponse
                }
                return (Data([0x89, 0x50, 0x4E, 0x47]), response)
            }
        )
        client.connectionMode = .portal
        client.portalToken = "npt_secret_token_123"
        client.lanPin = "9999"

        let apiReq = try client.makeRequest(method: "GET", path: "/api/deck")
        #expect(apiReq.url?.path == "/api/sora-labs/deck")
        #expect(apiReq.value(forHTTPHeaderField: "Authorization") == "Bearer npt_secret_token_123")

        _ = try await client.fetchImageData(for: "/api/media/references/linear/crawl/hero.png")
        _ = try await client.fetchImageData(for: "https://portal.nomi.build/api/sora-labs/media/linear.png")
        _ = try await client.fetchImageData(for: "https://cdn.unrelated.example/image.png")

        let recorded = await log.requests
        #expect(recorded.count == 3)
        #expect(recorded[0].value(forHTTPHeaderField: "Authorization") == "Bearer npt_secret_token_123")
        #expect(recorded[1].value(forHTTPHeaderField: "Authorization") == "Bearer npt_secret_token_123")
        #expect(recorded[2].value(forHTTPHeaderField: "Authorization") == nil)
        #expect(recorded[2].value(forHTTPHeaderField: "X-Sora-Pin") == nil)
    }

    @Test("Decodes PortalAuthResponse with token_id and user.memberId")
    func decodesPortalAuthResponse() throws {
        let json = """
        {
          "ok": true,
          "token": "npt_abc123",
          "token_id": 42,
          "user": {
            "id": 7,
            "email": "mario@nomi.build",
            "name": "Mario",
            "role": "member",
            "memberId": 19
          }
        }
        """
        let decoded = try JSONDecoder().decode(PortalAuthResponse.self, from: Data(json.utf8))
        #expect(decoded.ok == true)
        #expect(decoded.token == "npt_abc123")
        #expect(decoded.tokenId == 42)
        #expect(decoded.user.id == 7)
        #expect(decoded.user.email == "mario@nomi.build")
        #expect(decoded.user.name == "Mario")
        #expect(decoded.user.role == "member")
        #expect(decoded.user.memberId == 19)
    }

    @Test("Persists and restores SavedLabSession with POSIX 0600 permissions and no password")
    @MainActor
    func sessionPersistenceAndPermissions() throws {
        let tempDir = FileManager.default.temporaryDirectory
            .appendingPathComponent("sora-labs-session-test-\(UUID().uuidString)", isDirectory: true)
        let sessionURL = tempDir.appendingPathComponent("nested/session.json")
        defer { try? FileManager.default.removeItem(at: tempDir) }

        let writer = LabAPIClient(serverURL: "https://portal.nomi.build")
        writer.connectionMode = .portal
        writer.portalToken = "npt_persisted_token"
        writer.portalEmail = "mario@nomi.build"
        writer.portalUserName = "Mario"
        writer.expertRole = ExpertRoleOption.designLead.rawValue
        try writer.saveSession(to: sessionURL)

        let attrs = try FileManager.default.attributesOfItem(atPath: sessionURL.path)
        let perms = (attrs[.posixPermissions] as? NSNumber)?.intValue
        #expect(perms == 0o600)

        let rawJSON = try String(contentsOf: sessionURL, encoding: .utf8)
        #expect(!rawJSON.lowercased().contains("password"))
        #expect(rawJSON.contains("npt_persisted_token"))

        let reader = LabAPIClient()
        #expect(reader.loadSession(from: sessionURL) == true)
        #expect(reader.connectionMode == .portal)
        #expect(reader.serverURL == "https://portal.nomi.build")
        #expect(reader.portalToken == "npt_persisted_token")
        #expect(reader.portalEmail == "mario@nomi.build")
        #expect(reader.portalUserName == "Mario")
        #expect(reader.expertId == "Mario")
        #expect(reader.expertRole == ExpertRoleOption.designLead.rawValue)
        #expect(reader.isSignedInToPortal == true)

        let missingURL = tempDir.appendingPathComponent("does-not-exist.json")
        let fresh = LabAPIClient()
        #expect(fresh.loadSession(from: missingURL) == false)
    }

    @Test("Formats plain Portal error messages for auth and network failures")
    @MainActor
    func portalFriendlyErrorMessages() {
        let client = LabAPIClient(serverURL: "https://portal.nomi.build")
        client.connectionMode = .local
        #expect(
            client.friendlyErrorMessage(for: LabAPIError.httpError(statusCode: 401, message: "bad pin"))
                == "Check your LAN PIN and try again."
        )

        client.connectionMode = .portal
        #expect(
            client.friendlyErrorMessage(for: LabAPIError.httpError(statusCode: 401, message: "unauthorized"))
                == "Sign in with your Nomi Portal email and password to continue."
        )
        #expect(
            client.friendlyErrorMessage(for: LabAPIError.httpError(statusCode: 403, message: "forbidden"))
                == "Sign in with your Nomi Portal email and password to continue."
        )
        #expect(
            client.friendlyErrorMessage(for: URLError(.cannotConnectToHost))
                == "Can't reach Nomi Portal right now."
        )
    }

    @Test("loginToPortal sends clean credentials, updates state, persists session, and logout clears it")
    @MainActor
    func portalLoginAndLogoutFlow() async throws {
        actor RequestLog {
            var requests: [URLRequest] = []
            func append(_ req: URLRequest) { requests.append(req) }
        }
        let log = RequestLog()
        let tempDir = FileManager.default.temporaryDirectory
            .appendingPathComponent("sora-labs-login-test-\(UUID().uuidString)", isDirectory: true)
        let sessionURL = tempDir.appendingPathComponent("session.json")
        defer { try? FileManager.default.removeItem(at: tempDir) }

        let client = LabAPIClient(
            serverURL: "http://127.0.0.1:4310",
            loader: { req in
                await log.append(req)
                let url = req.url ?? URL(fileURLWithPath: "/")
                guard let response = HTTPURLResponse(
                    url: url,
                    statusCode: 200,
                    httpVersion: nil,
                    headerFields: nil
                ) else {
                    throw LabAPIError.invalidResponse
                }
                switch url.path {
                case "/api/sora-labs/auth/login":
                    let body = """
                    {"ok":true,"token":"npt_live_1","token_id":5,"user":{"id":2,"email":"nadia@nomi.build","name":"Nadia","role":"member","memberId":11}}
                    """
                    return (Data(body.utf8), response)
                case "/api/sora-labs/health":
                    return (try JSONEncoder().encode(SampleFixtures.health), response)
                case "/api/sora-labs/auth/logout":
                    return (Data("{\"ok\":true}".utf8), response)
                default:
                    return (Data("{}".utf8), response)
                }
            }
        )
        client.portalToken = "npt_stale_token"

        let user = try await client.loginToPortal(
            portalURL: "https://portal.nomi.build/",
            email: "nadia@nomi.build",
            password: "super-secret-password",
            sessionURL: sessionURL
        )

        #expect(user.email == "nadia@nomi.build")
        #expect(client.connectionMode == .portal)
        #expect(client.serverURL == "https://portal.nomi.build/")
        #expect(client.portalToken == "npt_live_1")
        #expect(client.portalEmail == "nadia@nomi.build")
        #expect(client.portalUserName == "Nadia")
        #expect(client.expertId == "Nadia")
        #expect(client.isSignedInToPortal == true)
        #expect(client.connectionBadgeLabel == "Portal · 100 sites")

        let recorded = await log.requests
        #expect(recorded.count == 2)
        #expect(recorded[0].url?.path == "/api/sora-labs/auth/login")
        #expect(recorded[0].httpMethod == "POST")
        #expect(recorded[0].value(forHTTPHeaderField: "Authorization") == nil)
        #expect(recorded[1].url?.path == "/api/sora-labs/health")
        #expect(recorded[1].value(forHTTPHeaderField: "Authorization") == "Bearer npt_live_1")

        let savedText = try String(contentsOf: sessionURL, encoding: .utf8)
        #expect(savedText.contains("npt_live_1"))
        #expect(!savedText.contains("super-secret-password"))

        await client.logoutFromPortal(sessionURL: sessionURL)
        #expect(client.portalToken.isEmpty)
        #expect(client.portalEmail.isEmpty)
        #expect(client.portalUserName.isEmpty)
        #expect(client.isSignedInToPortal == false)
        #expect(client.connectionState == .idle)
        #expect(!FileManager.default.fileExists(atPath: sessionURL.path))

        let afterLogout = await log.requests
        #expect(afterLogout.last?.url?.path == "/api/sora-labs/auth/logout")
        #expect(afterLogout.last?.value(forHTTPHeaderField: "Authorization") == "Bearer npt_live_1")
    }
}
