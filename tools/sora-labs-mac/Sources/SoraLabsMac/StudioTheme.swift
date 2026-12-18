import AppKit
import SoraLabsCore
import SwiftUI

enum StudioPalette {
    static let canvas = Color(red: 0.043, green: 0.047, blue: 0.059)
    static let panel = Color(red: 0.078, green: 0.086, blue: 0.110)
    static let elevated = Color(red: 0.106, green: 0.118, blue: 0.149)
    static let hairline = Color.white.opacity(0.08)
    static let hairlineStrong = Color.white.opacity(0.16)
    static let ink = Color(red: 0.957, green: 0.961, blue: 0.969)
    static let inkMuted = Color(red: 0.612, green: 0.639, blue: 0.686)
    static let accent = Color(red: 0.369, green: 0.416, blue: 0.824)
    static let emerald = Color(red: 0.133, green: 0.773, blue: 0.369)
    static let amber = Color(red: 0.961, green: 0.620, blue: 0.043)
    static let red = Color(red: 0.937, green: 0.267, blue: 0.267)
}

extension Color {
    init(soraHex: String, fallback: Color = StudioPalette.panel) {
        if let rgb = SoraFormatters.parseHexRGB(soraHex) {
            self.init(red: rgb.red, green: rgb.green, blue: rgb.blue)
        } else {
            self = fallback
        }
    }
}

struct StudioCardModifier: ViewModifier {
    var padding: CGFloat = 16
    var cornerRadius: CGFloat = 12

    func body(content: Content) -> some View {
        content
            .padding(padding)
            .background(StudioPalette.panel, in: RoundedRectangle(cornerRadius: cornerRadius, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                    .strokeBorder(StudioPalette.hairline, lineWidth: 1)
            )
    }
}

extension View {
    func studioCard(padding: CGFloat = 16, cornerRadius: CGFloat = 12) -> some View {
        modifier(StudioCardModifier(padding: padding, cornerRadius: cornerRadius))
    }
}

struct TierBadge: View {
    let tier: String

    private var tint: Color {
        switch tier.lowercased() {
        case "strong":
            return StudioPalette.emerald
        case "good":
            return StudioPalette.accent
        case "related":
            return StudioPalette.amber
        default:
            return StudioPalette.inkMuted
        }
    }

    var body: some View {
        Text(tier.uppercased())
            .font(.system(size: 10, weight: .semibold, design: .monospaced))
            .tracking(0.5)
            .padding(.horizontal, 7)
            .padding(.vertical, 3)
            .foregroundStyle(tint)
            .background(tint.opacity(0.14), in: Capsule())
            .overlay(Capsule().strokeBorder(tint.opacity(0.35), lineWidth: 1))
    }
}

struct AlignmentPercentPill: View {
    let percent: Int

    private var tint: Color {
        switch AlignmentTone.forPercent(percent) {
        case .emerald:
            return StudioPalette.emerald
        case .amber:
            return StudioPalette.amber
        case .red:
            return StudioPalette.red
        }
    }

    var body: some View {
        Text("\(percent)% aligned")
            .font(.system(size: 11, weight: .semibold, design: .monospaced))
            .monospacedDigit()
            .padding(.horizontal, 9)
            .padding(.vertical, 4)
            .foregroundStyle(tint)
            .background(tint.opacity(0.14), in: Capsule())
            .overlay(Capsule().strokeBorder(tint.opacity(0.4), lineWidth: 1))
    }
}

struct NotInReferenceBadge: View {
    var text: String = "not in reference"

    var body: some View {
        Text(text)
            .font(.system(size: 10, weight: .semibold, design: .monospaced))
            .foregroundStyle(StudioPalette.red)
            .padding(.horizontal, 7)
            .padding(.vertical, 3)
            .background(StudioPalette.red.opacity(0.08), in: Capsule())
            .overlay(Capsule().strokeBorder(StudioPalette.red.opacity(0.7), lineWidth: 1))
    }
}

/// Renders either base64 image data, a remote image URL, or a crisp token-backed studio preview card.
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
        Group {
            if let nsImage = decodedBase64Image {
                Image(nsImage: nsImage)
                    .resizable()
                    .scaledToFit()
                    .frame(maxWidth: .infinity, maxHeight: height)
                    .background(Color.black.opacity(0.35))
                    .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
            } else if let rawURL = imageURL, let url = URL(string: rawURL) {
                AsyncImage(url: url) { phase in
                    switch phase {
                    case .success(let image):
                        image
                            .resizable()
                            .scaledToFit()
                            .frame(maxWidth: .infinity, maxHeight: height)
                    case .failure:
                        tokenFallbackSurface
                    case .empty:
                        ZStack {
                            tokenFallbackSurface
                            ProgressView()
                                .controlSize(.small)
                        }
                    @unknown default:
                        tokenFallbackSurface
                    }
                }
                .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
            } else {
                tokenFallbackSurface
            }
        }
        .overlay(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .strokeBorder(StudioPalette.hairlineStrong, lineWidth: 1)
        )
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

    private var tokenFallbackSurface: some View {
        let ground = Color(soraHex: groundHex ?? "#14171F")
        let accent = Color(soraHex: accentHex ?? "#5E6AD2", fallback: StudioPalette.accent)
        let isLight = (mode?.lowercased() == "light")
        let textColor: Color = isLight ? Color(red: 0.08, green: 0.09, blue: 0.12) : .white

        return ZStack(alignment: .topLeading) {
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .fill(ground)

            VStack(alignment: .leading, spacing: 12) {
                HStack {
                    Circle().fill(accent).frame(width: 10, height: 10)
                    Text(title)
                        .font(.system(size: 15, weight: .semibold))
                        .foregroundStyle(textColor)
                    Spacer()
                    if let mode {
                        Text(mode.uppercased())
                            .font(.system(size: 9, weight: .bold, design: .monospaced))
                            .padding(.horizontal, 6)
                            .padding(.vertical, 2)
                            .foregroundStyle(textColor.opacity(0.75))
                            .background(textColor.opacity(0.08), in: Capsule())
                    }
                }

                if let subtitle, !subtitle.isEmpty {
                    Text(subtitle)
                        .font(.system(size: 12))
                        .foregroundStyle(textColor.opacity(0.7))
                }

                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .fill(textColor.opacity(0.06))
                    .overlay(
                        VStack(alignment: .leading, spacing: 8) {
                            RoundedRectangle(cornerRadius: 4)
                                .fill(textColor.opacity(0.18))
                                .frame(width: 150, height: 10)
                            RoundedRectangle(cornerRadius: 4)
                                .fill(textColor.opacity(0.10))
                                .frame(maxWidth: .infinity, maxHeight: 8)
                            HStack(spacing: 8) {
                                RoundedRectangle(cornerRadius: 6)
                                    .fill(accent)
                                    .frame(width: 84, height: 22)
                                RoundedRectangle(cornerRadius: 6)
                                    .strokeBorder(textColor.opacity(0.18), lineWidth: 1)
                                    .frame(width: 72, height: 22)
                            }
                        }
                        .padding(14),
                        alignment: .topLeading
                    )
                    .frame(height: max(92, height - 110))

                HStack(spacing: 6) {
                    if let groundHex {
                        Label(groundHex, systemImage: "square.fill")
                            .font(.system(size: 10, design: .monospaced))
                            .foregroundStyle(textColor.opacity(0.7))
                    }
                    if let accentHex {
                        Label(accentHex, systemImage: "circle.fill")
                            .font(.system(size: 10, design: .monospaced))
                            .foregroundStyle(accent)
                    }
                    Spacer()
                    ForEach(tags.prefix(3), id: \.self) { tag in
                        Text(tag)
                            .font(.system(size: 10, design: .monospaced))
                            .foregroundStyle(textColor.opacity(0.75))
                            .padding(.horizontal, 6)
                            .padding(.vertical, 2)
                            .background(textColor.opacity(0.08), in: Capsule())
                    }
                }
            }
            .padding(16)
        }
        .frame(maxWidth: .infinity)
        .frame(height: height)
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
