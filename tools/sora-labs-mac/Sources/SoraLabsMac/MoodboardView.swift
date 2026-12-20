import SoraLabsCore
import SwiftUI

struct MoodboardView: View {
    let client: LabAPIClient

    @State private var references: [ReferenceSummary] = []
    @State private var verticals: [String] = []
    @State private var searchText = ""
    @State private var selectedVertical = "all"
    @State private var selectedMode = "all"
    @State private var isLoading = false
    @State private var errorMessage: String?

    @State private var showExtractSheet = false
    @State private var selectedReference: ReferenceSummary?
    @State private var selectedDetail: BrandSystemResponse?
    @State private var isLoadingDetail = false
    @State private var detailErrorMessage: String?

    private let columns = [
        GridItem(.adaptive(minimum: 290, maximum: 380), spacing: 16)
    ]

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            NomiSectionHeader(
                title: "Reference library",
                subtitle: "Browse extracted websites and inspect their design systems."
            ) {
                HStack(spacing: 8) {
                    NomiPill(
                        text: "\(filteredReferences.count) of \(references.count) sites",
                        tone: .neutral
                    )

                    Button {
                        Task { await loadReferences() }
                    } label: {
                        Label("Refresh", systemImage: "arrow.clockwise")
                    }
                    .buttonStyle(NomiButtonStyle(variant: .secondary, size: .compact))

                    Button {
                        showExtractSheet = true
                    } label: {
                        Label("Extract URL", systemImage: "plus")
                    }
                    .buttonStyle(NomiButtonStyle(variant: .primary, size: .compact))
                }
            }

            filterBar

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

            contentArea
        }
        .padding(24)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .background(NomiPalette.bg)
        .sheet(isPresented: $showExtractSheet) {
            ExtractURLSheet(
                client: client,
                onExtracted: { _ in
                    Task { await loadReferences() }
                },
                onDismiss: {
                    showExtractSheet = false
                }
            )
        }
        .sheet(item: $selectedReference) { ref in
            referenceDetailSheet(ref)
        }
        .task {
            await loadReferences()
        }
    }

    private var filterBar: some View {
        HStack(spacing: 12) {
            HStack(spacing: 8) {
                Image(systemName: "magnifyingglass")
                    .font(.system(size: 13))
                    .foregroundStyle(NomiPalette.text3)
                TextField("Search websites, fonts, or styles…", text: $searchText)
                    .textFieldStyle(.plain)
                    .font(.system(size: 13))
                    .foregroundStyle(NomiPalette.text)
                if !searchText.isEmpty {
                    Button {
                        searchText = ""
                    } label: {
                        Image(systemName: "xmark.circle.fill")
                            .font(.system(size: 12))
                            .foregroundStyle(NomiPalette.text3)
                    }
                    .buttonStyle(.plain)
                }
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 8)
            .background(
                NomiPalette.surface,
                in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
            )
            .overlay(
                RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                    .strokeBorder(NomiPalette.border, lineWidth: 1)
            )

            Picker("Vertical", selection: $selectedVertical) {
                Text("All categories").tag("all")
                ForEach(verticals, id: \.self) { vertical in
                    Text(vertical).tag(vertical)
                }
            }
            .labelsHidden()
            .frame(width: 210)

            modeSegmentedToggle
        }
    }

    private var modeSegmentedToggle: some View {
        HStack(spacing: 2) {
            ForEach([("all", "All"), ("light", "Light"), ("dark", "Dark")], id: \.0) { value, label in
                let isActive = selectedMode == value
                Button {
                    selectedMode = value
                } label: {
                    Text(label)
                        .font(.system(size: 12, weight: isActive ? .semibold : .medium))
                        .padding(.horizontal, 12)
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

    @ViewBuilder
    private var contentArea: some View {
        if isLoading && references.isEmpty {
            VStack(spacing: 10) {
                ProgressView()
                Text("Loading reference sites…")
                    .font(.system(size: 13))
                    .foregroundStyle(NomiPalette.text2)
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        } else if filteredReferences.isEmpty {
            let hasFilters = !searchText.isEmpty || selectedVertical != "all" || selectedMode != "all"
            VStack {
                NomiEmptyState(
                    icon: hasFilters ? "magnifyingglass" : "square.grid.2x2",
                    title: hasFilters ? "No matching websites" : "No reference websites yet",
                    message: hasFilters
                        ? "Try clearing your search or picking a different category or appearance."
                        : "Add a website URL to extract its colors, typography, layout, and screenshot.",
                    actionTitle: hasFilters ? "Clear filters" : "Extract URL",
                    action: {
                        if hasFilters {
                            searchText = ""
                            selectedVertical = "all"
                            selectedMode = "all"
                        } else {
                            showExtractSheet = true
                        }
                    }
                )
                .frame(maxWidth: 460)
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        } else {
            ScrollView {
                LazyVGrid(columns: columns, spacing: 16) {
                    ForEach(filteredReferences) { ref in
                        ReferenceLibraryCard(client: client, reference: ref) {
                            openDetail(for: ref)
                        }
                    }
                }
                .padding(.bottom, 24)
            }
        }
    }

    @ViewBuilder
    private func referenceDetailSheet(_ ref: ReferenceSummary) -> some View {
        Group {
            if isLoadingDetail {
                VStack(spacing: 12) {
                    ProgressView()
                    Text("Loading \(ref.name)…")
                        .font(.system(size: 13))
                        .foregroundStyle(NomiPalette.text2)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else if let detail = selectedDetail {
                BrandSystemInspectorView(
                    system: detail,
                    client: client,
                    titleOverride: ref.name,
                    onClose: {
                        selectedReference = nil
                    }
                )
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                VStack(spacing: 16) {
                    HStack {
                        Spacer()
                        Button {
                            selectedReference = nil
                        } label: {
                            Image(systemName: "xmark")
                                .font(.system(size: 12, weight: .semibold))
                        }
                        .buttonStyle(NomiButtonStyle(variant: .ghost, size: .compact))
                        .keyboardShortcut(.cancelAction)
                    }
                    Spacer()
                    NomiEmptyState(
                        icon: "doc.text.magnifyingglass",
                        title: ref.name,
                        message: detailErrorMessage ?? (ref.bestFor ?? "Detailed design system notes aren't available for this site yet."),
                        actionTitle: "Close",
                        action: {
                            selectedReference = nil
                        }
                    )
                    .frame(maxWidth: 460)
                    Spacer()
                }
                .padding(24)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .frame(width: 1040, height: 680)
        .background(NomiPalette.bg)
        .clipped()
    }

    private var filteredReferences: [ReferenceSummary] {
        references.filter { ref in
            let matchesVertical = selectedVertical == "all" || ref.vertical == selectedVertical
            let matchesMode = selectedMode == "all" || ref.mode.lowercased() == selectedMode.lowercased()
            let query = searchText.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
            guard !query.isEmpty else {
                return matchesVertical && matchesMode
            }
            let haystack = ([
                ref.name,
                ref.slug,
                ref.vertical,
                ref.mode,
                ref.displayFont ?? "",
                ref.bodyFont ?? "",
                ref.bestFor ?? "",
                ref.groundHex,
                ref.accentHex
            ] + ref.tags)
                .joined(separator: " ")
                .lowercased()
            return matchesVertical && matchesMode && haystack.contains(query)
        }
    }

    private func openDetail(for ref: ReferenceSummary) {
        selectedReference = ref
        selectedDetail = nil
        detailErrorMessage = nil
        isLoadingDetail = true

        Task {
            defer { isLoadingDetail = false }
            if client.connectionState == .offlinePreview {
                selectedDetail = SampleFixtures.brandSystem
                return
            }
            do {
                selectedDetail = try await client.fetchReferenceDetail(slug: ref.slug)
            } catch {
                detailErrorMessage = client.friendlyErrorMessage(for: error)
                selectedDetail = fallbackBrandSystem(for: ref)
            }
        }
    }

    private func fallbackBrandSystem(for ref: ReferenceSummary) -> BrandSystemResponse {
        var tokens: [BrandColorToken] = [
            BrandColorToken(role: "Background", hex: ref.groundHex)
        ]
        if let surface = ref.surfaceHex, !surface.isEmpty {
            tokens.append(BrandColorToken(role: "Surface", hex: surface))
        }
        if let ink = ref.inkHex, !ink.isEmpty {
            tokens.append(BrandColorToken(role: "Text", hex: ink))
        }
        tokens.append(BrandColorToken(role: "Accent", hex: ref.accentHex))

        return BrandSystemResponse(
            slug: ref.slug,
            sourceURL: ref.sourceURL ?? "",
            confidenceTier: ref.tier,
            heroImageURL: ref.previewImageURL,
            overview: BrandOverview(
                title: ref.name,
                summary: ref.bestFor ?? "",
                aestheticMode: ref.mode,
                vertical: ref.vertical
            ),
            brandIdentity: BrandIdentity(brandName: ref.name),
            colours: BrandColours(tokens: tokens),
            typography: BrandTypography(
                displayFont: ref.displayFont ?? "",
                bodyFont: ref.bodyFont ?? ""
            ),
            tasteCard: TasteCardSummary(
                title: ref.name,
                groundHex: ref.groundHex,
                surfaceHex: ref.surfaceHex ?? ref.groundHex,
                inkHex: ref.inkHex ?? (ref.mode.lowercased() == "light" ? "#111827" : "#F3F4F6"),
                accentHex: ref.accentHex
            )
        )
    }

    private func loadReferences() async {
        isLoading = true
        defer { isLoading = false }
        errorMessage = nil

        if client.connectionState == .offlinePreview {
            let fixture = SampleFixtures.references
            references = fixture.references
            verticals = Array(Set(fixture.references.map(\.vertical))).sorted()
            return
        }

        do {
            let response = try await client.fetchReferences()
            references = response.references
            let sourceVerticals = response.verticals.isEmpty
                ? Array(Set(response.references.map(\.vertical)))
                : response.verticals
            verticals = sourceVerticals.sorted()
        } catch {
            errorMessage = client.friendlyErrorMessage(for: error)
        }
    }
}

private struct ReferenceLibraryCard: View {
    let client: LabAPIClient
    let reference: ReferenceSummary
    let onTap: () -> Void

    @State private var isHovering = false

    var body: some View {
        Button(action: onTap) {
            VStack(alignment: .leading, spacing: 12) {
                NomiMediaFrame(
                    client: client,
                    imageURL: reference.previewImageURL,
                    imageBase64: nil,
                    title: reference.name,
                    subtitle: reference.vertical,
                    groundHex: reference.groundHex,
                    accentHex: reference.accentHex,
                    mode: reference.mode,
                    height: 175,
                    aspectFill: true
                )

                VStack(alignment: .leading, spacing: 4) {
                    HStack(alignment: .center, spacing: 8) {
                        Text(reference.name)
                            .font(.system(size: 15, weight: .semibold))
                            .foregroundStyle(NomiPalette.text)
                            .lineLimit(1)
                        Spacer(minLength: 4)
                        NomiPill(
                            text: plainModeLabel,
                            tone: .neutral
                        )
                    }

                    Text(reference.vertical)
                        .font(.system(size: 12))
                        .foregroundStyle(NomiPalette.text2)
                        .lineLimit(1)
                }

                HStack(spacing: 8) {
                    HStack(spacing: 5) {
                        colorDot(reference.groundHex)
                        if let surfaceHex = reference.surfaceHex, !surfaceHex.isEmpty {
                            colorDot(surfaceHex)
                        }
                        colorDot(reference.accentHex)
                    }

                    if let displayFont = reference.displayFont, !displayFont.isEmpty {
                        Text(displayFont)
                            .font(.system(size: 12, weight: .medium))
                            .foregroundStyle(NomiPalette.text2)
                            .lineLimit(1)
                    }

                    Spacer(minLength: 0)
                }
            }
            .nomiCard(padding: 12, cornerRadius: NomiRadius.lg, elevated: isHovering)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .onHover { isHovering = $0 }
        .animation(.easeOut(duration: 0.14), value: isHovering)
    }

    private var plainModeLabel: String {
        switch reference.mode.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() {
        case "light":
            return "Light"
        case "dark":
            return "Dark"
        default:
            return "Mixed"
        }
    }

    private func colorDot(_ hex: String) -> some View {
        Circle()
            .fill(Color(soraHex: hex))
            .frame(width: 12, height: 12)
            .overlay(
                Circle()
                    .strokeBorder(NomiPalette.borderStrong, lineWidth: 1)
            )
    }
}
