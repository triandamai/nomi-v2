import SoraLabsCore
import SwiftUI

private enum ExtractorSection: String, CaseIterable, Identifiable {
    case overview = "Overview"
    case brandIdentity = "Brand Identity"
    case colors = "Colors"
    case typography = "Typography"
    case surfaces = "Surfaces"
    case layout = "Layout"
    case elevation = "Elevation"
    case interactions = "Interactions"
    case structure = "Structure"
    case dataDisplay = "Data Display"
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
        case .colors: return "paintpalette"
        case .typography: return "textformat.size"
        case .surfaces: return "square.on.square"
        case .layout: return "rectangle.split.3x3"
        case .elevation: return "square.stack.3d.down.right"
        case .interactions: return "cursorarrow.click"
        case .structure: return "list.bullet.indent"
        case .dataDisplay: return "tablecells"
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

    var body: some View {
        ExtractURLSheet(
            client: client,
            onExtracted: nil,
            onDismiss: {}
        )
    }
}

struct ExtractURLSheet: View {
    let client: LabAPIClient
    var onExtracted: ((BrandSystemResponse) -> Void)? = nil
    let onDismiss: () -> Void

    @State private var targetURL = "https://linear.app"
    @State private var extracted: BrandSystemResponse?
    @State private var isExtracting = false
    @State private var errorMessage: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 18) {
            HStack(alignment: .top) {
                VStack(alignment: .leading, spacing: 3) {
                    Text("Extract a website")
                        .font(.system(size: 19, weight: .semibold))
                        .foregroundStyle(NomiPalette.text)
                    Text("Capture colors, fonts, layout spacing, and a hero screenshot from any public URL.")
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

            HStack(spacing: 10) {
                HStack(spacing: 8) {
                    Image(systemName: "globe")
                        .font(.system(size: 13))
                        .foregroundStyle(NomiPalette.text3)
                    TextField("https://linear.app", text: $targetURL)
                        .textFieldStyle(.plain)
                        .font(.system(size: 13))
                        .foregroundStyle(NomiPalette.text)
                        .onSubmit {
                            Task { await performExtract() }
                        }
                }
                .padding(.horizontal, 12)
                .padding(.vertical, 9)
                .background(
                    NomiPalette.surface,
                    in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                )
                .overlay(
                    RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                        .strokeBorder(NomiPalette.border, lineWidth: 1)
                )

                Button {
                    Task { await performExtract() }
                } label: {
                    if isExtracting {
                        HStack(spacing: 6) {
                            ProgressView()
                                .controlSize(.small)
                            Text("Extracting…")
                        }
                    } else {
                        Text("Extract")
                    }
                }
                .buttonStyle(NomiButtonStyle(variant: .primary, size: .regular))
                .disabled(isExtracting)
            }

            if let errorMessage {
                HStack(spacing: 8) {
                    Image(systemName: "exclamationmark.triangle")
                        .font(.system(size: 12, weight: .semibold))
                    Text(errorMessage)
                        .font(.system(size: 12.5))
                }
                .foregroundStyle(NomiPalette.danger)
                .padding(.horizontal, 12)
                .padding(.vertical, 8)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(
                    NomiPalette.dangerSoft,
                    in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                )
            }

            if let system = extracted {
                BrandSystemInspectorView(
                    system: system,
                    client: client,
                    onClose: nil
                )
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else if isExtracting {
                VStack(spacing: 12) {
                    ProgressView()
                    Text("Reading styles, typography, layout rules, and capturing screenshot…")
                        .font(.system(size: 13))
                        .foregroundStyle(NomiPalette.text2)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .nomiCard(padding: 24, cornerRadius: NomiRadius.lg)
            } else {
                NomiEmptyState(
                    icon: "globe",
                    title: "Ready to inspect a website",
                    message: "Paste a link like https://linear.app above and choose Extract. It will also be saved into your library.",
                    actionTitle: client.connectionState == .offlinePreview ? "Load example" : nil,
                    action: client.connectionState == .offlinePreview ? {
                        extracted = SampleFixtures.brandSystem
                        errorMessage = nil
                    } : nil
                )
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .padding(24)
        .frame(width: extracted == nil ? 680 : 1040, height: extracted == nil ? 420 : 680)
        .background(NomiPalette.bg)
        .clipped()
    }

    private func performExtract() async {
        let trimmed = targetURL.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            errorMessage = "Enter a website URL to extract."
            return
        }

        isExtracting = true
        defer { isExtracting = false }
        errorMessage = nil

        if client.connectionState == .offlinePreview {
            let sample = SampleFixtures.brandSystem
            extracted = sample
            onExtracted?(sample)
            return
        }

        do {
            let result = try await client.runExtract(url: trimmed)
            extracted = result
            onExtracted?(result)
        } catch {
            errorMessage = client.friendlyErrorMessage(for: error)
        }
    }
}

struct BrandSystemInspectorView: View {
    let system: BrandSystemResponse
    let client: LabAPIClient
    var titleOverride: String? = nil
    var onClose: (() -> Void)? = nil

    @State private var selectedSection: ExtractorSection = .overview
    @State private var copiedHex: String?

    private var displayTitle: String {
        if let titleOverride, !titleOverride.isEmpty {
            return titleOverride
        }
        if let brandName = system.brandName, !brandName.isEmpty {
            return brandName
        }
        if !system.overview.title.isEmpty {
            return system.overview.title
        }
        if !system.brandIdentity.brandName.isEmpty {
            return system.brandIdentity.brandName
        }
        return system.slug ?? "Website"
    }

    private var modeLabel: String {
        switch system.overview.aestheticMode.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() {
        case "light":
            return "Light"
        case "dark":
            return "Dark"
        default:
            return "Mixed"
        }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            if onClose != nil {
                headerBar
            }

            HStack(alignment: .top, spacing: 14) {
                sectionRail
                    .frame(maxHeight: .infinity)
                inspectorPane
                    .frame(minWidth: 0, maxWidth: .infinity, maxHeight: .infinity)
                tasteCardPreview
                    .frame(width: 276)
                    .frame(maxHeight: .infinity)
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .padding(onClose != nil ? 22 : 0)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .background(onClose != nil ? NomiPalette.bg : Color.clear)
    }

    private var headerBar: some View {
        HStack(alignment: .center, spacing: 12) {
            VStack(alignment: .leading, spacing: 3) {
                HStack(spacing: 8) {
                    Text(displayTitle)
                        .font(.system(size: 19, weight: .semibold))
                        .foregroundStyle(NomiPalette.text)
                        .lineLimit(1)
                        .truncationMode(.tail)
                    NomiPill(text: modeLabel, tone: .neutral)
                }
                if !system.sourceURL.isEmpty {
                    Text(system.sourceURL)
                        .font(.system(size: 12))
                        .foregroundStyle(NomiPalette.text2)
                        .lineLimit(1)
                }
            }
            Spacer()
            if let onClose {
                Button("Close", action: onClose)
                    .buttonStyle(NomiButtonStyle(variant: .secondary, size: .compact))
                    .keyboardShortcut(.cancelAction)
            }
        }
    }

    private var sectionRail: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 2) {
                ForEach(ExtractorSection.allCases) { section in
                    let active = selectedSection == section
                    Button {
                        selectedSection = section
                    } label: {
                        HStack(spacing: 8) {
                            Image(systemName: section.symbol)
                                .font(.system(size: 12, weight: .medium))
                                .frame(width: 16)
                            Text(section.rawValue)
                                .font(.system(size: 12.5, weight: active ? .semibold : .regular))
                                .lineLimit(1)
                            Spacer(minLength: 0)
                        }
                        .padding(.horizontal, 10)
                        .padding(.vertical, 7)
                        .foregroundStyle(active ? NomiPalette.accentText : NomiPalette.text2)
                        .background(
                            active ? NomiPalette.accentSoft : Color.clear,
                            in: RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                        )
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                }
            }
        }
        .nomiCard(padding: 10, cornerRadius: NomiRadius.lg)
        .frame(width: 196)
    }

    private var inspectorPane: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                HStack(spacing: 8) {
                    Image(systemName: selectedSection.symbol)
                        .font(.system(size: 14, weight: .semibold))
                        .foregroundStyle(NomiPalette.accentText)
                    Text(selectedSection.rawValue)
                        .font(.system(size: 16, weight: .semibold))
                        .foregroundStyle(NomiPalette.text)
                    Spacer()
                }

                Rectangle()
                    .fill(NomiPalette.border)
                    .frame(height: 1)

                sectionBody
            }
        }
        .nomiCard(padding: 18, cornerRadius: NomiRadius.lg)
    }

    @ViewBuilder
    private var sectionBody: some View {
        switch selectedSection {
        case .overview:
            NomiMediaFrame(
                client: client,
                imageURL: system.heroImageURL,
                imageBase64: nil,
                title: displayTitle,
                subtitle: system.overview.vertical,
                groundHex: system.tasteCard.groundHex,
                accentHex: system.tasteCard.accentHex,
                mode: system.overview.aestheticMode,
                height: 210,
                aspectFill: true
            )
            infoRow("Title", system.overview.title)
            infoRow("Source URL", system.sourceURL)
            infoRow("Category", system.overview.vertical)
            infoRow("Appearance", modeLabel)
            infoRow("Summary", system.overview.summary)
            listBlock("Evidence notes", items: system.overview.evidenceNotes)

        case .brandIdentity:
            let resolvedBrand = (system.brandName?.isEmpty == false ? system.brandName : nil) ?? system.brandIdentity.brandName
            HStack(alignment: .center, spacing: 8) {
                infoRow("Brand name", resolvedBrand)
                if system.contemporaryAesthetic == true {
                    NomiPill(text: "Contemporary", tone: .accent)
                }
            }
            infoRow("Voice and tone", system.brandIdentity.voiceTone)
            infoRow("Visual style", system.brandIdentity.visualArchetype)
            listBlock("Avoid rules", items: system.brandIdentity.avoidRules)

        case .colors:
            infoRow("Color balance", system.colours.ratioRule)
            if !system.colourFamilies.isEmpty {
                VStack(alignment: .leading, spacing: 8) {
                    Text("Colour families")
                        .font(.system(size: 12, weight: .semibold))
                        .foregroundStyle(NomiPalette.text2)
                    ForEach(system.colourFamilies) { family in
                        HStack(spacing: 12) {
                            RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                                .fill(Color(soraHex: family.hex))
                                .frame(width: 34, height: 34)
                                .overlay(
                                    RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                                        .strokeBorder(NomiPalette.borderStrong, lineWidth: 1)
                                )
                            VStack(alignment: .leading, spacing: 2) {
                                HStack(spacing: 6) {
                                    Text(family.name)
                                        .font(.system(size: 13, weight: .semibold))
                                        .foregroundStyle(NomiPalette.text)
                                    NomiPill(text: family.category.capitalized, tone: .neutral)
                                }
                                Text(family.hex)
                                    .font(.system(size: 11.5, design: .monospaced))
                                    .foregroundStyle(NomiPalette.text2)
                                if !family.usage.isEmpty {
                                    Text(family.usage)
                                        .font(.system(size: 11.5))
                                        .foregroundStyle(NomiPalette.text3)
                                }
                            }
                            Spacer(minLength: 0)
                        }
                        .padding(10)
                        .background(
                            NomiPalette.surface2.opacity(0.65),
                            in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                        )
                    }
                }
            }
            if system.colours.tokens.isEmpty && system.colourFamilies.isEmpty {
                Text("No color swatches recorded.")
                    .font(.system(size: 13))
                    .foregroundStyle(NomiPalette.text2)
            } else if !system.colours.tokens.isEmpty {
                VStack(spacing: 8) {
                    ForEach(system.colours.tokens) { token in
                        swatchRow(token)
                    }
                }
            }

        case .typography:
            infoRow("Display font", system.typography.displayFont)
            infoRow("Body font", system.typography.bodyFont)
            infoRow("Monospace font", system.typography.monoFont)
            if let stack = system.rawFontStack, !stack.isEmpty {
                VStack(alignment: .leading, spacing: 4) {
                    Text("Exact font stack")
                        .font(.system(size: 12, weight: .semibold))
                        .foregroundStyle(NomiPalette.text2)
                    Text(stack)
                        .font(.system(size: 12, design: .monospaced))
                        .foregroundStyle(NomiPalette.text)
                        .textSelection(.enabled)
                        .padding(10)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .background(
                            NomiPalette.surface2.opacity(0.75),
                            in: RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                        )
                        .overlay(
                            RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                                .strokeBorder(NomiPalette.border, lineWidth: 1)
                        )
                }
            }
            if let swap = system.typography.openLicenseSwap, !swap.isEmpty {
                infoRow("Open-license alternative", swap)
            }
            listBlock("Type scale", items: system.typography.scaleSteps)

        case .surfaces:
            infoRow("Borders", system.surfaces.borderStyle)
            infoRow("Material notes", system.surfaces.materialNotes)
            listBlock("Corner radius scale", items: system.surfaces.radiusScale)
            if !system.gradientCards.isEmpty {
                VStack(alignment: .leading, spacing: 6) {
                    Text("Gradients")
                        .font(.system(size: 12, weight: .semibold))
                        .foregroundStyle(NomiPalette.text2)
                    ForEach(system.gradientCards) { grad in
                        VStack(alignment: .leading, spacing: 3) {
                            Text(grad.name)
                                .font(.system(size: 12.5, weight: .semibold))
                                .foregroundStyle(NomiPalette.text)
                            Text(grad.css)
                                .font(.system(size: 11, design: .monospaced))
                                .foregroundStyle(NomiPalette.text2)
                                .textSelection(.enabled)
                        }
                        .padding(10)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .background(
                            NomiPalette.surface2.opacity(0.65),
                            in: RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                        )
                    }
                }
            }

        case .layout:
            infoRow("Container width", system.layout.containerMaxWidth)
            infoRow("Grid system", system.layout.gridSystem)
            infoRow("Spacing rhythm", system.layout.spacingRhythm)
            infoRow("Column proportions", system.layout.columnProportions)

        case .elevation:
            infoRow("Shadow strategy", system.elevation.shadowStrategy)
            if !system.shadowCards.isEmpty {
                VStack(alignment: .leading, spacing: 6) {
                    Text("Shadow tokens")
                        .font(.system(size: 12, weight: .semibold))
                        .foregroundStyle(NomiPalette.text2)
                    ForEach(system.shadowCards) { shadow in
                        VStack(alignment: .leading, spacing: 3) {
                            HStack {
                                Text(shadow.name)
                                    .font(.system(size: 12.5, weight: .semibold))
                                    .foregroundStyle(NomiPalette.text)
                                Spacer()
                                NomiPill(text: shadow.kind.capitalized, tone: .neutral)
                            }
                            Text(shadow.css)
                                .font(.system(size: 11, design: .monospaced))
                                .foregroundStyle(NomiPalette.text2)
                                .textSelection(.enabled)
                        }
                        .padding(10)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .background(
                            NomiPalette.surface2.opacity(0.65),
                            in: RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                        )
                    }
                }
            }
            listBlock("Layering stack", items: system.elevation.layeringStack)

        case .interactions:
            infoRow("Focus style", system.interactions.focusStyle)
            if !system.buttonVariants.isEmpty {
                VStack(alignment: .leading, spacing: 6) {
                    Text("Button variants")
                        .font(.system(size: 12, weight: .semibold))
                        .foregroundStyle(NomiPalette.text2)
                    ForEach(system.buttonVariants) { variant in
                        VStack(alignment: .leading, spacing: 3) {
                            HStack {
                                Text(variant.name)
                                    .font(.system(size: 12.5, weight: .semibold))
                                    .foregroundStyle(NomiPalette.text)
                                Spacer()
                                if let radius = variant.radius, !radius.isEmpty {
                                    NomiPill(text: "r \(radius)", tone: .neutral)
                                }
                            }
                            if let desc = variant.description, !desc.isEmpty {
                                Text(desc)
                                    .font(.system(size: 12))
                                    .foregroundStyle(NomiPalette.text2)
                            }
                            if let sizes = variant.sizes, !sizes.isEmpty {
                                Text("Sizes: \(sizes)")
                                    .font(.system(size: 11, design: .monospaced))
                                    .foregroundStyle(NomiPalette.text3)
                            }
                        }
                        .padding(10)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .background(
                            NomiPalette.surface2.opacity(0.65),
                            in: RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                        )
                    }
                }
            }
            listBlock("Interactive elements", items: system.interactions.workingWidgets)
            listBlock("Static media", items: system.interactions.staticMedia)

        case .structure:
            listBlock("Page landmarks", items: system.structure.landmarks)
            listBlock("Heading hierarchy", items: system.structure.headingHierarchy)

        case .dataDisplay:
            if system.dataDisplay.isEmpty {
                Text("No data display patterns recorded.")
                    .font(.system(size: 13))
                    .foregroundStyle(NomiPalette.text2)
            } else {
                VStack(spacing: 8) {
                    ForEach(system.dataDisplay) { pattern in
                        VStack(alignment: .leading, spacing: 4) {
                            Text(pattern.name)
                                .font(.system(size: 13, weight: .semibold))
                                .foregroundStyle(NomiPalette.text)
                            if !pattern.description.isEmpty {
                                Text(pattern.description)
                                    .font(.system(size: 12))
                                    .foregroundStyle(NomiPalette.text2)
                            }
                            if !pattern.usageTags.isEmpty {
                                HStack(spacing: 6) {
                                    ForEach(pattern.usageTags, id: \.self) { tag in
                                        NomiPill(text: tag, tone: .neutral)
                                    }
                                }
                            }
                        }
                        .padding(12)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .background(
                            NomiPalette.surface2.opacity(0.65),
                            in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                        )
                    }
                }
            }

        case .motionDesign:
            infoRow("Page load", system.motionDesign.onLoad)
            infoRow("Hover feedback", system.motionDesign.hover)
            infoRow("Press feedback", system.motionDesign.press)
            infoRow("Scroll reveal", system.motionDesign.scrollReveal)
            infoRow("Easing curve", system.motionDesign.easingCurve)

        case .navigation:
            infoRow("Desktop pattern", system.navigation.pattern)
            infoRow("Mobile pattern", system.navigation.mobilePattern)
            if let bar = system.announcementBar, let text = bar.text, !text.isEmpty {
                infoRow("Announcement bar", text)
            }
            listBlock("Navigation links", items: system.navigation.items)

        case .icons:
            infoRow("Icon library", system.icons.library)
            infoRow("Stroke weight", system.icons.strokeWeight)
            infoRow("Sizing rule", system.icons.sizingRule)

        case .pageSections:
            if system.pageSections.isEmpty {
                Text("No page sections recorded.")
                    .font(.system(size: 13))
                    .foregroundStyle(NomiPalette.text2)
            } else {
                VStack(spacing: 8) {
                    ForEach(system.pageSections) { section in
                        HStack(alignment: .top, spacing: 10) {
                            Text("\(section.order)")
                                .font(.system(size: 12, weight: .semibold))
                                .monospacedDigit()
                                .foregroundStyle(NomiPalette.accentText)
                                .frame(width: 24, alignment: .leading)
                            VStack(alignment: .leading, spacing: 2) {
                                Text("\(section.name) · \(section.role)")
                                    .font(.system(size: 13, weight: .semibold))
                                    .foregroundStyle(NomiPalette.text)
                                if !section.notes.isEmpty {
                                    Text(section.notes)
                                        .font(.system(size: 12))
                                        .foregroundStyle(NomiPalette.text2)
                                }
                            }
                            Spacer(minLength: 0)
                        }
                        .padding(12)
                        .background(
                            NomiPalette.surface2.opacity(0.65),
                            in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                        )
                    }
                }
            }

        case .websiteAssets:
            if system.websiteAssets.isEmpty {
                Text("No website assets recorded.")
                    .font(.system(size: 13))
                    .foregroundStyle(NomiPalette.text2)
            } else {
                VStack(spacing: 8) {
                    ForEach(system.websiteAssets) { asset in
                        VStack(alignment: .leading, spacing: 4) {
                            HStack {
                                Text(asset.label)
                                    .font(.system(size: 13, weight: .semibold))
                                    .foregroundStyle(NomiPalette.text)
                                Spacer()
                                NomiPill(text: asset.kind.capitalized, tone: .neutral)
                            }
                            Text(asset.licenseAction)
                                .font(.system(size: 12))
                                .foregroundStyle(NomiPalette.accentText)
                        }
                        .padding(12)
                        .background(
                            NomiPalette.surface2.opacity(0.65),
                            in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                        )
                    }
                }
            }
        }
    }

    private func swatchRow(_ token: BrandColorToken) -> some View {
        let isCopied = copiedHex == token.hex

        return Button {
            copyHex(token.hex)
        } label: {
            HStack(spacing: 12) {
                RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                    .fill(Color(soraHex: token.hex))
                    .frame(width: 34, height: 34)
                    .overlay(
                        RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                            .strokeBorder(NomiPalette.borderStrong, lineWidth: 1)
                    )

                VStack(alignment: .leading, spacing: 2) {
                    Text(token.role)
                        .font(.system(size: 13, weight: .semibold))
                        .foregroundStyle(NomiPalette.text)
                    HStack(spacing: 6) {
                        Text(token.hex)
                            .font(.system(size: 12, weight: .medium))
                            .monospacedDigit()
                            .foregroundStyle(NomiPalette.text2)
                        if let note = token.contrastNote, !note.isEmpty {
                            Text("· \(note)")
                                .font(.system(size: 12))
                                .foregroundStyle(NomiPalette.text3)
                                .lineLimit(1)
                        }
                    }
                }

                Spacer(minLength: 8)

                if isCopied {
                    HStack(spacing: 4) {
                        Image(systemName: "checkmark")
                            .font(.system(size: 11, weight: .semibold))
                        Text("Copied")
                            .font(.system(size: 11.5, weight: .semibold))
                    }
                    .foregroundStyle(NomiPalette.accentText)
                } else if let evidence = token.evidence, !evidence.isEmpty {
                    NomiPill(text: evidence, tone: .neutral)
                } else {
                    Image(systemName: "doc.on.doc")
                        .font(.system(size: 12))
                        .foregroundStyle(NomiPalette.text3)
                }
            }
            .padding(10)
            .background(
                NomiPalette.surface2.opacity(0.65),
                in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
            )
            .overlay(
                RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                    .strokeBorder(isCopied ? NomiPalette.accent.opacity(0.35) : NomiPalette.border, lineWidth: 1)
            )
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .help("Click to copy \(token.hex)")
    }

    private var tasteCardPreview: some View {
        let card = system.tasteCard
        let ground = Color(soraHex: card.groundHex)
        let surface = Color(soraHex: card.surfaceHex)
        let ink = Color(soraHex: card.inkHex)
        let accent = Color(soraHex: card.accentHex)
        let buttonInk: Color = SoraFormatters.isLightHex(card.accentHex)
            ? Color(red: 0.08, green: 0.09, blue: 0.12)
            : Color.white

        return ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                Text("Taste card preview")
                    .font(.system(size: 14, weight: .semibold))
                    .foregroundStyle(NomiPalette.text)

                VStack(alignment: .leading, spacing: 12) {
                    Text(card.title.isEmpty ? displayTitle : card.title)
                        .font(.system(size: 14.5, weight: .semibold))
                        .foregroundStyle(ink)
                        .lineLimit(2)

                    VStack(alignment: .leading, spacing: 10) {
                        Text("Surface sample")
                            .font(.system(size: 11.5, weight: .semibold))
                            .foregroundStyle(ink)
                        Text("Primary button")
                            .font(.system(size: 11, weight: .semibold))
                            .foregroundStyle(buttonInk)
                            .padding(.horizontal, 12)
                            .padding(.vertical, 6)
                            .background(accent, in: RoundedRectangle(cornerRadius: NomiRadius.xs, style: .continuous))
                            .overlay(
                                RoundedRectangle(cornerRadius: NomiRadius.xs, style: .continuous)
                                    .strokeBorder(ink.opacity(0.18), lineWidth: 1)
                            )
                    }
                    .padding(12)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(surface, in: RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous))
                    .overlay(
                        RoundedRectangle(cornerRadius: NomiRadius.sm, style: .continuous)
                            .strokeBorder(ink.opacity(0.12), lineWidth: 1)
                    )

                    HStack(spacing: 6) {
                        clickableHexChip(label: "Ground", hex: card.groundHex)
                        clickableHexChip(label: "Accent", hex: card.accentHex)
                    }
                }
                .padding(14)
                .background(ground, in: RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous))
                .overlay(
                    RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)
                        .strokeBorder(NomiPalette.borderStrong, lineWidth: 1)
                )

                if !card.numericRules.isEmpty {
                    VStack(alignment: .leading, spacing: 6) {
                        Text("Key measurements")
                            .font(.system(size: 12.5, weight: .semibold))
                            .foregroundStyle(NomiPalette.text)
                        ForEach(card.numericRules, id: \.self) { rule in
                            Text("• \(rule)")
                                .font(.system(size: 12))
                                .foregroundStyle(NomiPalette.text2)
                        }
                    }
                }
            }
        }
        .nomiCard(padding: 16, cornerRadius: NomiRadius.lg)
    }

    private func clickableHexChip(label: String, hex: String) -> some View {
        let isCopied = copiedHex == hex

        return Button {
            copyHex(hex)
        } label: {
            HStack(spacing: 8) {
                RoundedRectangle(cornerRadius: 4, style: .continuous)
                    .fill(Color(soraHex: hex))
                    .frame(width: 16, height: 16)
                    .overlay(
                        RoundedRectangle(cornerRadius: 4, style: .continuous)
                            .strokeBorder(NomiPalette.borderStrong, lineWidth: 1)
                    )

                VStack(alignment: .leading, spacing: 1) {
                    Text(isCopied ? "Copied" : label)
                        .font(.system(size: 10, weight: .medium))
                        .foregroundStyle(isCopied ? NomiPalette.accentText : NomiPalette.text3)
                    Text(hex)
                        .font(.system(size: 11, weight: .semibold))
                        .monospacedDigit()
                        .foregroundStyle(NomiPalette.text)
                        .lineLimit(1)
                }
            }
            .padding(.horizontal, 8)
            .padding(.vertical, 6)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(
                NomiPalette.surface,
                in: RoundedRectangle(cornerRadius: NomiRadius.xs, style: .continuous)
            )
            .overlay(
                RoundedRectangle(cornerRadius: NomiRadius.xs, style: .continuous)
                    .strokeBorder(NomiPalette.border, lineWidth: 1)
            )
        }
        .buttonStyle(.plain)
        .help("Click to copy \(hex)")
    }

    private func infoRow(_ label: String, _ value: String) -> some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(label)
                .font(.system(size: 12, weight: .semibold))
                .foregroundStyle(NomiPalette.text2)
            Text(value.isEmpty ? "—" : value)
                .font(.system(size: 13))
                .foregroundStyle(NomiPalette.text)
                .textSelection(.enabled)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func listBlock(_ title: String, items: [String]) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(title)
                .font(.system(size: 12, weight: .semibold))
                .foregroundStyle(NomiPalette.text2)
            if items.isEmpty {
                Text("None recorded")
                    .font(.system(size: 12.5))
                    .foregroundStyle(NomiPalette.text3)
            } else {
                VStack(alignment: .leading, spacing: 4) {
                    ForEach(items, id: \.self) { item in
                        Text("• \(item)")
                            .font(.system(size: 13))
                            .foregroundStyle(NomiPalette.text)
                    }
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func copyHex(_ hex: String) {
        ClipboardHelper.copy(hex)
        copiedHex = hex
        Task {
            try? await Task.sleep(for: .seconds(1.8))
            if copiedHex == hex {
                copiedHex = nil
            }
        }
    }
}
