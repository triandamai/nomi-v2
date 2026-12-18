//! The one layout every email to a person goes through, so each reads as Nomi: clean pure-white
//! sheet with hairline borders in Light mode and neutral slate in Dark mode, restrained Nomi
//! wordmark up top, Nomi emerald CTA, and the 4-mascot Crew pill at the bottom.
//! Table-based with inline styles, since that's what mail apps render reliably; the shapes travel
//! inside the email as PNGs (see `brand`).

use crate::brand::{self, NOMI_LOOK};
use crate::{Email, InlineImage};

/// Who an email is from: Nomi, or one crew member wearing its own look.
#[derive(Debug, Clone, PartialEq)]
pub struct Sender {
    pub name: String,
    pub shape: String,
    pub tone: String,
    is_nomi: bool,
}

impl Sender {
    pub fn nomi() -> Self {
        Self { name: "Nomi".into(), shape: NOMI_LOOK.shape.into(), tone: NOMI_LOOK.tone.into(), is_nomi: true }
    }

    /// A built-in crew member, by agent_type ("money") and the name people see ("Money").
    pub fn crew(agent: &str, display_name: &str) -> Self {
        let look = brand::agent_look(agent);
        if look == NOMI_LOOK {
            return Self::nomi();
        }
        Self { name: display_name.into(), shape: look.shape.into(), tone: look.tone.into(), is_nomi: false }
    }

    /// A custom agent wearing the shape and tone it was given (unknown ones fall back to Nomi's).
    pub fn custom(name: &str, shape: &str, tone: &str) -> Self {
        let shape = if brand::is_shape(shape) { shape } else { NOMI_LOOK.shape };
        let tone = if brand::is_tone(tone) { tone } else { NOMI_LOOK.tone };
        Self { name: name.into(), shape: shape.into(), tone: tone.into(), is_nomi: false }
    }
}

/// Optional editorial callout card (e.g. referral link + launch token prize summary).
#[derive(Debug, Clone, PartialEq)]
pub struct Callout {
    pub eyebrow: String,
    pub body: String,
    pub detail: Option<String>,
}

/// Optional launch-grade styling additions on top of `BrandedEmail`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EmailOptions {
    pub header_tag: Option<String>,
    pub eyebrow: Option<String>,
    pub secondary_action: Option<Action>,
    pub callout: Option<Callout>,
    pub signoff: Option<String>,
}

/// An email's content; `build` lays it out.
#[derive(Debug, Clone)]
pub struct BrandedEmail {
    pub sender: Sender,
    pub to: String,
    pub subject: String,
    /// The line inbox lists show after the subject.
    pub preheader: String,
    pub title: String,
    pub paragraphs: Vec<String>,
    /// Something to copy, shown large in mono (a sign-in code).
    pub highlight: Option<String>,
    /// A button to the page the email is about.
    pub action: Option<Action>,
    /// Smaller print under the main text.
    pub notes: Vec<String>,
    /// The tag under a crew member's name, e.g. "Nomi crew".
    pub crew_label: String,
    /// The last line, e.g. why they got this email.
    pub footer: String,
}

/// A link shown as a button, with a clean text fallback in plain text.
#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    pub label: String,
    pub url: String,
}

const FONT_SANS: &str = "'Geist','Inter',-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,Helvetica,Arial,sans-serif";
const FONT_MONO: &str = "'Geist Mono',ui-monospace,SFMono-Regular,Menlo,Consolas,monospace";
const FONTS_LINK: &str = "https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600;700&family=Geist+Mono:wght@500;600&display=swap";

const PAGE: &str = "#F9F9F8";
const CARD: &str = "#FFFFFF";
const BORDER: &str = "#E8E8E4";
const RULE: &str = "#EFEFED";
const INK: &str = "#141413";
const BODY_INK: &str = "#474744";
const SOFT: &str = "#6E6E68";
const MUTED: &str = "#8A8A84";
const SURFACE_2: &str = "#F7F7F5";
const ACCENT: &str = "#059669";
const ACCENT_DARK: &str = "#34D399";
const ACCENT_DARK_INK: &str = "#092017";

/// The 4 core crew members inside the signature pill (nomi, koda, dana, kala).
const CREW: &[&str] = &["nomi", "coding", "money", "reminders"];

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Escaped body text with the cents of each amount raised ("Rp 12.500,50" -> "Rp 12.500<sup>,50</sup>"),
/// the way the app shows money: a separator and exactly two digits, right after a digit.
fn body_text(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let is_cents = matches!(chars[i], '.' | ',')
            && i > 0
            && chars[i - 1].is_ascii_digit()
            && chars.get(i + 1).is_some_and(char::is_ascii_digit)
            && chars.get(i + 2).is_some_and(char::is_ascii_digit)
            && !chars.get(i + 3).is_some_and(char::is_ascii_digit);
        if is_cents {
            let cents: String = chars[i..i + 3].iter().collect();
            out.push_str(&format!(r#"<sup style="font-size:0.6em;line-height:0;vertical-align:0.5em">{}</sup>"#, escape(&cents)));
            i += 3;
        } else {
            out.push_str(&escape(&chars[i].to_string()));
            i += 1;
        }
    }
    out
}

fn safe_url(action: Option<&Action>) -> Option<&Action> {
    action.filter(|a| a.url.starts_with("https://") || a.url.starts_with("http://"))
}

/// The footer's row of links, or nothing without any.
fn footer_links(links: &[Action]) -> String {
    if links.is_empty() {
        return String::new();
    }
    let anchors: Vec<String> = links
        .iter()
        .map(|l| {
            format!(
                r#"<a href="{}" style="color:{SOFT};text-decoration:underline;text-underline-offset:2px" class="soft">{}</a>"#,
                escape(&l.url),
                escape(&l.label)
            )
        })
        .collect();
    format!(
        r#"<p style="margin:10px 0 0;font-family:{FONT_SANS};font-size:12px;line-height:1.5;color:{MUTED}" class="muted footer-links">{}</p>"#,
        anchors.join(" &nbsp;&middot;&nbsp; ")
    )
}

fn image(content_id: &str, shape: &str, tone: &str, px: u32) -> InlineImage {
    InlineImage { content_id: content_id.into(), png: brand::shape_png(shape, tone, true, px) }
}

impl BrandedEmail {
    pub fn build(self) -> Email {
        self.build_with_options(&[], &EmailOptions::default())
    }

    /// Like `build`, with `links` (unsubscribe, the legal pages) in a row under the footer line.
    pub fn build_with_links(self, links: &[Action]) -> Email {
        self.build_with_options(links, &EmailOptions::default())
    }

    /// Full v4 email layout with optional header tag, eyebrow, callout card, and secondary CTA.
    pub fn build_with_options(self, links: &[Action], options: &EmailOptions) -> Email {
        let tone = brand::tone(&self.sender.tone);
        let accent = if self.sender.is_nomi { ACCENT } else { tone.accent };
        let dark_accent = if self.sender.is_nomi { ACCENT_DARK.to_string() } else { brand::lighten(tone.accent, 0.45) };

        let mut images = vec![image("sender", &self.sender.shape, tone.name, 72)];
        let crew_cells: String = CREW
            .iter()
            .map(|agent| {
                let id = format!("crew-{agent}");
                let look = brand::agent_look(agent);
                images.push(image(&id, look.shape, look.tone, 40));
                format!(r#"<td style="padding:0 3px;vertical-align:middle"><img src="cid:{id}" width="18" height="18" alt="" style="display:block;border:0"></td>"#)
            })
            .collect();

        let name = escape(&self.sender.name);
        let identity = if self.sender.is_nomi {
            format!(
                r#"<td style="padding-left:8px;vertical-align:middle;font-family:{FONT_SANS};font-size:18px;line-height:1;font-weight:700;letter-spacing:-0.03em;color:{INK}" class="ink">Nomi</td>"#
            )
        } else {
            format!(
                r#"<td style="padding-left:10px;vertical-align:middle"><div style="font-family:{FONT_SANS};font-size:16px;line-height:1.15;font-weight:700;letter-spacing:-0.02em;color:{INK}" class="ink">{name}</div><div style="padding-top:2px;font-family:{FONT_MONO};font-size:10px;letter-spacing:0.08em;text-transform:uppercase;color:{accent}" class="accent">{label}</div></td>"#,
                label = escape(&self.crew_label),
            )
        };

        let header_tag = options
            .header_tag
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|tag| {
                format!(
                    r#"<td align="right" valign="middle" style="font-family:{FONT_MONO};font-size:11px;font-weight:500;letter-spacing:0.08em;text-transform:uppercase;color:{MUTED}" class="muted">{}</td>"#,
                    escape(tag)
                )
            })
            .unwrap_or_default();

        let eyebrow = options
            .eyebrow
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|tag| {
                format!(
                    r#"<p style="margin:0 0 10px;font-family:{FONT_MONO};font-size:11px;font-weight:500;letter-spacing:0.08em;text-transform:uppercase;color:{accent}" class="accent">{}</p>"#,
                    escape(tag)
                )
            })
            .unwrap_or_default();

        let paragraphs: String = self
            .paragraphs
            .iter()
            .map(|p| format!(r#"<p style="margin:0 0 14px;font-family:{FONT_SANS};font-size:15.5px;line-height:1.65;color:{BODY_INK}" class="body-ink">{}</p>"#, body_text(p)))
            .collect();

        let callout_html = options
            .callout
            .as_ref()
            .map(|c| {
                let detail = c
                    .detail
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(|d| {
                        format!(
                            r#"<p style="margin:8px 0 0;font-family:{FONT_MONO};font-size:12.5px;line-height:1.5;color:{INK};word-break:break-all" class="ink">{}</p>"#,
                            escape(d)
                        )
                    })
                    .unwrap_or_default();
                format!(
                    r#"<tr><td style="padding:2px 32px 20px" class="px-mob"><table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="border-collapse:separate;border-radius:12px;border:1px solid {BORDER};background-color:{SURFACE_2}" class="callout"><tr><td style="padding:16px 18px"><p style="margin:0 0 6px;font-family:{FONT_MONO};font-size:10.5px;font-weight:600;letter-spacing:0.08em;text-transform:uppercase;color:{accent}" class="accent">{}</p><p style="margin:0;font-family:{FONT_SANS};font-size:14px;line-height:1.55;color:{BODY_INK}" class="body-ink">{}</p>{detail}</td></tr></table></td></tr>"#,
                    escape(&c.eyebrow),
                    body_text(&c.body),
                )
            })
            .unwrap_or_default();

        let highlight = self
            .highlight
            .as_deref()
            .map(|h| {
                format!(
                    r#"<tr><td style="padding:4px 32px 20px" class="px-mob"><table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="border-collapse:separate;border-radius:12px;border:1px solid {BORDER};background-color:{SURFACE_2}" class="highlight"><tr><td align="center" style="padding:20px 16px;font-family:{FONT_MONO};font-size:32px;line-height:1.1;font-weight:600;letter-spacing:0.24em;color:{INK}" class="ink">{}</td></tr></table></td></tr>"#,
                    escape(h),
                )
            })
            .unwrap_or_default();

        let action = safe_url(self.action.as_ref());
        let secondary = safe_url(options.secondary_action.as_ref());
        let button = action
            .map(|a| {
                let secondary_cell = secondary
                    .map(|s| {
                        format!(
                            r#"<td style="width:10px" class="btn-gap"></td><td style="border-radius:10px;border:1px solid {BORDER};background-color:{CARD}" class="btn-cell btn-secondary"><a href="{url}" style="display:inline-block;padding:11px 18px;font-family:{FONT_SANS};font-size:14px;line-height:1.2;font-weight:500;color:{INK};text-decoration:none;border-radius:10px;white-space:nowrap" class="btn-link btn-secondary-text">{label}</a></td>"#,
                            url = escape(&s.url),
                            label = escape(&s.label),
                        )
                    })
                    .unwrap_or_default();
                format!(
                    r#"<tr><td style="padding:6px 32px 22px" class="px-mob"><table role="presentation" cellpadding="0" cellspacing="0" border="0" class="btn-row"><tr><td style="border-radius:10px;background-color:{ACCENT}" class="btn-cell button"><a href="{url}" style="display:inline-block;padding:12px 22px;font-family:{FONT_SANS};font-size:14.5px;line-height:1.2;font-weight:600;color:#FFFFFF;text-decoration:none;border-radius:10px;white-space:nowrap" class="btn-link button-text">{label}</a></td>{secondary_cell}</tr></table><p style="margin:12px 0 0;font-family:{FONT_SANS};font-size:12px;line-height:1.5;color:{MUTED};word-break:break-all" class="muted"><a href="{url}" style="color:{MUTED};text-decoration:underline;text-underline-offset:2px" class="muted">{url}</a></p></td></tr>"#,
                    url = escape(&a.url),
                    label = escape(&a.label),
                )
            })
            .unwrap_or_default();

        let notes: String = self
            .notes
            .iter()
            .map(|n| format!(r#"<p style="margin:0 0 10px;font-family:{FONT_SANS};font-size:13.5px;line-height:1.55;color:{SOFT}" class="soft">{}</p>"#, body_text(n)))
            .collect();

        let signoff_plain = options.signoff.as_deref().map(str::trim).filter(|s| !s.is_empty()).unwrap_or(&self.sender.name);
        let signoff_html = escape(signoff_plain);

        let html = format!(
            r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="light dark"><meta name="supported-color-schemes" content="light dark">
<title>{subject}</title>
<link href="{FONTS_LINK}" rel="stylesheet">
<style>
@media (max-width: 480px) {{
  .px-mob {{ padding-left:22px !important; padding-right:22px !important; }}
  .h1-mob {{ font-size:23px !important; }}
  .btn-row {{ width:100% !important; }}
  .btn-cell {{ display:block !important; width:100% !important; text-align:center !important; box-sizing:border-box !important; }}
  .btn-gap {{ display:block !important; width:100% !important; height:10px !important; }}
  .btn-link {{ display:block !important; width:100% !important; box-sizing:border-box !important; text-align:center !important; }}
}}
@media (prefers-color-scheme: dark) {{
  .page {{ background-color:#111214 !important; }}
  .card {{ background-color:#181A1D !important; border-color:#2A2D32 !important; }}
  .header-rule {{ border-bottom-color:#26292E !important; }}
  .rule {{ border-top-color:#26292E !important; }}
  .ink {{ color:#F2F3F5 !important; }}
  .body-ink {{ color:#B8BDC4 !important; }}
  .soft {{ color:#8B919A !important; }}
  .muted {{ color:#6B7078 !important; }}
  .pill {{ background-color:#202327 !important; border-color:#2E3238 !important; }}
  .callout, .highlight {{ background-color:#202327 !important; border-color:#2E3238 !important; }}
  .accent {{ color:{dark_accent} !important; }}
  .button {{ background-color:{ACCENT_DARK} !important; }}
  .button-text {{ color:{ACCENT_DARK_INK} !important; }}
  .btn-secondary {{ background-color:#202327 !important; border-color:#32363D !important; }}
  .btn-secondary-text {{ color:#F2F3F5 !important; }}
}}
</style></head>
<body style="margin:0;padding:0;background-color:{PAGE};-webkit-font-smoothing:antialiased" class="page">
<div style="display:none;max-height:0;overflow:hidden;opacity:0;color:transparent">{preheader}</div>
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="background-color:{PAGE}" class="page"><tr><td align="center" style="padding:32px 16px 44px">
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="max-width:560px;border-collapse:separate;background-color:{CARD};border:1px solid {BORDER};border-radius:18px;overflow:hidden" class="card">
<tr><td style="padding:22px 32px 18px;border-bottom:1px solid {RULE}" class="px-mob header-rule"><table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0"><tr>
<td align="left" valign="middle"><table role="presentation" cellpadding="0" cellspacing="0" border="0"><tr><td style="width:24px;vertical-align:middle"><img src="cid:sender" width="24" height="24" alt="{name}" style="display:block;border:0"></td>{identity}</tr></table></td>{header_tag}
</tr></table></td></tr>
<tr><td style="padding:26px 32px 8px" class="px-mob">{eyebrow}<h1 style="margin:0 0 16px;font-family:{FONT_SANS};font-size:26px;line-height:1.2;font-weight:600;letter-spacing:-0.03em;color:{INK}" class="ink h1-mob">{title}</h1>{paragraphs}</td></tr>
{callout_html}
{highlight}
{button}
<tr><td style="padding:0 32px 24px" class="px-mob">{notes}<table role="presentation" cellpadding="0" cellspacing="0" border="0" style="margin-top:12px"><tr>
<td style="padding:5px 9px;border-radius:999px;border:1px solid {BORDER};background-color:{SURFACE_2}" class="pill"><table role="presentation" cellpadding="0" cellspacing="0" border="0"><tr>{crew_cells}</tr></table></td>
<td style="padding-left:12px;font-family:{FONT_SANS};font-size:14px;font-weight:600;color:{INK}" class="ink">&mdash; {signoff_html}</td>
</tr></table></td></tr>
<tr><td style="padding:20px 32px 24px;border-top:1px solid {RULE}" class="px-mob rule">
<p style="margin:0;font-family:{FONT_SANS};font-size:12px;line-height:1.55;color:{SOFT}" class="soft">{footer}</p>{footer_links}
<p style="margin:10px 0 0;font-family:{FONT_SANS};font-size:11.5px;line-height:1.5;color:{MUTED}" class="muted">PT Gak Kemahalan Gak Kemurahan &middot; Jakarta, Indonesia</p>
</td></tr>
</table>
</td></tr></table>
</body></html>"#,
            subject = escape(&self.subject),
            preheader = escape(&self.preheader),
            title = body_text(&self.title),
            footer = escape(&self.footer),
            footer_links = footer_links(links),
        );

        let mut text = format!("{}\n\n", self.title);
        for p in &self.paragraphs {
            text.push_str(&format!("{p}\n\n"));
        }
        if let Some(c) = &options.callout {
            text.push_str(&format!("{} — {}\n", c.eyebrow, c.body));
            if let Some(d) = c.detail.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                text.push_str(&format!("{d}\n"));
            }
            text.push('\n');
        }
        if let Some(h) = &self.highlight {
            text.push_str(&format!("    {h}\n\n"));
        }
        if let Some(a) = action {
            text.push_str(&format!("{}: {}\n\n", a.label, a.url));
        }
        if let Some(s) = secondary {
            text.push_str(&format!("{}: {}\n\n", s.label, s.url));
        }
        for n in &self.notes {
            text.push_str(&format!("{n}\n\n"));
        }
        text.push_str(&format!("— {}\n\n{}\n", signoff_plain, self.footer));
        if !links.is_empty() {
            text.push('\n');
            for link in links {
                text.push_str(&format!("{}: {}\n", link.label, link.url));
            }
        }

        Email { to: self.to, subject: self.subject, text, html: Some(html), inline_images: images, list_unsubscribe: None, from: None, reply_to: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn email(sender: Sender) -> Email {
        BrandedEmail {
            sender,
            to: "ana@example.com".into(),
            subject: "Your code: 123456".into(),
            preheader: "It works for 10 minutes.".into(),
            title: "Here's your code".into(),
            paragraphs: vec!["Enter it to sign in <now>.".into()],
            highlight: Some("123456".into()),
            action: None,
            notes: vec!["Didn't ask? Ignore this.".into()],
            crew_label: "Nomi crew".into(),
            footer: "You got this because someone signed in.".into(),
        }
        .build()
    }

    #[test]
    fn footer_links_show_in_html_and_text() {
        let links = [
            Action { label: "Unsubscribe".into(), url: "https://nomi.example.com/unsubscribe/abc".into() },
            Action { label: "Privacy & <Terms>".into(), url: "https://nomi.example.com/legal/privasi?a=1&b=2".into() },
        ];
        let e = BrandedEmail {
            sender: Sender::nomi(),
            to: "ana@example.com".into(),
            subject: "News".into(),
            preheader: String::new(),
            title: "News".into(),
            paragraphs: vec!["Hi".into()],
            highlight: None,
            action: None,
            notes: vec![],
            crew_label: "Nomi crew".into(),
            footer: "Why you got this.".into(),
        }
        .build_with_links(&links);
        let html = e.html.unwrap();
        assert!(html.contains(r#"href="https://nomi.example.com/unsubscribe/abc""#), "{html}");
        assert!(html.contains(">Unsubscribe</a>"));
        assert!(html.contains("Privacy &amp; &lt;Terms&gt;"), "labels are escaped");
        assert!(html.contains("legal/privasi?a=1&amp;b=2"), "addresses are escaped");
        assert!(e.text.contains("Unsubscribe: https://nomi.example.com/unsubscribe/abc"));
        assert!(e.text.ends_with("Privacy & <Terms>: https://nomi.example.com/legal/privasi?a=1&b=2\n"));
        assert_eq!(e.list_unsubscribe, None, "the header is the sender's call");
    }

    #[test]
    fn no_links_leaves_the_footer_as_it_was() {
        let html = email(Sender::nomi()).html.unwrap();
        assert!(!html.contains("class=\"footer-links\""));
    }

    #[test]
    fn cents_are_raised_in_amounts_only() {
        assert_eq!(
            body_text("Rp 12.500,50 & $3.99"),
            r#"Rp 12.500<sup style="font-size:0.6em;line-height:0;vertical-align:0.5em">,50</sup> &amp; $3<sup style="font-size:0.6em;line-height:0;vertical-align:0.5em">.99</sup>"#
        );
        assert_eq!(body_text("Rp 2.850.000 at 1.5x, room 12.345"), "Rp 2.850.000 at 1.5x, room 12.345");
        assert_eq!(body_text("<b>"), "&lt;b&gt;");
    }

    #[test]
    fn nomi_signs_with_v4_sheet_wordmark_and_four_crew_pill() {
        let e = email(Sender::nomi());
        let html = e.html.unwrap();
        assert!(html.contains(r#"src="cid:sender""#));
        assert!(html.contains(">Nomi</td>"));
        assert!(html.contains("#FFFFFF") && html.contains("#E8E8E4"), "clean white sheet with hairline border");
        assert!(html.contains("123456"));
        assert!(html.contains("&lt;now&gt;"), "text is escaped");
        assert_eq!(e.inline_images.len(), 1 + CREW.len());
        assert_eq!(CREW.len(), 4);
        assert!(e.inline_images.iter().all(|i| &i.png[1..4] == b"PNG"));
        assert!(e.text.contains("    123456") && e.text.contains("— Nomi"));
    }

    #[test]
    fn launch_options_render_eyebrow_callout_and_secondary_action() {
        let options = EmailOptions {
            header_tag: Some("LAUNCH DAY".into()),
            eyebrow: Some("WAVE 1 · EARLY ACCESS".into()),
            secondary_action: Some(Action { label: "Read the manifesto".into(), url: "https://nomi.build/manifesto".into() }),
            callout: Some(Callout {
                eyebrow: "REFER & WIN".into(),
                body: "Top 10 win up to 100M tokens on launch.".into(),
                detail: Some("https://nomi.build/?ref=KODA2027".into()),
            }),
            signoff: Some("Trian Damai, Founder & CEO".into()),
        };
        let e = BrandedEmail {
            sender: Sender::nomi(),
            to: "budi@kopi.id".into(),
            subject: "You're in".into(),
            preheader: "Your spot is confirmed".into(),
            title: "Welcome to Nomi".into(),
            paragraphs: vec!["Share your link to climb the leaderboard.".into()],
            highlight: None,
            action: Some(Action { label: "Open referral hub".into(), url: "https://nomi.build/waitlist/verify/abc".into() }),
            notes: vec![],
            crew_label: "Nomi crew".into(),
            footer: "Waitlist.".into(),
        }
        .build_with_options(&[], &options);
        let html = e.html.unwrap();
        assert!(html.contains("LAUNCH DAY"));
        assert!(html.contains("WAVE 1 · EARLY ACCESS"));
        assert!(html.contains("https://nomi.build/?ref=KODA2027"));
        assert!(html.contains("Read the manifesto"));
        assert!(e.text.contains("REFER & WIN — Top 10 win up to 100M tokens on launch."));
        assert!(e.text.contains("https://nomi.build/?ref=KODA2027"));
        assert!(e.text.contains("Read the manifesto: https://nomi.build/manifesto"));
    }

    #[test]
    fn a_crew_member_signs_in_its_own_colours() {
        let html = email(Sender::crew("money", "Dana")).html.unwrap();
        assert!(html.contains("#b8430f"), "ember accent");
        assert!(html.contains(">Dana</div>") && html.contains("Nomi crew"));
        assert!(html.contains("&mdash; Dana"));
    }

    #[test]
    fn a_custom_agent_wears_its_pick_or_nomis() {
        assert_eq!(Sender::custom("Chef", "pill", "bloom").shape, "pill");
        let fallback = Sender::custom("Chef", "hexagon", "neon");
        assert_eq!((fallback.shape.as_str(), fallback.tone.as_str()), ("cookie9", "glow"));
        assert_eq!(Sender::crew("chitchat", "Nomi"), Sender::nomi());
    }
}
