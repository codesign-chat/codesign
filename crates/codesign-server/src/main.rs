mod ai_planner;
mod css_extractor;

use ai_planner::{execute_ai_command, AiCommandRequest};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Json};
use axum::routing::{get, post};
use axum::Router;
use clap::Parser;
use codesign_bench::run_full_benchmark;
use codesign_engine::{auto_heal_engine, build_starter_document, DesignEngine, PatchError};
use codesign_exporter::{compile_lottie_json, compile_motion_react, compile_react_tailwind};
use codesign_ir::{get_design_system, InteractionState, PatchRequest};
use codesign_linter::LintSeverity;
use codesign_mcp::{handle_mcp_request, JsonRpcRequest};
use codesign_renderer::{render_filmstrip, render_snapshot};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use tokio::sync::broadcast;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[derive(Parser, Debug)]
#[command(name = "codesign-server", about = "Codesign HTTP + WS + Streamable MCP Server")]
struct Args {
    #[arg(long, default_value_t = 3001)]
    port: u16,
    #[arg(long)]
    static_dir: Option<PathBuf>,
}

struct AppState {
    engine: RwLock<DesignEngine>,
    ws_tx: broadcast::Sender<WsPayload>,
}

#[derive(Clone, Debug)]
enum WsPayload {
    Text(String),
    Binary(Vec<u8>),
}

fn broadcast_revision(state: &AppState, rev: u64, source: &str) {
    let msg = json!({
        "type": "engine_revision",
        "revision": rev,
        "source": source
    })
    .to_string();
    let _ = state.ws_tx.send(WsPayload::Text(msg));
}

fn document_bundle(engine: &DesignEngine) -> Value {
    json!({
        "document": engine.document(),
        "layout": engine.layout(),
        "lint": engine.lint(),
        "history": engine.history_entries(),
        "designSystem": get_design_system(None, None),
    })
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();

    let args = Args::parse();
    let (ws_tx, _) = broadcast::channel::<WsPayload>(256);
    let state = Arc::new(AppState {
        engine: RwLock::new(DesignEngine::new(build_starter_document())),
        ws_tx,
    });

    let mut app = Router::new()
        .route("/api/health", get(health_handler))
        .route("/api/document", get(get_document_handler))
        .route("/api/patch", post(apply_patch_handler))
        .route("/api/rollback", post(rollback_handler))
        .route("/api/auto-heal", post(auto_heal_handler))
        .route("/api/validate", post(validate_handler))
        .route(
            "/api/evaluate-motion",
            get(evaluate_motion_get_handler).post(evaluate_motion_handler),
        )
        .route(
            "/api/snapshot",
            get(snapshot_get_handler).post(snapshot_handler),
        )
        .route(
            "/api/filmstrip",
            get(filmstrip_get_handler).post(filmstrip_handler),
        )
        .route("/api/export", get(export_get_handler).post(export_handler))
        .route("/api/ai/command", post(ai_command_handler))
        .route(
            "/api/benchmarks/run",
            get(benchmark_handler).post(benchmark_handler),
        )
        .route("/mcp", post(mcp_http_handler))
        .route("/ws/collab", get(ws_collab_handler))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let assets_img_dir = PathBuf::from(
        "/home/antigravity/.gemini/jetski/brain/v1/default/jetski_remote_agents_3p_devbox/220da5d2-534f-4fdd-ba81-91aac8148e8f/scratch/aigocy_assets/assets/images",
    );
    if assets_img_dir.exists() {
        app = app.nest_service("/assets/images", ServeDir::new(&assets_img_dir));
    }

    if let Some(dir) = args.static_dir {
        if dir.exists() {
            let index = dir.join("index.html");
            let serve = ServeDir::new(&dir).fallback(ServeFile::new(index));
            app = app.fallback_service(serve);
        }
    }

    let v6_addr = format!("[::]:{}", args.port);
    let (listener, bound_addr) = match tokio::net::TcpListener::bind(&v6_addr).await {
        Ok(l) => (l, v6_addr),
        Err(_) => {
            let v4_addr = format!("0.0.0.0:{}", args.port);
            let l = tokio::net::TcpListener::bind(&v4_addr)
                .await
                .expect("failed to bind TCP listener");
            (l, v4_addr)
        }
    };
    tracing::info!("codesign-server listening on http://{bound_addr}");
    axum::serve(listener, app)
        .await
        .expect("server crashed");
}

async fn health_handler() -> Json<Value> {
    Json(json!({ "ok": true, "service": "codesign-server", "version": "0.1.0" }))
}

async fn get_document_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let eng = state.engine.read().expect("engine lock");
    Json(document_bundle(&eng))
}

async fn apply_patch_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<PatchRequest>,
) -> impl IntoResponse {
    let dry = req.dry_run;
    let mut eng = state.engine.write().expect("engine lock");
    match eng.apply_patch(req) {
        Ok(res) => {
            if !dry {
                broadcast_revision(&state, res.revision, "editor");
            }
            (
                StatusCode::OK,
                Json(json!({
                    "result": res,
                    "bundle": document_bundle(&eng),
                })),
            )
                .into_response()
        }
        Err(PatchError::LockedSubtree {
            locked_node_ids,
            attempted_ops,
        }) => (
            StatusCode::CONFLICT,
            Json(json!({
                "errorType": "LockedSubtree",
                "lockedNodeIds": locked_node_ids,
                "attemptedOps": attempted_ops,
                "message": "Target subtree has lockedByHuman=true"
            })),
        )
            .into_response(),
        Err(PatchError::SemanticValidation(issues)) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({
                "errorType": "SemanticValidation",
                "issues": issues
            })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "errorType": "PatchError",
                "message": e.to_string(),
                "currentRevision": eng.document().revision
            })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RollbackRequest {
    target_revision: u64,
}

async fn rollback_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RollbackRequest>,
) -> impl IntoResponse {
    let mut eng = state.engine.write().expect("engine lock");
    match eng.rollback_to(req.target_revision) {
        Ok(new_rev) => {
            broadcast_revision(&state, new_rev, "rollback");
            (
                StatusCode::OK,
                Json(json!({ "revision": new_rev, "bundle": document_bundle(&eng) })),
            )
                .into_response()
        }
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({ "error": e.to_string() }))).into_response(),
    }
}

async fn auto_heal_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let mut eng = state.engine.write().expect("engine lock");
    let report = auto_heal_engine(&mut eng, 3);
    broadcast_revision(&state, report.revision, "auto-heal");
    Json(json!({
        "report": report,
        "bundle": document_bundle(&eng)
    }))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct ValidateReq {
    node_id: Option<String>,
    rules: Option<Vec<String>>,
    min_severity: Option<String>,
}

async fn validate_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ValidateReq>,
) -> impl IntoResponse {
    let eng = state.engine.read().expect("engine lock");
    let sev = match req.min_severity.as_deref() {
        Some("error") => LintSeverity::Error,
        Some("warn") => LintSeverity::Warn,
        _ => LintSeverity::Info,
    };
    let report = eng.validate(req.node_id.as_deref(), req.rules.as_deref(), sev);
    Json(report)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EvaluateMotionReq {
    #[serde(default = "default_state")]
    state: InteractionState,
    #[serde(default = "default_one")]
    t: f32,
    #[serde(default)]
    reduced_motion: bool,
}

fn default_state() -> InteractionState {
    InteractionState::Default
}

fn default_one() -> f32 {
    1.0
}

async fn evaluate_motion_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<EvaluateMotionReq>,
) -> impl IntoResponse {
    evaluate_motion_inner(&state, req)
}

async fn evaluate_motion_get_handler(
    State(state): State<Arc<AppState>>,
    Query(req): Query<EvaluateMotionReq>,
) -> impl IntoResponse {
    evaluate_motion_inner(&state, req)
}

fn evaluate_motion_inner(state: &Arc<AppState>, req: EvaluateMotionReq) -> axum::response::Response {
    let eng = state.engine.read().expect("engine lock");
    let frame = eng.evaluate_motion(req.state, req.t, req.reduced_motion);
    Json(frame).into_response()
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct SnapshotReq {
    node_id: Option<String>,
    #[serde(default)]
    annotate_issues: bool,
    #[serde(default)]
    annotate_landmarks: bool,
}

async fn snapshot_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SnapshotReq>,
) -> impl IntoResponse {
    snapshot_inner(&state, req)
}

async fn snapshot_get_handler(
    State(state): State<Arc<AppState>>,
    Query(req): Query<SnapshotReq>,
) -> impl IntoResponse {
    snapshot_inner(&state, req)
}

fn snapshot_inner(state: &Arc<AppState>, req: SnapshotReq) -> axum::response::Response {
    let eng = state.engine.read().expect("engine lock");
    let frame = eng.evaluate_motion(InteractionState::Default, 1.0, false);
    match render_snapshot(
        eng.document(),
        eng.layout(),
        eng.lint(),
        &frame,
        req.node_id.as_deref(),
        req.annotate_issues,
        req.annotate_landmarks,
    ) {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e }))).into_response(),
    }
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct FilmstripReq {
    node_id: Option<String>,
    timestamps: Option<Vec<f32>>,
    state: Option<InteractionState>,
    #[serde(default)]
    reduced_motion: bool,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct FilmstripQuery {
    node_id: Option<String>,
    timestamps: Option<String>,
    state: Option<InteractionState>,
    #[serde(default)]
    reduced_motion: bool,
}

async fn filmstrip_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<FilmstripReq>,
) -> impl IntoResponse {
    filmstrip_inner(&state, req)
}

async fn filmstrip_get_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<FilmstripQuery>,
) -> impl IntoResponse {
    let timestamps = q.timestamps.and_then(|s| {
        let vals: Vec<f32> = s
            .split(',')
            .filter_map(|p| p.trim().parse::<f32>().ok())
            .collect();
        if vals.is_empty() {
            None
        } else {
            Some(vals)
        }
    });
    filmstrip_inner(
        &state,
        FilmstripReq {
            node_id: q.node_id,
            timestamps,
            state: q.state,
            reduced_motion: q.reduced_motion,
        },
    )
}

fn filmstrip_inner(state: &Arc<AppState>, req: FilmstripReq) -> axum::response::Response {
    let eng = state.engine.read().expect("engine lock");
    let ts = req
        .timestamps
        .unwrap_or_else(|| vec![0.0, 0.25, 0.5, 0.75, 1.0]);
    match render_filmstrip(
        eng.document(),
        eng.layout(),
        eng.lint(),
        req.node_id.as_deref(),
        &ts,
        req.state.unwrap_or(InteractionState::Default),
        req.reduced_motion,
    ) {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e }))).into_response(),
    }
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct ExportReq {
    target: Option<String>,
}

async fn export_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ExportReq>,
) -> impl IntoResponse {
    export_inner(&state, req)
}

async fn export_get_handler(
    State(state): State<Arc<AppState>>,
    Query(req): Query<ExportReq>,
) -> impl IntoResponse {
    export_inner(&state, req)
}

fn export_inner(state: &Arc<AppState>, req: ExportReq) -> axum::response::Response {
    let eng = state.engine.read().expect("engine lock");
    let target = req.target.as_deref().unwrap_or("all");
    let react = if target == "react" || target == "all" {
        compile_react_tailwind(eng.document(), eng.layout())
    } else {
        vec![]
    };
    let motion = if target == "motion" || target == "all" {
        compile_motion_react(eng.document())
    } else {
        vec![]
    };
    let lottie = if target == "lottie" || target == "all" {
        compile_lottie_json(eng.document(), eng.layout())
    } else {
        vec![]
    };
    Json(json!({
        "react": react,
        "motion": motion,
        "lottie": lottie
    }))
    .into_response()
}

async fn ai_command_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AiCommandRequest>,
) -> impl IntoResponse {
    let mut eng = state.engine.write().expect("engine lock");
    let resp = execute_ai_command(&mut eng, req);
    if resp.status == "applied" {
        broadcast_revision(&state, resp.revision, "ai-mcp-tx");
    }
    Json(json!({
        "ai": resp,
        "bundle": document_bundle(&eng)
    }))
}

async fn benchmark_handler() -> impl IntoResponse {
    match tokio::task::spawn_blocking(run_full_benchmark).await {
        Ok(report) => (StatusCode::OK, Json(report)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Benchmark join error: {e}") })),
        )
            .into_response(),
    }
}

async fn mcp_http_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<JsonRpcRequest>,
) -> impl IntoResponse {
    let mut eng = state.engine.write().expect("engine lock");
    match handle_mcp_request(&mut eng, req) {
        Some(outcome) => {
            if let Some(rev) = outcome.mutated_revision {
                broadcast_revision(&state, rev, "mcp");
            }
            (StatusCode::OK, Json(outcome.response)).into_response()
        }
        None => StatusCode::ACCEPTED.into_response(),
    }
}

async fn ws_collab_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws_socket(socket, state))
}

async fn handle_ws_socket(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.ws_tx.subscribe();

    let send_task = tokio::spawn(async move {
        while let Ok(payload) = rx.recv().await {
            let msg = match payload {
                WsPayload::Text(s) => Message::Text(s.into()),
                WsPayload::Binary(b) => Message::Binary(b.into()),
            };
            if sender.send(msg).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(msg)) = receiver.next().await {
        match msg {
            Message::Text(txt) => {
                let _ = state.ws_tx.send(WsPayload::Text(txt.to_string()));
            }
            Message::Binary(bin) => {
                let _ = state.ws_tx.send(WsPayload::Binary(bin.to_vec()));
            }
            Message::Close(_) => break,
            _ => {}
        }
    }

    send_task.abort();
}
