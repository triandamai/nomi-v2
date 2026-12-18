import SoraLabsCore
import SwiftUI

private enum ExtractorSection: String, CaseIterable, Identifiable {
    case overview = "Overview"
    case brandIdentity = "Brand Identity"
    case colours = "Colours"
    case typography = "Typography"
    case surfaces = "Surfaces"
    case layout = "Layout"
    case elevation = "Elevation"
    case interactions = "Interactions"
    case structure = "Structure"
    case motionDesign = "Motion Design"
    case navigation = "Navigation"
    case icons = "Icons"
    case pageSections = "Page Sections"
    case websiteAssets = "Website Assets"

    var id: String { rawValue }

    var symbol: String {
        switch self {
        case .overview: return "doc.text.magnifyingglass"
        case .brandIdentity: return "sparkles"
        case .colours: return "paintpalette"
        case .typography: return "textformat.size"
        case .surfaces: return "square.on.square"
        case .layout: return "rectangle.split.3x3"
        case .elevation: return "square.stack.3d.down.right"
        case .interactions: return "cursorarrow.click"
        case .structure: return "list.bullet.indent"
        case .motionDesign: return "waveform.path"
        case .navigation: return "menubar.rectangle"
        case .icons: return "star.square"
        case .pageSections: return "rectangle.3.group"
        case .websiteAssets: return "photo.stack"
        }
    }
}

struct ExtractorView: View {
    let client: LabAPIClient

    @State private var targetURL: String = "https://linear.app"
    @State private var selectedSection: ExtractorSection = .overview
    @State private var extracted: BrandSystemResponse?
    @State private var isExtracting: Bool = false
    @State private var errorMessage: String?

    var body: some View {
        VStack(spacing: 16) {
            urlBar

            if let errorMessage {
                Text(errorMessage)
                    .font(.system(size: 12))
                    .foregroundStyle(StudioPalette.red)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }

            if let system = extracted {
                HStack(alignment: .top, spacing: 16) {
                    stickySectionSidebar
                    sectionInspectorPane(system)
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                    tasteCardPreviewPane(system.tasteCard)
                        .frame(width: 280)
                }
                .frame(maxHeight: .infinity)
            } else if isExtracting {
                ProgressView("Extracting brand system & taste contract…")
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                VStack(spacing: 12) {
                    Image(systemName: "wand.and.stars")
                        .font(.system(size: 36))
                        .foregroundStyle(StudioPalette.accent)
                    Text("Brand & Taste Extractor")
                        .font(.system(size: 18, weight: .semibold))
                    Text("Enter any public URL to extract Observed, Inferred, and Substituted tokens across 14 inspector sections.")
                        .font(.system(size: 13))
                        .foregroundStyle(StudioPalette.inkMuted)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .padding(20)
        .background(StudioPalette.canvas)
        .onAppear {
            if extracted == nil && client.connectionState == .offlinePreview {
                extracted = SampleFixtures.brandSystem
            }
        }
    }

    private var urlBar: some View {
        HStack(spacing: 10) {
            HStack(spacing: 8) {
                Image(systemName: "globe")
                    .foregroundStyle(StudioPalette.inkMuted)
                TextField("https://example.com", text: $targetURL)
                    .textFieldStyle(.plain)
                    .font(.system(size: 13, design: .monospaced))
                    .onSubmit {
                        Task { await performExtract() }
                    }
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 8)
            .background(StudioPalette.panel, in: RoundedRectangle(cornerRadius: 8))
            .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(StudioPalette.hairline, lineWidth: 1))

            Button {
                Task { await performExtract() }
            } label: {
                if isExtracting {
                    ProgressView()
                        .controlSize(.small)
                } else {
                    Label("Extract", systemImage: "arrow.down.doc")
                }
            }
            .buttonStyle(.borderedProminent)
            .tint(StudioPalette.accent)
            .disabled(isExtracting)

            if client.connectionState == .offlinePreview || extracted == nil {
                Button("Load Sample") {
                    extracted = SampleFixtures.brandSystem
                    errorMessage = nil
                }
                .buttonStyle(.bordered)
            }
        }
    }

    private var stickySectionSidebar: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 4) {
                ForEach(ExtractorSection.allCases) { section in
                    let active = selectedSection == section
                    Button {
                        selectedSection = section
                    } label: {
                        HStack(spacing: 8) {
                            Image(systemName: section.symbol)
                                .font(.system(size: 12))
                                .frame(width: 16)
                            Text(section.rawValue)
                                .font(.system(size: 12, weight: active ? .semibold : .regular))
                            Spacer()
                        }
                        .padding(.horizontal, 10)
                        .padding(.vertical, 7)
                        .foregroundStyle(active ? StudioPalette.ink : StudioPalette.inkMuted)
                        .background(
                            active ? StudioPalette.accent.opacity(0.22) : Color.clear,
                            in: RoundedRectangle(cornerRadius: 7)
                        )
                    }
                    .buttonStyle(.plain)
                }
            }
        }
        .frame(width: 195)
        .studioCard(padding: 10)
    }

    private func sectionInspectorPane(_ system: BrandSystemResponse) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                HStack {
                    Label(selectedSection.rawValue, systemImage: selectedSection.symbol)
                        .font(.system(size: 16, weight: .semibold))
                    Spacer()
                    if let tier = system.confidenceTier {
                        TierBadge(tier: tier)
                    }
                }

                Divider().overlay(StudioPalette.hairline)

                switch selectedSection {
                case .overview:
                    inspectorRow("Title", system.overview.title)
                    inspectorRow("Source URL", system.sourceURL)
                    inspectorRow("Vertical", system.overview.vertical)
                    inspectorRow("Aesthetic Mode", system.overview.aestheticMode)
                    inspectorRow("Summary", system.overview.summary)
                    bulletSection("Evidence Notes", items: system.overview.evidenceNotes)

                case .brandIdentity:
                    inspectorRow("Brand Name", system.brandIdentity.brandName)
                    inspectorRow("Voice & Tone", system.brandIdentity.voiceTone)
                    inspectorRow("Visual Archetype", system.brandIdentity.visualArchetype)
                    bulletSection("Avoid Rules", items: system.brandIdentity.avoidRules)

                case .colours:
                    inspectorRow("Ratio Rule", system.colours.ratioRule)
                    ForEach(system.colours.tokens) { token in
                        HStack(spacing: 12) {
                            RoundedRectangle(cornerRadius: 6)
                                .fill(Color(soraHex: token.hex))
                                .frame(width: 34, height: 34)
                                .overlay(RoundedRectangle(cornerRadius: 6).strokeBorder(StudioPalette.hairlineStrong, lineWidth: 1))
                            VStack(alignment: .leading, spacing: 2) {
                                Text(token.role)
                                    .font(.system(size: 12, weight: .semibold, design: .monospaced))
                                Text("\(token.hex)\(token.contrastNote.map { " · \($0)" } ?? "")")
                                    .font(.system(size: 11, design: .monospaced))
                                    .foregroundStyle(StudioPalette.inkMuted)
                            }
                            Spacer()
                            if let evidence = token.evidence {
                                Text(evidence)
                                    .font(.system(size: 10, design: .monospaced))
                                    .padding(.horizontal, 7)
                                    .padding(.vertical, 3)
                                    .background(StudioPalette.elevated, in: Capsule())
                            }
                        }
                        .padding(10)
                        .background(StudioPalette.elevated.opacity(0.6), in: RoundedRectangle(cornerRadius: 8))
                    }

                case .typography:
                    inspectorRow("Display Font", system.typography.displayFont)
                    inspectorRow("Body Font", system.typography.bodyFont)
                    inspectorRow("Mono Font", system.typography.monoFont)
                    if let swap = system.typography.openLicenseSwap {
                        inspectorRow("Open-License Swap", swap)
                    }
                    bulletSection("Scale Steps", items: system.typography.scaleSteps)

                case .surfaces:
                    inspectorRow("Border Style", system.surfaces.borderStyle)
                    inspectorRow("Material Notes", system.surfaces.materialNotes)
                    bulletSection("Radius Scale", items: system.surfaces.radiusScale)

                case .layout:
                    inspectorRow("Container Max Width", system.layout.containerMaxWidth)
                    inspectorRow("Grid System", system.layout.gridSystem)
                    inspectorRow("Spacing Rhythm", system.layout.spacingRhythm)
                    inspectorRow("Column Proportions", system.layout.columnProportions)

                case .elevation:
                    inspectorRow("Shadow Strategy", system.elevation.shadowStrategy)
                    bulletSection("Paint-Order Layer Stack", items: system.elevation.layeringStack)

                case .interactions:
                    inspectorRow("Focus Style", system.interactions.focusStyle)
                    bulletSection("Working Widgets", items: system.interactions.workingWidgets)
                    bulletSection("Static Media", items: system.interactions.staticMedia)

                case .structure:
                    bulletSection("Landmarks", items: system.structure.landmarks)
                    bulletSection("Heading Hierarchy", items: system.structure.headingHierarchy)

                case .motionDesign:
                    inspectorRow("On Load", system.motionDesign.onLoad)
                    inspectorRow("Hover", system.motionDesign.hover)
                    inspectorRow("Press", system.motionDesign.press)
                    inspectorRow("Scroll Reveal", system.motionDesign.scrollReveal)
                    inspectorRow("Easing Curve", system.motionDesign.easingCurve)

                case .navigation:
                    inspectorRow("Desktop Pattern", system.navigation.pattern)
                    inspectorRow("Mobile Pattern", system.navigation.mobilePattern)
                    bulletSection("Nav Links", items: system.navigation.items)

                case .icons:
                    inspectorRow("Icon Library", system.icons.library)
                    inspectorRow("Stroke Weight", system.icons.strokeWeight)
                    inspectorRow("Sizing Rule", system.icons.sizingRule)

                case .pageSections:
                    ForEach(system.pageSections) { section in
                        HStack(alignment: .top, spacing: 10) {
                            Text("#\(section.order)")
                                .font(.system(size: 11, weight: .bold, design: .monospaced))
                                .foregroundStyle(StudioPalette.accent)
                                .frame(width: 28, alignment: .leading)
                            VStack(alignment: .leading, spacing: 2) {
                                Text("\(section.name) · \(section.role)")
                                    .font(.system(size: 12, weight: .semibold))
                                Text(section.notes)
                                    .font(.system(size: 11))
                                    .foregroundStyle(StudioPalette.inkMuted)
                            }
                        }
                        .padding(10)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .background(StudioPalette.elevated.opacity(0.6), in: RoundedRectangle(cornerRadius: 8))
                    }

                case .websiteAssets:
                    ForEach(system.websiteAssets) { asset in
                        VStack(alignment: .leading, spacing: 4) {
                            HStack {
                                Text(asset.label)
                                    .font(.system(size: 12, weight: .semibold))
                                Spacer()
                                Text(asset.kind.uppercased())
                                    .font(.system(size: 10, design: .monospaced))
                                    .foregroundStyle(StudioPalette.inkMuted)
                            }
                            Text(asset.licenseAction)
                                .font(.system(size: 11))
                                .foregroundStyle(StudioPalette.emerald)
                        }
                        .padding(10)
                        .background(StudioPalette.elevated.opacity(0.6), in: RoundedRectangle(cornerRadius: 8))
                    }
                }
            }
        }
        .studioCard()
    }

    private func tasteCardPreviewPane(_ card: TasteCardSummary) -> some View {
        let ground = Color(soraHex: card.groundHex)
        let surface = Color(soraHex: card.surfaceHex)
        let ink = Color(soraHex: card.inkHex)
        let accent = Color(soraHex: card.accentHex)

        return VStack(alignment: .leading, spacing: 14) {
            Text("Taste Card Preview")
                .font(.system(size: 14, weight: .semibold))

            VStack(alignment: .leading, spacing: 12) {
                Text(card.title.isEmpty ? "Extracted Taste" : card.title)
                    .font(.system(size: 15, weight: .semibold))
                    .foregroundStyle(ink)

                RoundedRectangle(cornerRadius: 8)
                    .fill(surface)
                    .frame(height: 82)
                    .overlay(
                        VStack(alignment: .leading, spacing: 8) {
                            Text("Role-Named Tokens")
                                .font(.system(size: 11, weight: .semibold))
                                .foregroundStyle(ink)
                            HStack(spacing: 6) {
                                RoundedRectangle(cornerRadius: 5)
                                    .fill(accent)
                                    .frame(width: 70, height: 22)
                                Text("Primary CTA")
                                    .font(.system(size: 10, design: .monospaced))
                                    .foregroundStyle(ink.opacity(0.75))
                            }
                        }
                        .padding(12),
                        alignment: .topLeading
                    )

                HStack(spacing: 6) {
                    tokenPill("Ground", card.groundHex)
                    tokenPill("Accent", card.accentHex)
                }
            }
            .padding(14)
            .background(ground, in: RoundedRectangle(cornerRadius: 12))
            .overlay(RoundedRectangle(cornerRadius: 12).strokeBorder(StudioPalette.hairlineStrong, lineWidth: 1))

            if !card.numericRules.isEmpty {
                VStack(alignment: .leading, spacing: 6) {
                    Text("Numeric Craft Rules")
                        .font(.system(size: 12, weight: .semibold))
                    ForEach(card.numericRules, id: \.self) { rule in
                        Text("• \(rule)")
                            .font(.system(size: 11, design: .monospaced))
                            .foregroundStyle(StudioPalette.inkMuted)
                    }
                }
            }

            Spacer()
        }
        .studioCard()
    }

    private func tokenPill(_ name: String, _ hex: String) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(name)
                .font(.system(size: 9))
                .foregroundStyle(StudioPalette.inkMuted)
            Text(hex)
                .font(.system(size: 10, weight: .semibold, design: .monospaced))
                .foregroundStyle(StudioPalette.ink)
        }
        .padding(.horizontal, 8)
        .padding(.vertical, 4)
        .background(StudioPalette.elevated, in: RoundedRectangle(cornerRadius: 6))
    }

    private func inspectorRow(_ label: String, _ value: String) -> some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(label.uppercased())
                .font(.system(size: 10, weight: .semibold, design: .monospaced))
                .foregroundStyle(StudioPalette.inkMuted)
            Text(value.isEmpty ? "—" : value)
                .font(.system(size: 13))
                .textSelection(.enabled)
        }
    }

    private func bulletSection(_ title: String, items: [String]) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(title.uppercased())
                .font(.system(size: 10, weight: .semibold, design: .monospaced))
                .foregroundStyle(StudioPalette.inkMuted)
            if items.isEmpty {
                Text("None recorded")
                    .font(.system(size: 12))
                    .foregroundStyle(StudioPalette.inkMuted)
            } else {
                ForEach(items, id: \.self) { item in
                    Text("• \(item)")
                        .font(.system(size: 12))
                }
            }
        }
    }

    private func performExtract() async {
        isExtracting = true
        defer { isExtracting = false }
        errorMessage = nil

        if client.connectionState == .offlinePreview {
            extracted = SampleFixtures.brandSystem
            return
        }

        do {
            extracted = try await client.runExtract(url: targetURL)
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}
