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
        assert_eq!(tools.len(), 6);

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
}
