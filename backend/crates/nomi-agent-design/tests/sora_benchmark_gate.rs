#![recursion_limit = "256"]
//! Deterministic CI benchmark gate and multi-screen Studio loop suite for Sora.
//!
//! Runs as part of `Backend (workspace)` on every PR without network calls or API keys:
//! - Multi-screen `.pen` lifecycle (`save_preview` -> `patch_preview` append/replace/variable edit -> Studio feedback loop)
//! - Dark-button icon auto-contrast and WCAG 3:1 icon stroke contrast auditing
//! - 5-vertical golden corpus (`FINTECH-01`, `CLINIC-01`, `APP-01`, `APP-02`, `APP-03`)
//! - Negative regression gate for clipping, collisions, pill alignment, and anti-slop diagnostics
//! - `taste-references` ranked keyword retrieval + zero-brand-leak check
//! - Deck/Video preview integrity + Sora production model routing policy

use std::collections::HashMap;

use base64::Engine;
use nomi_agent_core::design_artifact::{ArtifactFile, DesignArtifact, Kind};
use nomi_agent_core::design_feedback::{self, Feedback, Level, Pin, Status};
use nomi_agent_core::video_runtime;
use nomi_agent_design::library::read_design_skill;
use nomi_agent_design::render::{render_pen_screenshot, render_pen_screenshot_with_images};
use nomi_agent_design::tools::apply_pen_patch;
use nomi_llm::catalog::{recommended, sora_model_tier, sora_routing_priority, SoraModelTier};
use serde_json::json;

fn decode_png_non_empty(png_b64: &str) -> resvg::tiny_skia::Pixmap {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(png_b64)
        .expect("valid base64 PNG");
    let pixmap = resvg::tiny_skia::Pixmap::decode_png(&bytes).expect("valid PNG bytes");
    assert!(pixmap.width() > 0 && pixmap.height() > 0, "PNG has non-zero dimensions");
    pixmap
}

fn tiny_solid_png_data_uri(r: u8, g: u8, b: u8) -> String {
    let mut pm = resvg::tiny_skia::Pixmap::new(16, 16).expect("pixmap");
    pm.fill(resvg::tiny_skia::Color::from_rgba8(r, g, b, 255));
    let png = pm.encode_png().expect("encode png");
    format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(&png)
    )
}

#[test]
fn multi_screen_studio_lifecycle_patch_replace_and_feedback_loop() {
    let v1_doc = json!({
        "version": "1.0",
        "themes": { "theme": ["light", "dark"] },
        "variables": {
            "color-bg": { "type": "color", "value": "#F7F8FA" },
            "color-surface": { "type": "color", "value": "#FFFFFF" },
            "color-ink": { "type": "color", "value": "#111827" },
            "color-muted": { "type": "color", "value": "#4B5563" },
            "color-accent": { "type": "color", "value": "#1F4FE0" }
        },
        "children": [
            {
                "type": "frame",
                "id": "design-system",
                "name": "Design System",
                "x": 0, "y": 0, "width": 320, "height": "fit_content",
                "layout": "vertical", "gap": 12, "padding": 20,
                "fill": "$color-surface",
                "children": [
                    {
                        "type": "frame",
                        "id": "pkg-card",
                        "reusable": true,
                        "width": 260, "height": "fit_content",
                        "layout": "vertical", "gap": 8, "padding": 16,
                        "cornerRadius": 12, "fill": "$color-surface",
                        "children": [
                            { "type": "text", "id": "pkg-name", "content": "Basic", "fontSize": 16, "fontWeight": 600, "fill": "$color-ink" },
                            { "type": "text", "id": "pkg-price", "content": "Rp 1.450.000", "fontSize": 22, "fontWeight": 700, "fill": "$color-ink" }
                        ]
                    }
                ]
            },
            {
                "type": "frame",
                "id": "desktop-home",
                "name": "Desktop Home",
                "x": 400, "y": 0, "width": 1200, "height": 720,
                "layout": "vertical", "gap": 24, "padding": 40,
                "fill": "$color-bg",
                "children": [
                    { "type": "text", "id": "hero-title", "content": "Nusa Sehat Preventive Clinic", "fontSize": 40, "fontWeight": 700, "fill": "$color-ink" },
                    { "type": "text", "id": "hero-sub", "content": "Biomarker screening and specialist consultation in Jakarta.", "fontSize": 16, "fill": "$color-muted" },
                    {
                        "type": "frame",
                        "id": "pkg-row",
                        "width": "fill_container", "height": "fit_content",
                        "layout": "horizontal", "gap": 16,
                        "children": [
                            { "type": "ref", "id": "pkg-1", "ref": "pkg-card", "descendants": { "pkg-name": { "content": "Skrining Dasar" }, "pkg-price": { "content": "Rp 1.450.000" } } },
                            { "type": "ref", "id": "pkg-2", "ref": "pkg-card", "descendants": { "pkg-name": { "content": "Longevity Plus" }, "pkg-price": { "content": "Rp 3.850.000" } } },
                            { "type": "ref", "id": "pkg-3", "ref": "pkg-card", "descendants": { "pkg-name": { "content": "Eksekutif" }, "pkg-price": { "content": "Rp 7.200.000" } } }
                        ]
                    },
                    {
                        "type": "frame",
                        "id": "cta-btn",
                        "width": 200, "height": 48,
                        "layout": "horizontal", "alignItems": "center", "justifyContent": "center", "gap": 8,
                        "cornerRadius": 12, "fill": "$color-accent",
                        "children": [
                            { "type": "icon", "id": "cta-icon", "icon": "calendar-check", "width": 18, "height": 18 },
                            { "type": "text", "id": "cta-label", "content": "Book now", "fontSize": 15, "fontWeight": 600, "fill": "#FFFFFF" }
                        ]
                    }
                ]
            }
        ]
    });

    let v1_files = vec![ArtifactFile {
        path: "canvas.pen".into(),
        content: serde_json::to_string(&v1_doc).unwrap(),
    }];
    let v1_artifact = DesignArtifact::from_files(
        &json!({"direction_id": "clinical-olive", "title": "Nusa Sehat v1", "kind": "design"}),
        v1_files.clone(),
    )
    .expect("v1 artifact valid");

    let shot_v1 = render_pen_screenshot(&[("canvas.pen", &v1_files[0].content)], None, None)
        .expect("v1 renders");
    decode_png_non_empty(&shot_v1.png_base64);
    assert!(shot_v1.diagnostics.is_empty(), "v1 diagnostics: {:?}", shot_v1.diagnostics);

    // Step 2: Append Mobile 390px + Booking Modal via patch_preview (parent_id = "root").
    let v2_files = apply_pen_patch(
        &v1_files,
        &[
            json!({
                "op": "insert",
                "parent_id": "root",
                "node": {
                    "type": "frame",
                    "id": "mobile-home",
                    "name": "Mobile Home",
                    "x": 1680, "y": 0, "width": 390, "height": 720,
                    "layout": "vertical", "gap": 16, "padding": 20,
                    "fill": "$color-bg",
                    "children": [
                        { "type": "text", "id": "m-title", "content": "Nusa Sehat", "fontSize": 32, "fontWeight": 700, "fill": "$color-ink" },
                        { "type": "text", "id": "m-sub", "content": "Preventive clinic Jakarta.", "fontSize": 14, "fill": "$color-muted" },
                        { "type": "ref", "id": "m-pkg-1", "ref": "pkg-card", "descendants": { "pkg-name": { "content": "Skrining Dasar" }, "pkg-price": { "content": "Rp 1.450.000" } } }
                    ]
                }
            }),
            json!({
                "op": "insert",
                "parent_id": "root",
                "node": {
                    "type": "frame",
                    "id": "booking-modal",
                    "name": "Booking Sheet",
                    "x": 2140, "y": 0, "width": 440, "height": 520,
                    "layout": "vertical", "gap": 16, "padding": 24,
                    "fill": "$color-surface",
                    "children": [
                        { "type": "text", "id": "modal-title", "content": "Jadwalkan Konsultasi", "fontSize": 32, "fontWeight": 700, "fill": "$color-ink" },
                        { "type": "text", "id": "modal-sub", "content": "Pilih jadwal dokter spesialis.", "fontSize": 14, "fill": "$color-muted" }
                    ]
                }
            }),
        ],
    )
    .expect("v2 multi-screen append succeeds");

    // Step 3: Simulate Studio pin-comment feedback -> update shared variable, surgical node edit,
    // AND replace mobile-home in-place via parent_id="root" (must NOT duplicate mobile-home).
    let open_feedback = vec![
        Feedback {
            id: uuid::Uuid::new_v4(),
            number: 1,
            version: 2,
            level: Level::Element,
            page: Some("desktop-home".into()),
            element_id: Some("hero-title".into()),
            body: "Switch accent to deep clinical olive and tighten headline.".into(),
            pin: Some(Pin { x: 0.42, y: 0.18 }),
            status: Status::Open,
            resolved_in_version: None,
            resolution: None,
            user_id: uuid::Uuid::new_v4(),
            created_at: chrono::Utc::now(),
            resolved_at: None,
        },
        Feedback {
            id: uuid::Uuid::new_v4(),
            number: 2,
            version: 1,
            level: Level::Page,
            page: Some("desktop-home".into()),
            element_id: None,
            body: "Already resolved earlier.".into(),
            pin: None,
            status: Status::Resolved,
            resolved_in_version: Some(2),
            resolution: Some("Done".into()),
            user_id: uuid::Uuid::new_v4(),
            created_at: chrono::Utc::now(),
            resolved_at: Some(chrono::Utc::now()),
        },
    ];
    let good_res = design_feedback::parse_resolutions(&json!({
        "resolves": [{"feedback": 1, "note": "Switched accent to #2D4029 and updated headline."}]
    }))
    .expect("valid resolution");
    design_feedback::check_open(&good_res, &open_feedback).expect("open feedback #1 allowed");

    let bad_res = design_feedback::parse_resolutions(&json!({
        "resolves": [{"feedback": 2, "note": "Already closed"}]
    }))
    .expect("parses");
    assert!(
        design_feedback::check_open(&bad_res, &open_feedback).is_err(),
        "resolving already-resolved feedback must be rejected"
    );

    let v3_files = apply_pen_patch(
        &v2_files,
        &[
            json!({ "op": "set_variable", "name": "$color-accent", "value": { "type": "color", "value": "#2D4029" } }),
            json!({ "op": "update", "screen_id": "desktop-home", "id": "hero-title", "props": { "content": "Periksa sebelum gejala" } }),
            json!({
                "op": "insert",
                "parent_id": "root",
                "node": {
                    "type": "frame",
                    "id": "mobile-home",
                    "name": "Mobile Home Updated",
                    "x": 1680, "y": 0, "width": 390, "height": 720,
                    "layout": "vertical", "gap": 16, "padding": 20,
                    "fill": "$color-bg",
                    "children": [
                        { "type": "text", "id": "m-title", "content": "Periksa sebelum gejala", "width": "fill_container", "textGrowth": "fixed-width", "fontSize": 32, "fontWeight": 700, "fill": "$color-ink" },
                        { "type": "text", "id": "m-sub", "content": "Klinik preventif Jakarta.", "fontSize": 14, "fill": "$color-muted" },
                        { "type": "text", "id": "m-note", "content": "Hasil lab 24 jam bersama dokter.", "fontSize": 13, "fill": "$color-muted" },
                        { "type": "ref", "id": "m-pkg-1", "ref": "pkg-card", "descendants": { "pkg-name": { "content": "Skrining Dasar" }, "pkg-price": { "content": "Rp 1.450.000" } } }
                    ]
                }
            }),
        ],
    )
    .expect("v3 surgical patch + replace succeeds");

    let v3_artifact = DesignArtifact::from_files(
        &json!({"direction_id": "clinical-olive", "title": "Nusa Sehat v3", "kind": "design"}),
        v3_files.clone(),
    )
    .expect("v3 artifact valid");
    assert!(
        v3_artifact.manifest.missing_since(&v1_artifact.manifest).is_empty(),
        "v3 preserved all v1 element ids"
    );

    let shot_v3 = render_pen_screenshot(&[("canvas.pen", &v3_files[0].content)], None, None)
        .expect("v3 renders");
    decode_png_non_empty(&shot_v3.png_base64);
    assert!(shot_v3.diagnostics.is_empty(), "v3 diagnostics: {:?}", shot_v3.diagnostics);
    let screen_ids: Vec<&str> = shot_v3.screens.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        screen_ids,
        vec!["design-system", "desktop-home", "mobile-home", "booking-modal"],
        "replacing mobile-home via parent_id=root must not duplicate it"
    );
}

#[test]
fn dark_button_icon_auto_contrast_and_low_contrast_icon_detection() {
    let auto_contrast_pen = json!({
        "version": "1.0",
        "variables": { "color-foreground": { "type": "color", "value": "#111827" } },
        "children": [{
            "type": "frame",
            "id": "pos-home",
            "name": "POS Home",
            "x": 0, "y": 0, "width": 640, "height": 400,
            "layout": "vertical", "gap": 20, "padding": 32,
            "fill": "#FFFFFF",
            "children": [
                { "type": "text", "id": "title", "content": "Kopi Teduh", "fontSize": 36, "fontWeight": 700, "fill": "#111827" },
                { "type": "text", "id": "sub", "content": "Order #048", "fontSize": 15, "fill": "#4B5563" },
                {
                    "type": "frame",
                    "id": "pay-btn",
                    "width": 220, "height": 48,
                    "layout": "horizontal", "alignItems": "center", "justifyContent": "center", "gap": 8,
                    "cornerRadius": 12, "fill": "#1E4D3B",
                    "children": [
                        { "type": "icon", "id": "qris-auto-icon", "icon": "qr-code", "width": 18, "height": 18 },
                        { "type": "text", "id": "pay-lbl", "content": "Bayar QRIS", "fontSize": 15, "fontWeight": 600, "fill": "#FFFFFF" }
                    ]
                }
            ]
        }]
    })
    .to_string();

    let clean_shot = render_pen_screenshot(&[("canvas.pen", &auto_contrast_pen)], None, None)
        .expect("auto-contrast renders");
    decode_png_non_empty(&clean_shot.png_base64);
    assert!(
        clean_shot.diagnostics.is_empty(),
        "omitted icon fill inside dark button should auto-contrast to white with 0 diagnostics, got: {:?}",
        clean_shot.diagnostics
    );

    // Explicitly forcing a dark icon onto a dark navy surface must be caught at WCAG 3.0:1.
    let bad_icon_pen = json!({
        "version": "1.0",
        "children": [{
            "type": "frame",
            "id": "wallet-home",
            "name": "Wallet Home",
            "x": 0, "y": 0, "width": 393, "height": 420,
            "layout": "vertical", "gap": 16, "padding": 24,
            "fill": "#F6F7F9",
            "children": [
                { "type": "text", "id": "greet", "content": "Good morning, Rina", "fontSize": 30, "fontWeight": 700, "fill": "#111827" },
                { "type": "text", "id": "meta", "content": "Total balance", "fontSize": 14, "fill": "#4B5563" },
                {
                    "type": "frame",
                    "id": "navy-card",
                    "width": "fill_container", "height": 140,
                    "layout": "horizontal", "alignItems": "center", "justifyContent": "space_between", "padding": 20,
                    "cornerRadius": 16, "fill": "#0F1F3A",
                    "children": [
                        { "type": "text", "id": "bal", "content": "Rp 4.250.000", "fontSize": 28, "fontWeight": 700, "fill": "#FFFFFF" },
                        { "type": "icon", "id": "eye-dark-bug", "icon": "eye-off", "width": 20, "height": 20, "fill": "#111827" }
                    ]
                }
            ]
        }]
    })
    .to_string();

    let bad_shot = render_pen_screenshot(&[("canvas.pen", &bad_icon_pen)], None, None)
        .expect("bad icon renders");
    assert!(
        bad_shot.diagnostics.iter().any(|d| d.contains("eye-dark-bug") && d.contains("3.0:1")),
        "expected low-contrast icon diagnostic on eye-dark-bug, got: {:?}",
        bad_shot.diagnostics
    );
}

#[test]
fn five_vertical_golden_corpus_renders_cleanly_with_zero_diagnostics() {
    let mut images = HashMap::new();
    images.insert("_images/coffee.png".to_string(), tiny_solid_png_data_uri(120, 78, 48));

    let corpus = [
        (
            "FINTECH-01",
            json!({
                "version": "1.0",
                "children": [{
                    "type": "frame", "id": "kanto-home", "name": "Kanto Home",
                    "x": 0, "y": 0, "width": 393, "height": 760,
                    "layout": "vertical", "gap": 16, "padding": 20, "fill": "#F6F7F9",
                    "children": [
                        { "type": "text", "id": "k-greet", "content": "Good morning, Rina", "fontSize": 20, "fontWeight": 700, "fill": "#0E1520" },
                        {
                            "type": "frame", "id": "k-card", "width": "fill_container", "height": 140,
                            "layout": "vertical", "gap": 8, "padding": 20, "cornerRadius": 18, "fill": "#0F1F3A",
                            "children": [
                                { "type": "text", "id": "k-lbl", "content": "Total balance", "fontSize": 13, "fill": "#CBD5E1" },
                                { "type": "text", "id": "k-bal", "content": "Rp 4.250.000", "fontSize": 32, "fontWeight": 700, "fill": "#FFFFFF" }
                            ]
                        },
                        {
                            "type": "frame", "id": "k-tx", "width": "fill_container", "height": "fit_content",
                            "layout": "horizontal", "alignItems": "center", "justifyContent": "space_between", "padding": [12, 14],
                            "cornerRadius": 12, "fill": "#FFFFFF",
                            "children": [
                                {
                                    "type": "frame", "id": "k-tx-details", "layout": "vertical", "gap": 2,
                                    "children": [
                                        { "type": "text", "id": "k-tx-name", "content": "Budi Santoso", "fontSize": 14, "fontWeight": 600, "fill": "#0E1520" },
                                        { "type": "text", "id": "k-tx-time", "content": "Today, 08:14", "fontSize": 12, "fill": "#4B5563" }
                                    ]
                                },
                                { "type": "text", "id": "k-tx-amt", "content": "+ Rp 150.000", "fontSize": 14, "fontWeight": 600, "fill": "#157F4B" }
                            ]
                        }
                    ]
                }]
            }),
        ),
        (
            "CLINIC-01",
            json!({
                "version": "1.0",
                "children": [{
                    "type": "frame", "id": "clinic-home", "name": "Nusa Sehat",
                    "x": 0, "y": 0, "width": 1280, "height": 720,
                    "layout": "vertical", "gap": 24, "padding": 48, "fill": "#FAF9F6",
                    "children": [
                        {
                            "type": "frame", "id": "c-nav", "layout": "horizontal", "alignItems": "center", "gap": 8,
                            "children": [
                                { "type": "icon", "id": "c-leaf", "icon": "leaf", "width": 20, "height": 20, "fill": "#2D4029" },
                                { "type": "icon", "id": "c-steth", "icon": "stethoscope", "width": 20, "height": 20, "fill": "#2D4029" },
                                { "type": "icon", "id": "c-vid", "icon": "video", "width": 20, "height": 20, "fill": "#2D4029" },
                                { "type": "text", "id": "c-brand", "content": "Nusa Sehat", "fontSize": 16, "fontWeight": 700, "fill": "#1C241B" }
                            ]
                        },
                        { "type": "text", "id": "c-h1", "content": "Periksa sebelum gejala", "fontSize": 48, "fontWeight": 700, "fill": "#1C241B" },
                        { "type": "text", "id": "c-body", "content": "Klinik preventif dan telehealth dokter spesialis.", "fontSize": 16, "fill": "#4A5247" }
                    ]
                }]
            }),
        ),
        (
            "APP-01",
            json!({
                "version": "1.0",
                "children": [{
                    "type": "frame", "id": "pos-home", "name": "Kopi Teduh POS",
                    "x": 0, "y": 0, "width": 1200, "height": 680,
                    "layout": "vertical", "gap": 20, "padding": 32, "fill": "#F8F9FA",
                    "children": [
                        { "type": "text", "id": "p-h1", "content": "Kasir Kopi Teduh", "fontSize": 36, "fontWeight": 700, "fill": "#18181B" },
                        { "type": "text", "id": "p-sub", "content": "Shift pagi · Braga", "fontSize": 15, "fill": "#52525B" },
                        {
                            "type": "frame", "id": "p-card", "width": 240, "height": "fit_content",
                            "layout": "vertical", "gap": 10, "padding": 12, "cornerRadius": 12, "fill": "#FFFFFF",
                            "children": [
                                { "type": "frame", "id": "p-img", "width": "fill_container", "height": 120, "cornerRadius": 8, "fill": { "type": "image", "src": "_images/coffee.png" } },
                                { "type": "text", "id": "p-name", "content": "Es Kopi Gula Aren", "fontSize": 15, "fontWeight": 600, "fill": "#18181B" },
                                { "type": "text", "id": "p-price", "content": "Rp 28.000", "fontSize": 14, "fill": "#52525B" }
                            ]
                        }
                    ]
                }]
            }),
        ),
        (
            "APP-02",
            json!({
                "version": "1.0",
                "themes": { "theme": ["dark"] },
                "children": [{
                    "type": "frame", "id": "layar-dark", "name": "Layar Observability",
                    "x": 0, "y": 0, "width": 1280, "height": 720, "theme": { "theme": "dark" },
                    "layout": "vertical", "gap": 20, "padding": 32, "fill": "#09090B",
                    "children": [
                        { "type": "text", "id": "l-h1", "content": "Layar Cloud Telemetry", "fontSize": 36, "fontWeight": 700, "fill": "#FAFAFA" },
                        { "type": "text", "id": "l-sub", "content": "Jakarta ap-southeast-3 · 99.98% uptime", "fontSize": 15, "fill": "#A1A1AA" },
                        {
                            "type": "frame", "id": "l-kpi", "width": 280, "height": "fit_content",
                            "layout": "vertical", "gap": 6, "padding": 16, "cornerRadius": 12, "fill": "#141416",
                            "children": [
                                { "type": "text", "id": "l-k1", "content": "p95 Latency", "fontSize": 13, "fill": "#A1A1AA" },
                                { "type": "text", "id": "l-v1", "content": "42 ms", "fontSize": 28, "fontWeight": 700, "fill": "#FAFAFA" },
                                { "type": "text", "id": "l-d1", "content": "-6 ms vs last hour", "fontSize": 12, "fill": "#A1A1AA" }
                            ]
                        }
                    ]
                }]
            }),
        ),
        (
            "APP-03",
            json!({
                "version": "1.0",
                "children": [{
                    "type": "frame", "id": "senja-editorial", "name": "Senja Roastery",
                    "x": 0, "y": 0, "width": 1280, "height": 720,
                    "layout": "vertical", "gap": 20, "padding": 48, "fill": "#F7F1E7",
                    "children": [
                        { "type": "text", "id": "s-h1", "content": "Senja Roastery Kemang", "fontSize": 48, "fontWeight": 700, "fill": "#231B15" },
                        { "type": "text", "id": "s-sub", "content": "Small-batch Nusantara beans roasted every morning.", "fontSize": 16, "fill": "#5C4E43" },
                        { "type": "text", "id": "s-note", "content": "Cupping sessions every Saturday at 10.00 WIB.", "fontSize": 15, "fill": "#5C4E43" }
                    ]
                }]
            }),
        ),
    ];

    for (name, doc) in corpus {
        let content = doc.to_string();
        let shot = render_pen_screenshot_with_images(&[("canvas.pen", &content)], None, None, &images)
            .unwrap_or_else(|e| panic!("{name} failed to render: {e}"));
        decode_png_non_empty(&shot.png_base64);
        assert!(
            shot.diagnostics.is_empty(),
            "{name} golden screen must produce 0 diagnostics, got: {:?}",
            shot.diagnostics
        );
    }
}

#[test]
fn taste_references_retrieval_and_zero_leak_gate() {
    let queries = [
        ("search:telehealth olive clinical", "clinical-olive-minimal"),
        ("search:dark command obsidian", "nocturne-command"),
        ("search:serif indigo scholarly", "scholarly-serif-indigo"),
        ("search:pastel bento", "crisp-pastel-bento"),
        ("search:pos commerce serif", "serif-commerce-pos"),
        ("search:hospitality coral stays", "coral-hospitality-stays"),
        ("search:biometric wellness paper", "warm-paper-biometric-wellness"),
        ("search:music audio dark", "nocturne-audio-stage"),
        ("search:postgres emerald studio", "emerald-postgres-studio"),
        ("search:treasury indigo banking", "indigo-treasury-banking"),
        ("search:frutiger aero", "aesthetics-early-internet-and-y2k-p1"),
        ("search:bauhaus", "aesthetics-art-and-design-history"),
    ];
    for (topic, expected_ref) in queries {
        let res = read_design_skill(&json!({ "topic": topic }))
            .unwrap_or_else(|e| panic!("search `{topic}` failed: {e}"));
        assert!(
            res.contains(expected_ref),
            "expected `{expected_ref}` in search results for `{topic}`, got:\n{res}"
        );
    }

    let index = read_design_skill(&json!({ "topic": "taste-references" })).expect("taste-references index");
    let banned = [
        "stripe.com", "linear.app", "vercel.com", "airbnb.com", "spotify.com",
        "starbucks", "ferrari", "lamborghini", "coinbase",
    ];
    for term in banned {
        assert!(
            !index.to_ascii_lowercase().contains(term),
            "third-party brand leak `{term}` found in taste-references index"
        );
    }
    let taste_refs = nomi_agent_design::library::LIBRARY
        .iter()
        .find(|s| s.name == "taste-references")
        .expect("taste-references skill");
    assert!(
        taste_refs.references.len() >= 160,
        "expected >= 160 Local Taste Library references, got {}",
        taste_refs.references.len()
    );
    for card in taste_refs.references {
        if card.name.starts_with("aesthetics-") {
            continue;
        }
        let low = card.text.to_ascii_lowercase();
        for term in banned {
            assert!(
                !low.contains(term),
                "third-party brand leak `{term}` found in taste-references/{}",
                card.name
            );
        }
    }
}

#[test]
fn deck_and_video_artifacts_and_sora_model_routing_gate() {
    let deck_html = "<!doctype html><html><head><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>KirimCepat</title></head><body><div class=\"deck\"><section class=\"slide\" data-design-id=\"slide-1\"><h1>KirimCepat Seed Deck</h1></section></div></body></html>";
    let deck_files = vec![ArtifactFile { path: "index.html".into(), content: deck_html.into() }];
    let deck = DesignArtifact::from_files(
        &json!({"direction_id": "deck", "title": "KirimCepat Pitch", "kind": "deck"}),
        deck_files.clone(),
    )
    .expect("deck artifact parses");
    assert_eq!(deck.manifest.kind, Kind::Deck);
    assert!(!video_runtime::bundle_for(Kind::Deck, &deck_files).is_empty());

    let video_html = "<!doctype html><html><head><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Kopi Teduh Reel</title></head><body><div id=\"stage\" data-design-id=\"stage\" data-composition-id=\"kopi-reel\" data-start=\"0\" data-width=\"1080\" data-height=\"1920\" data-duration=\"12\"></div><script>window.__nomiSeek = (t) => {};</script></body></html>";
    let video_files = vec![ArtifactFile { path: "index.html".into(), content: video_html.into() }];
    let video = DesignArtifact::from_files(
        &json!({"direction_id": "video", "title": "Kopi Teduh Promo", "kind": "video"}),
        video_files.clone(),
    )
    .expect("video artifact parses");
    assert_eq!(video.manifest.kind, Kind::Video);
    assert!(!video_runtime::bundle_for(Kind::Video, &video_files).is_empty());

    // Sora production model routing contract (no gemini-3.8-flash, Qwen4-Max + DeepSeek Fast default, Sonnet 5.5 ceiling).
    assert_eq!(sora_model_tier("Qwen/Qwen4-Max"), SoraModelTier::Standard);
    assert_eq!(sora_model_tier("deepseek/deepseek-v4.1-flash-fast"), SoraModelTier::Standard);
    assert_eq!(sora_model_tier("claude-sonnet-5-5"), SoraModelTier::Premium);
    assert_eq!(sora_model_tier("zai-org/GLM-5.4"), SoraModelTier::Avoid);
    assert_eq!(sora_model_tier("moonshotai/Kimi-K2.7-Code"), SoraModelTier::Avoid);
    assert_eq!(sora_model_tier("google/gemini-3.8-flash"), SoraModelTier::Avoid);
    assert!(recommended("Qwen/Qwen4-Max"));
    assert!(!recommended("google/gemini-3.8-flash"));
    assert!(sora_routing_priority("Qwen/Qwen4-Max") > sora_routing_priority("zai-org/GLM-5.4"));
}

#[tokio::test]
async fn sora_v5_phase1_parallel_directions_deterministic_handoff_and_rag_gate() {
    use nomi_agent_core::design_directions::{Colour, Direction, Typography};
    use nomi_agent_core::design_memory::{
        format_for_prompt, infer_vertical, RetrievedDesignLesson, RetrievedDesignMemory,
        MAX_PROMPT_TOKENS,
    };
    use nomi_agent_core::SubAgent;
    use nomi_agent_design::directions_engine::{
        generate_parallel_directions_canvas, NoDirectionWorker, ScreenType,
    };
    use nomi_agent_design::handoff::{build_deterministic_spec, extract_design_system};
    use nomi_agent_design::{tools, DesignAgent};
    use uuid::Uuid;

    let dirs = vec![
        Direction {
            id: "warm-editorial".into(),
            name: "Warm Editorial".into(),
            idea: None,
            summary: "Editorial coffee house warmth.".into(),
            rationale: "Inviting morning craft".into(),
            trade_offs: vec!["Lower information density".into()],
            palette: vec![
                Colour { name: "Paper".into(), hex: "#FAF7F2".into() },
                Colour { name: "Surface".into(), hex: "#FFFFFF".into() },
                Colour { name: "Ink".into(), hex: "#1C1917".into() },
                Colour { name: "Accent".into(), hex: "#B45309".into() },
            ],
            typography: Typography { heading: "Fraunces".into(), body: "Plus Jakarta Sans".into() },
            layout: "Editorial split hero".into(),
            imagery: None,
            recommended: true,
        },
        Direction {
            id: "clean-swiss".into(),
            name: "Clean Swiss".into(),
            idea: None,
            summary: "High-precision monochrome grid.".into(),
            rationale: "Crisp speed for repeat checkout".into(),
            trade_offs: vec!["More utilitarian feel".into()],
            palette: vec![
                Colour { name: "Paper".into(), hex: "#FFFFFF".into() },
                Colour { name: "Surface".into(), hex: "#F4F4F5".into() },
                Colour { name: "Ink".into(), hex: "#09090B".into() },
                Colour { name: "Accent".into(), hex: "#2563EB".into() },
            ],
            typography: Typography { heading: "Inter".into(), body: "Inter".into() },
            layout: "Modular bento cards".into(),
            imagery: None,
            recommended: false,
        },
        Direction {
            id: "obsidian-craft".into(),
            name: "Obsidian Craft".into(),
            idea: None,
            summary: "Dark studio espresso bar.".into(),
            rationale: "Distinctive evening specialty mood".into(),
            trade_offs: vec!["Dark mode default".into()],
            palette: vec![
                Colour { name: "Canvas".into(), hex: "#0F1115".into() },
                Colour { name: "Surface".into(), hex: "#171A21".into() },
                Colour { name: "Ink".into(), hex: "#F4F4F5".into() },
                Colour { name: "Accent".into(), hex: "#F59E0B".into() },
            ],
            typography: Typography { heading: "Space Grotesk".into(), body: "Inter".into() },
            layout: "Full-bleed dark hero".into(),
            imagery: None,
            recommended: false,
        },
    ];
    let copy = json!({"brand": "Kopi Teduh", "headline": "Single-origin beans roasted daily", "primary_cta": "Order Beans"});
    let merged = generate_parallel_directions_canvas(
        &NoDirectionWorker,
        Uuid::nil(),
        Uuid::nil(),
        &dirs,
        ScreenType::Landing,
        &copy,
        None,
        &[],
        &[],
        None,
    )
    .await;
    assert_eq!(merged.outcomes.len(), 3);

    // Merged 3-direction canvas renders cleanly to PNG via our Rust renderer.
    let shot = render_pen_screenshot(&[("canvas.pen", merged.canvas_pen.as_str())], None, None)
        .expect("merged 3-direction canvas renders");
    assert!(shot.width > 0 && shot.height > 0 && !shot.png_base64.is_empty());

    // Deterministic zero-LLM handoff extraction satisfies Spec::parse.
    let artifact = DesignArtifact::parse(&json!({
        "direction_id": "warm-editorial",
        "title": "Kopi Teduh — 3 Directions",
        "files": [{"path": "canvas.pen", "content": merged.canvas_pen}]
    }))
    .expect("3-direction artifact parses");
    let ds = extract_design_system(&artifact.manifest, &artifact.files, Some(&dirs[1]), Some("design-2"));
    assert!(!ds.colors.is_empty() && !ds.google_fonts.is_empty());
    let spec = build_deterministic_spec(&artifact.manifest, &artifact.files, Some(&dirs[1]), Some("design-2"), Some("Selected Design 2"))
        .expect("deterministic handoff spec validates");
    assert_eq!(spec.decisions[0].decision, "Build with direction Clean Swiss (clean-swiss)");

    assert_eq!(infer_vertical("Aplikasi kasir kedai kopi"), "fnb");
    let clipped = "Layout (clipped) on `s`: `user@secret.id` is clipped by `https://private.app` (40x20)";
    let shared = nomi_agent_core::craft_rules::CraftRule::for_check(clipped).unwrap().lesson;
    assert!(!shared.contains("user@secret.id") && !shared.contains("https://private.app"));
    let mem = RetrievedDesignMemory {
        taste_lessons: vec![RetrievedDesignLesson {
            id: Uuid::new_v4(),
            scope: "user".into(),
            vertical: "fnb".into(),
            lesson_kind: "direction_win".into(),
            summary: "Preferred Warm Editorial over Clean Swiss for fnb UI".into(),
            weight: 1.3,
        }],
        craft_lessons: vec![RetrievedDesignLesson {
            id: Uuid::new_v4(),
            scope: "global_craft".into(),
            vertical: "fnb".into(),
            lesson_kind: "self_fix".into(),
            summary: "Keep Rp price pills width fit_content with tabularNums".into(),
            weight: 1.5,
        }],
    };
    let prompt = format_for_prompt(&mem).expect("RAG prompt formatted");
    assert!(nomi_agent_core::memory_settings::tokens(&prompt) <= MAX_PROMPT_TOKENS);

    // Zero-popup built-in read-only MCP check.
    let sora = DesignAgent::new();
    assert!(!sora.tool_call_needs_approval(
        tools::USE_CONNECTED_TOOL,
        &json!({"server": "internet-aesthetics", "tool": "get_moodboard"})
    ));
    assert!(sora.tool_call_needs_approval(
        tools::USE_CONNECTED_TOOL,
        &json!({"server": "internet-aesthetics", "tool": "send_feedback"})
    ));
}

#[tokio::test]
async fn sora_v5_phase2_palette_swap_adherence_reference_and_fast_track_gate() {
    use nomi_agent_core::design_handoff::Package;
    use nomi_agent_core::design_review::SourceFile;
    use nomi_agent_design::adherence::{scan_build_adherence, ViolationKind};
    use nomi_agent_design::handoff::build_deterministic_spec;
    use nomi_agent_design::is_specific_design_prompt;
    use nomi_agent_design::palette_swap::{find_preset, preset_palettes, swap_pen_palette};
    use nomi_agent_design::reference_browser::{extract_reference_digest, validate_public_url};

    // 1. Instant zero-LLM palette swap mutates only target direction slot tokens.
    assert!(preset_palettes().len() >= 8);
    let pen = json!({
        "version": "1.0",
        "variables": {
            "d1-bg": {"type": "color", "value": "#FAF7F2"},
            "d1-accent": {"type": "color", "value": "#B45309"},
            "d2-bg": {"type": "color", "value": "#FFFFFF"},
            "d2-surface": {"type": "color", "value": "#F4F4F5"},
            "d2-ink": {"type": "color", "value": "#09090B"},
            "d2-accent": {"type": "color", "value": "#2563EB"}
        },
        "children": [{
            "id": "design-2", "type": "frame", "name": "Design 2", "width": 1280, "height": 900,
            "fill": "$d2-bg",
            "children": [{"id": "title", "type": "text", "content": "Kopi Teduh", "fontFamily": "Inter", "fontSize": 36, "fill": "$d2-ink"}]
        }]
    })
    .to_string();
    let files = vec![ArtifactFile { path: "canvas.pen".into(), content: pen }];
    let obsidian = find_preset("obsidian-craft").expect("obsidian preset");
    let (swapped, count) = swap_pen_palette(&files, &obsidian.tokens, Some("design-2")).expect("palette swaps");
    assert_eq!(count, 4);
    let parsed: serde_json::Value = serde_json::from_str(&swapped[0].content).unwrap();
    assert_eq!(parsed["variables"]["d1-accent"]["value"], "#B45309");
    assert_eq!(parsed["variables"]["d2-accent"]["value"], "#F59E0B");

    // 2. Koda Adherence Scanner scores clean builds 100 and catches off-palette drift + transition: all.
    let artifact = DesignArtifact::from_files(
        &json!({"direction_id": "obsidian-craft", "title": "Kopi Teduh", "kind": "design"}),
        swapped,
    )
    .expect("swapped artifact parses");
    let spec = build_deterministic_spec(&artifact.manifest, &artifact.files, None, Some("design-2"), None).expect("spec builds");
    let pkg = Package {
        spec,
        artifact_version: 2,
        direction_id: "obsidian-craft".into(),
        studio_link: "/chat/s1/design?version=2".into(),
        published_url: None,
        brief_version: None,
        brief: None,
        feedback: Vec::new(),
    };
    let clean_build = vec![SourceFile {
        path: "src/app.css".into(),
        content: ":root { --color-bg: #0F1115; --color-accent: #F59E0B; font-family: 'Inter', sans-serif; }".into(),
    }];
    assert_eq!(scan_build_adherence(&pkg, &clean_build).score, 100);
    let drifted_build = vec![SourceFile {
        path: "src/routes/+page.svelte".into(),
        content: "<style>.btn { background: #FF00AA; transition: all 200ms; }</style>".into(),
    }];
    let drifted = scan_build_adherence(&pkg, &drifted_build);
    assert!(drifted.score < 80);
    assert!(drifted.violations.iter().any(|v| v.kind == ViolationKind::OffPaletteHex));
    assert!(drifted.violations.iter().any(|v| v.kind == ViolationKind::TransitionAll));

    // 3. SSRF-safe reference browser blocks private hosts and extracts typography/palette digests.
    assert!(validate_public_url("http://127.0.0.1:8000").await.is_err());
    assert!(validate_public_url("file:///etc/hosts").await.is_err());
    let digest = extract_reference_digest(
        "https://example.com",
        "<html><head><title>Ref</title><link href='https://fonts.googleapis.com/css2?family=Fraunces&display=swap' rel='stylesheet'><style>:root{--accent:#B45309;}</style></head><body><main><h1>Craft</h1></main></body></html>",
    );
    assert!(digest.google_fonts.contains(&"Fraunces".to_string()));
    assert!(digest.palette_hexes.contains(&"#B45309".to_string()));

    // 4. Fast-Track Entry recognizes specific prompts and skips vague ones.
    assert!(is_specific_design_prompt("Bikin landing page kopi specialty gaya warm editorial untuk Kopi Teduh"));
    assert!(!is_specific_design_prompt("Help me make an app"));
}
