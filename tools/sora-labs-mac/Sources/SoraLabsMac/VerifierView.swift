import SoraLabsCore
import SwiftUI

struct VerifierView: View {
    let client: LabAPIClient

    @State private var mode: VerificationMode = .inspiredLayout
    @State private var referenceSlug: String = "obsidian-issue-tracker"
    @State private var referenceURL: String = "https://linear.app"
    @State private var candidatePath: String = ".sora-lab/runs/Gen-1/APP-02/output.pen"
    @State private var report: VerificationReport?
    @State private var isVerifying: Bool = false
    @State private var errorMessage: String?
    @State private var copiedPrompt: Bool = false

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                controlsHeader

                if let errorMessage {
                    Text(errorMessage)
                        .font(.system(size: 12))
                        .foregroundStyle(StudioPalette.red)
                }

                if isVerifying {
                    ProgressView("Running 5-dimension visual taste & fidelity verification…")
                        .frame(maxWidth: .infinity, minHeight: 240)
                } else if let report {
                    sideBySideComparator(report)
                    dimensionsSection(report)
                    deviationsSection(report)
                    visualIdentitySection(report)
                    fixPromptSection(report)
                } else {
                    VStack(spacing: 12) {
                        Image(systemName: "checkmark.seal")
                            .font(.system(size: 36))
                            .foregroundStyle(StudioPalette.accent)
                        Text("Taste Fidelity & Reference Verifier")
                            .font(.system(size: 18, weight: .semibold))
                        Text("Compare a built page or Sora .pen canvas against any Reference Brand in Clone Fidelity or Inspired Layout mode.")
                            .font(.system(size: 13))
                            .foregroundStyle(StudioPalette.inkMuted)
                    }
                    .frame(maxWidth: .infinity, minHeight: 260)
                }
            }
            .padding(20)
        }
        .background(StudioPalette.canvas)
        .onAppear {
            if report == nil && client.connectionState == .offlinePreview {
                report = SampleFixtures.verificationReport
            }
        }
    }

    private var controlsHeader: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text("Taste Verifier")
                        .font(.system(size: 20, weight: .semibold))
                    Text("Side-by-side Reference Brand vs Page You Built / Sora .pen audit.")
                        .font(.system(size: 12))
                        .foregroundStyle(StudioPalette.inkMuted)
                }
                Spacer()
                Picker("Verification Mode", selection: $mode) {
                    ForEach(VerificationMode.allCases) { item in
                        Text(item.label).tag(item)
                    }
                }
                .pickerStyle(.segmented)
                .frame(width: 280)
            }

            HStack(spacing: 10) {
                TextField("Reference slug (e.g. obsidian-issue-tracker)", text: $referenceSlug)
                    .textFieldStyle(.roundedBorder)
                    .frame(width: 230)

                TextField("Reference URL (optional)", text: $referenceURL)
                    .textFieldStyle(.roundedBorder)
                    .frame(width: 210)

                TextField("Candidate URL or .pen path", text: $candidatePath)
                    .textFieldStyle(.roundedBorder)
                    .font(.system(size: 12, design: .monospaced))

                Button {
                    Task { await runVerify() }
                } label: {
                    Label("Verify", systemImage: "checkmark.shield")
                }
                .buttonStyle(.borderedProminent)
                .tint(StudioPalette.accent)
                .disabled(isVerifying)

                if client.connectionState == .offlinePreview || report == nil {
                    Button("Load Sample") {
                        report = SampleFixtures.verificationReport
                        errorMessage = nil
                    }
                    .buttonStyle(.bordered)
                }
            }
        }
        .studioCard()
    }

    private func sideBySideComparator(_ report: VerificationReport) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Text("Side-by-Side Comparison")
                    .font(.system(size: 14, weight: .semibold))
                Spacer()
                Text(report.mode.label)
                    .font(.system(size: 11, weight: .medium, design: .monospaced))
                    .foregroundStyle(StudioPalette.inkMuted)
                AlignmentPercentPill(percent: report.overallAlignedPercent)
            }

            HStack(spacing: 16) {
                VStack(alignment: .leading, spacing: 8) {
                    HStack {
                        Text("REFERENCE BRAND")
                            .font(.system(size: 10, weight: .bold, design: .monospaced))
                            .foregroundStyle(StudioPalette.inkMuted)
                        Spacer()
                        Text(report.referenceName)
                            .font(.system(size: 12, weight: .semibold))
                    }
                    RenderPreviewCanvas(
                        title: report.referenceName,
                        subtitle: report.referenceURL ?? "Measured Taste Card",
                        imageURL: report.referencePreviewURL,
                        imageBase64: nil,
                        groundHex: "#09090B",
                        accentHex: "#5E6AD2",
                        mode: "dark",
                        tags: ["reference", report.mode.rawValue],
                        height: 220
                    )
                }
                .studioCard(padding: 12)

                VStack(alignment: .leading, spacing: 8) {
                    HStack {
                        Text("PAGE YOU BUILT / SORA .PEN")
                            .font(.system(size: 10, weight: .bold, design: .monospaced))
                            .foregroundStyle(StudioPalette.inkMuted)
                        Spacer()
                        Text(report.candidateLabel)
                            .font(.system(size: 12, weight: .semibold))
                    }
                    RenderPreviewCanvas(
                        title: report.candidateLabel,
                        subtitle: "Evaluated Artifact",
                        imageURL: report.candidatePreviewURL,
                        imageBase64: nil,
                        groundHex: "#0B0C10",
                        accentHex: "#3B82F6",
                        mode: "dark",
                        tags: ["candidate", "\(report.overallAlignedPercent)%"],
                        height: 220
                    )
                }
                .studioCard(padding: 12)
            }
        }
    }

    private func dimensionsSection(_ report: VerificationReport) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("5-Dimension Alignment Scores")
                .font(.system(size: 14, weight: .semibold))

            LazyVGrid(columns: [GridItem(.adaptive(minimum: 220), spacing: 10)], spacing: 10) {
                ForEach(report.dimensions) { dim in
                    VStack(alignment: .leading, spacing: 8) {
                        HStack {
                            Text(dim.dimension)
                                .font(.system(size: 13, weight: .semibold))
                            Spacer()
                            AlignmentPercentPill(percent: dim.alignedPercent)
                        }
                        Text("Ref: \(dim.referenceValue)")
                            .font(.system(size: 11, design: .monospaced))
                            .foregroundStyle(StudioPalette.inkMuted)
                        Text("Built: \(dim.candidateValue)")
                            .font(.system(size: 11, design: .monospaced))
                            .foregroundStyle(StudioPalette.ink)
                    }
                    .padding(12)
                    .background(StudioPalette.elevated, in: RoundedRectangle(cornerRadius: 10))
                    .overlay(RoundedRectangle(cornerRadius: 10).strokeBorder(StudioPalette.hairline, lineWidth: 1))
                }
            }
        }
        .studioCard()
    }

    private func deviationsSection(_ report: VerificationReport) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Flagged Deviations")
                .font(.system(size: 14, weight: .semibold))

            if report.deviations.isEmpty {
                Text("Zero unmapped deviations found.")
                    .font(.system(size: 12))
                    .foregroundStyle(StudioPalette.emerald)
            } else {
                ForEach(report.deviations) { dev in
                    HStack(alignment: .top, spacing: 10) {
                        Text(dev.category.uppercased())
                            .font(.system(size: 10, weight: .bold, design: .monospaced))
                            .foregroundStyle(StudioPalette.inkMuted)
                            .frame(width: 72, alignment: .leading)

                        VStack(alignment: .leading, spacing: 3) {
                            HStack(spacing: 8) {
                                Text(dev.label)
                                    .font(.system(size: 13, weight: .semibold))
                                if dev.notInReference {
                                    NotInReferenceBadge()
                                }
                            }
                            Text(dev.detail)
                                .font(.system(size: 12))
                                .foregroundStyle(StudioPalette.inkMuted)
                        }
                        Spacer()
                    }
                    .padding(10)
                    .background(StudioPalette.elevated.opacity(0.65), in: RoundedRectangle(cornerRadius: 8))
                }
            }
        }
        .studioCard()
    }

    private func visualIdentitySection(_ report: VerificationReport) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Visual Identity · 4-Axis Critique")
                .font(.system(size: 14, weight: .semibold))

            ForEach(report.visualIdentity) { axis in
                HStack(spacing: 12) {
                    Text(axis.axis)
                        .font(.system(size: 12, weight: .semibold))
                        .frame(width: 140, alignment: .leading)
                    Text(axis.referenceObservation)
                        .font(.system(size: 11))
                        .foregroundStyle(StudioPalette.inkMuted)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    Text(axis.candidateObservation)
                        .font(.system(size: 11))
                        .frame(maxWidth: .infinity, alignment: .leading)
                    AlignmentPercentPill(percent: axis.alignedPercent)
                    Text(axis.verdict)
                        .font(.system(size: 11, weight: .medium, design: .monospaced))
                        .frame(width: 130, alignment: .trailing)
                }
                .padding(10)
                .background(StudioPalette.elevated.opacity(0.55), in: RoundedRectangle(cornerRadius: 8))
            }
        }
        .studioCard()
    }

    private func fixPromptSection(_ report: VerificationReport) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Label("Fix Patch Prompt", systemImage: "wrench.and.screwdriver")
                    .font(.system(size: 14, weight: .semibold))
                Spacer()
                Button {
                    ClipboardHelper.copy(report.fixPatchPrompt)
                    copiedPrompt = true
                    Task {
                        try? await Task.sleep(for: .seconds(2))
                        copiedPrompt = false
                    }
                } label: {
                    Label(copiedPrompt ? "Copied!" : "Copy Fix Prompt", systemImage: copiedPrompt ? "checkmark" : "doc.on.doc")
                }
                .buttonStyle(.borderedProminent)
                .tint(copiedPrompt ? StudioPalette.emerald : StudioPalette.accent)
            }

            Text(report.fixPatchPrompt)
                .font(.system(size: 12, design: .monospaced))
                .textSelection(.enabled)
                .padding(12)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(StudioPalette.elevated, in: RoundedRectangle(cornerRadius: 8))
        }
        .studioCard()
    }

    private func runVerify() async {
        isVerifying = true
        defer { isVerifying = false }
        errorMessage = nil

        if client.connectionState == .offlinePreview {
            let sample = SampleFixtures.verificationReport
            report = VerificationReport(
                id: sample.id,
                mode: mode,
                referenceName: sample.referenceName,
                referenceURL: sample.referenceURL,
                candidateLabel: candidatePath,
                overallAlignedPercent: sample.overallAlignedPercent,
                dimensions: sample.dimensions,
                deviations: sample.deviations,
                visualIdentity: sample.visualIdentity,
                fixPatchPrompt: sample.fixPatchPrompt
            )
            return
        }

        do {
            report = try await client.runVerify(
                referenceSlug: referenceSlug,
                referenceURL: referenceURL.isEmpty ? nil : referenceURL,
                candidatePath: candidatePath,
                mode: mode
            )
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}
