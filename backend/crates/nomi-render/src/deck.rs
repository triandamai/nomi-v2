//! Deck exports: HTML slide decks (`.deck > section.slide`) → 16:9 PDF or PowerPoint (`.pptx`).

use std::path::Path;

use crate::cdp::CdpPage;
use crate::pptx::{build_pptx, PptxSlide};
use crate::{RenderError, RenderOutput};

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;

const HIDE_CHROME_JS: &str = r#"(async () => {
    const style = document.createElement('style');
    style.textContent = '.deck-header,.deck-footer,.progress-bar,.notes-overlay,.overview{display:none!important}';
    document.head.appendChild(style);
    if (document.fonts && document.fonts.ready) {
        await document.fonts.ready;
    }
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    const ending = (document.getAnimations ? document.getAnimations() : []).filter(
        (a) => a.effect && Number.isFinite(a.effect.getComputedTiming().endTime)
    );
    await Promise.race([
        Promise.all(ending.map((a) => a.finished.catch(() => {}))),
        new Promise((r) => setTimeout(r, 5000))
    ]);
    return true;
})()"#;

const EXTRACT_SLIDES_JS: &str = r#"(() => {
    const sections = [...document.querySelectorAll('.deck > section.slide')];
    return sections.map((section) =>
        [...section.querySelectorAll('.notes, aside.notes, .speaker-notes')]
            .map((el) => (el.textContent || '').trim())
            .filter(Boolean)
            .join('\n\n')
    );
})()"#;

fn file_url(path: &Path) -> String {
    format!("file://{}", path.display())
}

fn slide_url(base_url: &str, idx: usize) -> String {
    format!("{base_url}?preview={}", idx + 1)
}

async fn open_and_settle(page: &mut CdpPage, url: &str) -> Result<(), RenderError> {
    page.navigate(url).await?;
    page.eval_json(HIDE_CHROME_JS).await?;
    Ok(())
}

async fn extract_slide_notes(page: &mut CdpPage) -> Result<Vec<Option<String>>, RenderError> {
    let val = page.eval_json(EXTRACT_SLIDES_JS).await?;
    let arr = val
        .as_array()
        .ok_or_else(|| RenderError::Failed("could not inspect deck slides".into()))?;
    if arr.is_empty() {
        return Err(RenderError::Failed("the deck has no slides (.deck > section.slide)".into()));
    }
    Ok(arr
        .iter()
        .map(|v| v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string))
        .collect())
}

/// Renders `work_dir/index.html` to a 16:9 PDF (one page per slide).
pub async fn render_deck_pdf(chromium: &Path, work_dir: &Path) -> Result<RenderOutput, RenderError> {
    let index = work_dir.join("index.html");
    if !index.is_file() {
        return Err(RenderError::InvalidInput("a deck needs an index.html entry file".into()));
    }
    let url = file_url(&index);
    let mut page = CdpPage::launch(chromium, work_dir, WIDTH, HEIGHT, true).await?;
    let result = async {
        open_and_settle(&mut page, &url).await?;
        extract_slide_notes(&mut page).await?;
        page.emulate_media("print").await?;
        let bytes = page.print_to_pdf(WIDTH, HEIGHT).await?;
        Ok(RenderOutput {
            bytes,
            content_type: "application/pdf",
            extension: "pdf",
        })
    }
    .await;
    page.close().await;
    result
}

/// Renders `work_dir/index.html` to a 16:9 widescreen PowerPoint (`.pptx`) with speaker notes.
pub async fn render_deck_pptx(
    chromium: &Path,
    work_dir: &Path,
    title: Option<&str>,
) -> Result<RenderOutput, RenderError> {
    let index = work_dir.join("index.html");
    if !index.is_file() {
        return Err(RenderError::InvalidInput("a deck needs an index.html entry file".into()));
    }
    let base_url = file_url(&index);
    let mut page = CdpPage::launch(chromium, work_dir, WIDTH, HEIGHT, true).await?;
    let result = async {
        open_and_settle(&mut page, &base_url).await?;
        let notes = extract_slide_notes(&mut page).await?;
        let mut slides = Vec::with_capacity(notes.len());
        for (idx, note) in notes.into_iter().enumerate() {
            open_and_settle(&mut page, &slide_url(&base_url, idx)).await?;
            // Ensure only the requested slide is visible even if the deck has no preview-mode JS.
            let _ = page
                .eval_json(&format!(
                    "(() => {{ const s = document.querySelectorAll('.deck > section.slide'); \
                     if (s.length > 1) {{ s.forEach((el, i) => {{ el.style.display = i === {idx} ? '' : 'none'; }}); }} return true; }})()"
                ))
                .await;
            let png = page.screenshot_png(WIDTH, HEIGHT).await?;
            slides.push(PptxSlide { png, notes: note });
        }
        let bytes = build_pptx(title, &slides).map_err(RenderError::Failed)?;
        Ok(RenderOutput {
            bytes,
            content_type: "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            extension: "pptx",
        })
    }
    .await;
    page.close().await;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_url_prefixes_path() {
        assert_eq!(file_url(Path::new("/tmp/index.html")), "file:///tmp/index.html");
    }

    #[test]
    fn slide_url_counts_from_one_as_the_runtime_does() {
        assert_eq!(slide_url("file:///d/index.html", 0), "file:///d/index.html?preview=1");
        assert_eq!(slide_url("file:///d/index.html", 2), "file:///d/index.html?preview=3");
    }

    #[tokio::test]
    async fn deck_renders_reject_missing_index_html() {
        let tmp = tempfile::tempdir().unwrap();
        let pdf_err = render_deck_pdf(Path::new("/bin/false"), tmp.path()).await.unwrap_err();
        assert!(matches!(pdf_err, RenderError::InvalidInput(_)));
        let pptx_err = render_deck_pptx(Path::new("/bin/false"), tmp.path(), Some("Deck"))
            .await
            .unwrap_err();
        assert!(matches!(pptx_err, RenderError::InvalidInput(_)));
    }
}

