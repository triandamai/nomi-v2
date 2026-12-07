//! Built-in Lucide 24×24 SVG stroke path registry for `.pen` `icon` / `icon_font` nodes.
//! Kept in lockstep with `frontend-new/src/lib/design/lucideIcons.ts`.

fn normalize_icon_name(raw: &str) -> String {
    let trimmed = raw
        .trim()
        .strip_prefix("lucide:")
        .or_else(|| raw.trim().strip_prefix("lucide/"))
        .unwrap_or(raw.trim());
    let mut out = String::with_capacity(trimmed.len() + 4);
    let mut prev_dash = true;
    let mut prev_alpha = false;
    for ch in trimmed.chars() {
        if ch == '_' || ch == '-' || ch.is_whitespace() {
            if !prev_dash {
                out.push('-');
                prev_dash = true;
            }
            prev_alpha = false;
        } else if ch.is_ascii_uppercase() {
            if !prev_dash && !out.is_empty() {
                out.push('-');
            }
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
            prev_alpha = true;
        } else if ch.is_ascii_digit() {
            if prev_alpha && !prev_dash {
                out.push('-');
            }
            out.push(ch);
            prev_dash = false;
            prev_alpha = false;
        } else if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
            prev_alpha = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

/// Returns a Lucide 24×24 viewBox SVG path (`d` attribute) for a named icon, or `None` if unknown.
pub fn lucide_path(name: &str) -> Option<&'static str> {
    let key = normalize_icon_name(name);
    let d = match key.as_str() {
        "arrow-right" => "M5 12h14M12 5l7 7-7 7",
        "arrow-left" => "M19 12H5M12 19l-7-7 7-7",
        "arrow-up" => "M12 19V5M5 12l7-7 7 7",
        "arrow-down" => "M12 5v14M19 12l-7 7-7-7",
        "arrow-up-right" => "M7 17L17 7M7 7h10v10",
        "chevron-right" => "M9 18l6-6-6-6",
        "chevron-left" => "M15 18l-6-6 6-6",
        "chevron-down" => "M6 9l6 6 6-6",
        "chevron-up" => "M18 15l-6-6-6 6",
        "check" => "M20 6L9 17l-5-5",
        "x" | "close" => "M18 6L6 18M6 6l12 12",
        "plus" => "M5 12h14M12 5v14",
        "minus" => "M5 12h14",
        "menu" => "M4 6h16M4 12h16M4 18h16",
        "search" => "M21 21l-4.35-4.35M19 11a8 8 0 1 1-16 0 8 8 0 0 1 16 0Z",
        "home" => "M3 10a2 2 0 0 1 .71-1.53l7-6a2 2 0 0 1 2.58 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-9Z M9 21v-8a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v8",
        "user" => "M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2M16 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0Z",
        "users" => "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0ZM22 21v-2a4 4 0 0 0-3-3.87M16 3.13a4 4 0 0 1 0 7.75",
        "settings" => "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.6 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.6a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z",
        "bell" => "M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9M13.73 21a2 2 0 0 1-3.46 0",
        "mail" => "M4 4h16c1.1 0 2 .9 2 2v12c0 1.1-.9 2-2 2H4c-1.1 0-2-.9-2-2V6c0-1.1.9-2 2-2ZM22 6l-10 7L2 6",
        "phone" => "M22 16.92v3a2 2 0 0 1-2.18 2 19.79 19.79 0 0 1-8.63-3.07 19.5 19.5 0 0 1-6-6 19.79 19.79 0 0 1-3.07-8.67A2 2 0 0 1 4.11 2h3a2 2 0 0 1 2 1.72 12.84 12.84 0 0 0 .7 2.81 2 2 0 0 1-.45 2.11L8.09 9.91a16 16 0 0 0 6 6l1.27-1.27a2 2 0 0 1 2.11-.45 12.84 12.84 0 0 0 2.81.7A2 2 0 0 1 22 16.92Z",
        "map-pin" => "M20 10c0 6-8 12-8 12s-8-6-8-12a8 8 0 0 1 16 0ZM12 13a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z",
        "clock" => "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20ZM12 6v6l4 2",
        "calendar" => "M8 2v4M16 2v4M3 10h18M5 4h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2Z",
        "credit-card" => "M3 5h18a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2ZM2 10h20",
        "wallet" => "M19 7V4a1 1 0 0 0-1-1H5a2 2 0 0 0 0 4h15a1 1 0 0 1 1 1v4h-3a2 2 0 0 0 0 4h3a1 1 0 0 0 1-1v-2a1 1 0 0 0-1-1M3 5v14a2 2 0 0 0 2 2h15a1 1 0 0 0 1-1v-4",
        "shopping-bag" => "M6 2L3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4ZM3 6h18M16 10a4 4 0 0 1-8 0",
        "shopping-cart" => "M1 1h4l2.68 13.39a2 2 0 0 0 2 1.61h9.72a2 2 0 0 0 2-1.61L23 6H6M9 21a1 1 0 1 0 0-2 1 1 0 0 0 0 2ZM20 21a1 1 0 1 0 0-2 1 1 0 0 0 0 2Z",
        "star" => "M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2Z",
        "heart" => "M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z",
        "filter" => "M22 3H2l8 9.46V19l4 2v-8.54L22 3Z",
        "sliders" => "M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M1 14h6M9 8h6M17 16h6",
        "download" => "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5M12 15V3",
        "upload" => "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M17 8l-5-5-5 5M12 3v12",
        "share-2" | "share" => "M18 8a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM6 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM18 22a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM8.59 13.51l6.83 3.98M15.41 6.51l-6.82 3.98",
        "copy" => "M9 9h11a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2V11a2 2 0 0 1 2-2ZM5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1",
        "edit" | "pencil" => "M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z",
        "trash-2" | "trash" => "M3 6h18M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2M10 11v6M14 11v6",
        "eye" => "M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7ZM12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z",
        "lock" => "M5 11h14a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2ZM7 11V7a5 5 0 0 1 10 0v4",
        "sun" => "M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8ZM12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41",
        "moon" => "M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z",
        "sparkles" => "M12 3l1.9 5.8L20 10l-6.1 1.2L12 17l-1.9-5.8L4 10l6.1-1.2L12 3ZM5 3v4M3 5h4M19 17v4M17 19h4",
        "zap" => "M13 2L3 14h9l-1 8 10-12h-9l1-8Z",
        "bar-chart-2" | "bar-chart" => "M18 20V10M12 20V4M6 20v-6",
        "trending-up" => "M22 7l-8.5 8.5-5-5L2 17M16 7h6v6",
        "play" => "M5 3l14 9-14 9V3Z",
        "pause" => "M6 4h4v16H6zM14 4h4v16h-4z",
        "image" => "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2ZM8.5 10a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3ZM21 15l-5-5L5 21",
        "file-text" => "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8ZM14 2v6h6M16 13H8M16 17H8M10 9H8",
        "message-circle" => "M7.9 20A9 9 0 1 0 4 16.1L2 22Z",
        "globe" => "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20ZM2 12h20M12 2a14.5 14.5 0 0 1 4 10 14.5 14.5 0 0 1-4 10 14.5 14.5 0 0 1-4-10 14.5 14.5 0 0 1 4-10Z",
        "layers" => "M12 2L2 7l10 5 10-5-10-5ZM2 17l10 5 10-5M2 12l10 5 10-5",
        "info" => "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20ZM12 16v-4M12 8h.01",
        "alert-circle" => "M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20ZM12 8v4M12 16h.01",
        _ => return None,
    };
    Some(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_lucide_names_and_returns_paths() {
        assert!(lucide_path("arrow-right").is_some());
        assert_eq!(lucide_path("ArrowRight"), lucide_path("arrow-right"));
        assert_eq!(lucide_path("lucide:shopping_bag"), lucide_path("shopping-bag"));
        assert_eq!(lucide_path("BarChart2"), lucide_path("bar-chart-2"));
        assert!(lucide_path("unknown-nonexistent-icon").is_none());
    }
}
