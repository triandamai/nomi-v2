import SoraLabsCore
import SwiftUI

struct MoodboardView: View {
    let client: LabAPIClient

    @State private var references: [ReferenceSummary] = []
    @State private var verticals: [String] = []
    @State private var searchText: String = ""
    @State private var selectedVertical: String = "all"
    @State private var selectedTier: String = "all"
    @State private var selectedMode: String = "all"
    @State private var isLoading: Bool = false
    @State private var errorMessage: String?

    @State private var selectedReference: ReferenceSummary?
    @State private var selectedDetail: BrandSystemResponse?
    @State private var isLoadingDetail: Bool = false

    private let columns = [
        GridItem(.adaptive(minimum: 270, maximum: 360), spacing: 14)
    ]

    var body: some View {
        VStack(spacing: 14) {
            filterHeader

            if let errorMessage {
                Text(errorMessage)
                    .font(.system(size: 12))
                    .foregroundStyle(StudioPalette.amber)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }

            if isLoading {
                ProgressView("Loading taste references…")
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else if filteredReferences.isEmpty {
                VStack(spacing: 10) {
                    Image(systemName: "square.grid.3x3.slash")
                        .font(.system(size: 32))
                        .foregroundStyle(StudioPalette.inkMuted)
                    Text("No references match your filters")
                        .font(.system(size: 15, weight: .semibold))
                    Button("Clear Filters") {
                        searchText = ""
                        selectedVertical = "all"
                        selectedTier = "all"
                        selectedMode = "all"
                    }
                    .buttonStyle(.bordered)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                ScrollView {
                    LazyVGrid(columns: columns, spacing: 14) {
                        ForEach(filteredReferences) { ref in
                            referenceCard(ref)
                                .onTapGesture {
                                    openDetail(for: ref)
                                }
                        }
                    }
                    .padding(.bottom, 20)
                }
            }
        }
        .padding(20)
        .background(StudioPalette.canvas)
        .sheet(item: $selectedReference) { ref in
            referenceDetailSheet(ref)
        }
        .task {
            await loadReferences()
        }
    }

    private var filterHeader: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text("100-Reference Taste Moodboard")
                        .font(.system(size: 20, weight: .semibold))
                    Text("Filter curated product systems and aesthetic sheets by vertical, confidence tier, and ground mode.")
                        .font(.system(size: 12))
                        .foregroundStyle(StudioPalette.inkMuted)
                }
                Spacer()
                Text("\(filteredReferences.count) / \(references.count) refs")
                    .font(.system(size: 12, weight: .semibold, design: .monospaced))
                    .monospacedDigit()
                    .padding(.horizontal, 10)
                    .padding(.vertical, 5)
                    .background(StudioPalette.panel, in: Capsule())
                    .overlay(Capsule().strokeBorder(StudioPalette.hairline, lineWidth: 1))

                Button {
                    Task { await loadReferences() }
                } label: {
                    Label("Refresh", systemImage: "arrow.clockwise")
                }
                .buttonStyle(.bordered)
            }

            HStack(spacing: 10) {
                HStack(spacing: 6) {
                    Image(systemName: "magnifyingglass")
                        .foregroundStyle(StudioPalette.inkMuted)
                    TextField("Search name, font, hex, tag…", text: $searchText)
                        .textFieldStyle(.plain)
                }
                .padding(.horizontal, 10)
                .padding(.vertical, 6)
                .background(StudioPalette.panel, in: RoundedRectangle(cornerRadius: 8))
                .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(StudioPalette.hairline, lineWidth: 1))

                Picker("Vertical", selection: $selectedVertical) {
                    Text("All Verticals").tag("all")
                    ForEach(verticals, id: \.self) { v in
                        Text(v).tag(v)
                    }
                }
                .frame(width: 210)

                Picker("Tier", selection: $selectedTier) {
                    Text("All Tiers").tag("all")
                    ForEach(ConfidenceTier.allCases) { tier in
                        Text(tier.rawValue.capitalized).tag(tier.rawValue)
                    }
                }
                .frame(width: 140)

                Picker("Mode", selection: $selectedMode) {
                    Text("All Modes").tag("all")
                    Text("Dark").tag("dark")
                    Text("Light").tag("light")
                }
                .frame(width: 120)
            }
        }
    }

    private func referenceCard(_ ref: ReferenceSummary) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            ZStack(alignment: .topTrailing) {
                RenderPreviewCanvas(
                    title: ref.name,
                    subtitle: ref.vertical,
                    imageURL: ref.previewImageURL,
                    imageBase64: nil,
                    groundHex: ref.groundHex,
                    accentHex: ref.accentHex,
                    mode: ref.mode,
                    tags: ref.tags,
                    height: 155
                )

                TierBadge(tier: ref.tier)
                    .padding(10)
            }

            HStack(spacing: 8) {
                swatchChip(hex: ref.groundHex, label: "Ground")
                if let surface = ref.surfaceHex {
                    swatchChip(hex: surface, label: "Surface")
                }
                swatchChip(hex: ref.accentHex, label: "Accent")
                Spacer()
                if let confidence = ref.confidence {
                    Text("\(Int((confidence * 100).rounded()))%")
                        .font(.system(size: 11, weight: .semibold, design: .monospaced))
                        .monospacedDigit()
                        .foregroundStyle(StudioPalette.inkMuted)
                }
            }

            if let displayFont = ref.displayFont {
                HStack(spacing: 6) {
                    Image(systemName: "textformat")
                        .font(.system(size: 11))
                        .foregroundStyle(StudioPalette.inkMuted)
                    Text("\(displayFont)\(ref.bodyFont.map { " / \($0)" } ?? "")")
                        .font(.system(size: 11, weight: .medium))
                        .lineLimit(1)
                }
            }

            if let bestFor = ref.bestFor {
                Text(bestFor)
                    .font(.system(size: 11))
                    .foregroundStyle(StudioPalette.inkMuted)
                    .lineLimit(2)
            }
        }
        .studioCard(padding: 12)
        .contentShape(Rectangle())
    }

    private func swatchChip(hex: String, label: String) -> some View {
        HStack(spacing: 4) {
            RoundedRectangle(cornerRadius: 3)
                .fill(Color(soraHex: hex))
                .frame(width: 12, height: 12)
                .overlay(RoundedRectangle(cornerRadius: 3).strokeBorder(StudioPalette.hairlineStrong, lineWidth: 1))
            Text(hex)
                .font(.system(size: 10, design: .monospaced))
                .foregroundStyle(StudioPalette.inkMuted)
        }
        .help(label)
    }

    @ViewBuilder
    private func referenceDetailSheet(_ ref: ReferenceSummary) -> some View {
        VStack(alignment: .leading, spacing: 16) {
            HStack {
                VStack(alignment: .leading, spacing: 4) {
                    HStack(spacing: 8) {
                        Text(ref.name)
                            .font(.system(size: 20, weight: .semibold))
                        TierBadge(tier: ref.tier)
                    }
                    Text("\(ref.vertical) · \(ref.slug)")
                        .font(.system(size: 12, design: .monospaced))
                        .foregroundStyle(StudioPalette.inkMuted)
                }
                Spacer()
                Button("Close") {
                    selectedReference = nil
                }
                .keyboardShortcut(.cancelAction)
            }

            if isLoadingDetail {
                ProgressView("Loading extracted brand system…")
                    .frame(maxWidth: .infinity, minHeight: 260)
            } else if let detail = selectedDetail {
                ScrollView {
                    VStack(alignment: .leading, spacing: 14) {
                        Text(detail.overview.summary)
                            .font(.system(size: 13))

                        HStack(spacing: 12) {
                            ForEach(detail.colours.tokens) { token in
                                VStack(alignment: .leading, spacing: 4) {
                                    RoundedRectangle(cornerRadius: 8)
                                        .fill(Color(soraHex: token.hex))
                                        .frame(width: 84, height: 42)
                                        .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(StudioPalette.hairlineStrong, lineWidth: 1))
                                    Text(token.role)
                                        .font(.system(size: 10, weight: .semibold, design: .monospaced))
                                    Text(token.hex)
                                        .font(.system(size: 10, design: .monospaced))
                                        .foregroundStyle(StudioPalette.inkMuted)
                                }
                            }
                        }

                        if !detail.brandIdentity.avoidRules.isEmpty {
                            VStack(alignment: .leading, spacing: 6) {
                                Text("Avoid Rules")
                                    .font(.system(size: 13, weight: .semibold))
                                ForEach(detail.brandIdentity.avoidRules, id: \.self) { rule in
                                    Label(rule, systemImage: "nosign")
                                        .font(.system(size: 12))
                                        .foregroundStyle(StudioPalette.amber)
                                }
                            }
                            .studioCard(padding: 12)
                        }

                        if !detail.tasteCard.numericRules.isEmpty {
                            VStack(alignment: .leading, spacing: 6) {
                                Text("Numeric Craft Rules")
                                    .font(.system(size: 13, weight: .semibold))
                                ForEach(detail.tasteCard.numericRules, id: \.self) { rule in
                                    Label(rule, systemImage: "ruler")
                                        .font(.system(size: 12, design: .monospaced))
                                }
                            }
                            .studioCard(padding: 12)
                        }
                    }
                }
            } else {
                VStack(alignment: .leading, spacing: 10) {
                    Text(ref.bestFor ?? "No extended brand system file found for this reference.")
                        .font(.system(size: 13))
                    HStack(spacing: 12) {
                        swatchChip(hex: ref.groundHex, label: "Ground")
                        swatchChip(hex: ref.accentHex, label: "Accent")
                    }
                }
                .studioCard()
            }
        }
        .padding(24)
        .frame(minWidth: 720, minHeight: 460)
        .background(StudioPalette.canvas)
    }

    private var filteredReferences: [ReferenceSummary] {
        references.filter { ref in
            let matchesVertical = selectedVertical == "all" || ref.vertical == selectedVertical
            let matchesTier = selectedTier == "all" || ref.tier.lowercased() == selectedTier.lowercased()
            let matchesMode = selectedMode == "all" || ref.mode.lowercased() == selectedMode.lowercased()
            let q = searchText.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
            let matchesQuery: Bool
            if q.isEmpty {
                matchesQuery = true
            } else {
                let haystack = [
                    ref.name,
                    ref.slug,
                    ref.vertical,
                    ref.displayFont ?? "",
                    ref.bodyFont ?? "",
                    ref.bestFor ?? "",
                    ref.groundHex,
                    ref.accentHex
                ] + ref.tags
                matchesQuery = haystack.joined(separator: " ").lowercased().contains(q)
            }
            return matchesVertical && matchesTier && matchesMode && matchesQuery
        }
    }

    private func openDetail(for ref: ReferenceSummary) {
        selectedReference = ref
        selectedDetail = nil
        isLoadingDetail = true

        Task {
            defer { isLoadingDetail = false }
            if client.connectionState == .offlinePreview {
                selectedDetail = SampleFixtures.brandSystem
                return
            }
            selectedDetail = try? await client.fetchReferenceDetail(slug: ref.slug)
        }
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
            let allVerticals = response.verticals.isEmpty
                ? Array(Set(response.references.map(\.vertical)))
                : response.verticals
            verticals = allVerticals.sorted()
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}
