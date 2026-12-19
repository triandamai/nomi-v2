import Foundation

/// Color tier for verification alignment percentage pills.
public enum AlignmentTone: String, Sendable, Equatable {
    case emerald
    case amber
    case red

    public static func forPercent(_ percent: Int) -> AlignmentTone {
        if percent >= 85 {
            return .emerald
        }
        if percent >= 60 {
            return .amber
        }
        return .red
    }
}

/// Pure formatters for Glicko-2 ratings, win rates, and diagnostic deltas.
public enum SoraFormatters {
    public static func glickoSummary(mu: Double, phi: Double) -> String {
        String(format: "%.0f ± %.0f", mu, phi)
    }

    public static func winRatePercent(_ winRate: Double) -> String {
        let clamped = max(0.0, min(1.0, winRate))
        return String(format: "%.1f%%", clamped * 100.0)
    }

    public static func signedDelta(_ delta: Double, decimals: Int = 2) -> String {
        let prefix = delta >= 0 ? "+" : ""
        return prefix + String(format: "%.\(decimals)f", delta)
    }

    public static func signedIntDelta(_ delta: Int) -> String {
        delta > 0 ? "+\(delta)" : "\(delta)"
    }

    public static func plainTierLabel(_ tier: String) -> String {
        switch tier.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() {
        case "s", "gold", "strong":
            return "Top Pick"
        case "a", "silver", "good":
            return "Strong"
        case "b", "standard", "related":
            return "Good"
        case "discovery":
            return "Explore"
        case "capture", "sora_gen":
            return "Generated"
        case let other where !other.isEmpty:
            return other.replacingOccurrences(of: "_", with: " ").capitalized
        default:
            return "Good"
        }
    }

    public static func parseHexRGB(_ rawHex: String) -> (red: Double, green: Double, blue: Double)? {
        let trimmed = rawHex.trimmingCharacters(in: .whitespacesAndNewlines)
        let cleaned = trimmed.hasPrefix("#") ? String(trimmed.dropFirst()) : trimmed
        guard cleaned.count == 6 || cleaned.count == 8 else {
            return nil
        }
        let hex6 = cleaned.count == 8 ? String(cleaned.prefix(6)) : cleaned
        guard let value = UInt64(hex6, radix: 16) else {
            return nil
        }
        let r = Double((value >> 16) & 0xFF) / 255.0
        let g = Double((value >> 8) & 0xFF) / 255.0
        let b = Double(value & 0xFF) / 255.0
        return (r, g, b)
    }

    public static func isLightHex(_ rawHex: String) -> Bool {
        guard let rgb = parseHexRGB(rawHex) else {
            return false
        }
        let luminance = 0.2126 * rgb.red + 0.7152 * rgb.green + 0.0722 * rgb.blue
        return luminance > 0.55
    }
}
