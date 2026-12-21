import SoraLabsCore
import SwiftUI

private enum CheckBuildTab: String, CaseIterable, Identifiable {
    case verify = "Verify a page"
    case progress = "Sora progress"

    var id: String { rawValue }
}

struct VerifierView: View {
    let client: LabAPIClient

    @State private var selectedTab: CheckBuildTab = .verify
    @State private var savedReports: [VerificationReport] = []
    @State private var selectedReportKey: String?
    @State private var references: [ReferenceSummary] = []
    @State private var isLoading = false
    @State private var errorMessage: String?
    @State private var showNewCheckSheet = false
    @State private var copiedPrompt = false

    private var selectedReport: VerificationReport? {
        guard !savedReports.isEmpty else { return nil }
        if let key = selectedReportKey,
           let match = savedReports.first(where: { reportKey($0) == key }) {
            return match
        }
        return savedReports.first
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            NomiSectionHeader(
                title: "Check a build",
                subtitle: "Compare a built page against a reference, or check Sora's progress."
            ) {
                tabSwitcher
            }

            if selectedTab == .progress {
                EvolutionLauncherView(client: client, embedded: true)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                verifyWorkspace
            }
        }
        .padding(24)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .background(NomiPalette.bg)
        .sheet(isPresented: $showNewCheckSheet) {
            NewCheckSheet(
                client: client,
                references: references,
                onCompleted: { newReport in
                    savedReports.insert(newReport, at: 0)
                    selectedReportKey = reportKey(newReport)
                    showNewCheckSheet = false
                },
                onDismiss: {
                    showNewCheckSheet = false
                }
            )
        }
        .task {
            await loadInitialData()
        }
    }

    private var tabSwitcher: some View {
        HStack(spacing: 2) {
            ForEach(CheckBuildTab.allCases) { tab in
                let isActive = selectedTab == tab
                Button {
                    selectedTab = tab
                } label: {
                    Text(tab.rawValue)
                        .font(.system(size: 12.5, weight: isActive ? .semibold : .medium))
                        .padding(.horizontal, 14)
                        .padding(.vertical, 6)
                        .foregroundStyle(isActive ? NomiPalette.text : NomiPalette.text2)
                        .background(
                            isActive ? NomiPalette.surface : Color.clear,
                            in: RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                        )
                        .overlay(
                            RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                                .strokeBorder(isActive ? NomiPalette.border : Color.clear, lineWidth: 1)
                        )
                }
                .buttonStyle(.plain)
            }
        }
        .padding(3)
        .background(
            NomiPalette.surface2,
            in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
        )
        .overlay(
            RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                .strokeBorder(NomiPalette.border, lineWidth: 1)
        )
    }

    private var verifyWorkspace: some View {
        HStack(alignment: .top, spacing: 16) {
            reportsRail
                .frame(width: 272)
                .frame(maxHeight: .infinity)

            Group {
                if isLoading && savedReports.isEmpty {
                    VStack(spacing: 10) {
                        ProgressView()
                        Text("Loading saved build checks…")
                            .font(.system(size: 13))
                            .foregroundStyle(NomiPalette.text2)
                    }
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else if let report = selectedReport {
                    reportDetailPane(report)
                } else {
                    VStack(spacing: 12) {
                        if let errorMessage {
                            Text(errorMessage)
                                .font(.system(size: 12.5))
                                .foregroundStyle(NomiPalette.warn)
                        }
                        NomiEmptyState(
                            icon: "checkmark.shield",
                            title: "No checks yet",
                            message: "Pick a reference site and compare your built page or layout file against it.",
                            actionTitle: "New check",
                            action: { showNewCheckSheet = true }
                        )
                        .frame(maxWidth: 440)
                    }
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
    }

    private var reportsRail: some View {
        VStack(alignment: .leading, spacing: 12) {
            Button {
                showNewCheckSheet = true
            } label: {
                Label("New check", systemImage: "plus")
                    .frame(maxWidth: .infinity)
            }
            .buttonStyle(NomiButtonStyle(variant: .primary, size: .regular))

            if let errorMessage, !savedReports.isEmpty {
                Text(errorMessage)
                    .font(.system(size: 11.5))
                    .foregroundStyle(NomiPalette.warn)
            }

            if savedReports.isEmpty && !isLoading {
                Text("Saved checks will appear here.")
                    .font(.system(size: 12))
                    .foregroundStyle(NomiPalette.text3)
                    .padding(.vertical, 12)
                    .frame(maxWidth: .infinity, alignment: .center)
            } else {
                ScrollView {
                    VStack(spacing: 6) {
                        ForEach(Array(savedReports.enumerated()), id: \.offset) { _, report in
                            let key = reportKey(report)
                            let isActive = selectedReport.map { reportKey($0) == key } ?? false
                            SavedReportRow(
                                report: report,
                                isSelected: isActive
                            ) {
                                selectedReportKey = key
                                copiedPrompt = false
                            }
                        }
                    }
                }
            }

            Spacer(minLength: 0)
        }
        .nomiCard(padding: 12, cornerRadius: NomiRadius.lg)
    }

    private func reportDetailPane(_ report: VerificationReport) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                overallHeaderCard(report)
                sideBySideCard(report)
                dimensionsCard(report)
                deviationsCard(report)
                visualIdentityCard(report)
                fixInstructionsCard(report)
            }
            .padding(.bottom, 24)
        }
    }

    private func overallHeaderCard(_ report: VerificationReport) -> some View {
        HStack(alignment: .center, spacing: 16) {
            VStack(alignment: .leading, spacing: 4) {
                HStack(spacing: 10) {
                    Text("\(report.overallAlignedPercent)% match")
                        .font(.system(size: 24, weight: .semibold))
                        .monospacedDigit()
                        .foregroundStyle(NomiPalette.text)
                    NomiPill(text: report.mode.plainLabel, tone: .neutral)
                }
                Text("\(report.referenceName) vs \(report.candidateLabel)")
                    .font(.system(size: 13))
                    .foregroundStyle(NomiPalette.text2)
                    .lineLimit(1)
            }
            Spacer(minLength: 12)
            AlignmentPercentPill(percent: report.overallAlignedPercent)
        }
        .nomiCard(padding: 18, cornerRadius: NomiRadius.lg)
    }

    private func sideBySideCard(_ report: VerificationReport) -> some View {
        HStack(spacing: 14) {
            VStack(alignment: .leading, spacing: 8) {
                HStack {
                    Text("Reference")
                        .font(.system(size: 13, weight: .semibold))
                        .foregroundStyle(NomiPalette.text)
                    Spacer()
                    Text(report.referenceName)
                        .font(.system(size: 12))
                        .foregroundStyle(NomiPalette.text2)
                        .lineLimit(1)
                }
                NomiMediaFrame(
                    client: client,
                    imageURL: report.referencePreviewURL,
                    imageBase64: nil,
                    title: report.referenceName,
                    subtitle: report.referenceURL ?? "Reference site",
                    groundHex: nil,
                    accentHex: nil,
                    mode: nil,
                    height: 220,
                    aspectFill: false
                )
            }
            .nomiCard(padding: 14, cornerRadius: NomiRadius.lg)

            VStack(alignment: .leading, spacing: 8) {
                HStack {
                    Text("Your build")
                        .font(.system(size: 13, weight: .semibold))
                        .foregroundStyle(NomiPalette.text)
                    Spacer()
                    Text(report.candidateLabel)
                        .font(.system(size: 12))
                        .foregroundStyle(NomiPalette.text2)
                        .lineLimit(1)
                }
                NomiMediaFrame(
                    client: client,
                    imageURL: report.candidatePreviewURL,
                    imageBase64: nil,
                    title: report.candidateLabel,
                    subtitle: "Checked page",
                    groundHex: nil,
                    accentHex: nil,
                    mode: nil,
                    height: 220,
                    aspectFill: false
                )
            }
            .nomiCard(padding: 14, cornerRadius: NomiRadius.lg)
        }
    }

    private func dimensionsCard(_ report: VerificationReport) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Breakdown")
                .font(.system(size: 14.5, weight: .semibold))
                .foregroundStyle(NomiPalette.text)

            LazyVGrid(columns: [GridItem(.adaptive(minimum: 220), spacing: 10)], spacing: 10) {
                ForEach(report.dimensions) { dim in
                    VStack(alignment: .leading, spacing: 8) {
                        HStack(spacing: 8) {
                            Text(friendlyDimensionTitle(dim.dimension))
                                .font(.system(size: 13, weight: .semibold))
                                .foregroundStyle(NomiPalette.text)
                                .lineLimit(1)
                            Spacer(minLength: 4)
                            AlignmentPercentPill(percent: dim.alignedPercent)
                        }
                        if !dim.referenceValue.isEmpty {
                            Text("Ref: \(dim.referenceValue)")
                                .font(.system(size: 11.5))
                                .foregroundStyle(NomiPalette.text2)
                                .lineLimit(2)
                        }
                        if !dim.candidateValue.isEmpty {
                            Text("Built: \(dim.candidateValue)")
                                .font(.system(size: 11.5))
                                .foregroundStyle(NomiPalette.text)
                                .lineLimit(2)
                        }
                    }
                    .padding(12)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(
                        NomiPalette.surface2.opacity(0.65),
                        in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                    )
                    .overlay(
                        RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                            .strokeBorder(NomiPalette.border, lineWidth: 1)
                    )
                }
            }
        }
        .nomiCard(padding: 16, cornerRadius: NomiRadius.lg)
    }

    private func deviationsCard(_ report: VerificationReport) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Flagged differences")
                .font(.system(size: 14.5, weight: .semibold))
                .foregroundStyle(NomiPalette.text)

            if report.deviations.isEmpty {
                HStack(spacing: 8) {
                    Image(systemName: "checkmark.circle.fill")
                        .foregroundStyle(NomiPalette.accent)
                    Text("No unexpected differences found.")
                        .font(.system(size: 13))
                        .foregroundStyle(NomiPalette.text2)
                }
            } else {
                VStack(spacing: 8) {
                    ForEach(report.deviations) { deviation in
                        HStack(alignment: .top, spacing: 12) {
                            Text(deviation.category.capitalized)
                                .font(.system(size: 11.5, weight: .semibold))
                                .foregroundStyle(NomiPalette.text2)
                                .frame(width: 72, alignment: .leading)

                            VStack(alignment: .leading, spacing: 3) {
                                HStack(spacing: 8) {
                                    Text(deviation.label)
                                        .font(.system(size: 13, weight: .semibold))
                                        .foregroundStyle(NomiPalette.text)
                                    if deviation.notInReference {
                                        NotInReferenceBadge(text: "Not in reference")
                                    }
                                }
                                Text(deviation.detail)
                                    .font(.system(size: 12.5))
                                    .foregroundStyle(NomiPalette.text2)
                            }
                            Spacer(minLength: 0)
                        }
                        .padding(12)
                        .background(
                            NomiPalette.surface2.opacity(0.6),
                            in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                        )
                    }
                }
            }
        }
        .nomiCard(padding: 16, cornerRadius: NomiRadius.lg)
    }

    private func visualIdentityCard(_ report: VerificationReport) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Visual identity notes")
                .font(.system(size: 14.5, weight: .semibold))
                .foregroundStyle(NomiPalette.text)

            if report.visualIdentity.isEmpty {
                Text("No extra identity notes recorded for this check.")
                    .font(.system(size: 12.5))
                    .foregroundStyle(NomiPalette.text2)
            } else {
                VStack(spacing: 8) {
                    ForEach(report.visualIdentity) { axis in
                        HStack(alignment: .top, spacing: 12) {
                            VStack(alignment: .leading, spacing: 2) {
                                Text(axis.axis)
                                    .font(.system(size: 13, weight: .semibold))
                                    .foregroundStyle(NomiPalette.text)
                                if !axis.verdict.isEmpty {
                                    Text(axis.verdict)
                                        .font(.system(size: 11.5))
                                        .foregroundStyle(NomiPalette.text2)
                                }
                            }
                            .frame(width: 140, alignment: .leading)

                            VStack(alignment: .leading, spacing: 3) {
                                Text(axis.referenceObservation)
                                    .font(.system(size: 12))
                                    .foregroundStyle(NomiPalette.text2)
                                Text(axis.candidateObservation)
                                    .font(.system(size: 12))
                                    .foregroundStyle(NomiPalette.text)
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)

                            AlignmentPercentPill(percent: axis.alignedPercent)
                        }
                        .padding(12)
                        .background(
                            NomiPalette.surface2.opacity(0.6),
                            in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                        )
                    }
                }
            }
        }
        .nomiCard(padding: 16, cornerRadius: NomiRadius.lg)
    }

    private func fixInstructionsCard(_ report: VerificationReport) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Text("Fix instructions")
                    .font(.system(size: 14.5, weight: .semibold))
                    .foregroundStyle(NomiPalette.text)
                Spacer()
                Button {
                    ClipboardHelper.copy(report.fixPatchPrompt)
                    copiedPrompt = true
                    Task {
                        try? await Task.sleep(for: .seconds(2))
                        copiedPrompt = false
                    }
                } label: {
                    Label(
                        copiedPrompt ? "Copied" : "Copy fix instructions",
                        systemImage: copiedPrompt ? "checkmark" : "doc.on.doc"
                    )
                }
                .buttonStyle(NomiButtonStyle(variant: .primary, size: .compact))
            }

            Text(report.fixPatchPrompt.isEmpty ? "No fixes suggested for this check." : report.fixPatchPrompt)
                .font(.system(size: 12.5))
                .foregroundStyle(NomiPalette.text)
                .textSelection(.enabled)
                .padding(14)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(
                    NomiPalette.surface2.opacity(0.75),
                    in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                )
        }
        .nomiCard(padding: 16, cornerRadius: NomiRadius.lg)
    }

    private func friendlyDimensionTitle(_ raw: String) -> String {
        let lower = raw.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        if lower.contains("palette") || lower.contains("color") || lower.contains("colour") {
            return "Colors"
        }
        if lower.contains("typo") || lower.contains("font") {
            return "Typography"
        }
        if lower.contains("layout") || lower.contains("spacing") {
            return "Layout"
        }
        if lower.contains("surface") || lower.contains("material") {
            return "Surfaces"
        }
        if lower.contains("shadow") || lower.contains("elevation") {
            return "Shadows"
        }
        return raw
    }

    private func reportKey(_ report: VerificationReport) -> String {
        if let id = report.id, !id.isEmpty {
            return id
        }
        return "\(report.referenceName)-\(report.candidateLabel)-\(report.mode.rawValue)"
    }

    private func loadInitialData() async {
        isLoading = true
        defer { isLoading = false }
        errorMessage = nil

        if client.connectionState == .offlinePreview {
            references = SampleFixtures.references.references
            savedReports = [SampleFixtures.verificationReport]
            selectedReportKey = reportKey(SampleFixtures.verificationReport)
            return
        }

        async let verificationsTask = client.fetchVerifications()
        async let referencesTask = client.fetchReferences()

        do {
            let verifications = try await verificationsTask
            savedReports = verifications.verifications
            if selectedReportKey == nil, let first = savedReports.first {
                selectedReportKey = reportKey(first)
            }
        } catch {
            errorMessage = client.friendlyErrorMessage(for: error)
        }

        if let refsResponse = try? await referencesTask {
            references = refsResponse.references
        }
    }
}

private struct SavedReportRow: View {
    let report: VerificationReport
    let isSelected: Bool
    let action: () -> Void

    @State private var isHovering = false

    var body: some View {
        Button(action: action) {
            VStack(alignment: .leading, spacing: 6) {
                Text("\(report.referenceName) vs \(report.candidateLabel)")
                    .font(.system(size: 12.5, weight: .semibold))
                    .foregroundStyle(isSelected ? NomiPalette.accentText : NomiPalette.text)
                    .lineLimit(2)
                    .multilineTextAlignment(.leading)

                HStack(spacing: 6) {
                    Text(report.mode.plainLabel)
                        .font(.system(size: 11))
                        .foregroundStyle(isSelected ? NomiPalette.accentText.opacity(0.85) : NomiPalette.text2)
                        .lineLimit(1)
                    Spacer(minLength: 4)
                    AlignmentPercentPill(percent: report.overallAlignedPercent)
                }
            }
            .padding(10)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(
                rowBackground,
                in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
            )
            .overlay(
                RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                    .strokeBorder(isSelected ? NomiPalette.accent.opacity(0.24) : NomiPalette.border, lineWidth: 1)
            )
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .onHover { isHovering = $0 }
    }

    private var rowBackground: Color {
        if isSelected {
            return NomiPalette.accentSoft
        }
        return isHovering ? NomiPalette.surface2 : Color.clear
    }
}

private struct NewCheckSheet: View {
    let client: LabAPIClient
    let references: [ReferenceSummary]
    let onCompleted: (VerificationReport) -> Void
    let onDismiss: () -> Void

    @State private var selectedSlug = ""
    @State private var searchFilter = ""
    @State private var mode: VerificationMode = .inspiredLayout
    @State private var candidatePath = ""
    @State private var isRunning = false
    @State private var validationMessage: String?

    private var filteredReferences: [ReferenceSummary] {
        let query = searchFilter.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard !query.isEmpty else { return references }
        return references.filter { ref in
            ref.name.lowercased().contains(query) ||
                ref.vertical.lowercased().contains(query) ||
                ref.slug.lowercased().contains(query)
        }
    }

    private var selectedReference: ReferenceSummary? {
        references.first(where: { $0.slug == selectedSlug })
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 18) {
            HStack(alignment: .top) {
                VStack(alignment: .leading, spacing: 3) {
                    Text("New build check")
                        .font(.system(size: 18, weight: .semibold))
                        .foregroundStyle(NomiPalette.text)
                    Text("Choose a reference site and enter the page URL or .pen file to compare.")
                        .font(.system(size: 12.5))
                        .foregroundStyle(NomiPalette.text2)
                }
                Spacer()
                Button {
                    onDismiss()
                } label: {
                    Image(systemName: "xmark")
                        .font(.system(size: 12, weight: .semibold))
                }
                .buttonStyle(NomiButtonStyle(variant: .ghost, size: .compact))
                .keyboardShortcut(.cancelAction)
            }

            VStack(alignment: .leading, spacing: 14) {
                VStack(alignment: .leading, spacing: 6) {
                    Text("Reference site")
                        .font(.system(size: 12, weight: .semibold))
                        .foregroundStyle(NomiPalette.text2)

                    TextField("Filter sites by name or category…", text: $searchFilter)
                        .textFieldStyle(.plain)
                        .font(.system(size: 12.5))
                        .padding(.horizontal, 10)
                        .padding(.vertical, 7)
                        .background(NomiPalette.surface2, in: RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous))
                        .overlay(RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous).strokeBorder(NomiPalette.border, lineWidth: 1))

                    Picker("Reference site", selection: $selectedSlug) {
                        if filteredReferences.isEmpty {
                            Text("No matching sites").tag("")
                        } else {
                            ForEach(filteredReferences) { ref in
                                Text("\(ref.name) · \(ref.vertical)").tag(ref.slug)
                            }
                        }
                    }
                    .labelsHidden()
                    .frame(maxWidth: .infinity, alignment: .leading)
                }

                VStack(alignment: .leading, spacing: 6) {
                    Text("Comparison mode")
                        .font(.system(size: 12, weight: .semibold))
                        .foregroundStyle(NomiPalette.text2)

                    HStack(spacing: 4) {
                        ForEach([VerificationMode.inspiredLayout, .clone]) { option in
                            let isActive = mode == option
                            Button {
                                mode = option
                            } label: {
                                Text(option.plainLabel)
                                    .font(.system(size: 12.5, weight: isActive ? .semibold : .medium))
                                    .frame(maxWidth: .infinity)
                                    .padding(.vertical, 7)
                                    .foregroundStyle(isActive ? NomiPalette.accentText : NomiPalette.text2)
                                    .background(
                                        isActive ? NomiPalette.accentSoft : Color.clear,
                                        in: RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                                    )
                            }
                            .buttonStyle(.plain)
                        }
                    }
                    .padding(3)
                    .background(NomiPalette.surface2, in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous))
                    .overlay(RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous).strokeBorder(NomiPalette.border, lineWidth: 1))
                }

                VStack(alignment: .leading, spacing: 6) {
                    Text("Built page URL or .pen path")
                        .font(.system(size: 12, weight: .semibold))
                        .foregroundStyle(NomiPalette.text2)

                    TextField("http://localhost:5173 or path/to/output.pen", text: $candidatePath)
                        .textFieldStyle(.plain)
                        .font(.system(size: 13))
                        .padding(.horizontal, 12)
                        .padding(.vertical, 9)
                        .background(NomiPalette.surface2, in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous))
                        .overlay(RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous).strokeBorder(NomiPalette.border, lineWidth: 1))
                }
            }
            .nomiCard(padding: 16, cornerRadius: NomiRadius.lg)

            if let validationMessage {
                Text(validationMessage)
                    .font(.system(size: 12.5))
                    .foregroundStyle(NomiPalette.danger)
            }

            HStack {
                Spacer()
                Button("Cancel", action: onDismiss)
                    .buttonStyle(NomiButtonStyle(variant: .secondary, size: .regular))

                Button {
                    Task { await runCheck() }
                } label: {
                    if isRunning {
                        HStack(spacing: 6) {
                            ProgressView()
                                .controlSize(.small)
                            Text("Checking…")
                        }
                    } else {
                        Text("Run check")
                    }
                }
                .buttonStyle(NomiButtonStyle(variant: .primary, size: .regular))
                .disabled(isRunning)
                .keyboardShortcut(.defaultAction)
            }
        }
        .padding(24)
        .frame(width: 500)
        .background(NomiPalette.bg)
        .onAppear {
            if selectedSlug.isEmpty, let first = references.first {
                selectedSlug = first.slug
            }
        }
        .onChange(of: searchFilter) { _, _ in
            if !filteredReferences.contains(where: { $0.slug == selectedSlug }),
               let first = filteredReferences.first {
                selectedSlug = first.slug
            }
        }
    }

    private func runCheck() async {
        let trimmedPath = candidatePath.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !selectedSlug.isEmpty else {
            validationMessage = "Choose a reference site before running a check."
            return
        }
        guard !trimmedPath.isEmpty else {
            validationMessage = "Enter a built page URL or a .pen file path."
            return
        }

        isRunning = true
        defer { isRunning = false }
        validationMessage = nil

        if client.connectionState == .offlinePreview {
            let sample = SampleFixtures.verificationReport
            let report = VerificationReport(
                id: "preview-\(UUID().uuidString.prefix(8))",
                mode: mode,
                referenceName: selectedReference?.name ?? sample.referenceName,
                referenceURL: selectedReference?.sourceURL ?? sample.referenceURL,
                candidateLabel: trimmedPath,
                overallAlignedPercent: sample.overallAlignedPercent,
                dimensions: sample.dimensions,
                deviations: sample.deviations,
                visualIdentity: sample.visualIdentity,
                fixPatchPrompt: sample.fixPatchPrompt
            )
            onCompleted(report)
            return
        }

        do {
            let report = try await client.runVerify(
                referenceSlug: selectedSlug,
                referenceURL: selectedReference?.sourceURL,
                candidatePath: trimmedPath,
                mode: mode
            )
            onCompleted(report)
        } catch {
            validationMessage = client.friendlyErrorMessage(for: error)
        }
    }
}
