import SoraLabsCore
import SwiftUI

struct EvolutionLauncherView: View {
    let client: LabAPIClient
    var embedded: Bool = false

    @State private var generations: [GenerationSummary] = []
    @State private var gateReadiness = GateReadinessStatus()
    @State private var cliHelpers: [CliHelperCommand] = []
    @State private var isLoading = false
    @State private var errorMessage: String?
    @State private var copiedCommandID: String?
    @State private var showCommands = false

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                headerRow

                if let errorMessage {
                    HStack(spacing: 8) {
                        Image(systemName: "exclamationmark.triangle")
                            .font(.system(size: 12, weight: .semibold))
                        Text(errorMessage)
                            .font(.system(size: 12.5))
                    }
                    .foregroundStyle(NomiPalette.warn)
                    .padding(.horizontal, 12)
                    .padding(.vertical, 8)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(
                        NomiPalette.warnSoft,
                        in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                    )
                }

                if isLoading && generations.isEmpty {
                    VStack(spacing: 10) {
                        ProgressView()
                        Text("Loading Sora progress…")
                            .font(.system(size: 13))
                            .foregroundStyle(NomiPalette.text2)
                    }
                    .frame(maxWidth: .infinity, minHeight: 220)
                } else {
                    generationsComparison
                    promotionGateCard
                    terminalCommandsDisclosure
                }
            }
            .padding(embedded ? 0 : 24)
            .padding(.bottom, 24)
        }
        .background(embedded ? Color.clear : NomiPalette.bg)
        .task {
            await loadGenerations()
        }
    }

    @ViewBuilder
    private var headerRow: some View {
        if embedded {
            HStack {
                Text("Baseline vs current")
                    .font(.system(size: 14.5, weight: .semibold))
                    .foregroundStyle(NomiPalette.text)
                Spacer()
                Button {
                    Task { await loadGenerations() }
                } label: {
                    Label("Refresh", systemImage: "arrow.clockwise")
                }
                .buttonStyle(NomiButtonStyle(variant: .secondary, size: .compact))
            }
        } else {
            NomiSectionHeader(
                title: "Sora progress",
                subtitle: "Compare baseline and current builds and review team promotion readiness."
            ) {
                Button {
                    Task { await loadGenerations() }
                } label: {
                    Label("Refresh", systemImage: "arrow.clockwise")
                }
                .buttonStyle(NomiButtonStyle(variant: .secondary, size: .compact))
            }
        }
    }

    private var generationsComparison: some View {
        LazyVGrid(columns: [GridItem(.adaptive(minimum: 340), spacing: 14)], spacing: 14) {
            ForEach(generations) { gen in
                VStack(alignment: .leading, spacing: 14) {
                    HStack(alignment: .center, spacing: 8) {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(gen.genId)
                                .font(.system(size: 16, weight: .semibold))
                                .foregroundStyle(NomiPalette.text)
                            Text(gen.label)
                                .font(.system(size: 12.5))
                                .foregroundStyle(NomiPalette.text2)
                        }
                        Spacer()
                        statusBadge(gen.status)
                    }

                    LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 10) {
                        metricTile(
                            title: "Visual score",
                            value: String(format: "%.1f / 25", gen.trainMean),
                            delta: gen.trainDelta.map { SoraFormatters.signedDelta($0) }
                        )
                        metricTile(
                            title: "New test score",
                            value: String(format: "%.1f / 25", gen.holdoutMean),
                            delta: gen.holdoutDelta.map { SoraFormatters.signedDelta($0) }
                        )
                        metricTile(
                            title: "First-pass issues",
                            value: "\(gen.pass1Diagnostics)",
                            delta: gen.pass1DiagnosticsDelta.map { SoraFormatters.signedIntDelta($0) },
                            invertDeltaColor: true
                        )
                        metricTile(
                            title: "Quality checks",
                            value: gen.zeroWeedPassed ? "Passed" : "Needs attention",
                            delta: nil,
                            valueTone: gen.zeroWeedPassed ? NomiPalette.accentText : NomiPalette.danger
                        )
                    }

                    if let notes = gen.notes, !notes.isEmpty {
                        Text(notes)
                            .font(.system(size: 12.5))
                            .foregroundStyle(NomiPalette.text2)
                    }
                }
                .nomiCard(padding: 16, cornerRadius: NomiRadius.lg)
            }
        }
    }

    private var promotionGateCard: some View {
        let total = max(1, gateReadiness.minimumVotesRequired)
        let current = min(gateReadiness.recordedVotes, total)
        let progress = Double(current) / Double(total)

        return VStack(alignment: .leading, spacing: 14) {
            HStack(alignment: .center) {
                VStack(alignment: .leading, spacing: 2) {
                    Text("Team promotion gate")
                        .font(.system(size: 15, weight: .semibold))
                        .foregroundStyle(NomiPalette.text)
                    Text("\(gateReadiness.recordedVotes) of \(gateReadiness.minimumVotesRequired) votes recorded · \(gateReadiness.tier1ExpertsActive) active reviewers")
                        .font(.system(size: 12.5))
                        .monospacedDigit()
                        .foregroundStyle(NomiPalette.text2)
                }
                Spacer()
                NomiPill(
                    text: gateReadiness.ready ? "Ready to promote" : "Waiting on votes",
                    icon: gateReadiness.ready ? "checkmark.circle.fill" : "clock",
                    tone: gateReadiness.ready ? .accent : .warn
                )
            }

            GeometryReader { proxy in
                ZStack(alignment: .leading) {
                    Capsule()
                        .fill(NomiPalette.surface2)
                        .frame(height: 8)
                    Capsule()
                        .fill(gateReadiness.ready ? NomiPalette.accent : NomiPalette.warn)
                        .frame(width: max(8, proxy.size.width * progress), height: 8)
                }
            }
            .frame(height: 8)

            if !gateReadiness.checks.isEmpty {
                VStack(spacing: 6) {
                    ForEach(gateReadiness.checks) { check in
                        HStack(spacing: 10) {
                            Image(systemName: check.passed ? "checkmark.circle.fill" : "circle")
                                .font(.system(size: 13))
                                .foregroundStyle(check.passed ? NomiPalette.accent : NomiPalette.warn)
                            Text(check.name)
                                .font(.system(size: 12.5, weight: .medium))
                                .foregroundStyle(NomiPalette.text)
                            Spacer(minLength: 8)
                            Text(check.detail)
                                .font(.system(size: 12))
                                .foregroundStyle(NomiPalette.text2)
                                .lineLimit(1)
                        }
                        .padding(.horizontal, 12)
                        .padding(.vertical, 9)
                        .background(
                            NomiPalette.surface2.opacity(0.6),
                            in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                        )
                    }
                }
            }
        }
        .nomiCard(padding: 18, cornerRadius: NomiRadius.lg)
    }

    private var terminalCommandsDisclosure: some View {
        DisclosureGroup(isExpanded: $showCommands) {
            VStack(spacing: 8) {
                ForEach(cliHelpers) { helper in
                    let isCopied = copiedCommandID == helper.id
                    HStack(alignment: .top, spacing: 12) {
                        VStack(alignment: .leading, spacing: 3) {
                            Text(helper.title)
                                .font(.system(size: 13, weight: .semibold))
                                .foregroundStyle(NomiPalette.text)
                            Text(helper.description)
                                .font(.system(size: 12))
                                .foregroundStyle(NomiPalette.text2)
                            Text(helper.command)
                                .font(.system(size: 11.5, design: .monospaced))
                                .foregroundStyle(NomiPalette.text)
                                .textSelection(.enabled)
                                .padding(.top, 2)
                        }
                        Spacer(minLength: 8)
                        Button {
                            ClipboardHelper.copy(helper.command)
                            copiedCommandID = helper.id
                            Task {
                                try? await Task.sleep(for: .seconds(2))
                                if copiedCommandID == helper.id {
                                    copiedCommandID = nil
                                }
                            }
                        } label: {
                            Label(
                                isCopied ? "Copied" : "Copy",
                                systemImage: isCopied ? "checkmark" : "doc.on.doc"
                            )
                        }
                        .buttonStyle(NomiButtonStyle(variant: .secondary, size: .compact))
                    }
                    .padding(12)
                    .background(
                        NomiPalette.surface2.opacity(0.65),
                        in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                    )
                }
            }
            .padding(.top, 10)
        } label: {
            Text("Terminal commands")
                .font(.system(size: 13.5, weight: .semibold))
                .foregroundStyle(NomiPalette.text)
        }
        .nomiCard(padding: 16, cornerRadius: NomiRadius.lg)
    }

    private func metricTile(
        title: String,
        value: String,
        delta: String?,
        invertDeltaColor: Bool = false,
        valueTone: Color = NomiPalette.text
    ) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(title)
                .font(.system(size: 11.5, weight: .medium))
                .foregroundStyle(NomiPalette.text2)
            Text(value)
                .font(.system(size: 15, weight: .semibold))
                .monospacedDigit()
                .foregroundStyle(valueTone)
                .lineLimit(1)
            if let delta {
                let isNegative = delta.hasPrefix("-")
                let isGood = invertDeltaColor ? isNegative : !isNegative
                Text(delta)
                    .font(.system(size: 11.5, weight: .semibold))
                    .monospacedDigit()
                    .foregroundStyle(isGood ? NomiPalette.accentText : NomiPalette.warn)
            }
        }
        .padding(11)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(
            NomiPalette.surface2.opacity(0.72),
            in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
        )
    }

    private func statusBadge(_ status: String) -> some View {
        let lower = status.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let label: String
        let tone: NomiPillTone
        switch lower {
        case "champion", "current":
            label = "Current best"
            tone = .accent
        case "reverted":
            label = "Reverted"
            tone = .danger
        case "baseline":
            label = "Baseline"
            tone = .neutral
        default:
            label = status.capitalized
            tone = .info
        }
        return NomiPill(text: label, tone: tone)
    }

    private func loadGenerations() async {
        isLoading = true
        defer { isLoading = false }
        errorMessage = nil

        if client.connectionState == .offlinePreview {
            let fixture = SampleFixtures.generations
            generations = fixture.generations
            gateReadiness = fixture.gateReadiness
            cliHelpers = fixture.cliHelpers
            return
        }

        do {
            let response = try await client.fetchGenerations()
            generations = response.generations
            gateReadiness = response.gateReadiness
            cliHelpers = response.cliHelpers
        } catch {
            errorMessage = client.friendlyErrorMessage(for: error)
            cliHelpers = SampleFixtures.generations.cliHelpers
        }
    }
}
