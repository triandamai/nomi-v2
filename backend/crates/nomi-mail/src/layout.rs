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
    pub lang: Option<String>,
    pub skip_inline_images: bool,
    pub header_tag: Option<String>,
    pub eyebrow: Option<String>,
    pub secondary_action: Option<Action>,
    pub callout: Option<Callout>,
    pub signoff: Option<String>,
}

/// A lightweight 1:1 personal letter (no marketing box, no buttons, no inline attachments) so
/// founder introductions land in Gmail's Primary inbox instead of Promotions/Updates.
#[derive(Debug, Clone)]
pub struct PersonalEmail {
    pub to: String,
    pub subject: String,
    pub lang: String,
    pub paragraphs: Vec<String>,
    pub links: Vec<Action>,
    pub signoff: String,
    pub footer: String,
    pub footer_links: Vec<Action>,
}

impl PersonalEmail {
    pub fn build(self) -> Email {
        let lang = if self.lang.trim().is_empty() { "en" } else { self.lang.trim() };
        let paragraphs: String = self
            .paragraphs
            .iter()
            .map(|p| format!(r#"<p style="margin:0 0 14px;font-family:{FONT_SANS};font-size:15px;line-height:1.65">{}</p>"#, body_text(p)))
            .collect();
        let body_links: String = self
            .links
            .iter()
            .filter(|a| a.url.starts_with("https://") || a.url.starts_with("http://"))
            .map(|a| {
                let label = escape(&a.label);
                let url = escape(&a.url);
                if a.url.len() <= 48 {
                    format!(
                        r#"<p style="margin:0 0 10px;font-family:{FONT_SANS};font-size:15px;line-height:1.6">{label}: <a href="{url}" style="color:{ACCENT};text-decoration:underline;text-underline-offset:2px">{url}</a></p>"#,
                    )
                } else {
                    format!(
                        r#"<p style="margin:0 0 10px;font-family:{FONT_SANS};font-size:15px;line-height:1.6"><a href="{url}" style="color:{ACCENT};text-decoration:underline;text-underline-offset:2px">{label}</a></p>"#,
                    )
                }
            })
            .collect();
        let footer_links_html = footer_links(&self.footer_links);
        let footer_trim = self.footer.trim();
        let footer_html = if footer_trim.is_empty() && footer_links_html.is_empty() {
            String::new()
        } else if footer_trim.is_empty() {
            format!(r#"<div style="margin:24px 0 0">{footer_links_html}</div>"#)
        } else {
            format!(
                r#"<p style="margin:28px 0 0;font-family:{FONT_SANS};font-size:12px;line-height:1.5;color:{SOFT}">{footer}</p>{footer_links_html}"#,
                footer = escape(footer_trim),
            )
        };
        let html = format!(
            r#"<!doctype html>
<html lang="{lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="light dark"><meta name="supported-color-schemes" content="light dark"><title>{subject}</title></head>
<body style="margin:0;padding:24px 16px;font-family:{FONT_SANS}">
<div style="max-width:560px">
{paragraphs}{body_links}<p style="margin:20px 0 0;font-family:{FONT_SANS};font-size:15px;line-height:1.6">&mdash; {signoff}</p>{footer_html}
</div>
</body></html>"#,
            lang = escape(lang),
            subject = escape(&self.subject),
            signoff = escape(&self.signoff),
        );

        let mut text = String::new();
        for p in &self.paragraphs {
            text.push_str(&format!("{p}\n\n"));
        }
        for a in self.links.iter().filter(|a| a.url.starts_with("https://") || a.url.starts_with("http://")) {
            text.push_str(&format!("{}: {}\n", a.label, a.url));
        }
        if !self.links.is_empty() {
            text.push('\n');
        }
        text.push_str(&format!("— {}\n", self.signoff));
        if !footer_trim.is_empty() {
            text.push_str(&format!("\n{footer_trim}\n"));
        }
        if !self.footer_links.is_empty() {
            if footer_trim.is_empty() {
                text.push('\n');
            }
            for l in &self.footer_links {
                text.push_str(&format!("{}: {}\n", l.label, l.url));
            }
        }

        Email { to: self.to, subject: self.subject, text, html: Some(html), inline_images: Vec::new(), list_unsubscribe: None, from: None, reply_to: None }
    }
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

const FONT_SANS: &str = "-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,Helvetica,Arial,sans-serif";
const FONT_MONO: &str = "ui-monospace,SFMono-Regular,Menlo,Consolas,monospace";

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
const NOMI_LOGO_LIGHT_PNG: &[u8] = include_bytes!("../assets/nomi-logo-light.png");
const NOMI_LOGO_DARK_PNG: &[u8] = include_bytes!("../assets/nomi-logo-dark.png");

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

    /// Full v4 email layout with optional language, header tag, eyebrow, callout card, and secondary CTA.
    pub fn build_with_options(self, links: &[Action], options: &EmailOptions) -> Email {
        let tone = brand::tone(&self.sender.tone);
        let accent = if self.sender.is_nomi { ACCENT } else { tone.accent };
        let dark_accent = if self.sender.is_nomi { ACCENT_DARK.to_string() } else { brand::lighten(tone.accent, 0.45) };
        let lang = options
            .lang
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("en");

        let images = if options.skip_inline_images {
            Vec::new()
        } else if self.sender.is_nomi {
            vec![
                InlineImage { content_id: "sender".into(), png: NOMI_LOGO_LIGHT_PNG.to_vec() },
                InlineImage { content_id: "nomi-dark".into(), png: NOMI_LOGO_DARK_PNG.to_vec() },
            ]
        } else {
            vec![image("sender", &self.sender.shape, tone.name, 48)]
        };

        let name = escape(&self.sender.name);
        let brand_cells = if self.sender.is_nomi {
            if options.skip_inline_images {
                format!(
                    r#"<td style="vertical-align:middle;font-family:{FONT_SANS};font-size:18px;line-height:1;font-weight:700;letter-spacing:-0.03em;color:{INK}" class="ink">Nomi</td>"#
                )
            } else {
                r#"<td style="vertical-align:middle"><img src="cid:sender" width="78" height="22" alt="Nomi" style="display:block;border:0;height:22px;width:78px" class="logo-light"><img src="cid:nomi-dark" width="78" height="22" alt="Nomi" style="display:none;max-height:0;overflow:hidden;border:0;height:22px;width:78px;mso-hide:all" class="logo-dark"></td>"#.to_string()
            }
        } else {
            let logo_cell = if options.skip_inline_images {
                String::new()
            } else {
                format!(r#"<td style="width:24px;padding-right:8px;vertical-align:middle"><img src="cid:sender" width="24" height="24" alt="{name}" style="display:block;border:0"></td>"#)
            };
            format!(
                r#"{logo_cell}<td style="vertical-align:middle"><div style="font-family:{FONT_SANS};font-size:16px;line-height:1.15;font-weight:700;letter-spacing:-0.02em;color:{INK}" class="ink">{name}</div><div style="padding-top:2px;font-family:{FONT_SANS};font-size:11px;font-weight:500;color:{accent}" class="accent">{label}</div></td>"#,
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
                    r#"<td align="right" valign="middle" style="font-family:{FONT_SANS};font-size:12px;font-weight:500;color:{MUTED}" class="muted">{}</td>"#,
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
                    r#"<p style="margin:0 0 10px;font-family:{FONT_SANS};font-size:12.5px;font-weight:600;color:{accent}" class="accent">{}</p>"#,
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
                            r#"<p style="margin:8px 0 0;font-family:{FONT_MONO};font-size:13px;line-height:1.5;color:{INK};word-break:break-all" class="ink">{}</p>"#,
                            escape(d)
                        )
                    })
                    .unwrap_or_default();
                format!(
                    r#"<tr><td style="padding:2px 32px 20px" class="px-mob"><table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="border-collapse:separate;border-radius:12px;border:1px solid {BORDER};background-color:{SURFACE_2}" class="callout"><tr><td style="padding:16px 18px"><p style="margin:0 0 6px;font-family:{FONT_SANS};font-size:12.5px;font-weight:600;color:{accent}" class="accent">{}</p><p style="margin:0;font-family:{FONT_SANS};font-size:14px;line-height:1.55;color:{BODY_INK}" class="body-ink">{}</p>{detail}</td></tr></table></td></tr>"#,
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
                    r#"<tr><td style="padding:6px 32px 22px" class="px-mob"><table role="presentation" cellpadding="0" cellspacing="0" border="0" class="btn-row"><tr><td style="border-radius:10px;background-color:{ACCENT}" class="btn-cell button"><a href="{url}" style="display:inline-block;padding:12px 22px;font-family:{FONT_SANS};font-size:14.5px;line-height:1.2;font-weight:600;color:#FFFFFF;text-decoration:none;border-radius:10px;white-space:nowrap" class="btn-link button-text">{label}</a></td>{secondary_cell}</tr></table></td></tr>"#,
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

        let preheader_html = if self.preheader.trim().is_empty() {
            String::new()
        } else {
            format!(
                r#"<div style="display:none;font-size:1px;line-height:1px;max-height:0;max-width:0;overflow:hidden;mso-hide:all">{}</div>"#,
                escape(&self.preheader)
            )
        };

        let company_line = if links.is_empty() {
            String::new()
        } else {
            format!(
                r#"<p style="margin:10px 0 0;font-family:{FONT_SANS};font-size:11.5px;line-height:1.5;color:{MUTED}" class="muted">PT Gak Kemahalan Gak Kemurahan &middot; Jakarta, Indonesia</p>"#
            )
        };

        let html = format!(
            r#"<!doctype html>
<html lang="{lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="light dark"><meta name="supported-color-schemes" content="light dark">
<title>{subject}</title>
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
  .callout, .highlight {{ background-color:#202327 !important; border-color:#2E3238 !important; }}
  .accent {{ color:{dark_accent} !important; }}
  .button {{ background-color:{ACCENT_DARK} !important; }}
  .button-text {{ color:{ACCENT_DARK_INK} !important; }}
  .btn-secondary {{ background-color:#202327 !important; border-color:#32363D !important; }}
  .btn-secondary-text {{ color:#F2F3F5 !important; }}
  .logo-light {{ display:none !important; max-height:0 !important; overflow:hidden !important; }}
  .logo-dark {{ display:block !important; max-height:none !important; overflow:visible !important; }}
}}
</style></head>
<body style="margin:0;padding:0;background-color:{PAGE};-webkit-font-smoothing:antialiased" class="page">
{preheader_html}
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="background-color:{PAGE}" class="page"><tr><td align="center" style="padding:32px 16px 44px">
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="max-width:560px;border-collapse:separate;background-color:{CARD};border:1px solid {BORDER};border-radius:18px;overflow:hidden" class="card">
<tr><td style="padding:22px 32px 18px;border-bottom:1px solid {RULE}" class="px-mob header-rule"><table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0"><tr>
<td align="left" valign="middle"><table role="presentation" cellpadding="0" cellspacing="0" border="0"><tr>{brand_cells}</tr></table></td>{header_tag}
</tr></table></td></tr>
<tr><td style="padding:26px 32px 8px" class="px-mob">{eyebrow}<h1 style="margin:0 0 16px;font-family:{FONT_SANS};font-size:26px;line-height:1.2;font-weight:600;letter-spacing:-0.03em;color:{INK}" class="ink h1-mob">{title}</h1>{paragraphs}</td></tr>
{callout_html}
{highlight}
{button}
<tr><td style="padding:0 32px 24px" class="px-mob">{notes}<p style="margin:12px 0 0;font-family:{FONT_SANS};font-size:14px;font-weight:600;color:{INK}" class="ink">&mdash; {signoff_html}</p></td></tr>
<tr><td style="padding:20px 32px 24px;border-top:1px solid {RULE}" class="px-mob rule">
<p style="margin:0;font-family:{FONT_SANS};font-size:12px;line-height:1.55;color:{SOFT}" class="soft">{footer}</p>{footer_links}{company_line}
</td></tr>
</table>
</td></tr></table>
</body></html>"#,
            lang = escape(lang),
            subject = escape(&self.subject),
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
        assert!(!html.contains("PT Gak Kemahalan Gak Kemurahan"), "transactional emails without links omit commercial address line");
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
    fn nomi_uses_clean_deliverable_html_and_official_logo_lockups() {
        let e = email(Sender::nomi());
        let html = e.html.unwrap();
        assert!(html.contains(r#"src="cid:sender""#));
        assert!(html.contains(r#"src="cid:nomi-dark""#));
        assert!(html.contains(r#"alt="Nomi""#));
        assert!(html.contains("#FFFFFF") && html.contains("#E8E8E4"), "clean white sheet with hairline border");
        assert!(html.contains("123456"));
        assert!(html.contains("&lt;now&gt;"), "text is escaped");
        assert!(!html.contains("opacity:0") && !html.contains("color:transparent"), "avoid hidden-text spam triggers");
        assert!(!html.contains("fonts.googleapis.com"), "avoid external font stylesheet fetches");
        assert_eq!(e.inline_images.len(), 2, "embed only the official Light and Dark Nomi logo lockups");
        assert_eq!(e.inline_images[0].png.as_slice(), NOMI_LOGO_LIGHT_PNG);
        assert_eq!(e.inline_images[1].png.as_slice(), NOMI_LOGO_DARK_PNG);
        assert!(e.text.contains("    123456") && e.text.contains("— Nomi"));
    }

    #[test]
    fn minimal_founder_options_skip_inline_images_and_set_html_lang() {
        let options = EmailOptions {
            lang: Some("id".into()),
            skip_inline_images: true,
            signoff: Some("Trian Damai, Founder & CEO".into()),
            ..Default::default()
        };
        let e = BrandedEmail {
            sender: Sender::nomi(),
            to: "budi@kopisenja.id".into(),
            subject: "Kenalan dulu".into(),
            preheader: "Salam dari founder Nomi.".into(),
            title: "Makasih udah gabung.".into(),
            paragraphs: vec!["Halo dari Trian.".into()],
            highlight: None,
            action: Some(Action { label: "Buka halaman kamu".into(), url: "https://nomi.build/waitlist/verify/abc".into() }),
            notes: vec![],
            crew_label: "Kru Nomi".into(),
            footer: "Daftar tunggu.".into(),
        }
        .build_with_options(&[], &options);
        let html = e.html.unwrap();
        assert!(html.contains(r#"<html lang="id">"#), "{html}");
        assert!(e.inline_images.is_empty(), "founder letter should carry zero binary attachments");
        assert!(!html.contains("cid:"), "no broken cid references when images are skipped");
        assert_eq!(html.matches("https://nomi.build/waitlist/verify/abc").count(), 1, "avoid duplicate raw URL link under CTA");
    }

    #[test]
    fn launch_options_render_eyebrow_callout_and_secondary_action() {
        let options = EmailOptions {
            header_tag: Some("Launch day".into()),
            eyebrow: Some("Wave 1 · Early access".into()),
            secondary_action: Some(Action { label: "Read the manifesto".into(), url: "https://nomi.build/manifesto".into() }),
            callout: Some(Callout {
                eyebrow: "Share with friends".into(),
                body: "Top 10 receive extra Nomi launch credits on release day.".into(),
                detail: Some("https://nomi.build/?ref=KODA2027".into()),
            }),
            signoff: Some("Trian Damai, Founder & CEO".into()),
            ..Default::default()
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
        assert!(html.contains("Launch day"));
        assert!(html.contains("Wave 1 · Early access"));
        assert!(html.contains("https://nomi.build/?ref=KODA2027"));
        assert!(html.contains("Read the manifesto"));
        assert!(e.text.contains("Share with friends — Top 10 receive extra Nomi launch credits on release day."));
        assert!(e.text.contains("https://nomi.build/?ref=KODA2027"));
        assert!(e.text.contains("Read the manifesto: https://nomi.build/manifesto"));
    }

    #[test]
    fn personal_letter_omits_marketing_chrome_and_attachments() {
        let long_url = "https://nomi.build/waitlist/verify/0123456789abcdef0123456789abcdef0123456789abcdef";
        let e = PersonalEmail {
            to: "budi@kopisenja.id".into(),
            subject: "Kenalan dulu — aku Trian, founder Nomi".into(),
            lang: "id".into(),
            paragraphs: vec!["Halo Budi,".into(), "Kenalin, aku Trian.".into()],
            links: vec![
                Action { label: "Halaman daftar tunggu kamu".into(), url: long_url.into() },
                Action { label: "Bagikan ke teman".into(), url: "https://nomi.build/?ref=BUDI2027".into() },
            ],
            signoff: "Trian Damai, Founder & CEO".into(),
            footer: "Kamu dapet email ini karena gabung daftar tunggu Nomi.".into(),
            footer_links: vec![Action { label: "Berhenti berlangganan".into(), url: "https://nomi.build/unsubscribe/tok".into() }],
        }
        .build();
        assert!(e.inline_images.is_empty());
        assert_eq!(e.list_unsubscribe, None);
        let html = e.html.unwrap();
        assert!(html.contains(r#"<html lang="id">"#));
        assert!(html.contains(r#"<meta name="color-scheme" content="light dark">"#));
        assert!(!html.contains("role=\"presentation\""), "personal letter uses plain flow, not newsletter tables");
        assert!(html.contains(&format!(r#"href="{long_url}""#)));
        assert!(html.contains(">Halaman daftar tunggu kamu</a>"), "long token links use readable label text");
        assert!(html.contains(">https://nomi.build/?ref=BUDI2027</a>"), "short share links stay visible for easy copying");
        assert!(e.text.contains("— Trian Damai, Founder & CEO"));

        let clean = PersonalEmail {
            to: "budi@kopisenja.id".into(),
            subject: "Konfirmasi email".into(),
            lang: "id".into(),
            paragraphs: vec!["Halo Budi,".into()],
            links: vec![Action { label: "Konfirmasi email".into(), url: long_url.into() }],
            signoff: "Tim Nomi".into(),
            footer: String::new(),
            footer_links: Vec::new(),
        }
        .build();
        let clean_html = clean.html.unwrap();
        assert!(!clean_html.contains("font-size:12px"), "empty footer omits automated boilerplate");
        assert!(clean.text.ends_with("— Tim Nomi\n"));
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
