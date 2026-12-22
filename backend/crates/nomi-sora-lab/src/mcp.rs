use std::path::{Path, PathBuf};

use base64::Engine as _;
use nomi_agent_core::design_artifact::ArtifactFile;
use nomi_agent_core::design_review::SourceFile;
use serde_json::{json, Value};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt, BufReader};

use crate::{
    browse_reference, check_adherence, get_reference_extract, live_drawing_briefs, live_looking_brief, load_prompt_bundle,
    patch_pen_and_render_with_reference_mode, read_skill,
    render_pen_to_dir_with_reference_mode, search_references_v2, validate_directions_json,
    validate_media, verify_design_specs,
};

struct McpImageBlock {
    mime_type: String,
    data: String,
}

struct ToolCallContent {
    text: String,
    images: Vec<McpImageBlock>,
}

impl ToolCallContent {
    fn text(text: String) -> Self {
        Self {
            text,
            images: Vec::new(),
        }
    }
}

fn readonly_annotations() -> Value {
    json!({
        "readOnlyHint": true,
        "destructiveHint": false,
        "idempotentHint": true
    })
}

fn mutating_annotations() -> Value {
    json!({
        "readOnlyHint": false,
        "destructiveHint": false
    })
}

fn resolve_references_index_path(worktree: &Path, explicit: Option<&str>) -> PathBuf {
    if let Some(raw) = explicit.map(str::trim).filter(|s| !s.is_empty()) {
        return PathBuf::from(raw);
    }
    let primary = worktree
        .join("backend/crates/nomi-agent-design/library/styles/taste-references/references-index.json");
    let candidates = [
        primary.clone(),
        worktree.join(".sora-lab/references/index.json"),
        worktree.join(".sora-lab/references/references-index.json"),
    ];
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .unwrap_or(primary)
}

fn resolve_references_dir(worktree: &Path, explicit: Option<&str>) -> PathBuf {
    if let Some(raw) = explicit.map(str::trim).filter(|s| !s.is_empty()) {
        return PathBuf::from(raw);
    }
    worktree.join(".sora-lab/references")
}

fn encode_png_block(path: &Path) -> Result<McpImageBlock, String> {
    let bytes = std::fs::read(path)
        .map_err(|e| format!("failed to read rendered contact sheet {}: {e}", path.display()))?;
    Ok(McpImageBlock {
        mime_type: "image/png".to_string(),
        data: base64::engine::general_purpose::STANDARD.encode(bytes),
    })
}

fn search_with_optional_sheet(
    args: &Value,
    worktree: &Path,
    query: &str,
    explicit_out: Option<&str>,
    force_sheet: bool,
) -> Result<ToolCallContent, String> {
    let index_path = resolve_references_index_path(
        worktree,
        args.get("index_path").and_then(Value::as_str),
    );
    let tier = args.get("tier").and_then(Value::as_str);
    let vertical = args.get("vertical").and_then(Value::as_str);
    let mode = args.get("mode").and_then(Value::as_str);
    let include_discovery = args
        .get("include_discovery")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let limit = args
        .get("limit")
        .and_then(Value::as_u64)
        .map(|n| n as usize)
        .unwrap_or(12);

    let (sheet_path, cleanup_temp) = if let Some(path) = explicit_out.map(str::trim).filter(|s| !s.is_empty()) {
        (Some(PathBuf::from(path)), false)
    } else if force_sheet {
        (
            Some(std::env::temp_dir().join(format!("sora-contact-sheet-{}.png", uuid::Uuid::new_v4()))),
            true,
        )
    } else {
        (None, false)
    };

    let result = search_references_v2(
        &index_path,
        query,
        tier,
        vertical,
        mode,
        include_discovery,
        limit,
        sheet_path.as_deref(),
    );

    let mut images = Vec::new();
    let payload = match result {
        Ok(val) => {
            if let Some(ref path) = sheet_path {
                let encoded = encode_png_block(path);
                if cleanup_temp {
                    let _ = std::fs::remove_file(path);
                }
                images.push(encoded?);
            }
            serde_json::to_string_pretty(&val).map_err(|e| e.to_string())?
        }
        Err(err) => {
            if cleanup_temp {
                if let Some(ref path) = sheet_path {
                    let _ = std::fs::remove_file(path);
                }
            }
            return Err(err);
        }
    };

    Ok(ToolCallContent {
        text: payload,
        images,
    })
}

fn rpc_result(id: Option<Value>, result: Value) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": id.unwrap_or(Value::Null),
        "result": result,
    })
    .to_string()
}

fn rpc_error(id: Option<Value>, code: i64, message: impl Into<String>) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": id.unwrap_or(Value::Null),
        "error": {
            "code": code,
            "message": message.into(),
        }
    })
    .to_string()
}

fn tool_definitions() -> Value {
    let ro = readonly_annotations();
    let rw = mutating_annotations();
    json!([
        {
            "name": "sora_get_prompt",
            "description": "Load Sora's system prompt markdown from the candidate worktree.",
            "annotations": ro,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "stage": { "type": "string", "description": "all, core, preview, change, handoff, or media" }
                }
            }
        },
        {
            "name": "sora_read_skill",
            "description": "Read a Sora design skill or reference from the candidate worktree (falling back to compiled library).",
            "annotations": ro,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "topic": { "type": "string" },
                    "reference": { "type": "string" }
                },
                "required": ["topic"]
            }
        },
        {
            "name": "sora_browse_reference",
            "description": "Fetch and digest a public inspiration URL into observed visual tokens and landmarks.",
            "annotations": ro,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "url": { "type": "string" }
                },
                "required": ["url"]
            }
        },
        {
            "name": "sora_validate_directions",
            "description": "Validate proposed design directions JSON against DesignDirections::parse.",
            "annotations": ro,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "directions": { "type": "object" },
                    "json": { "type": "string" }
                }
            }
        },
        {
            "name": "sora_drawing_briefs",
            "description": "The exact instructions the live product gives the model that draws each direction, with the taste card each one is drawn from. Draw from these, one artboard per brief.",
            "annotations": ro,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "directions": { "type": "array" },
                    "screen_type": { "type": "string", "description": "landing, webapp or mobile" },
                    "shared_copy": { "type": "object" },
                    "hero_image": { "type": "string" }
                },
                "required": ["directions", "shared_copy"]
            }
        },
        {
            "name": "sora_look_at_design",
            "description": "The picture of a drawn artboard with the exact instructions the live product looks at it with. Call it after every change until there is nothing left to fix.",
            "annotations": rw,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "directions": { "type": "array" },
                    "direction_id": { "type": "string" },
                    "screen_type": { "type": "string" },
                    "files": { "type": "array" },
                    "out_dir": { "type": "string" },
                    "offline": { "type": "boolean" }
                },
                "required": ["directions", "direction_id", "files"]
            }
        },
        {
            "name": "sora_render_pen",
            "description": "Render .pen files to PNGs and layout/taste diagnostics in out_dir.",
            "annotations": rw,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "files": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": { "path": {"type": "string"}, "content": {"type": "string"} },
                            "required": ["path", "content"]
                        }
                    },
                    "out_dir": { "type": "string" },
                    "target": { "type": "string" },
                    "theme": { "type": "string" },
                    "offline": { "type": "boolean" },
                    "reference_mode": { "type": "boolean" }
                },
                "required": ["files"]
            }
        },
        {
            "name": "sora_patch_pen",
            "description": "Apply surgical JSON patch ops to .pen files and render the updated screens.",
            "annotations": rw,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "files": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": { "path": {"type": "string"}, "content": {"type": "string"} },
                            "required": ["path", "content"]
                        }
                    },
                    "ops": { "type": "array" },
                    "out_dir": { "type": "string" },
                    "offline": { "type": "boolean" },
                    "reference_mode": { "type": "boolean" }
                },
                "required": ["files", "ops"]
            }
        },
        {
            "name": "sora_check_adherence",
            "description": "Scan built frontend source files for adherence to an approved handoff package.",
            "annotations": ro,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "package": { "type": "object" },
                    "package_json": { "type": "string" },
                    "sources": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": { "path": {"type": "string"}, "content": {"type": "string"} },
                            "required": ["path", "content"]
                        }
                    }
                },
                "required": ["sources"]
            }
        },
        {
            "name": "sora_validate_media",
            "description": "Validate deck, video, or asset files against Nomi runtime and Zero-Weed rules.",
            "annotations": ro,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "kind": { "type": "string" },
                    "files": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": { "path": {"type": "string"}, "content": {"type": "string"} },
                            "required": ["path", "content"]
                        }
                    }
                },
                "required": ["kind", "files"]
            }
        },
        {
            "name": "sora_search_references",
            "description": "Search the Local Taste Library references index and optionally render a 4x3 PNG contact sheet.",
            "annotations": ro,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string" },
                    "index_path": { "type": "string" },
                    "tier": { "type": "string" },
                    "vertical": { "type": "string" },
                    "mode": { "type": "string", "enum": ["dark", "light"] },
                    "include_discovery": { "type": "boolean" },
                    "limit": { "type": "integer" },
                    "contact_sheet_out": { "type": "string" },
                    "include_contact_sheet": { "type": "boolean" }
                },
                "required": ["query"]
            }
        },
        {
            "name": "sora_get_reference_extract",
            "description": "Read and optionally slice modules from a reference's brand-system.json extract.",
            "annotations": ro,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "slug": { "type": "string" },
                    "modules": { "type": "array", "items": { "type": "string" } },
                    "references_dir": { "type": "string" },
                    "include_taste_card": { "type": "boolean" }
                },
                "required": ["slug"]
            }
        },
        {
            "name": "sora_contact_sheet",
            "description": "Render a 4x3 PNG contact sheet from the Local Taste Library references index and return it inline.",
            "annotations": ro,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string" },
                    "index_path": { "type": "string" },
                    "tier": { "type": "string" },
                    "vertical": { "type": "string" },
                    "limit": { "type": "integer" },
                    "out_path": { "type": "string" }
                }
            }
        },
        {
            "name": "sora_verify_design",
            "description": "Verify candidate .pen or brand-system JSON against a reference brand-system spec across 5 axes.",
            "annotations": ro,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "reference_json": { "type": "string" },
                    "candidate_pen": { "description": ".pen JSON string, object, or files array" },
                    "candidate_json": { "description": "brand-system JSON string or object" },
                    "mode": { "type": "string", "description": "clone or inspired_layout" }
                },
                "required": ["reference_json"]
            }
        }
    ])
}

fn parse_artifact_files(args: &Value) -> Result<Vec<ArtifactFile>, String> {
    let arr = args
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(|| "files array is required".to_string())?;
    let mut out = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let path = item
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("files[{idx}].path is required"))?;
        let content = item
            .get("content")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("files[{idx}].content is required"))?;
        out.push(ArtifactFile {
            path: path.to_string(),
            content: content.to_string(),
        });
    }
    Ok(out)
}

fn parse_source_files(args: &Value) -> Result<Vec<SourceFile>, String> {
    let arr = args
        .get("sources")
        .and_then(Value::as_array)
        .ok_or_else(|| "sources array is required".to_string())?;
    let mut out = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let path = item
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("sources[{idx}].path is required"))?;
        let content = item
            .get("content")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("sources[{idx}].content is required"))?;
        out.push(SourceFile {
            path: path.to_string(),
            content: content.to_string(),
        });
    }
    Ok(out)
}

async fn look_at_design(args: &Value) -> Result<ToolCallContent, String> {
    let files = parse_artifact_files(args)?;
    let pen = files.iter().find(|file| file.path.ends_with(".pen")).ok_or("files needs a .pen")?;
    let brief = live_looking_brief(args, &pen.content)?;
    let out_dir = args.get("out_dir").and_then(Value::as_str).map_or_else(|| std::env::temp_dir().join("sora-lab-mcp-look"), PathBuf::from);
    let offline = args.get("offline").and_then(Value::as_bool).unwrap_or(true);
    render_pen_to_dir_with_reference_mode(&[(pen.path.as_str(), pen.content.as_str())], &out_dir, None, None, offline, false).await?;
    let picture = std::fs::read(out_dir.join("overview.png")).map_err(|e| format!("couldn't read the picture: {e}"))?;
    Ok(ToolCallContent {
        text: serde_json::to_string_pretty(&brief).map_err(|e| e.to_string())?,
        images: vec![McpImageBlock { mime_type: "image/png".to_string(), data: base64::engine::general_purpose::STANDARD.encode(picture) }],
    })
}

async fn call_tool(name: &str, args: &Value, worktree: &Path) -> Result<Result<ToolCallContent, String>, String> {
    let result = match name {
        "sora_get_prompt" => {
            let stage = args.get("stage").and_then(Value::as_str).unwrap_or("all");
            load_prompt_bundle(worktree, stage).map(ToolCallContent::text)
        }
        "sora_read_skill" => {
            let topic = args
                .get("topic")
                .and_then(Value::as_str)
                .ok_or_else(|| "topic is required".to_string());
            match topic {
                Ok(t) => {
                    let reference = args.get("reference").and_then(Value::as_str);
                    read_skill(worktree, t, reference).map(ToolCallContent::text)
                }
                Err(e) => Err(e),
            }
        }
        "sora_browse_reference" => match args.get("url").and_then(Value::as_str) {
            Some(url) => browse_reference(url)
                .await
                .and_then(|v| serde_json::to_string_pretty(&v).map_err(|e| e.to_string()))
                .map(ToolCallContent::text),
            None => Err("url is required".to_string()),
        },
        "sora_validate_directions" => {
            let raw = if let Some(s) = args.get("json").and_then(Value::as_str) {
                Ok(s.to_string())
            } else if let Some(obj) = args.get("directions") {
                Ok(json!({ "directions": obj }).to_string())
            } else if args.get("directions").is_none() && args.is_object() {
                Ok(args.to_string())
            } else {
                Err("directions or json is required".to_string())
            };
            raw.and_then(|r| validate_directions_json(&r))
                .and_then(|v| serde_json::to_string_pretty(&v).map_err(|e| e.to_string()))
                .map(ToolCallContent::text)
        }
        "sora_drawing_briefs" => live_drawing_briefs(args)
            .and_then(|briefs| serde_json::to_string_pretty(&briefs).map_err(|e| e.to_string()))
            .map(ToolCallContent::text),
        "sora_look_at_design" => look_at_design(args).await,
        "sora_render_pen" => match parse_artifact_files(args) {
            Ok(files) => {
                let out_dir = args
                    .get("out_dir")
                    .and_then(Value::as_str)
                    .map(PathBuf::from)
                    .unwrap_or_else(|| std::env::temp_dir().join("sora-lab-mcp-render"));
                let target = args.get("target").and_then(Value::as_str);
                let theme = args.get("theme").and_then(Value::as_str);
                let offline = args.get("offline").and_then(Value::as_bool).unwrap_or(true);
                let reference_mode = args.get("reference_mode").and_then(Value::as_bool).unwrap_or(false);
                let refs: Vec<(&str, &str)> = files
                    .iter()
                    .map(|f| (f.path.as_str(), f.content.as_str()))
                    .collect();
                render_pen_to_dir_with_reference_mode(&refs, &out_dir, target, theme, offline, reference_mode)
                    .await
                    .and_then(|v| serde_json::to_string_pretty(&v).map_err(|e| e.to_string()))
                    .map(ToolCallContent::text)
            }
            Err(e) => Err(e),
        },
        "sora_patch_pen" => match (parse_artifact_files(args), args.get("ops").and_then(Value::as_array)) {
            (Ok(files), Some(ops)) => {
                let out_dir = args
                    .get("out_dir")
                    .and_then(Value::as_str)
                    .map(PathBuf::from)
                    .unwrap_or_else(|| std::env::temp_dir().join("sora-lab-mcp-patch"));
                let offline = args.get("offline").and_then(Value::as_bool).unwrap_or(true);
                let reference_mode = args.get("reference_mode").and_then(Value::as_bool).unwrap_or(false);
                patch_pen_and_render_with_reference_mode(&files, ops, &out_dir, offline, reference_mode)
                    .await
                    .and_then(|v| serde_json::to_string_pretty(&v).map_err(|e| e.to_string()))
                    .map(ToolCallContent::text)
            }
            (Err(e), _) => Err(e),
            (_, None) => Err("ops array is required".to_string()),
        },
        "sora_check_adherence" => match parse_source_files(args) {
            Ok(sources) => {
                let pkg = if let Some(s) = args.get("package_json").and_then(Value::as_str) {
                    Ok(s.to_string())
                } else if let Some(obj) = args.get("package") {
                    Ok(obj.to_string())
                } else {
                    Err("package or package_json is required".to_string())
                };
                pkg.and_then(|p| check_adherence(&p, &sources))
                    .and_then(|v| serde_json::to_string_pretty(&v).map_err(|e| e.to_string()))
                    .map(ToolCallContent::text)
            }
            Err(e) => Err(e),
        },
        "sora_validate_media" => match (args.get("kind").and_then(Value::as_str), parse_artifact_files(args)) {
            (Some(kind), Ok(files)) => validate_media(kind, &files)
                .and_then(|v| serde_json::to_string_pretty(&v).map_err(|e| e.to_string()))
                .map(ToolCallContent::text),
            (None, _) => Err("kind is required".to_string()),
            (_, Err(e)) => Err(e),
        },
        "sora_search_references" => match args.get("query").and_then(Value::as_str) {
            Some(query) => {
                let include_sheet = args
                    .get("include_contact_sheet")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let explicit_out = args.get("contact_sheet_out").and_then(Value::as_str);
                search_with_optional_sheet(args, worktree, query, explicit_out, include_sheet)
            }
            None => Err("query is required".to_string()),
        },
        "sora_get_reference_extract" => match args.get("slug").and_then(Value::as_str) {
            Some(slug) => {
                let refs_dir = resolve_references_dir(
                    worktree,
                    args.get("references_dir").and_then(Value::as_str),
                );
                let modules: Option<Vec<String>> = args
                    .get("modules")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(Value::as_str)
                            .map(ToString::to_string)
                            .collect()
                    });
                let include_taste_card = args
                    .get("include_taste_card")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                get_reference_extract(&refs_dir, slug, modules.as_deref(), include_taste_card)
                    .and_then(|v| serde_json::to_string_pretty(&v).map_err(|e| e.to_string()))
                    .map(ToolCallContent::text)
            }
            None => Err("slug is required".to_string()),
        },
        "sora_contact_sheet" => {
            let query = args.get("query").and_then(Value::as_str).unwrap_or("");
            let explicit_out = args.get("out_path").and_then(Value::as_str);
            search_with_optional_sheet(args, worktree, query, explicit_out, true)
        }
        "sora_verify_design" => {
            let reference_json = args
                .get("reference_json")
                .and_then(Value::as_str)
                .ok_or_else(|| "reference_json is required".to_string());
            let candidate_input = args
                .get("candidate_pen")
                .or_else(|| args.get("candidate_json"))
                .ok_or_else(|| "candidate_pen or candidate_json is required".to_string());
            match (reference_json, candidate_input) {
                (Ok(ref_json), Ok(cand)) => {
                    let mode = args.get("mode").and_then(Value::as_str).unwrap_or("clone");
                    verify_design_specs(ref_json, cand, mode)
                        .and_then(|v| serde_json::to_string_pretty(&v).map_err(|e| e.to_string()))
                        .map(ToolCallContent::text)
                }
                (Err(e), _) | (_, Err(e)) => Err(e),
            }
        }
        unknown => return Err(format!("unknown tool \"{unknown}\"")),
    };
    Ok(result)
}

/// Processes one JSON-RPC 2.0 line for the Sora Lab MCP server.
pub async fn handle_rpc_line(line: &str, worktree: &Path) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let req: Value = match serde_json::from_str(trimmed) {
        Ok(v) => v,
        Err(_) => return Some(rpc_error(None, -32700, "Parse error")),
    };
    let id = req.get("id").cloned();
    let Some(method) = req.get("method").and_then(Value::as_str) else {
        return id.map(|i| rpc_error(Some(i), -32600, "Invalid Request"));
    };

    if method == "notifications/initialized" || id.is_none() {
        return None;
    }

    let response = match method {
        "initialize" => rpc_result(
            id,
            json!({
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "nomi-sora-lab",
                    "version": "0.1.0"
                }
            }),
        ),
        "ping" => rpc_result(id, json!({})),
        "tools/list" => rpc_result(id, json!({ "tools": tool_definitions() })),
        "tools/call" => {
            let params = req.get("params").unwrap_or(&Value::Null);
            let Some(name) = params.get("name").and_then(Value::as_str) else {
                return Some(rpc_error(id, -32602, "params.name is required"));
            };
            let arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            match call_tool(name, &arguments, worktree).await {
                Ok(Ok(call_content)) => {
                    let mut content = vec![json!({ "type": "text", "text": call_content.text })];
                    for img in call_content.images {
                        content.push(json!({
                            "type": "image",
                            "mimeType": img.mime_type,
                            "data": img.data,
                        }));
                    }
                    rpc_result(
                        id,
                        json!({
                            "content": content,
                            "isError": false
                        }),
                    )
                }
                Ok(Err(msg)) => rpc_result(
                    id,
                    json!({
                        "content": [{ "type": "text", "text": msg }],
                        "isError": true
                    }),
                ),
                Err(unknown) => rpc_error(id, -32602, unknown),
            }
        }
        other => rpc_error(id, -32601, format!("Method not found: {other}")),
    };
    Some(response)
}

/// Serves JSON-RPC 2.0 MCP requests from `reader` and writes responses to `writer`.
pub async fn serve_io<R, W>(reader: R, mut writer: W, worktree: PathBuf)
where
    R: AsyncBufRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let mut lines = reader.lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(reply) = handle_rpc_line(&line, &worktree).await {
            if writer.write_all(reply.as_bytes()).await.is_err() {
                break;
            }
            if writer.write_all(b"\n").await.is_err() {
                break;
            }
            if writer.flush().await.is_err() {
                break;
            }
        }
    }
}

/// Serves JSON-RPC 2.0 MCP requests over stdin/stdout.
pub async fn serve_stdio(worktree: PathBuf) {
    serve_io(
        BufReader::new(tokio::io::stdin()),
        tokio::io::stdout(),
        worktree,
    )
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use tempfile::tempdir;

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .unwrap()
    }

    fn sample_pen() -> &'static str {
        r##"{
            "variables": { "bg": { "value": "#FAF7F2" }, "ink": { "value": "#1C1917" } },
            "children": [
                {
                    "id": "home",
                    "type": "frame",
                    "name": "Home",
                    "width": 390,
                    "height": 844,
                    "fill": "$bg",
                    "children": [
                        { "id": "headline", "type": "text", "content": "Kopi Pagi", "fontSize": 24, "fill": "$ink" }
                    ]
                }
            ]
        }"##
    }

    #[tokio::test]
    async fn handles_initialize_notifications_ping_and_tools_list() {
        let root = workspace_root();

        assert!(handle_rpc_line("   ", &root).await.is_none());

        let init_req = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}).to_string();
        let init_resp: Value = serde_json::from_str(&handle_rpc_line(&init_req, &root).await.unwrap()).unwrap();
        assert_eq!(init_resp["id"], 1);
        assert_eq!(init_resp["result"]["protocolVersion"], "2024-11-05");
        assert_eq!(init_resp["result"]["serverInfo"]["name"], "nomi-sora-lab");
        assert!(init_resp["result"]["capabilities"]["tools"].is_object());

        let notif = json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string();
        assert!(handle_rpc_line(&notif, &root).await.is_none());

        let ping_req = json!({"jsonrpc":"2.0","id":2,"method":"ping"}).to_string();
        let ping_resp: Value = serde_json::from_str(&handle_rpc_line(&ping_req, &root).await.unwrap()).unwrap();
        assert_eq!(ping_resp["result"], json!({}));

        let list_req = json!({"jsonrpc":"2.0","id":3,"method":"tools/list"}).to_string();
        let list_resp: Value = serde_json::from_str(&handle_rpc_line(&list_req, &root).await.unwrap()).unwrap();
        let tools = list_resp["result"]["tools"].as_array().unwrap();
        let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
        for expected in [
            "sora_get_prompt",
            "sora_read_skill",
            "sora_browse_reference",
            "sora_validate_directions",
            "sora_render_pen",
            "sora_patch_pen",
            "sora_check_adherence",
            "sora_validate_media",
            "sora_search_references",
            "sora_verify_design",
        ] {
            assert!(names.contains(&expected), "missing tool {expected} in {names:?}");
        }
    }

    #[tokio::test]
    async fn handles_tool_calls_and_errors() {
        let root = workspace_root();
        let out_dir = tempdir().unwrap();

        let prompt_call = json!({
            "jsonrpc": "2.0",
            "id": 10,
            "method": "tools/call",
            "params": { "name": "sora_get_prompt", "arguments": { "stage": "core" } }
        })
        .to_string();
        let prompt_resp: Value = serde_json::from_str(&handle_rpc_line(&prompt_call, &root).await.unwrap()).unwrap();
        assert_eq!(prompt_resp["result"]["isError"], false);
        assert!(prompt_resp["result"]["content"][0]["text"].as_str().unwrap().contains("Sora"));

        let skill_call = json!({
            "jsonrpc": "2.0",
            "id": 11,
            "method": "tools/call",
            "params": { "name": "sora_read_skill", "arguments": { "topic": "sora-critique" } }
        })
        .to_string();
        let skill_resp: Value = serde_json::from_str(&handle_rpc_line(&skill_call, &root).await.unwrap()).unwrap();
        assert_eq!(skill_resp["result"]["isError"], false);
        assert!(!skill_resp["result"]["content"][0]["text"].as_str().unwrap().is_empty());

        let render_call = json!({
            "jsonrpc": "2.0",
            "id": 12,
            "method": "tools/call",
            "params": {
                "name": "sora_render_pen",
                "arguments": {
                    "files": [{"path": "canvas.pen", "content": sample_pen()}],
                    "out_dir": out_dir.path().to_str().unwrap(),
                    "offline": true
                }
            }
        })
        .to_string();
        let render_resp: Value = serde_json::from_str(&handle_rpc_line(&render_call, &root).await.unwrap()).unwrap();
        assert_eq!(render_resp["result"]["isError"], false, "render resp: {render_resp}");

        let patch_call = json!({
            "jsonrpc": "2.0",
            "id": 13,
            "method": "tools/call",
            "params": {
                "name": "sora_patch_pen",
                "arguments": {
                    "files": [{"path": "canvas.pen", "content": sample_pen()}],
                    "ops": [{"op": "update", "id": "headline", "props": {"content": "Kopi Senja"}}],
                    "out_dir": out_dir.path().to_str().unwrap(),
                    "offline": true
                }
            }
        })
        .to_string();
        let patch_resp: Value = serde_json::from_str(&handle_rpc_line(&patch_call, &root).await.unwrap()).unwrap();
        assert_eq!(patch_resp["result"]["isError"], false);

        let dir_call = json!({
            "jsonrpc": "2.0",
            "id": 14,
            "method": "tools/call",
            "params": {
                "name": "sora_validate_directions",
                "arguments": {
                    "directions": [
                        {
                            "id": "warm-paper",
                            "name": "Warm Paper",
                            "summary": "Sunlit roastery",
                            "rationale": "Fits coffee",
                            "trade_offs": ["Light surface"],
                            "palette": [{"name": "Paper", "hex": "#FAF7F2"}, {"name": "Ink", "hex": "#1C1917"}],
                            "typography": {"heading": "Fraunces", "body": "Plus Jakarta Sans"},
                            "layout": "Single column"
                        },
                        {
                            "id": "slate-counter",
                            "name": "Slate Counter",
                            "summary": "Dark espresso board",
                            "rationale": "Fast menu scan",
                            "trade_offs": ["Dark surface"],
                            "palette": [{"name": "Slate", "hex": "#111827"}, {"name": "Cream", "hex": "#F9FAFB"}],
                            "typography": {"heading": "Space Grotesk", "body": "Inter"},
                            "layout": "Two-column rail"
                        }
                    ]
                }
            }
        })
        .to_string();
        let dir_resp: Value = serde_json::from_str(&handle_rpc_line(&dir_call, &root).await.unwrap()).unwrap();
        assert_eq!(dir_resp["result"]["isError"], false);

        let media_call = json!({
            "jsonrpc": "2.0",
            "id": 15,
            "method": "tools/call",
            "params": {
                "name": "sora_validate_media",
                "arguments": {
                    "kind": "asset",
                    "files": [{"path": "canvas.pen", "content": sample_pen()}]
                }
            }
        })
        .to_string();
        let media_resp: Value = serde_json::from_str(&handle_rpc_line(&media_call, &root).await.unwrap()).unwrap();
        assert_eq!(media_resp["result"]["isError"], false);

        let browse_err = json!({
            "jsonrpc": "2.0",
            "id": 16,
            "method": "tools/call",
            "params": { "name": "sora_browse_reference", "arguments": { "url": "http://127.0.0.1:8080" } }
        })
        .to_string();
        let browse_resp: Value = serde_json::from_str(&handle_rpc_line(&browse_err, &root).await.unwrap()).unwrap();
        assert_eq!(browse_resp["result"]["isError"], true);

        let adh_ok = json!({
            "jsonrpc": "2.0",
            "id": 170,
            "method": "tools/call",
            "params": {
                "name": "sora_check_adherence",
                "arguments": {
                    "package": {
                        "spec": {
                            "design_system": {
                                "colors": [
                                    {"name": "Paper", "value": "#FAF7F2"},
                                    {"name": "Ink", "value": "#1C1917"},
                                    {"name": "Accent", "value": "#B45309"}
                                ],
                                "typography": [
                                    {"role": "Heading", "font": "Fraunces"},
                                    {"role": "Body", "font": "Plus Jakarta Sans"}
                                ]
                            },
                            "sitemap": [{"path": "index.html", "title": "Home", "purpose": "Landing"}],
                            "user_flows": [{"name": "Order", "steps": ["Open", "Order"]}],
                            "pages": [{"path": "index.html", "purpose": "Home", "sections": ["hero"]}],
                            "components": [{"id": "hero", "name": "Hero", "description": "Hero"}],
                            "responsive": ["Single column under 720px"],
                            "accessibility": ["Contrast >= 4.5:1"],
                            "decisions": [{"decision": "Warm Paper", "reason": "Selected"}]
                        },
                        "artifact_version": 1,
                        "direction_id": "warm-paper",
                        "studio_link": "/chat/s1/design?version=1",
                        "published_url": null,
                        "brief_version": null,
                        "brief": null,
                        "feedback": []
                    },
                    "sources": [{
                        "path": "src/app.css",
                        "content": ":root { --color-paper: #FAF7F2; --color-ink: #1C1917; --color-accent: #B45309; font-family: 'Fraunces', 'Plus Jakarta Sans', sans-serif; }"
                    }]
                }
            }
        })
        .to_string();
        let adh_ok_resp: Value = serde_json::from_str(&handle_rpc_line(&adh_ok, &root).await.unwrap()).unwrap();
        assert_eq!(adh_ok_resp["result"]["isError"], false);

        let adh_err = json!({
            "jsonrpc": "2.0",
            "id": 17,
            "method": "tools/call",
            "params": { "name": "sora_check_adherence", "arguments": { "sources": [] } }
        })
        .to_string();
        let adh_resp: Value = serde_json::from_str(&handle_rpc_line(&adh_err, &root).await.unwrap()).unwrap();
        assert_eq!(adh_resp["result"]["isError"], true);

        let missing_name = json!({
            "jsonrpc": "2.0",
            "id": 171,
            "method": "tools/call",
            "params": {}
        })
        .to_string();
        let missing_name_resp: Value = serde_json::from_str(&handle_rpc_line(&missing_name, &root).await.unwrap()).unwrap();
        assert_eq!(missing_name_resp["error"]["code"], -32602);

        let invalid_req = json!({"jsonrpc": "2.0", "id": 172}).to_string();
        let invalid_req_resp: Value = serde_json::from_str(&handle_rpc_line(&invalid_req, &root).await.unwrap()).unwrap();
        assert_eq!(invalid_req_resp["error"]["code"], -32600);

        let unknown_tool = json!({
            "jsonrpc": "2.0",
            "id": 18,
            "method": "tools/call",
            "params": { "name": "nonexistent_tool", "arguments": {} }
        })
        .to_string();
        let unknown_tool_resp: Value = serde_json::from_str(&handle_rpc_line(&unknown_tool, &root).await.unwrap()).unwrap();
        assert_eq!(unknown_tool_resp["error"]["code"], -32602);

        let bad_method = json!({"jsonrpc":"2.0","id":19,"method":"unknown/method"}).to_string();
        let bad_resp: Value = serde_json::from_str(&handle_rpc_line(&bad_method, &root).await.unwrap()).unwrap();
        assert_eq!(bad_resp["error"]["code"], -32601);

        let bad_json = handle_rpc_line("{broken", &root).await.unwrap();
        let bad_json_val: Value = serde_json::from_str(&bad_json).unwrap();
        assert_eq!(bad_json_val["error"]["code"], -32700);
    }

    #[tokio::test]
    async fn sora_render_pen_supports_reference_mode_and_schema() {
        let root = workspace_root();
        let out_dir = tempdir().unwrap();

        let list_req = json!({"jsonrpc":"2.0","id":20,"method":"tools/list"}).to_string();
        let list_resp: Value = serde_json::from_str(&handle_rpc_line(&list_req, &root).await.unwrap()).unwrap();
        let tools = list_resp["result"]["tools"].as_array().unwrap();
        let render_tool = tools.iter().find(|t| t["name"] == "sora_render_pen").unwrap();
        assert_eq!(
            render_tool["inputSchema"]["properties"]["reference_mode"]["type"],
            "boolean"
        );

        let brand_pen = r##"{
            "version": "1.0",
            "themes": { "theme": ["dark"] },
            "variables": { "bg": { "value": "#031323" }, "ink": { "value": "#FFFFFF" } },
            "children": [
                {
                    "type": "frame",
                    "id": "brand-hero",
                    "name": "Brand Hero",
                    "x": 0,
                    "y": 0,
                    "width": 390,
                    "height": 400,
                    "layout": "vertical",
                    "padding": 24,
                    "gap": 12,
                    "theme": { "theme": "dark" },
                    "fill": "$bg",
                    "children": [
                        { "type": "ellipse", "id": "dot-blue", "width": 16, "height": 16, "fill": "#4285F4" },
                        { "type": "ellipse", "id": "dot-gold", "width": 16, "height": 16, "fill": "#FBBC05" },
                        { "type": "text", "id": "hero-title", "content": "Brand Hero", "fontSize": 28, "fontWeight": 700, "fill": "$ink" }
                    ]
                }
            ]
        }"##;

        let default_call = json!({
            "jsonrpc": "2.0",
            "id": 21,
            "method": "tools/call",
            "params": {
                "name": "sora_render_pen",
                "arguments": {
                    "files": [{"path": "brand.pen", "content": brand_pen}],
                    "out_dir": out_dir.path().join("default").to_str().unwrap(),
                    "offline": true
                }
            }
        })
        .to_string();
        let default_resp: Value = serde_json::from_str(&handle_rpc_line(&default_call, &root).await.unwrap()).unwrap();
        assert_eq!(default_resp["result"]["isError"], false);
        let default_report: Value =
            serde_json::from_str(default_resp["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        let default_diags: Vec<&str> = default_report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(default_diags.iter().any(|d| d.contains("Taste (neon)")));
        assert!(default_diags.iter().any(|d| d.contains("Taste (surface neutrality)")));

        let ref_call = json!({
            "jsonrpc": "2.0",
            "id": 22,
            "method": "tools/call",
            "params": {
                "name": "sora_render_pen",
                "arguments": {
                    "files": [{"path": "brand.pen", "content": brand_pen}],
                    "out_dir": out_dir.path().join("ref").to_str().unwrap(),
                    "offline": true,
                    "reference_mode": true
                }
            }
        })
        .to_string();
        let ref_resp: Value = serde_json::from_str(&handle_rpc_line(&ref_call, &root).await.unwrap()).unwrap();
        assert_eq!(ref_resp["result"]["isError"], false);
        let ref_report: Value =
            serde_json::from_str(ref_resp["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        let ref_diags: Vec<&str> = ref_report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(
            !ref_diags.iter().any(|d| d.contains("Taste (neon)")),
            "reference_mode: true should suppress Taste (neon), got: {ref_diags:?}"
        );
        assert!(
            !ref_diags.iter().any(|d| d.contains("Taste (surface neutrality)")),
            "reference_mode: true should suppress Taste (surface neutrality), got: {ref_diags:?}"
        );
    }

    #[tokio::test]
    async fn serve_io_and_rpc_error_paths() {
        let root = workspace_root();
        let input = concat!(
            "\n",
            "{invalid json}\n",
            r#"{"jsonrpc":"2.0","id":1}"#,
            "\n",
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":2,"method":"initialize"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":3,"method":"unknown_method"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{}}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"unknown_tool"}}"#,
            "\n",
        );
        let mut output = Vec::new();
        serve_io(std::io::Cursor::new(input.as_bytes()), &mut output, root.clone()).await;
        let out_str = String::from_utf8(output).unwrap();
        let lines: Vec<Value> = out_str
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(lines.len(), 6);
        assert_eq!(lines[0]["error"]["code"], -32700);
        assert_eq!(lines[1]["error"]["code"], -32600);
        assert_eq!(lines[2]["id"], 2);
        assert_eq!(lines[3]["error"]["code"], -32601);
        assert_eq!(lines[4]["error"]["code"], -32602);
        assert_eq!(lines[5]["error"]["code"], -32602);

        for (tool, args) in [
            ("sora_read_skill", json!({})),
            ("sora_browse_reference", json!({})),
            ("sora_validate_directions", json!("not-an-object")),
            ("sora_render_pen", json!({})),
            ("sora_render_pen", json!({"files": [{}]})),
            ("sora_render_pen", json!({"files": [{"path": "a.pen"}]})),
            ("sora_patch_pen", json!({"files": [], "ops": "not-array"})),
            ("sora_patch_pen", json!({"ops": []})),
            ("sora_check_adherence", json!({})),
            ("sora_check_adherence", json!({"sources": [{}]})),
            ("sora_check_adherence", json!({"sources": [{"path": "a.ts"}]})),
            ("sora_check_adherence", json!({"sources": [{"path": "a.ts", "content": ""}]})),
            ("sora_validate_media", json!({"files": []})),
            ("sora_validate_media", json!({"kind": "asset"})),
            ("sora_search_references", json!({})),
            ("sora_verify_design", json!({})),
            ("sora_verify_design", json!({"reference_json": "{}"})),
        ] {
            let call = json!({
                "jsonrpc": "2.0",
                "id": 99,
                "method": "tools/call",
                "params": { "name": tool, "arguments": args }
            })
            .to_string();
            let resp: Value = serde_json::from_str(&handle_rpc_line(&call, &root).await.unwrap()).unwrap();
            assert_eq!(resp["result"]["isError"], true, "expected isError=true for {tool} with {args}");
        }
    }

    #[tokio::test]
    async fn handles_search_references_and_verify_design_tools() {
        let root = workspace_root();
        let tmp = tempdir().unwrap();

        let index_path = tmp.path().join("index.json");
        std::fs::write(
            &index_path,
            r#"[{"slug":"emerald-ledger","title":"Emerald Ledger","tier":"strong","vertical":"fintech"}]"#,
        )
        .unwrap();
        let sheet_out = tmp.path().join("sheet.png");

        let search_call = json!({
            "jsonrpc": "2.0",
            "id": 30,
            "method": "tools/call",
            "params": {
                "name": "sora_search_references",
                "arguments": {
                    "query": "emerald",
                    "index_path": index_path.to_str().unwrap(),
                    "tier": "strong",
                    "vertical": "fintech",
                    "limit": 5,
                    "contact_sheet_out": sheet_out.to_str().unwrap()
                }
            }
        })
        .to_string();
        let search_resp: Value = serde_json::from_str(&handle_rpc_line(&search_call, &root).await.unwrap()).unwrap();
        assert_eq!(search_resp["result"]["isError"], false, "search_resp: {search_resp}");
        assert!(sheet_out.is_file());

        let verify_call = json!({
            "jsonrpc": "2.0",
            "id": 31,
            "method": "tools/call",
            "params": {
                "name": "sora_verify_design",
                "arguments": {
                    "reference_json": r##"{"colours":{"palette":[{"hex":"#FAF8F5","role":"ground"}]},"typography":{"fonts":[{"family":"Inter"}],"scaleRatio":2.0}}"##,
                    "candidate_pen": sample_pen(),
                    "mode": "inspired_layout"
                }
            }
        })
        .to_string();
        let verify_resp: Value = serde_json::from_str(&handle_rpc_line(&verify_call, &root).await.unwrap()).unwrap();
        assert_eq!(verify_resp["result"]["isError"], false, "verify_resp: {verify_resp}");
    }

    #[tokio::test]
    async fn tools_list_includes_every_tool_with_annotations() {
        let root = workspace_root();
        let list_req = json!({"jsonrpc":"2.0","id":40,"method":"tools/list"}).to_string();
        let list_resp: Value = serde_json::from_str(&handle_rpc_line(&list_req, &root).await.unwrap()).unwrap();
        let tools = list_resp["result"]["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 14, "expected 14 tools, got {}", tools.len());

        for name in [
            "sora_get_prompt",
            "sora_read_skill",
            "sora_browse_reference",
            "sora_validate_directions",
            "sora_drawing_briefs",
            "sora_check_adherence",
            "sora_validate_media",
            "sora_search_references",
            "sora_get_reference_extract",
            "sora_contact_sheet",
            "sora_verify_design",
        ] {
            let tool = tools
                .iter()
                .find(|t| t["name"] == name)
                .unwrap_or_else(|| panic!("missing tool {name}"));
            assert_eq!(tool["annotations"]["readOnlyHint"], true, "{name} readOnlyHint");
            assert_eq!(tool["annotations"]["destructiveHint"], false, "{name} destructiveHint");
            assert_eq!(tool["annotations"]["idempotentHint"], true, "{name} idempotentHint");
        }
        for name in ["sora_render_pen", "sora_patch_pen", "sora_look_at_design"] {
            let tool = tools
                .iter()
                .find(|t| t["name"] == name)
                .unwrap_or_else(|| panic!("missing tool {name}"));
            assert_eq!(tool["annotations"]["readOnlyHint"], false, "{name} readOnlyHint");
            assert_eq!(tool["annotations"]["destructiveHint"], false, "{name} destructiveHint");
        }
    }

    #[tokio::test]
    async fn contact_sheet_tool_returns_inline_base64_png_block() {
        use base64::Engine as _;

        let root = workspace_root();
        let tmp = tempdir().unwrap();
        let index_path = tmp.path().join("index.json");
        std::fs::write(
            &index_path,
            r#"[{"slug":"emerald-ledger","title":"Emerald Ledger","tier":"strong","vertical":"fintech"}]"#,
        )
        .unwrap();

        let call = json!({
            "jsonrpc": "2.0",
            "id": 41,
            "method": "tools/call",
            "params": {
                "name": "sora_contact_sheet",
                "arguments": {
                    "query": "emerald",
                    "index_path": index_path.to_str().unwrap(),
                    "tier": "strong",
                    "vertical": "fintech",
                    "limit": 4
                }
            }
        })
        .to_string();
        let resp: Value = serde_json::from_str(&handle_rpc_line(&call, &root).await.unwrap()).unwrap();
        assert_eq!(resp["result"]["isError"], false, "resp: {resp}");
        let content = resp["result"]["content"].as_array().unwrap();
        assert_eq!(content.len(), 2, "expected text + image content blocks, got {content:?}");
        assert_eq!(content[0]["type"], "text");
        assert_eq!(content[1]["type"], "image");
        assert_eq!(content[1]["mimeType"], "image/png");
        let b64 = content[1]["data"].as_str().unwrap();
        let bytes = base64::engine::general_purpose::STANDARD.decode(b64).unwrap();
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "inline data must be a valid PNG");
    }

    fn two_directions_for_a_roastery() -> Value {
        json!({
            "screen_type": "landing",
            "shared_copy": {"brand": "Kopi Pagi", "headline": "Coffee roastery in Bandung"},
            "directions": [
                {
                    "id": "warm-paper", "name": "Warm Paper", "summary": "Sunlit roastery", "rationale": "Fits coffee", "trade_offs": ["Light surface"],
                    "palette": [{"name": "Paper", "hex": "#FAF7F2"}, {"name": "Ink", "hex": "#1C1917"}],
                    "typography": {"heading": "Fraunces", "body": "Plus Jakarta Sans"}, "layout": "Single column"
                },
                {
                    "id": "slate-counter", "name": "Slate Counter", "summary": "Dark espresso board", "rationale": "Fast menu scan", "trade_offs": ["Dark surface"],
                    "palette": [{"name": "Slate", "hex": "#111827"}, {"name": "Cream", "hex": "#F9FAFB"}],
                    "typography": {"heading": "Space Grotesk", "body": "Inter"}, "layout": "Two-column rail"
                }
            ]
        })
    }

    async fn call(name: &str, arguments: Value) -> Value {
        let line = json!({"jsonrpc": "2.0", "id": 60, "method": "tools/call", "params": {"name": name, "arguments": arguments}}).to_string();
        serde_json::from_str::<Value>(&handle_rpc_line(&line, &workspace_root()).await.unwrap()).unwrap()["result"].take()
    }

    #[tokio::test]
    async fn the_lab_draws_from_the_same_brief_as_the_live_product() {
        let answer = call("sora_drawing_briefs", two_directions_for_a_roastery()).await;
        assert_eq!(answer["isError"], false, "{answer}");
        let briefs: Value = serde_json::from_str(answer["content"][0]["text"].as_str().unwrap()).unwrap();
        let briefs = briefs.as_array().unwrap();
        assert_eq!(briefs.len(), 2);
        assert_ne!(briefs[0]["reference"], briefs[1]["reference"]);
        for brief in briefs {
            assert!(brief["reference"].is_string(), "{brief}");
            assert!(brief["system"].as_str().unwrap().contains("## Layout contract"));
            assert!(brief["prompt"].as_str().unwrap().contains("## Taste Card Reference"));
        }
    }

    #[tokio::test]
    async fn the_lab_looks_at_a_design_the_same_way_as_the_live_product() {
        let mut arguments = two_directions_for_a_roastery();
        arguments["direction_id"] = json!("warm-paper");
        arguments["files"] = json!([{"path": "canvas.pen", "content": sample_pen()}]);
        arguments["out_dir"] = json!(tempdir().unwrap().path());
        let answer = call("sora_look_at_design", arguments.clone()).await;
        assert_eq!(answer["isError"], false, "{answer}");
        let brief: Value = serde_json::from_str(answer["content"][0]["text"].as_str().unwrap()).unwrap();
        assert!(brief["system"].as_str().unwrap().contains(nomi_agent_design::directions_engine::LOOKING_TASK));
        assert!(brief["prompt"].as_str().unwrap().contains("Warm Paper"));
        assert_eq!(answer["content"][1]["mimeType"], "image/png");

        arguments["direction_id"] = json!("not-one-of-them");
        assert_eq!(call("sora_look_at_design", arguments).await["isError"], true);
    }

    #[tokio::test]
    async fn search_references_attaches_inline_png_when_requested() {
        use base64::Engine as _;

        let root = workspace_root();
        let tmp = tempdir().unwrap();
        let index_path = tmp.path().join("index.json");
        std::fs::write(
            &index_path,
            r#"[{"slug":"warm-roastery","title":"Warm Roastery","tier":"strong","vertical":"coffee"}]"#,
        )
        .unwrap();

        let plain_call = json!({
            "jsonrpc": "2.0",
            "id": 42,
            "method": "tools/call",
            "params": {
                "name": "sora_search_references",
                "arguments": {
                    "query": "roastery",
                    "index_path": index_path.to_str().unwrap()
                }
            }
        })
        .to_string();
        let plain_resp: Value = serde_json::from_str(&handle_rpc_line(&plain_call, &root).await.unwrap()).unwrap();
        assert_eq!(plain_resp["result"]["isError"], false);
        assert_eq!(plain_resp["result"]["content"].as_array().unwrap().len(), 1);

        let with_sheet_call = json!({
            "jsonrpc": "2.0",
            "id": 43,
            "method": "tools/call",
            "params": {
                "name": "sora_search_references",
                "arguments": {
                    "query": "roastery",
                    "index_path": index_path.to_str().unwrap(),
                    "include_contact_sheet": true
                }
            }
        })
        .to_string();
        let with_sheet_resp: Value = serde_json::from_str(&handle_rpc_line(&with_sheet_call, &root).await.unwrap()).unwrap();
        assert_eq!(with_sheet_resp["result"]["isError"], false, "resp: {with_sheet_resp}");
        let content = with_sheet_resp["result"]["content"].as_array().unwrap();
        assert_eq!(content.len(), 2, "expected text + image block");
        assert_eq!(content[1]["type"], "image");
        assert_eq!(content[1]["mimeType"], "image/png");
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(content[1]["data"].as_str().unwrap())
            .unwrap();
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));

        let out_path = tmp.path().join("explicit-sheet.png");
        let explicit_call = json!({
            "jsonrpc": "2.0",
            "id": 44,
            "method": "tools/call",
            "params": {
                "name": "sora_search_references",
                "arguments": {
                    "query": "roastery",
                    "index_path": index_path.to_str().unwrap(),
                    "contact_sheet_out": out_path.to_str().unwrap()
                }
            }
        })
        .to_string();
        let explicit_resp: Value = serde_json::from_str(&handle_rpc_line(&explicit_call, &root).await.unwrap()).unwrap();
        assert_eq!(explicit_resp["result"]["isError"], false);
        assert!(out_path.is_file());
        assert_eq!(explicit_resp["result"]["content"].as_array().unwrap().len(), 2);
        assert_eq!(explicit_resp["result"]["content"][1]["mimeType"], "image/png");
    }

    #[tokio::test]
    async fn default_index_path_falls_back_to_sora_lab_references() {
        let tmp_index = tempdir().unwrap();
        let refs_dir = tmp_index.path().join(".sora-lab/references");
        std::fs::create_dir_all(&refs_dir).unwrap();
        std::fs::write(
            refs_dir.join("index.json"),
            r#"[{"slug":"fallback-one","title":"Fallback One","tier":"strong"}]"#,
        )
        .unwrap();

        let call = json!({
            "jsonrpc": "2.0",
            "id": 45,
            "method": "tools/call",
            "params": {
                "name": "sora_search_references",
                "arguments": { "query": "fallback" }
            }
        })
        .to_string();
        let resp: Value = serde_json::from_str(&handle_rpc_line(&call, tmp_index.path()).await.unwrap()).unwrap();
        assert_eq!(resp["result"]["isError"], false, "resp: {resp}");
        let body: Value = serde_json::from_str(resp["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(body["matched_count"], 1);
        assert_eq!(body["results"][0]["slug"], "fallback-one");

        let tmp_alt = tempdir().unwrap();
        let refs_alt = tmp_alt.path().join(".sora-lab/references");
        std::fs::create_dir_all(&refs_alt).unwrap();
        std::fs::write(
            refs_alt.join("references-index.json"),
            r#"[{"slug":"fallback-two","title":"Fallback Two","tier":"good"}]"#,
        )
        .unwrap();
        let resp_alt: Value = serde_json::from_str(&handle_rpc_line(&call, tmp_alt.path()).await.unwrap()).unwrap();
        assert_eq!(resp_alt["result"]["isError"], false, "resp_alt: {resp_alt}");
        let body_alt: Value = serde_json::from_str(resp_alt["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(body_alt["matched_count"], 1);
        assert_eq!(body_alt["results"][0]["slug"], "fallback-two");
    }

    #[tokio::test]
    async fn get_reference_extract_and_search_v2_mcp_tools() {
        let tmp = tempdir().unwrap();
        let refs_dir = tmp.path().join(".sora-lab/references");
        let brand_dir = refs_dir.join("raycast-app");
        std::fs::create_dir_all(&brand_dir).unwrap();
        std::fs::write(
            refs_dir.join("index.json"),
            serde_json::to_string_pretty(&json!({
                "schema_version": 2,
                "references": [
                    {
                        "slug": "raycast-app",
                        "brand_name": "Raycast",
                        "title": "Raycast",
                        "mode": "dark",
                        "style_primary": "obsidian",
                        "keywords": ["cli", "launcher"],
                        "similar_slugs": ["neighbor-light", "neighbor-dark"],
                        "brand_system": { "huge": true }
                    },
                    {
                        "slug": "neighbor-dark",
                        "brand_name": "Warp Neighbor",
                        "title": "Warp Neighbor",
                        "mode": "dark",
                        "style_primary": "terminal"
                    },
                    {
                        "slug": "neighbor-light",
                        "brand_name": "Paper Light",
                        "title": "Paper Light",
                        "mode": "light",
                        "style_primary": "editorial"
                    }
                ]
            }))
            .unwrap(),
        )
        .unwrap();
        std::fs::write(
            brand_dir.join("brand-system.json"),
            serde_json::to_string_pretty(&json!({
                "schema_version": 2,
                "llm_enriched": true,
                "vision_model": "gemini-2.5-pro",
                "profile": { "brand_name": "Raycast" },
                "colours": { "baseline": { "ground": "#07080A" } },
                "typography": { "fonts": [{ "family": "Geist Mono", "role": "mono" }] },
                "motion": { "easing": "ease-out" }
            }))
            .unwrap(),
        )
        .unwrap();
        std::fs::write(brand_dir.join("taste-card.md"), "# Raycast\n\nFast command launcher.\n").unwrap();

        let search_call = json!({
            "jsonrpc": "2.0",
            "id": 50,
            "method": "tools/call",
            "params": {
                "name": "sora_search_references",
                "arguments": {
                    "query": "launcher",
                    "mode": "dark",
                    "include_discovery": true,
                    "include_contact_sheet": true
                }
            }
        })
        .to_string();
        let search_resp: Value = serde_json::from_str(&handle_rpc_line(&search_call, tmp.path()).await.unwrap()).unwrap();
        assert_eq!(search_resp["result"]["isError"], false, "search_resp: {search_resp}");
        let content = search_resp["result"]["content"].as_array().unwrap();
        assert_eq!(content.len(), 2);
        assert_eq!(content[1]["mimeType"], "image/png");
        let search_body: Value = serde_json::from_str(content[0]["text"].as_str().unwrap()).unwrap();
        let items = search_body["results"].as_array().unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["slug"], "raycast-app");
        assert!(items[0].get("brand_system").is_none());
        assert_eq!(items[1]["slug"], "neighbor-dark");
        assert_eq!(items[1]["match_tier"], "discovery");

        let extract_call = json!({
            "jsonrpc": "2.0",
            "id": 51,
            "method": "tools/call",
            "params": {
                "name": "sora_get_reference_extract",
                "arguments": {
                    "slug": "raycast-app",
                    "modules": ["colors", "typography", "profile"],
                    "include_taste_card": true
                }
            }
        })
        .to_string();
        let extract_resp: Value = serde_json::from_str(&handle_rpc_line(&extract_call, tmp.path()).await.unwrap()).unwrap();
        assert_eq!(extract_resp["result"]["isError"], false, "extract_resp: {extract_resp}");
        let extract_body: Value = serde_json::from_str(extract_resp["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(extract_body["slug"], "raycast-app");
        assert_eq!(extract_body["profile"]["brand_name"], "Raycast");
        assert_eq!(extract_body["typography"]["fonts"][0]["family"], "Geist Mono");
        assert!(extract_body.get("colours").is_some());
        assert!(extract_body.get("motion").is_none());
        assert!(extract_body["taste_card"].as_str().unwrap().contains("Fast command launcher"));

        let bad_extract = json!({
            "jsonrpc": "2.0",
            "id": 52,
            "method": "tools/call",
            "params": {
                "name": "sora_get_reference_extract",
                "arguments": { "slug": "../secret" }
            }
        })
        .to_string();
        let bad_resp: Value = serde_json::from_str(&handle_rpc_line(&bad_extract, tmp.path()).await.unwrap()).unwrap();
        assert_eq!(bad_resp["result"]["isError"], true);
    }
}
