pub mod handler;

pub use handler::*;

#[cfg(test)]
mod tests {
    use super::*;
    use codesign_engine::{build_starter_document, DesignEngine};
    use serde_json::json;

    #[test]
    fn test_mcp_initialize_list_and_all_6_tools() {
        let mut engine = DesignEngine::new(build_starter_document());

        // 1. initialize
        let init = handle_mcp_request(
            &mut engine,
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(1)),
                method: "initialize".into(),
                params: json!({}),
            },
        )
        .unwrap();
        assert_eq!(init.response.result.unwrap()["serverInfo"]["name"], "codesign-mcp");

        // 2. tools/list == 6 tools
        let list = handle_mcp_request(
            &mut engine,
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(2)),
                method: "tools/list".into(),
                params: json!({}),
            },
        )
        .unwrap();
        let tools = list.response.result.unwrap()["tools"].as_array().unwrap().clone();
        assert_eq!(tools.len(), 9);

        // 3. get_design_system
        let ds_call = handle_mcp_request(
            &mut engine,
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(3)),
                method: "tools/call".into(),
                params: json!({ "name": "get_design_system", "arguments": {} }),
            },
        )
        .unwrap();
        assert_eq!(ds_call.response.result.unwrap()["isError"], false);

        // 4. inspect_tree
        let tree_call = handle_mcp_request(
            &mut engine,
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(4)),
                method: "tools/call".into(),
                params: json!({ "name": "inspect_tree", "arguments": { "depth": 2 } }),
            },
        )
        .unwrap();
        assert_eq!(tree_call.response.result.unwrap()["isError"], false);

        // 5. apply_patch
        let patch_call = handle_mcp_request(
            &mut engine,
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(5)),
                method: "tools/call".into(),
                params: json!({
                    "name": "apply_patch",
                    "arguments": {
                        "baseRevision": 1,
                        "summary": "Switch to dark theme",
                        "ops": [{ "op": "updateTheme", "theme": "dark" }]
                    }
                }),
            },
        )
        .unwrap();
        assert_eq!(patch_call.mutated_revision, Some(2));

        // 6. validate_design
        let val_call = handle_mcp_request(
            &mut engine,
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(6)),
                method: "tools/call".into(),
                params: json!({ "name": "validate_design", "arguments": { "minSeverity": "error" } }),
            },
        )
        .unwrap();
        assert_eq!(
            val_call.response.result.unwrap()["structuredContent"]["errorCount"],
            0
        );

        // 7. render_snapshot
        let snap_call = handle_mcp_request(
            &mut engine,
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(7)),
                method: "tools/call".into(),
                params: json!({
                    "name": "render_snapshot",
                    "arguments": { "nodeId": "screen_mobile", "annotateLandmarks": true }
                }),
            },
        )
        .unwrap();
        assert_eq!(
            snap_call.response.result.unwrap()["content"][0]["mimeType"],
            "image/png"
        );

        // 8. render_filmstrip
        let strip_call = handle_mcp_request(
            &mut engine,
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(8)),
                method: "tools/call".into(),
                params: json!({
                    "name": "render_filmstrip",
                    "arguments": { "nodeId": "hero_check_rig", "timestamps": [0.0, 0.5, 1.0] }
                }),
            },
        )
        .unwrap();
        assert_eq!(
            strip_call.response.result.unwrap()["content"][0]["mimeType"],
            "image/png"
        );
    }

    #[test]
    fn test_e2e_style_extraction_swap_and_pricing_page_zero_lint_errors() {
        let mut engine = DesignEngine::new(build_starter_document());

        // 1. Extract style from reference (dark minimal rounded) & hot-swap
        let extract_call = handle_mcp_request(
            &mut engine,
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(10)),
                method: "tools/call".into(),
                params: json!({
                    "name": "extract_style_from_reference",
                    "arguments": {
                        "imagePath": "sec-01.png",
                        "themeOverride": "dark"
                    }
                }),
            },
        )
        .unwrap();
        let extract_res = extract_call.response.result.unwrap();
        assert_eq!(extract_res["isError"], false, "extract failed: {extract_res}");
        let sc = &extract_res["structuredContent"];
        assert_eq!(sc["ok"], true);
        assert!(!sc["generatedThemeId"].as_str().unwrap().is_empty());
        assert_eq!(engine.document().theme, codesign_ir::ThemeMode::Dark);

        // 2. Apply patch to generate a pricing section/page
        let rev = engine.document().revision;
        let patch_call = handle_mcp_request(
            &mut engine,
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(11)),
                method: "tools/call".into(),
                params: json!({
                    "name": "apply_patch",
                    "arguments": {
                        "baseRevision": rev,
                        "summary": "Generate pricing page section",
                        "ops": [
                            {
                                "op": "addNode",
                                "parentId": "main_col",
                                "node": {
                                    "id": "pricing_section",
                                    "name": "Pricing Section",
                                    "semanticRole": "section",
                                    "layout": {
                                        "mode": "flex",
                                        "direction": "column",
                                        "gapToken": "$space.4",
                                        "padding": {
                                            "top": "$space.4",
                                            "right": "$space.4",
                                            "bottom": "$space.4",
                                            "left": "$space.4"
                                        },
                                        "width": { "mode": "fill" },
                                        "height": { "mode": "hug" }
                                    },
                                    "surface": {
                                        "backgroundToken": "$color.bg.canvas"
                                    },
                                    "kind": { "type": "container", "children": [] }
                                }
                            },
                            {
                                "op": "addNode",
                                "parentId": "pricing_section",
                                "node": {
                                    "id": "pricing_card_pro",
                                    "name": "Pro Pricing Card",
                                    "semanticRole": "card",
                                    "layout": {
                                        "mode": "flex",
                                        "direction": "column",
                                        "gapToken": "$space.3",
                                        "padding": {
                                            "top": "$space.4",
                                            "right": "$space.4",
                                            "bottom": "$space.4",
                                            "left": "$space.4"
                                        },
                                        "width": { "mode": "fill" },
                                        "height": { "mode": "hug" }
                                    },
                                    "surface": {
                                        "backgroundToken": "$color.surface.card",
                                        "borderToken": "$color.border.default",
                                        "borderWidth": 1.0,
                                        "radiusToken": "$radius.lg"
                                    },
                                    "kind": {
                                        "type": "componentInstance",
                                        "component": "Card",
                                        "variant": "elevated",
                                        "props": {},
                                        "slots": {}
                                    }
                                }
                            },
                            {
                                "op": "addNode",
                                "parentId": "pricing_card_pro",
                                "slot": "body",
                                "node": {
                                    "id": "pricing_pro_badge",
                                    "name": "Pro Badge",
                                    "semanticRole": "badge",
                                    "layout": {
                                        "width": { "mode": "hug" },
                                        "height": { "mode": "hug" }
                                    },
                                    "surface": {},
                                    "kind": {
                                        "type": "componentInstance",
                                        "component": "Badge",
                                        "variant": "info",
                                        "props": { "label": "Most Popular" },
                                        "slots": {}
                                    }
                                }
                            },
                            {
                                "op": "addNode",
                                "parentId": "pricing_card_pro",
                                "slot": "body",
                                "node": {
                                    "id": "pricing_pro_price",
                                    "name": "Pro Price",
                                    "semanticRole": "h2",
                                    "layout": {
                                        "width": { "mode": "hug" },
                                        "height": { "mode": "hug" }
                                    },
                                    "surface": {},
                                    "kind": {
                                        "type": "text",
                                        "content": "$29 / month",
                                        "typographyToken": "$type.heading.md",
                                        "colorToken": "$color.text.primary"
                                    }
                                }
                            },
                            {
                                "op": "addNode",
                                "parentId": "pricing_card_pro",
                                "slot": "body",
                                "node": {
                                    "id": "pricing_pro_cta",
                                    "name": "Upgrade CTA",
                                    "semanticRole": "generic",
                                    "layout": {
                                        "width": { "mode": "hug" },
                                        "height": { "mode": "hug" }
                                    },
                                    "surface": {},
                                    "kind": {
                                        "type": "componentInstance",
                                        "component": "Button",
                                        "variant": "primary",
                                        "props": { "label": "Upgrade Now" },
                                        "slots": {}
                                    }
                                }
                            }
                        ]
                    }
                }),
            },
        )
        .unwrap();
        let patch_res = patch_call.response.result.unwrap();
        assert_eq!(patch_res["isError"], false, "apply_patch failed: {patch_res}");

        // 3. Validate design -> 0 errors across Zod, Taffy layout, and all 8 Linter rules
        let val_call = handle_mcp_request(
            &mut engine,
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(12)),
                method: "tools/call".into(),
                params: json!({
                    "name": "validate_design",
                    "arguments": { "minSeverity": "error" }
                }),
            },
        )
        .unwrap();
        let val_res = val_call.response.result.unwrap();
        assert_eq!(val_res["isError"], false);
        assert_eq!(
            val_res["structuredContent"]["errorCount"],
            0,
            "Expected 0 lint errors, got: {}",
            val_res["structuredContent"]
        );
    }

    #[test]
    fn test_e2e_ingest_design_system_and_rollback() {
        let mut engine = DesignEngine::new(build_starter_document());
        let ingest_call = handle_mcp_request(
            &mut engine,
            JsonRpcRequest {
                jsonrpc: Some("2.0".into()),
                id: Some(json!(20)),
                method: "tools/call".into(),
                params: json!({
                    "name": "ingest_design_system",
                    "arguments": {
                        "sourceKind": "figma_json",
                        "sourcePath": "packages/ds-ingestor/fixtures/figma-variables.json",
                        "mergeStrategy": "replace"
                    }
                }),
            },
        )
        .unwrap();
        let ingest_res = ingest_call.response.result.unwrap();
        assert_eq!(ingest_res["isError"], false, "ingest failed: {ingest_res}");
        assert_eq!(ingest_res["structuredContent"]["ok"], true);
        assert_ne!(engine.active_design_system_id(), "codesign-default");

        let rolled = engine.rollback_design_system().expect("snapshot should exist");
        assert_eq!(rolled.design_system_id, "codesign-default");
        assert_eq!(engine.active_design_system_id(), "codesign-default");
    }
}
