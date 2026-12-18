import SoraLabsCore
import SwiftUI

struct LeaderboardView: View {
    let client: LabAPIClient

    @State private var rankings: [LeaderboardRanking] = []
    @State private var disagreements: [DisagreementItem] = []
    @State private var coachDigest: [CoachDigestItem] = []
    @State private var totalVotes: Int = 0
    @State private var sortOrder: [KeyPathComparator<LeaderboardRanking>] = [
        KeyPathComparator(\.mu, order: .reverse)
    ]
    @State private var isLoading: Bool = false
    @State private var errorMessage: String?

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                headerBar

                if let errorMessage {
                    Text(errorMessage)
                        .font(.system(size: 12))
                        .foregroundStyle(StudioPalette.amber)
                }

                rankingsTableSection

                HStack(alignment: .top, spacing: 16) {
                    disagreementSpotlightSection
                        .frame(maxWidth: .infinity)
                    coachParetoSection
                        .frame(maxWidth: .infinity)
                }
            }
            .padding(20)
        }
        .background(StudioPalette.canvas)
        .task {
            await loadLeaderboard()
        }
    }

    private var headerBar: some View {
        HStack {
            VStack(alignment: .leading, spacing: 4) {
                Text("Glicko-2 Arena Leaderboard")
                    .font(.system(size: 20, weight: .semibold))
                Text("Live skill ratings (μ ± φ), expert split spotlights, and Pareto rejection coaching.")
                    .font(.system(size: 12))
                    .foregroundStyle(StudioPalette.inkMuted)
            }
            Spacer()
            Label("\(totalVotes) total votes", systemImage: "hand.thumbsup")
                .font(.system(size: 12, weight: .semibold, design: .monospaced))
                .monospacedDigit()
                .padding(.horizontal, 10)
                .padding(.vertical, 5)
                .background(StudioPalette.panel, in: Capsule())
                .overlay(Capsule().strokeBorder(StudioPalette.hairline, lineWidth: 1))

            Button {
                Task { await loadLeaderboard() }
            } label: {
                Label("Refresh", systemImage: "arrow.clockwise")
            }
            .buttonStyle(.bordered)
        }
    }

    private var rankingsTableSection: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Rankings")
                .font(.system(size: 14, weight: .semibold))

            if isLoading {
                ProgressView("Loading rankings…")
                    .frame(maxWidth: .infinity, minHeight: 180)
            } else if sortedRankings.isEmpty {
                Text("No Glicko-2 rankings recorded yet.")
                    .font(.system(size: 13))
                    .foregroundStyle(StudioPalette.inkMuted)
                    .frame(maxWidth: .infinity, minHeight: 120)
            } else {
                Table(sortedRankings, sortOrder: $sortOrder) {
                    TableColumn("Candidate / Reference", value: \.name) { item in
                        VStack(alignment: .leading, spacing: 2) {
                            Text(item.name)
                                .font(.system(size: 13, weight: .medium))
                            if let vertical = item.vertical {
                                Text(vertical)
                                    .font(.system(size: 11))
                                    .foregroundStyle(StudioPalette.inkMuted)
                            }
                        }
                    }
                    .width(min: 200, ideal: 260)

                    TableColumn("Tier", value: \.tier) { item in
                        TierBadge(tier: item.tier)
                    }
                    .width(105)

                    TableColumn("Rating (μ ± φ)", value: \.mu) { item in
                        Text(SoraFormatters.glickoSummary(mu: item.mu, phi: item.phi))
                            .font(.system(size: 12, weight: .semibold, design: .monospaced))
                            .monospacedDigit()
                    }
                    .width(130)

                    TableColumn("Win Rate", value: \.winRate) { item in
                        Text(SoraFormatters.winRatePercent(item.winRate))
                            .font(.system(size: 12, weight: .semibold, design: .monospaced))
                            .monospacedDigit()
                            .foregroundStyle(item.winRate >= 0.65 ? StudioPalette.emerald : StudioPalette.ink)
                    }
                    .width(95)

                    TableColumn("W / L", value: \.wins) { item in
                        Text("\(item.wins)-\(item.losses)\(item.ties.map { "-\($0)" } ?? "")")
                            .font(.system(size: 12, design: .monospaced))
                            .monospacedDigit()
                            .foregroundStyle(StudioPalette.inkMuted)
                    }
                    .width(90)
                }
                .frame(minHeight: 240, maxHeight: 320)
                .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
            }
        }
        .studioCard()
    }

    private var disagreementSpotlightSection: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Label("Disagreement Spotlight", systemImage: "bolt.horizontal.circle")
                    .font(.system(size: 14, weight: .semibold))
                Spacer()
                Text("\(disagreements.count)")
                    .font(.system(size: 11, design: .monospaced))
                    .foregroundStyle(StudioPalette.inkMuted)
            }

            if disagreements.isEmpty {
                Text("No split expert verdicts detected.")
                    .font(.system(size: 12))
                    .foregroundStyle(StudioPalette.inkMuted)
            } else {
                ForEach(disagreements) { item in
                    VStack(alignment: .leading, spacing: 8) {
                        HStack {
                            Text("\(item.itemA) vs \(item.itemB)")
                                .font(.system(size: 13, weight: .semibold))
                            Spacer()
                            Text(item.expertSplit)
                                .font(.system(size: 11, weight: .bold, design: .monospaced))
                                .padding(.horizontal, 8)
                                .padding(.vertical, 3)
                                .foregroundStyle(StudioPalette.amber)
                                .background(StudioPalette.amber.opacity(0.14), in: Capsule())
                        }

                        if let summary = item.summary, !summary.isEmpty {
                            Text(summary)
                                .font(.system(size: 12))
                                .foregroundStyle(StudioPalette.inkMuted)
                        }

                        HStack(spacing: 6) {
                            if let scenario = item.scenarioId {
                                Text(scenario)
                                    .font(.system(size: 10, design: .monospaced))
                                    .padding(.horizontal, 6)
                                    .padding(.vertical, 2)
                                    .background(StudioPalette.elevated, in: Capsule())
                            }
                            ForEach(item.topReasons, id: \.self) { reason in
                                Text(reason)
                                    .font(.system(size: 10, design: .monospaced))
                                    .foregroundStyle(StudioPalette.accent)
                                    .padding(.horizontal, 6)
                                    .padding(.vertical, 2)
                                    .background(StudioPalette.accent.opacity(0.14), in: Capsule())
                            }
                        }
                    }
                    .padding(12)
                    .background(StudioPalette.elevated, in: RoundedRectangle(cornerRadius: 10))
                }
            }
        }
        .studioCard()
    }

    private var coachParetoSection: some View {
        VStack(alignment: .leading, spacing: 12) {
            Label("Rejection-Tag Coach Pareto", systemImage: "chart.bar.doc.horizontal")
                .font(.system(size: 14, weight: .semibold))

            if coachDigest.isEmpty {
                Text("No rejection tags accumulated yet.")
                    .font(.system(size: 12))
                    .foregroundStyle(StudioPalette.inkMuted)
            } else {
                ForEach(coachDigest) { item in
                    VStack(alignment: .leading, spacing: 6) {
                        HStack {
                            Text(item.tag)
                                .font(.system(size: 12, weight: .semibold, design: .monospaced))
                            Spacer()
                            Text("\(item.count) · \(SoraFormatters.winRatePercent(item.share))")
                                .font(.system(size: 11, design: .monospaced))
                                .monospacedDigit()
                                .foregroundStyle(StudioPalette.inkMuted)
                        }

                        GeometryReader { geo in
                            ZStack(alignment: .leading) {
                                RoundedRectangle(cornerRadius: 4)
                                    .fill(StudioPalette.elevated)
                                RoundedRectangle(cornerRadius: 4)
                                    .fill(StudioPalette.accent)
                                    .frame(width: max(8, geo.size.width * min(1.0, item.share)))
                            }
                        }
                        .frame(height: 8)

                        Text(item.recommendation)
                            .font(.system(size: 11))
                            .foregroundStyle(StudioPalette.inkMuted)

                        if let gene = item.targetGene {
                            Text(gene)
                                .font(.system(size: 10, design: .monospaced))
                                .foregroundStyle(StudioPalette.amber)
                                .lineLimit(1)
                                .truncationMode(.middle)
                        }
                    }
                    .padding(10)
                    .background(StudioPalette.elevated.opacity(0.6), in: RoundedRectangle(cornerRadius: 8))
                }
            }
        }
        .studioCard()
    }

    private var sortedRankings: [LeaderboardRanking] {
        rankings.sorted(using: sortOrder)
    }

    private func loadLeaderboard() async {
        isLoading = true
        defer { isLoading = false }
        errorMessage = nil

        if client.connectionState == .offlinePreview {
            let fixture = SampleFixtures.leaderboard
            rankings = fixture.rankings
            disagreements = fixture.disagreements
            coachDigest = fixture.coachDigest
            totalVotes = fixture.totalVotes ?? 0
            return
        }

        do {
            let response = try await client.fetchLeaderboard()
            rankings = response.rankings
            disagreements = response.disagreements
            coachDigest = response.coachDigest
            totalVotes = response.totalVotes ?? 0
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}
