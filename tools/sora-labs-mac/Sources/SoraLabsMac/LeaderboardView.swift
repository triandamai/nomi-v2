import SoraLabsCore
import SwiftUI

private enum LeaderboardSortField {
    case score
    case winRate
    case wins
}

struct LeaderboardView: View {
    let client: LabAPIClient
    var onStartVoting: (() -> Void)? = nil

    @State private var rankings: [LeaderboardRanking] = []
    @State private var disagreements: [DisagreementItem] = []
    @State private var coachDigest: [CoachDigestItem] = []
    @State private var totalVotes: Int = 0
    @State private var sortField: LeaderboardSortField = .score
    @State private var sortAscending: Bool = false
    @State private var isLoading: Bool = false
    @State private var errorMessage: String?

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                headerSection

                if let errorMessage {
                    errorBanner(errorMessage)
                }

                kpiStripSection
                rankingsSection

                ViewThatFits(in: .horizontal) {
                    HStack(alignment: .top, spacing: 16) {
                        disagreementsCard
                            .frame(maxWidth: .infinity)
                        reasonsCard
                            .frame(maxWidth: .infinity)
                    }

                    VStack(spacing: 16) {
                        disagreementsCard
                        reasonsCard
                    }
                }
            }
            .padding(24)
            .frame(maxWidth: 1220)
            .frame(maxWidth: .infinity)
        }
        .background(NomiPalette.bg)
        .task(id: client.connectionState == .offlinePreview) {
            await loadLeaderboard()
        }
    }

    private var headerSection: some View {
        NomiSectionHeader(
            title: "Team rankings",
            subtitle: "Live scores from every vote, sorted by team preference."
        ) {
            Button {
                Task { await loadLeaderboard() }
            } label: {
                HStack(spacing: 6) {
                    Image(systemName: "arrow.clockwise")
                    Text("Refresh")
                }
            }
            .buttonStyle(NomiButtonStyle(variant: .secondary, size: .compact))
        }
    }

    private func errorBanner(_ message: String) -> some View {
        HStack(spacing: 10) {
            Image(systemName: "exclamationmark.triangle")
                .font(.system(size: 13, weight: .semibold))
                .foregroundStyle(NomiPalette.warn)
            Text(message)
                .font(.system(size: 13))
                .foregroundStyle(NomiPalette.text)
            Spacer()
            Button("Try again") {
                Task { await loadLeaderboard() }
            }
            .buttonStyle(NomiButtonStyle(variant: .secondary, size: .compact))
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 10)
        .background(NomiPalette.warnSoft, in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous))
        .overlay(
            RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                .strokeBorder(NomiPalette.warn.opacity(0.24), lineWidth: 1)
        )
    }

    private var kpiStripSection: some View {
        HStack(spacing: 0) {
            kpiCell(
                label: "Total votes",
                value: "\(totalVotes)"
            )

            Rectangle()
                .fill(NomiPalette.border)
                .frame(width: 1)
                .padding(.vertical, 16)

            kpiCell(
                label: "Top rated",
                value: topRatedName
            )

            Rectangle()
                .fill(NomiPalette.border)
                .frame(width: 1)
                .padding(.vertical, 16)

            kpiCell(
                label: "Tracked designs",
                value: "\(rankings.count)"
            )
        }
        .nomiCard(padding: 0, cornerRadius: NomiRadius.lg)
        .fixedSize(horizontal: false, vertical: true)
    }

    private func kpiCell(label: String, value: String) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(label)
                .font(.system(size: 12, weight: .medium))
                .foregroundStyle(NomiPalette.text2)
            Text(value)
                .font(.system(size: 24, weight: .semibold))
                .foregroundStyle(NomiPalette.text)
                .monospacedDigit()
                .lineLimit(1)
                .minimumScaleFactor(0.75)
        }
        .padding(.horizontal, 20)
        .padding(.vertical, 18)
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    @ViewBuilder
    private var rankingsSection: some View {
        if isLoading {
            VStack(spacing: 10) {
                ProgressView()
                Text("Loading rankings…")
                    .font(.system(size: 13))
                    .foregroundStyle(NomiPalette.text2)
            }
            .frame(maxWidth: .infinity, minHeight: 200)
            .nomiCard(padding: 16, cornerRadius: NomiRadius.lg)
        } else if sortedRankings.isEmpty {
            NomiEmptyState(
                icon: "hand.thumbsup",
                title: "No votes recorded yet",
                message: "Vote on a few comparisons or websites to build your team rankings.",
                actionTitle: "Start voting",
                action: { onStartVoting?() }
            )
        } else {
            VStack(spacing: 0) {
                tableHeaderRow

                Divider()
                    .background(NomiPalette.border)

                ForEach(Array(sortedRankings.enumerated()), id: \.element.id) { index, item in
                    RankingRowView(rank: index + 1, item: item)

                    if index < sortedRankings.count - 1 {
                        Rectangle()
                            .fill(NomiPalette.border)
                            .frame(height: 1)
                            .padding(.horizontal, 16)
                    }
                }
            }
            .nomiCard(padding: 0, cornerRadius: NomiRadius.lg)
        }
    }

    private var tableHeaderRow: some View {
        HStack(spacing: 12) {
            Text("Rank")
                .frame(width: 48, alignment: .leading)

            Text("Design")
                .frame(maxWidth: .infinity, alignment: .leading)

            Text("Tier")
                .frame(width: 96, alignment: .leading)

            sortableHeader(title: "Score", field: .score, width: 112, alignment: .trailing)

            sortableHeader(title: "Win rate", field: .winRate, width: 88, alignment: .trailing)

            sortableHeader(title: "W / L", field: .wins, width: 92, alignment: .trailing)
        }
        .font(.system(size: 12, weight: .medium))
        .foregroundStyle(NomiPalette.text3)
        .padding(.horizontal, 16)
        .padding(.vertical, 11)
    }

    private func sortableHeader(
        title: String,
        field: LeaderboardSortField,
        width: CGFloat,
        alignment: Alignment
    ) -> some View {
        let isActive = sortField == field
        return Button {
            if sortField == field {
                sortAscending.toggle()
            } else {
                sortField = field
                sortAscending = false
            }
        } label: {
            HStack(spacing: 4) {
                Text(title)
                    .foregroundStyle(isActive ? NomiPalette.text : NomiPalette.text3)
                if isActive {
                    Image(systemName: sortAscending ? "chevron.up" : "chevron.down")
                        .font(.system(size: 9, weight: .semibold))
                        .foregroundStyle(NomiPalette.text2)
                }
            }
            .frame(width: width, alignment: alignment)
        }
        .buttonStyle(.plain)
    }

    private var disagreementsCard: some View {
        VStack(alignment: .leading, spacing: 14) {
            HStack {
                Text("Where team & AI disagreed")
                    .font(.system(size: 15, weight: .semibold))
                    .foregroundStyle(NomiPalette.text)
                Spacer()
                if !disagreements.isEmpty {
                    NomiPill(text: "\(disagreements.count)", tone: .neutral)
                }
            }

            if disagreements.isEmpty {
                Text("No disagreements yet. Team votes and automated picks line up.")
                    .font(.system(size: 13))
                    .foregroundStyle(NomiPalette.text2)
                    .padding(.vertical, 8)
            } else {
                VStack(spacing: 0) {
                    ForEach(Array(disagreements.enumerated()), id: \.element.id) { index, item in
                        VStack(alignment: .leading, spacing: 8) {
                            HStack(spacing: 8) {
                                Text("\(item.itemA) vs \(item.itemB)")
                                    .font(.system(size: 13, weight: .semibold))
                                    .foregroundStyle(NomiPalette.text)
                                    .lineLimit(1)
                                Spacer(minLength: 8)
                                NomiPill(text: item.expertSplit, tone: .warn)
                            }

                            if let summary = item.summary, !summary.isEmpty {
                                Text(summary)
                                    .font(.system(size: 12))
                                    .foregroundStyle(NomiPalette.text2)
                            }

                            if !item.topReasons.isEmpty {
                                HStack(spacing: 6) {
                                    ForEach(item.topReasons, id: \.self) { reason in
                                        NomiPill(text: plainReasonLabel(reason), tone: .accent)
                                    }
                                }
                            }
                        }
                        .padding(.vertical, 12)
                        .frame(maxWidth: .infinity, alignment: .leading)

                        if index < disagreements.count - 1 {
                            Rectangle()
                                .fill(NomiPalette.border)
                                .frame(height: 1)
                        }
                    }
                }
            }
        }
        .nomiCard(padding: 18, cornerRadius: NomiRadius.lg)
    }

    private var reasonsCard: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Top reasons we passed")
                .font(.system(size: 15, weight: .semibold))
                .foregroundStyle(NomiPalette.text)

            if coachDigest.isEmpty {
                Text("No pass reasons logged yet. Add an optional reason when voting to surface patterns.")
                    .font(.system(size: 13))
                    .foregroundStyle(NomiPalette.text2)
                    .padding(.vertical, 8)
            } else {
                VStack(spacing: 0) {
                    ForEach(Array(coachDigest.enumerated()), id: \.element.id) { index, item in
                        VStack(alignment: .leading, spacing: 7) {
                            HStack(spacing: 8) {
                                Text(plainReasonLabel(item.tag))
                                    .font(.system(size: 13, weight: .semibold))
                                    .foregroundStyle(NomiPalette.text)
                                Spacer()
                                Text("\(item.count) · \(SoraFormatters.winRatePercent(item.share))")
                                    .font(.system(size: 12))
                                    .foregroundStyle(NomiPalette.text2)
                                    .monospacedDigit()
                            }

                            GeometryReader { geo in
                                ZStack(alignment: .leading) {
                                    Capsule()
                                        .fill(NomiPalette.surface2)
                                    Capsule()
                                        .fill(NomiPalette.accent)
                                        .frame(width: max(8, geo.size.width * min(1.0, max(0.0, item.share))))
                                }
                            }
                            .frame(height: 7)

                            if !item.recommendation.isEmpty {
                                Text(item.recommendation)
                                    .font(.system(size: 12))
                                    .foregroundStyle(NomiPalette.text2)
                            }
                        }
                        .padding(.vertical, 12)
                        .frame(maxWidth: .infinity, alignment: .leading)

                        if index < coachDigest.count - 1 {
                            Rectangle()
                                .fill(NomiPalette.border)
                                .frame(height: 1)
                        }
                    }
                }
            }
        }
        .nomiCard(padding: 18, cornerRadius: NomiRadius.lg)
    }

    private var sortedRankings: [LeaderboardRanking] {
        rankings.sorted { lhs, rhs in
            let ascendingOrder: Bool
            switch sortField {
            case .score:
                ascendingOrder = lhs.mu == rhs.mu ? lhs.name < rhs.name : lhs.mu < rhs.mu
            case .winRate:
                ascendingOrder = lhs.winRate == rhs.winRate ? lhs.mu < rhs.mu : lhs.winRate < rhs.winRate
            case .wins:
                ascendingOrder = lhs.wins == rhs.wins ? lhs.mu < rhs.mu : lhs.wins < rhs.wins
            }
            return sortAscending ? ascendingOrder : !ascendingOrder
        }
    }

    private var topRatedName: String {
        guard let leader = rankings.max(by: { $0.mu < $1.mu }) else { return "—" }
        return leader.name
    }

    private func plainReasonLabel(_ raw: String) -> String {
        if let tag = VoteReasonTag(rawValue: raw) {
            return tag.plainLabel
        }
        return raw
            .replacingOccurrences(of: "_", with: " ")
            .replacingOccurrences(of: "-", with: " ")
            .trimmingCharacters(in: .whitespacesAndNewlines)
            .capitalized
    }

    private func loadLeaderboard() async {
        isLoading = true
        errorMessage = nil
        defer { isLoading = false }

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
            errorMessage = client.friendlyErrorMessage(for: error)
        }
    }
}

private struct RankingRowView: View {
    let rank: Int
    let item: LeaderboardRanking
    @State private var isHovering = false

    var body: some View {
        HStack(spacing: 12) {
            Text("#\(rank)")
                .font(.system(size: 13, weight: .semibold))
                .foregroundStyle(rank == 1 ? NomiPalette.accentText : NomiPalette.text3)
                .monospacedDigit()
                .frame(width: 48, alignment: .leading)

            VStack(alignment: .leading, spacing: 2) {
                Text(item.name)
                    .font(.system(size: 13, weight: .semibold))
                    .foregroundStyle(NomiPalette.text)
                    .lineLimit(1)
                if let vertical = item.vertical, !vertical.isEmpty {
                    Text(vertical)
                        .font(.system(size: 12))
                        .foregroundStyle(NomiPalette.text3)
                        .lineLimit(1)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)

            TierBadge(tier: item.tier)
                .frame(width: 96, alignment: .leading)

            HStack(spacing: 4) {
                Text("\(Int(item.mu.rounded()))")
                    .font(.system(size: 13, weight: .semibold))
                    .foregroundStyle(NomiPalette.text)
                    .monospacedDigit()
                Text("± \(Int(item.phi.rounded()))")
                    .font(.system(size: 12))
                    .foregroundStyle(NomiPalette.text3)
                    .monospacedDigit()
            }
            .frame(width: 112, alignment: .trailing)

            Text(SoraFormatters.winRatePercent(item.winRate))
                .font(.system(size: 13, weight: .semibold))
                .foregroundStyle(item.winRate >= 0.65 ? NomiPalette.accentText : NomiPalette.text)
                .monospacedDigit()
                .frame(width: 88, alignment: .trailing)

            Text(recordLabel)
                .font(.system(size: 12))
                .foregroundStyle(NomiPalette.text2)
                .monospacedDigit()
                .frame(width: 92, alignment: .trailing)
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 12)
        .background(isHovering ? NomiPalette.surface2.opacity(0.45) : .clear)
        .onHover { isHovering = $0 }
    }

    private var recordLabel: String {
        if let ties = item.ties, ties > 0 {
            return "\(item.wins) / \(item.losses) / \(ties)"
        }
        return "\(item.wins) / \(item.losses)"
    }
}
