import SoraLabsCore
import SwiftUI

struct EvolutionLauncherView: View {
    let client: LabAPIClient

    @State private var generations: [GenerationSummary] = []
    @State private var gateReadiness: GateReadinessStatus = GateReadinessStatus()
    @State private var cliHelpers: [CliHelperCommand] = []
    @State private var isLoading: Bool = false
    @State private var errorMessage: String?
    @State private var copiedCommandID: String?

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                headerBar

                if let errorMessage {
                    Text(errorMessage)
                        .font(.system(size: 12))
                        .foregroundStyle(StudioPalette.amber)
                }

                if isLoading {
                    ProgressView("Loading generation ledger & gate status…")
                        .frame(maxWidth: .infinity, minHeight: 200)
                } else {
                    generationsGrid
                    gateReadinessCard
                    cliHelpersSection
                }
            }
            .padding(20)
        }
        .background(StudioPalette.canvas)
        .task {
            await loadGenerations()
        }
    }

    private var headerBar: some View {
        HStack {
            VStack(alignment: .leading, spacing: 2) {
                Text("Evolution Launcher & Gate Status")
                    .font(.system(size: 20, weight: .semibold))
                Text("Gen-0 / Gen-1 trajectory, Pass-1 diagnostic deltas, Tier-1 Expert promotion readiness, and CLI helpers.")
                    .font(.system(size: 12))
                    .foregroundStyle(StudioPalette.inkMuted)
            }
            Spacer()
            Button {
                Task { await loadGenerations() }
            } label: {
                Label("Refresh", systemImage: "arrow.clockwise")
            }
            .buttonStyle(.bordered)
        }
    }

    private var generationsGrid: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Generations & Pass-1 Diagnostic Deltas")
                .font(.system(size: 14, weight: .semibold))

            LazyVGrid(columns: [GridItem(.adaptive(minimum: 340), spacing: 14)], spacing: 14) {
                ForEach(generations) { gen in
                    VStack(alignment: .leading, spacing: 12) {
                        HStack {
                            Text(gen.genId)
                                .font(.system(size: 16, weight: .bold, design: .monospaced))
                            Text(gen.label)
                                .font(.system(size: 13, weight: .medium))
                                .foregroundStyle(StudioPalette.inkMuted)
                            Spacer()
                            statusPill(gen.status)
                        }

                        HStack(spacing: 12) {
                            metricTile(
                                title: "Train Mean",
                                value: String(format: "%.1f / 25", gen.trainMean),
                                delta: gen.trainDelta.map { SoraFormatters.signedDelta($0) }
                            )
                            metricTile(
                                title: "Holdout Mean",
                                value: String(format: "%.1f / 25", gen.holdoutMean),
                                delta: gen.holdoutDelta.map { SoraFormatters.signedDelta($0) }
                            )
                            metricTile(
                                title: "Pass-1 Diags",
                                value: "\(gen.pass1Diagnostics)",
                                delta: gen.pass1DiagnosticsDelta.map { SoraFormatters.signedIntDelta($0) },
                                invertDeltaColor: true
                            )
                        }

                        HStack(spacing: 10) {
                            Label(
                                gen.zeroWeedPassed ? "Zero-Weed Pass" : "Zero-Weed Fail",
                                systemImage: gen.zeroWeedPassed ? "checkmark.shield.fill" : "exclamationmark.triangle.fill"
                            )
                            .font(.system(size: 11, weight: .semibold))
                            .foregroundStyle(gen.zeroWeedPassed ? StudioPalette.emerald : StudioPalette.red)

                            if let ratio = gen.tokenRatio {
                                Text(String(format: "Token Ratio: %.2fx", ratio))
                                    .font(.system(size: 11, design: .monospaced))
                                    .monospacedDigit()
                                    .foregroundStyle(ratio <= 1.10 ? StudioPalette.inkMuted : StudioPalette.amber)
                            }
                        }

                        if let notes = gen.notes, !notes.isEmpty {
                            Text(notes)
                                .font(.system(size: 12))
                                .foregroundStyle(StudioPalette.inkMuted)
                        }
                    }
                    .studioCard(padding: 14)
                }
            }
        }
    }

    private var gateReadinessCard: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Label("Tier-1 Expert Gate Readiness", systemImage: "flag.checkered")
                    .font(.system(size: 14, weight: .semibold))
                Spacer()
                Text(gateReadiness.ready ? "READY TO PROMOTE" : "NEEDS MORE VOTES / CHECKS")
                    .font(.system(size: 11, weight: .bold, design: .monospaced))
                    .padding(.horizontal, 10)
                    .padding(.vertical, 4)
                    .foregroundStyle(gateReadiness.ready ? StudioPalette.emerald : StudioPalette.amber)
                    .background(
                        (gateReadiness.ready ? StudioPalette.emerald : StudioPalette.amber).opacity(0.14),
                        in: Capsule()
                    )
            }

            HStack(spacing: 16) {
                Text("\(gateReadiness.recordedVotes) / \(gateReadiness.minimumVotesRequired) expert votes")
                    .font(.system(size: 12, weight: .semibold, design: .monospaced))
                    .monospacedDigit()
                Text("Active Tier-1 Experts: \(gateReadiness.tier1ExpertsActive)")
                    .font(.system(size: 12, design: .monospaced))
                    .foregroundStyle(StudioPalette.inkMuted)
                Spacer()
            }

            ProgressView(
                value: Double(min(gateReadiness.recordedVotes, max(1, gateReadiness.minimumVotesRequired))),
                total: Double(max(1, gateReadiness.minimumVotesRequired))
            )
            .tint(gateReadiness.ready ? StudioPalette.emerald : StudioPalette.accent)

            ForEach(gateReadiness.checks) { check in
                HStack(spacing: 10) {
                    Image(systemName: check.passed ? "checkmark.circle.fill" : "xmark.circle.fill")
                        .foregroundStyle(check.passed ? StudioPalette.emerald : StudioPalette.red)
                    Text(check.name)
                        .font(.system(size: 12, weight: .semibold))
                    Spacer()
                    Text(check.detail)
                        .font(.system(size: 11, design: .monospaced))
                        .foregroundStyle(StudioPalette.inkMuted)
                }
                .padding(8)
                .background(StudioPalette.elevated.opacity(0.55), in: RoundedRectangle(cornerRadius: 8))
            }
        }
        .studioCard()
    }

    private var cliHelpersSection: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("CLI Command Helpers")
                .font(.system(size: 14, weight: .semibold))

            ForEach(cliHelpers) { helper in
                HStack(spacing: 12) {
                    VStack(alignment: .leading, spacing: 4) {
                        Text(helper.title)
                            .font(.system(size: 13, weight: .semibold))
                        Text(helper.description)
                            .font(.system(size: 11))
                            .foregroundStyle(StudioPalette.inkMuted)
                        Text(helper.command)
                            .font(.system(size: 11, design: .monospaced))
                            .foregroundStyle(StudioPalette.ink)
                            .textSelection(.enabled)
                            .padding(.top, 2)
                    }
                    Spacer()
                    let isCopied = copiedCommandID == helper.id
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
                        Label(isCopied ? "Copied" : "Copy", systemImage: isCopied ? "checkmark" : "doc.on.doc")
                    }
                    .buttonStyle(.bordered)
                }
                .padding(12)
                .background(StudioPalette.elevated.opacity(0.65), in: RoundedRectangle(cornerRadius: 10))
            }
        }
        .studioCard()
    }

    private func metricTile(
        title: String,
        value: String,
        delta: String?,
        invertDeltaColor: Bool = false
    ) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(title)
                .font(.system(size: 10, weight: .semibold))
                .foregroundStyle(StudioPalette.inkMuted)
            Text(value)
                .font(.system(size: 14, weight: .bold, design: .monospaced))
                .monospacedDigit()
            if let delta {
                let isNegative = delta.hasPrefix("-")
                let positiveTone = invertDeltaColor ? isNegative : !isNegative
                Text(delta)
                    .font(.system(size: 11, weight: .semibold, design: .monospaced))
                    .monospacedDigit()
                    .foregroundStyle(positiveTone ? StudioPalette.emerald : StudioPalette.amber)
            }
        }
        .padding(10)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(StudioPalette.elevated, in: RoundedRectangle(cornerRadius: 8))
    }

    private func statusPill(_ status: String) -> some View {
        let lower = status.lowercased()
        let tint: Color = lower == "champion"
            ? StudioPalette.emerald
            : (lower == "reverted" ? StudioPalette.red : StudioPalette.accent)
        return Text(status.uppercased())
            .font(.system(size: 10, weight: .bold, design: .monospaced))
            .padding(.horizontal, 8)
            .padding(.vertical, 3)
            .foregroundStyle(tint)
            .background(tint.opacity(0.14), in: Capsule())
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
            errorMessage = error.localizedDescription
            cliHelpers = SampleFixtures.generations.cliHelpers
        }
    }
}
