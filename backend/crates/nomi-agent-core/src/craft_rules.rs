#[derive(Debug, PartialEq, Eq)]
pub struct CraftRule {
    pub slug: &'static str,
    pub lesson: &'static str,
    said_by: &'static [&'static str],
}

impl CraftRule {
    pub fn slugs() -> Vec<&'static str> {
        RULES.iter().map(|rule| rule.slug).collect()
    }

    pub fn for_check(message: &str) -> Option<&'static CraftRule> {
        RULES.iter().find(|rule| rule.said_by.iter().any(|said| message.contains(said)))
    }
}

pub static RULES: &[CraftRule] = &[
    CraftRule {
        slug: "contrast",
        lesson: "Check text against the surface it sits on before saving: 4.5:1 for body and muted copy, 3:1 for large headings and icons.",
        said_by: &["Layout (contrast)", "hard to read on what lies behind it"],
    },
    CraftRule {
        slug: "missing_photos",
        lesson: "Put a real picture where a picture belongs, never the words 'photo of'.",
        said_by: &["Layout (missing photos)"],
    },
    CraftRule {
        slug: "missing_tokens",
        lesson: "Declare the colour, spacing and type tokens first and refer to them by name everywhere.",
        said_by: &["Unresolved color token", "Unresolved number token"],
    },
    CraftRule {
        slug: "collision",
        lesson: "Give wrapped text a fit_content height and leave at least 24px between raised controls and what sits under them.",
        said_by: &["Layout (collision)"],
    },
    CraftRule {
        slug: "clipped",
        lesson: "Size containers to their content: show fewer items or give the container more room so nothing is cut off.",
        said_by: &["Layout (clipped)"],
    },
    CraftRule {
        slug: "label_alignment",
        lesson: "Centre button and pill labels vertically with alignItems center.",
        said_by: &["Layout (alignment)"],
    },
    CraftRule {
        slug: "overlapping_screens",
        lesson: "Leave at least 120px between screens on the canvas.",
        said_by: &["overlap on the canvas"],
    },
    CraftRule {
        slug: "text_without_width",
        lesson: "Text that wraps inside a row needs a width; otherwise let it hug its content.",
        said_by: &["has no width to wrap to"],
    },
    CraftRule {
        slug: "overflow",
        lesson: "Keep children inside their parent: use fill_container widths and fit_content heights instead of fixed sizes.",
        said_by: &["overflows parent"],
    },
    CraftRule {
        slug: "collapsed_size",
        lesson: "Give every frame a real width and height so nothing collapses to zero.",
        said_by: &["has collapsed size"],
    },
    CraftRule {
        slug: "missing_fill",
        lesson: "Set a background fill on every screen.",
        said_by: &["has no `fill`"],
    },
    CraftRule {
        slug: "unknown_component",
        lesson: "Define a reusable component before placing copies of it.",
        said_by: &["references unknown component"],
    },
    CraftRule {
        slug: "unknown_icon",
        lesson: "Use standard Lucide icon names or draw the icon as a path.",
        said_by: &["names an unknown icon", "uses `icon_font`"],
    },
    CraftRule {
        slug: "missing_image_file",
        lesson: "Generate an image first, then point the fill at the saved file.",
        said_by: &["Image fill `"],
    },
    CraftRule {
        slug: "sideways_scroll",
        lesson: "Check the built page at 390px wide: nothing may scroll sideways.",
        said_by: &["horizontal overflow"],
    },
    CraftRule {
        slug: "broken_images",
        lesson: "Check that every image loads in the built page before calling it done.",
        said_by: &["broken image(s)"],
    },
    CraftRule {
        slug: "space_inside",
        lesson: "Keep space between the edge of every box and what is in it: 16 in a card or panel, 24 in a dialog or sheet, and 16 at both sides of a phone screen.",
        said_by: &["touches the edge"],
    },
    CraftRule {
        slug: "crowded_row",
        lesson: "On a phone a row holds one text and at most two small controls. Move the rest to a second line or a menu, so no text lies on another.",
        said_by: &["lies on top of"],
    },
    CraftRule {
        slug: "squeezed_list",
        lesson: "In a panel with a list, a total and a button only the list scrolls. It keeps room for two rows, and the total and the button stay in view on a low screen.",
        said_by: &["has no room left"],
    },
    CraftRule {
        slug: "one_shell",
        lesson: "The header and the menu stand in the shared layout and nowhere else. One bar is fixed to the bottom at most, so no button lies under another one.",
        said_by: &["the same bar is on the page twice", "a button lies under another bar"],
    },
    CraftRule {
        slug: "room_for_words",
        lesson: "A name keeps the width of its longest word: give it that room before the buttons and the menu beside it get theirs.",
        said_by: &["words break into letters"],
    },
    CraftRule {
        slug: "whole_name",
        lesson: "A name people read or choose by is always whole: `min-w-0` and a second line, never `truncate`. When the row is narrow, the price and the buttons go on a line of their own under it.",
        said_by: &["a name is cut off"],
    },
    CraftRule {
        slug: "named_menu",
        lesson: "On a phone every page in the menu keeps its word, under its icon, in one bar at the bottom of the screen. What a page needs down there too, like an order's total with its pay button, sits on top of that same bar.",
        said_by: &["icons without words"],
    },
    CraftRule {
        slug: "whole_price",
        lesson: "A price, a total or a time never breaks over two lines: give it `whitespace-nowrap` and let the name beside it take the second line.",
        said_by: &["a price is broken over two lines"],
    },
    CraftRule {
        slug: "whole_panel",
        lesson: "An order or cart panel beside the page ends at the bottom of the screen, its main button in sight at once: under a sticky 4rem header `sticky top-16 h-[calc(100dvh-4rem)]`, never `h-dvh`. Only its list scrolls.",
        said_by: &["its button falls off the bottom"],
    },
    CraftRule {
        slug: "room_around_button",
        lesson: "A button keeps the same space on every side, 8px or more: under a photo and along the edge of its card.",
        said_by: &["a button is pressed against"],
    },
    CraftRule {
        slug: "status_with_name",
        lesson: "A status belongs to the item, not to the button: put it at the top beside the name, or in a column of its own in a table. The button that changes it stands alone, at the bottom of the card or in the last column.",
        said_by: &["a status label sits right beside a button"],
    },
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::design_memory::MAX_SUMMARY_CHARS;

    #[test]
    fn every_rule_is_distinct_and_short_enough_to_store() {
        let slugs: HashSet<_> = RULES.iter().map(|rule| rule.slug).collect();
        let lessons: HashSet<_> = RULES.iter().map(|rule| rule.lesson).collect();
        assert_eq!((slugs.len(), lessons.len()), (RULES.len(), RULES.len()));
        assert!(RULES.iter().all(|rule| rule.lesson.chars().count() <= MAX_SUMMARY_CHARS));
    }

    #[test]
    fn a_check_finds_its_rule_whatever_the_design_says() {
        let rule = CraftRule::for_check("Node `kopi-senja` (320x80 at 0,0) overflows parent `menu` (300x80).").unwrap();
        assert_eq!(rule.slug, "overflow");
        assert_eq!(CraftRule::for_check("Kopi Senja"), None);
    }
}
