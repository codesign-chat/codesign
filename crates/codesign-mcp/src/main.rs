use clap::Parser;
use codesign_engine::{build_starter_document, DesignEngine};
use codesign_ir::DesignDocument;
use codesign_mcp::{handle_mcp_request, JsonRpcRequest};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

#[derive(Parser, Debug)]
#[command(name = "codesign-mcp", about = "Codesign Transactional MCP Stdio Server")]
struct Args {
    /// Optional path to a DesignDocument JSON file to load and persist edits to
    #[arg(long)]
    doc: Option<PathBuf>,
}

fn main() {
    tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let args = Args::parse();
    let doc = if let Some(path) = &args.doc {
        if path.exists() {
            let raw = std::fs::read_to_string(path).expect("failed to read --doc file");
            serde_json::from_str::<DesignDocument>(&raw).expect("invalid DesignDocument JSON")
        } else {
            build_starter_document()
        }
    } else {
        build_starter_document()
    };

    let mut engine = DesignEngine::new(doc);
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: JsonRpcRequest = match serde_json::from_str(trimmed) {
            Ok(r) => r,
            Err(e) => {
                let err_resp = serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": null,
                    "error": { "code": -32700, "message": format!("Parse error: {e}") }
                });
                let _ = writeln!(stdout, "{err_resp}");
                let _ = stdout.flush();
                continue;
            }
        };

        if let Some(outcome) = handle_mcp_request(&mut engine, req) {
            if outcome.mutated_revision.is_some() {
                if let Some(path) = &args.doc {
                    if let Ok(json_str) = serde_json::to_string_pretty(engine.document()) {
                        let _ = std::fs::write(path, json_str);
                    }
                }
            }
            if let Ok(resp_str) = serde_json::to_string(&outcome.response) {
                let _ = writeln!(stdout, "{resp_str}");
                let _ = stdout.flush();
            }
        }
    }
}
