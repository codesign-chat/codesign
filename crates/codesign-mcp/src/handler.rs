use codesign_engine::{DesignEngine, DesignSystemSwapStrategy, PatchError, SwappedDesignSystemSpec};
use codesign_ir::{InteractionState, PatchRequest, ThemeMode};
use codesign_linter::LintSeverity;
use codesign_renderer::{render_filmstrip, render_snapshot};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Deserialize)]
pub struct JsonRpcRequest {
    #[allow(dead_code)]
    pub jsonrpc: Option<String>,
    pub id: Option<Value>,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: &'static str,
    pub id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

#[derive(Debug, Clone, Serialize)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpCallOutcome {
    pub response: JsonRpcResponse,
    pub mutated_revision: Option<u64>,
}

pub fn mcp_tool_definitions() -> Value {
    json!({
        "tools": [
            {
                "name": "get_design_system",
                "description": "Two-tier Design System loader. Returns compact token keys and core pack (15) component summaries (<700 tokens) by default; pass packs (e.g. [\"core\", \"dashboard\"]) or componentNames to expand full props/slots schemas and examples.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "tokenCategories": { "type": "array", "items": { "type": "string" } },
                        "componentNames": { "type": "array", "items": { "type": "string" } },
                        "packs": { "type": "array", "items": { "type": "string" } }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "search_components",
                "description": "Searches registered ComponentPlugins across core and domain packs by keyword, tag, or usage intent (supports English and Chinese queries).",
                "inputSchema": {
                    "type": "object",
                    "required": ["query"],
                    "properties": {
                        "query": { "type": "string" },
                        "pack": { "type": "string" },
                        "limit": { "type": "integer", "minimum": 1, "maximum": 8, "default": 5 }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "inspect_tree",
                "description": "Inspects the Semantic Design IR tree and Taffy-measured ComputedBox geometry.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "nodeId": { "type": "string" },
                        "depth": { "type": "integer", "minimum": 0, "default": 2 },
                        "includeComputedBox": { "type": "boolean", "default": true }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "apply_patch",
                "description": "Atomically validates and applies 1..=20 PatchOps via Clone-on-Write with optimistic baseRevision locking, lockedByHuman protection, Taffy layout, and inline lintSummary.",
                "inputSchema": {
                    "type": "object",
                    "required": ["baseRevision", "summary", "ops"],
                    "properties": {
                        "baseRevision": { "type": "integer" },
                        "summary": { "type": "string" },
                        "dryRun": { "type": "boolean", "default": false },
                        "ops": { "type": "array", "minItems": 1, "maxItems": 20 },
                        "approvedLockedNodeIds": { "type": "array", "items": { "type": "string" } },
                        "autoRelock": { "type": "boolean", "default": true }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "validate_design",
                "description": "Runs deterministic geometry, WCAG AA contrast, boolean, shadow, and motion Linter rules and emits suggestedPatch fixes.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "nodeId": { "type": "string" },
                        "rules": { "type": "array", "items": { "type": "string" } },
                        "minSeverity": { "type": "string", "enum": ["info", "warn", "error"], "default": "warn" }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "render_snapshot",
                "description": "Renders a lossless PNG snapshot (with >1600px 1440/120px slicing) and optional Set-of-Mark #1/#2 issue boxes or S1..S18 landmarks.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "nodeId": { "type": "string" },
                        "annotateIssues": { "type": "boolean", "default": false },
                        "annotateLandmarks": { "type": "boolean", "default": false }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "render_filmstrip",
                "description": "Evaluates evaluateAt(IR, state, t) across timestamps and stitches a horizontal filmstrip PNG for VLM motion review.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "nodeId": { "type": "string" },
                        "timestamps": { "type": "array", "items": { "type": "number" } },
                        "state": { "type": "string", "enum": ["default", "hover", "press", "focus", "active"] },
                        "reducedMotion": { "type": "boolean", "default": false }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "ingest_design_system",
                "description": "Deterministically ingests an enterprise design system (Figma/W3C DTCG JSON, Tailwind v4 CSS variables, or React+TS components) and hot-swaps the active DesignSystemSpec.",
                "inputSchema": {
                    "type": "object",
                    "required": ["sourceKind", "sourcePath"],
                    "properties": {
                        "sourceKind": { "type": "string", "enum": ["figma_json", "tailwind_css", "react_repo"] },
                        "sourcePath": { "type": "string" },
                        "mergeStrategy": { "type": "string", "enum": ["replace", "merge"], "default": "replace" }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "extract_style_from_reference",
                "description": "Extracts a 6-dimension StyleFingerprint from a reference image, synthesizes WCAG-AA compliant OKLCH tokens, and hot-swaps the active DesignSystemSpec.",
                "inputSchema": {
                    "type": "object",
                    "required": ["imagePath"],
                    "properties": {
                        "imagePath": { "type": "string" },
                        "preserveBrandHex": { "type": "string" },
                        "themeOverride": { "type": "string", "enum": ["light", "dark"] }
                    },
                    "additionalProperties": false
                }
            }
        ]
    })
}

pub fn handle_mcp_request(
    engine: &mut DesignEngine,
    req: JsonRpcRequest,
) -> Option<McpCallOutcome> {
    if req.method == "notifications/initialized" || req.id.is_none() {
        return None;
    }
    let id = req.id.unwrap_or(Value::Null);

    let ok = |result: Value, mutated_revision: Option<u64>| -> McpCallOutcome {
        McpCallOutcome {
            response: JsonRpcResponse {
                jsonrpc: "2.0",
                id: id.clone(),
                result: Some(result),
                error: None,
            },
            mutated_revision,
        }
    };

    let err = |code: i32, msg: String| -> McpCallOutcome {
        McpCallOutcome {
            response: JsonRpcResponse {
                jsonrpc: "2.0",
                id: id.clone(),
                result: None,
                error: Some(JsonRpcError {
                    code,
                    message: msg,
                    data: None,
                }),
            },
            mutated_revision: None,
        }
    };

    match req.method.as_str() {
        "initialize" => Some(ok(
            json!({
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": "codesign-mcp", "version": "0.1.0" }
            }),
            None,
        )),
        "ping" => Some(ok(json!({}), None)),
        "tools/list" => Some(ok(mcp_tool_definitions(), None)),
        "tools/call" => {
            let Some(name) = req.params.get("name").and_then(|v| v.as_str()) else {
                return Some(err(-32602, "Missing tool name".to_string()));
            };
            let args = req
                .params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            Some(dispatch_tool(engine, id, name, args))
        }
        other => Some(err(-32601, format!("Method not found: {other}"))),
    }
}

fn tool_ok_text(id: Value, payload: Value, mutated_revision: Option<u64>) -> McpCallOutcome {
    let text = serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string());
    McpCallOutcome {
        response: JsonRpcResponse {
            jsonrpc: "2.0",
            id,
            result: Some(json!({
                "content": [{ "type": "text", "text": text }],
                "structuredContent": payload,
                "isError": false
            })),
            error: None,
        },
        mutated_revision,
    }
}

fn tool_err_text(id: Value, payload: Value) -> McpCallOutcome {
    let text = serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string());
    McpCallOutcome {
        response: JsonRpcResponse {
            jsonrpc: "2.0",
            id,
            result: Some(json!({
                "content": [{ "type": "text", "text": text }],
                "structuredContent": payload,
                "isError": true
            })),
            error: None,
        },
        mutated_revision: None,
    }
}

fn dispatch_tool(
    engine: &mut DesignEngine,
    id: Value,
    tool_name: &str,
    args: Value,
) -> McpCallOutcome {
    match tool_name {
        "get_design_system" => {
            let token_categories: Option<Vec<String>> = args
                .get("tokenCategories")
                .and_then(|v| serde_json::from_value(v.clone()).ok());
            let component_names: Option<Vec<String>> = args
                .get("componentNames")
                .and_then(|v| serde_json::from_value(v.clone()).ok());
            let packs: Option<Vec<String>> = args
                .get("packs")
                .and_then(|v| serde_json::from_value(v.clone()).ok());
            let ds = codesign_ir::get_design_system_with_packs(
                token_categories.as_deref(),
                component_names.as_deref(),
                packs.as_deref(),
            );
            tool_ok_text(id, serde_json::to_value(ds).unwrap_or_default(), None)
        }
        "search_components" => {
            let Some(query) = args.get("query").and_then(|v| v.as_str()) else {
                return tool_err_text(id, json!({ "error": "Missing query" }));
            };
            let pack = args
                .get("pack")
                .and_then(|v| v.as_str())
                .and_then(codesign_ir::ComponentPack::from_str_opt);
            let limit = args
                .get("limit")
                .and_then(|v| v.as_u64())
                .unwrap_or(5)
                .clamp(1, 8) as usize;
            let matches = codesign_ir::search_components(query, pack, limit);
            tool_ok_text(
                id,
                json!({
                    "ok": true,
                    "matches": matches
                }),
                None,
            )
        }
        "inspect_tree" => {
            let node_id = args.get("nodeId").and_then(|v| v.as_str());
            let depth = args.get("depth").and_then(|v| v.as_u64()).unwrap_or(2) as usize;
            let include_box = args
                .get("includeComputedBox")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let tree = engine.inspect_tree(node_id, depth, include_box);
            tool_ok_text(
                id,
                json!({
                    "revision": engine.document().revision,
                    "theme": engine.document().theme,
                    "tree": tree
                }),
                None,
            )
        }
        "apply_patch" => {
            let patch_req: PatchRequest = match serde_json::from_value(args) {
                Ok(p) => p,
                Err(e) => {
                    return tool_err_text(
                        id,
                        json!({
                            "errorType": "SchemaValidationError",
                            "message": e.to_string()
                        }),
                    );
                }
            };
            let dry = patch_req.dry_run;
            match engine.apply_patch(patch_req) {
                Ok(res) => {
                    let rev = if dry { None } else { Some(res.revision) };
                    tool_ok_text(id, serde_json::to_value(res).unwrap_or_default(), rev)
                }
                Err(PatchError::SemanticValidation(issues)) => tool_err_text(
                    id,
                    json!({
                        "errorType": "SemanticValidationError",
                        "issues": issues
                    }),
                ),
                Err(PatchError::LockedSubtree {
                    locked_node_ids,
                    attempted_ops,
                }) => tool_err_text(
                    id,
                    json!({
                        "errorType": "LockedSubtreeError",
                        "lockedNodeIds": locked_node_ids,
                        "attemptedOps": attempted_ops,
                        "message": "Target subtree has lockedByHuman=true; pass approvedLockedNodeIds to proceed"
                    }),
                ),
                Err(e) => tool_err_text(
                    id,
                    json!({
                        "errorType": "PatchError",
                        "message": e.to_string(),
                        "currentRevision": engine.document().revision
                    }),
                ),
            }
        }
        "validate_design" => {
            let node_id = args.get("nodeId").and_then(|v| v.as_str());
            let rules: Option<Vec<String>> = args
                .get("rules")
                .and_then(|v| serde_json::from_value(v.clone()).ok());
            let min_sev = match args.get("minSeverity").and_then(|v| v.as_str()) {
                Some("info") => LintSeverity::Info,
                Some("error") => LintSeverity::Error,
                _ => LintSeverity::Warn,
            };
            let report = engine.validate(node_id, rules.as_deref(), min_sev);
            tool_ok_text(id, serde_json::to_value(report).unwrap_or_default(), None)
        }
        "render_snapshot" => {
            let node_id = args.get("nodeId").and_then(|v| v.as_str());
            let annotate_issues = args
                .get("annotateIssues")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let annotate_landmarks = args
                .get("annotateLandmarks")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let frame = engine.evaluate_motion(InteractionState::Default, 1.0, false);
            match render_snapshot(
                engine.document(),
                engine.layout(),
                engine.lint(),
                &frame,
                node_id,
                annotate_issues,
                annotate_landmarks,
            ) {
                Ok(snap) => {
                    let meta = json!({
                        "width": snap.width,
                        "height": snap.height,
                        "sliceCount": snap.slices.len(),
                        "annotations": snap.annotations,
                        "slices": snap.slices.iter().map(|s| json!({
                            "index": s.index,
                            "offsetY": s.offset_y,
                            "width": s.width,
                            "height": s.height,
                        })).collect::<Vec<_>>()
                    });
                    let mut content = vec![
                        json!({ "type": "image", "data": snap.png_base64, "mimeType": "image/png" }),
                        json!({ "type": "text", "text": serde_json::to_string_pretty(&meta).unwrap_or_default() }),
                    ];
                    if snap.slices.len() > 1 {
                        for sl in &snap.slices[1..] {
                            content.push(json!({ "type": "image", "data": sl.png_base64, "mimeType": "image/png" }));
                        }
                    }
                    McpCallOutcome {
                        response: JsonRpcResponse {
                            jsonrpc: "2.0",
                            id,
                            result: Some(json!({
                                "content": content,
                                "structuredContent": snap,
                                "isError": false
                            })),
                            error: None,
                        },
                        mutated_revision: None,
                    }
                }
                Err(e) => tool_err_text(id, json!({ "error": e })),
            }
        }
        "render_filmstrip" => {
            let node_id = args.get("nodeId").and_then(|v| v.as_str());
            let timestamps: Vec<f32> = args
                .get("timestamps")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_else(|| vec![0.0, 0.25, 0.5, 0.75, 1.0]);
            let state: InteractionState = args
                .get("state")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or(InteractionState::Default);
            let reduced = args
                .get("reducedMotion")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

            match render_filmstrip(
                engine.document(),
                engine.layout(),
                engine.lint(),
                node_id,
                &timestamps,
                state,
                reduced,
            ) {
                Ok(strip) => {
                    let meta = json!({
                        "width": strip.width,
                        "height": strip.height,
                        "frames": strip.frames
                    });
                    McpCallOutcome {
                        response: JsonRpcResponse {
                            jsonrpc: "2.0",
                            id,
                            result: Some(json!({
                                "content": [
                                    { "type": "image", "data": strip.png_base64, "mimeType": "image/png" },
                                    { "type": "text", "text": serde_json::to_string_pretty(&meta).unwrap_or_default() }
                                ],
                                "structuredContent": strip,
                                "isError": false
                            })),
                            error: None,
                        },
                        mutated_revision: None,
                    }
                }
                Err(e) => tool_err_text(id, json!({ "error": e })),
            }
        }
        "ingest_design_system" => {
            let Some(source_kind) = args.get("sourceKind").and_then(|v| v.as_str()) else {
                return tool_err_text(id, json!({ "error": "Missing sourceKind" }));
            };
            let Some(source_path) = args.get("sourcePath").and_then(|v| v.as_str()) else {
                return tool_err_text(id, json!({ "error": "Missing sourcePath" }));
            };
            let strategy = match args.get("mergeStrategy").and_then(|v| v.as_str()) {
                Some("merge") => DesignSystemSwapStrategy::MergeTokens,
                _ => DesignSystemSwapStrategy::Replace,
            };

            let payload = json!({
                "sourceKind": source_kind,
                "sourcePath": source_path
            });
            let output = match run_node_bridge("packages/ds-ingestor/dist/bundle/cli.cjs", &payload) {
                Ok(v) => v,
                Err(e) => return tool_err_text(id, json!({ "error": e })),
            };

            let Some(spec_val) = output.get("spec") else {
                return tool_err_text(id, json!({ "error": "Missing spec from ds-ingestor" }));
            };
            let report = output.get("report").cloned().unwrap_or_else(|| json!({}));
            let swapped = extract_swapped_spec(spec_val);
            let swap_res = engine.swap_design_system(swapped, strategy);

            tool_ok_text(
                id,
                json!({
                    "ok": true,
                    "designSystemId": swap_res.design_system_id,
                    "report": report,
                    "lintSummary": swap_res.lint_summary
                }),
                None,
            )
        }
        "extract_style_from_reference" => {
            let Some(image_path) = args.get("imagePath").and_then(|v| v.as_str()) else {
                return tool_err_text(id, json!({ "error": "Missing imagePath" }));
            };
            let preserve_brand_hex = args.get("preserveBrandHex").and_then(|v| v.as_str());
            let theme_override = args.get("themeOverride").and_then(|v| v.as_str());

            let mut payload = json!({ "imagePath": image_path });
            if let Some(hex) = preserve_brand_hex {
                payload["preserveBrandHex"] = json!(hex);
            }
            if let Some(t) = theme_override {
                payload["themeOverride"] = json!(t);
            }

            let output = match run_node_bridge("packages/style-extractor/dist/bundle/cli.cjs", &payload) {
                Ok(v) => v,
                Err(e) => return tool_err_text(id, json!({ "error": e })),
            };

            let fingerprint = output
                .get("fingerprint")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let contrast_adjustments = output
                .get("contrastAdjustments")
                .cloned()
                .unwrap_or_else(|| json!([]));
            let Some(spec_val) = output.get("designSystemSpec") else {
                return tool_err_text(
                    id,
                    json!({ "error": "Missing designSystemSpec from style-extractor" }),
                );
            };
            let swapped = extract_swapped_spec(spec_val);
            let swap_res = engine.swap_design_system(swapped, DesignSystemSwapStrategy::Replace);

            tool_ok_text(
                id,
                json!({
                    "ok": true,
                    "fingerprint": fingerprint,
                    "generatedThemeId": swap_res.design_system_id,
                    "contrastAdjustments": contrast_adjustments,
                    "lintSummary": swap_res.lint_summary
                }),
                None,
            )
        }
        other => tool_err_text(id, json!({ "error": format!("Unknown tool: {other}") })),
    }
}

fn resolve_workspace_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if let Some(root) = manifest_dir.parent().and_then(|p| p.parent()) {
        if root.join("packages").is_dir() {
            return root.to_path_buf();
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn run_node_bridge(rel_cli: &str, payload: &Value) -> Result<Value, String> {
    let root = resolve_workspace_root();
    let cli_path = root.join(rel_cli);
    if !cli_path.is_file() {
        return Err(format!(
            "CLI bridge not found at {} (run `npm ci && npm run build` in the package to regenerate it)",
            cli_path.display()
        ));
    }

    let mut child = Command::new("node")
        .arg(&cli_path)
        .current_dir(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn node {}: {e}", cli_path.display()))?;

    if let Some(mut stdin) = child.stdin.take() {
        let bytes = serde_json::to_vec(payload).map_err(|e| e.to_string())?;
        stdin
            .write_all(&bytes)
            .map_err(|e| format!("Failed writing stdin to node bridge: {e}"))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("Failed waiting for node bridge: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Node bridge failed ({}): {stderr}", output.status));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str::<Value>(&stdout)
        .map_err(|e| format!("Invalid JSON from node bridge: {e}; stdout={stdout}"))
}

fn extract_swapped_spec(spec_val: &Value) -> SwappedDesignSystemSpec {
    let id = spec_val
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("swapped-ds")
        .to_string();
    let name = spec_val
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("Swapped Design System")
        .to_string();
    let theme_str = spec_val
        .get("themeMode")
        .and_then(|v| v.as_str())
        .unwrap_or("light");
    let theme = if theme_str == "dark" {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };

    let mut token_overrides = BTreeMap::new();
    if let Some(colors) = spec_val.get("colors").and_then(|v| v.as_array()) {
        for pair in colors {
            let Some(key) = pair.get("key").and_then(|v| v.as_str()) else {
                continue;
            };
            let hex_opt = if theme == ThemeMode::Dark {
                pair.get("dark").and_then(|v| v.as_str())
            } else {
                pair.get("light").and_then(|v| v.as_str())
            };
            if let Some(hex) = hex_opt {
                token_overrides.insert(key.to_string(), hex.to_string());
            }
        }
    }

    SwappedDesignSystemSpec {
        id,
        name,
        theme: Some(theme),
        token_overrides,
    }
}
