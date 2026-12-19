import AppKit
import SoraLabsCore
import SwiftUI

/// User-selectable appearance override for Sora Labs.
enum NomiAppearance: String, CaseIterable, Identifiable, Sendable {
    case system
    case light
    case dark

    var id: String { rawValue }

    var colorScheme: ColorScheme? {
        switch self {
        case .system:
            return nil
        case .light:
            return .light
        case .dark:
            return .dark
        }
    }

    var label: String {
        switch self {
        case .system:
            return "System"
        case .light:
            return "Light"
        case .dark:
            return "Dark"
        }
    }

    var symbol: String {
        switch self {
        case .system:
            return "circle.lefthalf.filled"
        case .light:
            return "sun.max"
        case .dark:
            return "moon"
        }
    }
}

/// Adaptive Nomi v4 design tokens backed by dynamic sRGB AppKit colors.
enum NomiPalette {
    static let bg = adaptive(
        light: (0.9819, 0.9804, 0.9746, 1.0),
        dark: (0.0319, 0.0375, 0.0472, 1.0)
    )
    static let rail = adaptive(
        light: (0.9622, 0.9608, 0.9550, 1.0),
        dark: (0.0518, 0.0591, 0.0709, 1.0)
    )
    static let surface = adaptive(
        light: (1.0, 1.0, 1.0, 1.0),
        dark: (0.0737, 0.0824, 0.0964, 1.0)
    )
    static let surface2 = adaptive(
        light: (0.9421, 0.9399, 0.9313, 1.0),
        dark: (0.1019, 0.1121, 0.1284, 1.0)
    )
    static let surfaceHover = adaptive(
        light: (0.9195, 0.9166, 0.9051, 1.0),
        dark: (0.1228, 0.1343, 0.1530, 1.0)
    )
    static let border = adaptive(
        light: (0.0, 0.0, 0.0, 0.075),
        dark: (1.0, 1.0, 1.0, 0.08)
    )
    static let borderStrong = adaptive(
        light: (0.0, 0.0, 0.0, 0.14),
        dark: (1.0, 1.0, 1.0, 0.14)
    )
    static let imgOutline = adaptive(
        light: (0.0, 0.0, 0.0, 0.10),
        dark: (1.0, 1.0, 1.0, 0.10)
    )
    static let text = adaptive(
        light: (0.0566, 0.0651, 0.0787, 1.0),
        dark: (0.9352, 0.9417, 0.9521, 1.0)
    )
    static let text2 = adaptive(
        light: (0.2792, 0.2923, 0.3135, 1.0),
        dark: (0.6581, 0.6703, 0.6899, 1.0)
    )
    static let text3 = adaptive(
        light: (0.4458, 0.4572, 0.4755, 1.0),
        dark: (0.4345, 0.4458, 0.4640, 1.0)
    )
    static let accent = adaptive(
        light: (0.0000, 0.5572, 0.3460, 1.0),
        dark: (0.2484, 0.8128, 0.5856, 1.0)
    )
    static let accentInk = adaptive(
        light: (0.9783, 0.9906, 0.9837, 1.0),
        dark: (0.0036, 0.0587, 0.0290, 1.0)
    )
    static let accentSoft = adaptive(
        light: (0.0000, 0.5572, 0.3460, 0.11),
        dark: (0.2484, 0.8128, 0.5856, 0.14)
    )
    static let accentText = adaptive(
        light: (0.0000, 0.4094, 0.2242, 1.0),
        dark: (0.4193, 0.8715, 0.6674, 1.0)
    )
    static let warn = adaptive(
        light: (0.6957, 0.3024, 0.0000, 1.0),
        dark: (0.9496, 0.7081, 0.2887, 1.0)
    )
    static let warnSoft = adaptive(
        light: (0.9098, 0.6157, 0.1412, 0.16),
        dark: (0.9496, 0.7081, 0.2887, 0.14)
    )
    static let danger = adaptive(
        light: (0.8159, 0.1687, 0.1932, 1.0),
        dark: (0.9843, 0.3769, 0.3713, 1.0)
    )
    static let dangerSoft = adaptive(
        light: (0.8159, 0.1687, 0.1932, 0.11),
        dark: (0.9843, 0.3769, 0.3713, 0.14)
    )
    static let info = adaptive(
        light: (0.0304, 0.4433, 0.7578, 1.0),
        dark: (0.4390, 0.7186, 0.9787, 1.0)
    )
    static let infoSoft = adaptive(
        light: (0.0304, 0.4433, 0.7578, 0.11),
        dark: (0.4390, 0.7186, 0.9787, 0.14)
    )

    static let canvas = bg
    static let panel = surface
    static let elevated = surface2
    static let hairline = border
    static let hairlineStrong = borderStrong
    static let ink = text
    static let inkMuted = text2
    static let emerald = accent
    static let amber = warn
    static let red = danger

    private typealias RGBA = (CGFloat, CGFloat, CGFloat, CGFloat)

    private static func adaptive(light: RGBA, dark: RGBA) -> Color {
        let nsColor = NSColor(name: nil) { appearance in
            let isDark = appearance.bestMatch(from: [
                .darkAqua,
                .vibrantDark,
                .accessibilityHighContrastDarkAqua,
                .aqua,
                .vibrantLight,
                .accessibilityHighContrastAqua
            ]).map { match in
                match == .darkAqua || match == .vibrantDark || match == .accessibilityHighContrastDarkAqua
            } ?? false
            let c = isDark ? dark : light
            return NSColor(srgbRed: c.0, green: c.1, blue: c.2, alpha: c.3)
        }
        return Color(nsColor: nsColor)
    }
}

/// Compatibility alias preserving existing Stage 1 view references.
typealias StudioPalette = NomiPalette

/// Continuous corner radius scale matching Nomi v4.
enum NomiRadius {
    static let xs: CGFloat = 6
    static let sm: CGFloat = 8
    static let md: CGFloat = 10
    static let lg: CGFloat = 14
    static let xl: CGFloat = 18
    static let pill: CGFloat = 999
}

extension Color {
    init(soraHex: String, fallback: Color = NomiPalette.surface2) {
        if let rgb = SoraFormatters.parseHexRGB(soraHex) {
            self.init(red: rgb.red, green: rgb.green, blue: rgb.blue)
        } else {
            self = fallback
        }
    }
}

struct NomiCardModifier: ViewModifier {
    @Environment(\.colorScheme) private var colorScheme
    var padding: CGFloat = 16
    var cornerRadius: CGFloat = NomiRadius.lg
    var elevated: Bool = false

    func body(content: Content) -> some View {
        let shape = RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
        let fill = elevated ? NomiPalette.surface2 : NomiPalette.surface

        content
            .padding(padding)
            .background(fill, in: shape)
            .overlay(
                shape.strokeBorder(
                    elevated ? NomiPalette.borderStrong : NomiPalette.border,
                    lineWidth: 1
                )
            )
            .overlay(alignment: .top) {
                if colorScheme == .dark {
                    shape
                        .strokeBorder(
                            LinearGradient(
                                colors: [Color.white.opacity(0.08), Color.clear],
                                startPoint: .top,
                                endPoint: .center
                            ),
                            lineWidth: 1
                        )
                        .allowsHitTesting(false)
                }
            }
            .shadow(
                color: colorScheme == .light ? Color.black.opacity(elevated ? 0.06 : 0.035) : .clear,
                radius: elevated ? 10 : 6,
                x: 0,
                y: elevated ? 4 : 2
            )
    }
}

extension View {
    func nomiCard(
        padding: CGFloat = 16,
        cornerRadius: CGFloat = NomiRadius.lg,
        elevated: Bool = false
    ) -> some View {
        modifier(NomiCardModifier(padding: padding, cornerRadius: cornerRadius, elevated: elevated))
    }

    func studioCard(padding: CGFloat = 16, cornerRadius: CGFloat = NomiRadius.lg) -> some View {
        modifier(NomiCardModifier(padding: padding, cornerRadius: cornerRadius, elevated: false))
    }
}

enum NomiButtonVariant {
    case primary
    case secondary
    case ghost
    case danger
    case subtleAccent
}

enum NomiButtonSize {
    case regular
    case compact
}

/// Tactile Nomi v4 button style with continuous radius and crisp press feedback.
struct NomiButtonStyle: ButtonStyle {
    var variant: NomiButtonVariant = .secondary
    var size: NomiButtonSize = .regular

    func makeBody(configuration: Configuration) -> some View {
        NomiButtonBody(
            configuration: configuration,
            variant: variant,
            size: size
        )
    }

    private struct NomiButtonBody: View {
        let configuration: Configuration
        let variant: NomiButtonVariant
        let size: NomiButtonSize
        @Environment(\.isEnabled) private var isEnabled
        @State private var isHovering = false

        var body: some View {
            let horizontalPadding: CGFloat = size == .compact ? 10 : 14
            let verticalPadding: CGFloat = size == .compact ? 6 : 8
            let fontSize: CGFloat = size == .compact ? 12 : 13
            let shape = RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)

            configuration.label
                .font(.system(size: fontSize, weight: .semibold))
                .padding(.horizontal, horizontalPadding)
                .padding(.vertical, verticalPadding)
                .foregroundStyle(foregroundColor)
                .background(backgroundColor(pressed: configuration.isPressed), in: shape)
                .overlay(
                    shape.strokeBorder(borderColor, lineWidth: variant == .ghost ? 0 : 1)
                )
                .scaleEffect(configuration.isPressed && isEnabled ? 0.98 : 1.0)
                .opacity(isEnabled ? 1.0 : 0.48)
                .animation(.easeOut(duration: 0.14), value: configuration.isPressed)
                .animation(.easeOut(duration: 0.14), value: isHovering)
                .onHover { isHovering = $0 }
        }

        private var foregroundColor: Color {
            switch variant {
            case .primary:
                return NomiPalette.accentInk
            case .secondary:
                return NomiPalette.text
            case .ghost:
                return isHovering ? NomiPalette.text : NomiPalette.text2
            case .danger:
                return NomiPalette.danger
            case .subtleAccent:
                return NomiPalette.accentText
            }
        }

        private func backgroundColor(pressed: Bool) -> Color {
            switch variant {
            case .primary:
                return NomiPalette.accent.opacity(pressed ? 0.86 : (isHovering ? 0.92 : 1.0))
            case .secondary:
                if pressed || isHovering {
                    return NomiPalette.surfaceHover
                }
                return NomiPalette.surface2
            case .ghost:
                if pressed || isHovering {
                    return NomiPalette.surface2
                }
                return .clear
            case .danger:
                return NomiPalette.dangerSoft.opacity(pressed ? 1.0 : (isHovering ? 0.9 : 0.72))
            case .subtleAccent:
                return NomiPalette.accentSoft.opacity(pressed ? 1.0 : (isHovering ? 0.9 : 0.72))
            }
        }

        private var borderColor: Color {
            switch variant {
            case .primary:
                return NomiPalette.accent.opacity(0.25)
            case .secondary:
                return isHovering ? NomiPalette.borderStrong : NomiPalette.border
            case .ghost:
                return .clear
            case .danger:
                return NomiPalette.danger.opacity(0.28)
            case .subtleAccent:
                return NomiPalette.accent.opacity(0.24)
            }
        }
    }
}

enum NomiPillTone {
    case neutral
    case accent
    case warn
    case danger
    case info
}

/// Calm pill badge used for status, tiers, and metadata labels.
struct NomiPill: View {
    let text: String
    var icon: String? = nil
    var tone: NomiPillTone = .neutral

    var body: some View {
        HStack(spacing: 5) {
            if let icon {
                Image(systemName: icon)
                    .font(.system(size: 10, weight: .semibold))
            }
            Text(text)
                .font(.system(size: 11, weight: .semibold))
                .monospacedDigit()
        }
        .padding(.horizontal, 8)
        .padding(.vertical, 3.5)
        .foregroundStyle(foreground)
        .background(background, in: Capsule())
        .overlay(Capsule().strokeBorder(border, lineWidth: 1))
    }

    private var foreground: Color {
        switch tone {
        case .neutral:
            return NomiPalette.text2
        case .accent:
            return NomiPalette.accentText
        case .warn:
            return NomiPalette.warn
        case .danger:
            return NomiPalette.danger
        case .info:
            return NomiPalette.info
        }
    }

    private var background: Color {
        switch tone {
        case .neutral:
            return NomiPalette.surface2
        case .accent:
            return NomiPalette.accentSoft
        case .warn:
            return NomiPalette.warnSoft
        case .danger:
            return NomiPalette.dangerSoft
        case .info:
            return NomiPalette.infoSoft
        }
    }

    private var border: Color {
        switch tone {
        case .neutral:
            return NomiPalette.border
        case .accent:
            return NomiPalette.accent.opacity(0.22)
        case .warn:
            return NomiPalette.warn.opacity(0.24)
        case .danger:
            return NomiPalette.danger.opacity(0.24)
        case .info:
            return NomiPalette.info.opacity(0.24)
        }
    }
}

/// Standardized section header with title, supporting subtitle, and optional trailing actions.
struct NomiSectionHeader<Trailing: View>: View {
    let title: String
    var subtitle: String? = nil
    @ViewBuilder let trailing: () -> Trailing

    init(
        title: String,
        subtitle: String? = nil,
        @ViewBuilder trailing: @escaping () -> Trailing = { EmptyView() }
    ) {
        self.title = title
        self.subtitle = subtitle
        self.trailing = trailing
    }

    var body: some View {
        HStack(alignment: .center, spacing: 12) {
            VStack(alignment: .leading, spacing: 3) {
                Text(title)
                    .font(.system(size: 20, weight: .semibold))
                    .foregroundStyle(NomiPalette.text)
                if let subtitle, !subtitle.isEmpty {
                    Text(subtitle)
                        .font(.system(size: 13))
                        .foregroundStyle(NomiPalette.text2)
                }
            }
            Spacer(minLength: 8)
            trailing()
        }
    }
}

/// Clean empty-state panel with optional single primary recovery action.
struct NomiEmptyState: View {
    let icon: String
    let title: String
    let message: String
    var actionTitle: String? = nil
    var action: (() -> Void)? = nil

    var body: some View {
        VStack(spacing: 12) {
            Image(systemName: icon)
                .font(.system(size: 24, weight: .medium))
                .foregroundStyle(NomiPalette.text3)
                .frame(width: 48, height: 48)
                .background(NomiPalette.surface2, in: Circle())
            Text(title)
                .font(.system(size: 15, weight: .semibold))
                .foregroundStyle(NomiPalette.text)
            Text(message)
                .font(.system(size: 13))
                .foregroundStyle(NomiPalette.text2)
                .multilineTextAlignment(.center)
                .frame(maxWidth: 360)
            if let actionTitle, let action {
                Button(actionTitle, action: action)
                    .buttonStyle(NomiButtonStyle(variant: .primary, size: .regular))
                    .padding(.top, 4)
            }
        }
        .frame(maxWidth: .infinity)
        .padding(.vertical, 36)
        .padding(.horizontal, 24)
        .nomiCard(padding: 16, cornerRadius: NomiRadius.lg)
    }
}

/// Renders the bundled Nomi wordmark adapted to the active color scheme.
struct NomiWordmarkView: View {
    @Environment(\.colorScheme) private var colorScheme
    var height: CGFloat = 20

    var body: some View {
        if let image = logoImage {
            Image(nsImage: image)
                .resizable()
                .scaledToFit()
                .frame(height: height)
        } else {
            HStack(spacing: 6) {
                Circle()
                    .fill(NomiPalette.accent)
                    .frame(width: 8, height: 8)
                Text("nomi")
                    .font(.system(size: height * 0.9, weight: .semibold))
                    .tracking(-0.4)
                    .foregroundStyle(NomiPalette.text)
            }
        }
    }

    private var logoImage: NSImage? {
        let name = colorScheme == .dark ? "nomi-logo-dark" : "nomi-logo-light"
        if let url = Bundle.main.url(forResource: name, withExtension: "webp") {
            return NSImage(contentsOf: url)
        }
        if let url = Bundle.main.url(forResource: name, withExtension: "webp", subdirectory: "Resources") {
            return NSImage(contentsOf: url)
        }
        return nil
    }
}

struct TierBadge: View {
    let tier: String

    private var tone: NomiPillTone {
        switch tier.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() {
        case "s", "gold", "strong":
            return .accent
        case "a", "silver", "good":
            return .info
        case "b", "standard", "related":
            return .warn
        default:
            return .neutral
        }
    }

    var body: some View {
        NomiPill(text: SoraFormatters.plainTierLabel(tier), tone: tone)
    }
}

struct AlignmentPercentPill: View {
    let percent: Int

    private var tone: NomiPillTone {
        switch AlignmentTone.forPercent(percent) {
        case .emerald:
            return .accent
        case .amber:
            return .warn
        case .red:
            return .danger
        }
    }

    var body: some View {
        NomiPill(text: "\(percent)% aligned", tone: tone)
    }
}

struct NotInReferenceBadge: View {
    var text: String = "Extra element"

    var body: some View {
        NomiPill(text: text, tone: .danger)
    }
}

@MainActor
private enum NomiImageCache {
    static let shared: NSCache<NSString, NSImage> = {
        let cache = NSCache<NSString, NSImage>()
        cache.countLimit = 180
        return cache
    }()
}

/// Loads authenticated or local preview images with in-memory caching and a clean placeholder fallback.
struct NomiMediaFrame: View {
    var client: LabAPIClient? = nil
    let imageURL: String?
    var imageBase64: String? = nil
    let title: String
    var subtitle: String? = nil
    var groundHex: String? = nil
    var accentHex: String? = nil
    var mode: String? = nil
    let height: CGFloat
    var aspectFill: Bool = false

    @State private var loadedImage: NSImage?
    @State private var loadFailed = false
    @State private var isLoading = false
    @State private var pulse = false

    var body: some View {
        let shape = RoundedRectangle(cornerRadius: NomiRadius.md, style: .continuous)

        Group {
            if let base64Image = decodedBase64Image {
                imageView(base64Image)
            } else if let loadedImage {
                imageView(loadedImage)
            } else if shouldAttemptLoad && !loadFailed {
                loadingPlaceholder
            } else {
                fallbackCard
            }
        }
        .frame(maxWidth: .infinity)
        .frame(height: height)
        .clipShape(shape)
        .overlay(shape.strokeBorder(NomiPalette.imgOutline, lineWidth: 1))
        .task(id: cacheKey) {
            await loadIfNeeded()
        }
    }

    private var shouldAttemptLoad: Bool {
        guard let raw = imageURL?.trimmingCharacters(in: .whitespacesAndNewlines) else { return false }
        return !raw.isEmpty
    }

    private var cacheKey: String {
        let base = client?.serverURL ?? "direct"
        return "\(base)|\(imageURL ?? "")"
    }

    @ViewBuilder
    private func imageView(_ image: NSImage) -> some View {
        if aspectFill {
            Color.clear
                .frame(maxWidth: .infinity)
                .frame(height: height)
                .overlay {
                    Image(nsImage: image)
                        .resizable()
                        .scaledToFill()
                }
                .clipped()
        } else {
            Image(nsImage: image)
                .resizable()
                .scaledToFit()
                .frame(maxWidth: .infinity, maxHeight: height)
                .background(NomiPalette.surface2.opacity(0.6))
        }
    }

    private var loadingPlaceholder: some View {
        ZStack {
            NomiPalette.surface2
                .opacity(pulse ? 0.55 : 0.95)
            Image(systemName: "photo")
                .font(.system(size: 18, weight: .regular))
                .foregroundStyle(NomiPalette.text3.opacity(0.6))
        }
        .onAppear {
            withAnimation(.easeInOut(duration: 0.9).repeatForever(autoreverses: true)) {
                pulse = true
            }
        }
    }

    private var decodedBase64Image: NSImage? {
        guard let raw = imageBase64, !raw.isEmpty else { return nil }
        let cleaned: String
        if let commaRange = raw.range(of: "base64,") {
            cleaned = String(raw[commaRange.upperBound...])
        } else {
            cleaned = raw
        }
        guard let data = Data(base64Encoded: cleaned, options: .ignoreUnknownCharacters) else {
            return nil
        }
        return NSImage(data: data)
    }

    private var fallbackCard: some View {
        let isLight = (mode?.lowercased() == "light")
        let ground = Color(soraHex: groundHex ?? "", fallback: isLight ? Color.white : NomiPalette.surface2)
        let accent = Color(soraHex: accentHex ?? "", fallback: NomiPalette.accent)
        let inkColor: Color = isLight ? Color(red: 0.08, green: 0.09, blue: 0.12) : Color(red: 0.94, green: 0.95, blue: 0.96)

        return ZStack(alignment: .center) {
            ground
            VStack(spacing: 8) {
                Circle()
                    .fill(accent)
                    .frame(width: 10, height: 10)
                Text(title)
                    .font(.system(size: 14, weight: .semibold))
                    .foregroundStyle(inkColor)
                    .multilineTextAlignment(.center)
                    .lineLimit(2)
                    .padding(.horizontal, 16)
                if let subtitle, !subtitle.isEmpty {
                    Text(subtitle)
                        .font(.system(size: 11))
                        .foregroundStyle(inkColor.opacity(0.68))
                        .lineLimit(1)
                        .padding(.horizontal, 16)
                }
            }
        }
    }

    @MainActor
    private func loadIfNeeded() async {
        loadedImage = nil
        loadFailed = false

        guard let raw = imageURL?.trimmingCharacters(in: .whitespacesAndNewlines), !raw.isEmpty else {
            return
        }
        let key = cacheKey as NSString
        if let cached = NomiImageCache.shared.object(forKey: key) {
            loadedImage = cached
            return
        }
        isLoading = true
        defer { isLoading = false }

        do {
            let data: Data
            if let client {
                data = try await client.fetchImageData(for: raw)
            } else if let url = URL(string: raw),
                      let scheme = url.scheme?.lowercased(),
                      scheme == "http" || scheme == "https" {
                let (bytes, response) = try await URLSession.shared.data(from: url)
                guard let http = response as? HTTPURLResponse, (200...299).contains(http.statusCode) else {
                    loadFailed = true
                    return
                }
                data = bytes
            } else {
                loadFailed = true
                return
            }
            guard let image = NSImage(data: data) else {
                loadFailed = true
                return
            }
            NomiImageCache.shared.setObject(image, forKey: key)
            if !Task.isCancelled {
                loadedImage = image
            }
        } catch {
            if !Task.isCancelled {
                loadFailed = true
            }
        }
    }
}

/// Compatibility preview canvas forwarding to `NomiMediaFrame`.
struct RenderPreviewCanvas: View {
    let title: String
    let subtitle: String?
    let imageURL: String?
    let imageBase64: String?
    let groundHex: String?
    let accentHex: String?
    let mode: String?
    let tags: [String]
    let height: CGFloat

    var body: some View {
        NomiMediaFrame(
            client: nil,
            imageURL: imageURL,
            imageBase64: imageBase64,
            title: title,
            subtitle: subtitle,
            groundHex: groundHex,
            accentHex: accentHex,
            mode: mode,
            height: height,
            aspectFill: false
        )
    }
}

enum ClipboardHelper {
    @MainActor
    static func copy(_ text: String) {
        let pasteboard = NSPasteboard.general
        pasteboard.clearContents()
        pasteboard.setString(text, forType: .string)
    }
}
