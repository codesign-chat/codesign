# Codesign — AI-Native Deterministic Design Engine & Workbench

**Codesign** is a constrained-generation, deterministic design engine and collaborative visual workbench built in **Rust** and **React.js (TypeScript + Yjs)**.

Instead of exposing imperative drawing APIs or unconstrained coordinates to LLMs, Codesign enforces **Semantic Design IR**, **Taffy + fontdue deterministic layout**, **15 built-in UI components**, **light/dark semantic tokens**, **atomic Clone-on-Write MCP transactions**, **dual-loop Linter + 5-dimension visual quality gates**, **3-layer declarative motion (`evaluateAt`)**, **non-destructive Boolean operations (`kurbo` + `i_overlay`)**, and **byte-reproducible exports** (`React + Tailwind v4`, `motion/react`, `Lottie JSON 5.7+`).

## Workspace Structure

```text
codesign/
├── crates/
│   ├── codesign-ir/        # Semantic Design IR, Light/Dark & Motion tokens, 15 UI components, 26 $icon.*, 5 $vector.* rigs, Levenshtein validCandidates
│   ├── codesign-geometry/  # kurbo 0.25px flatten + i_overlay integer booleans, hash cache, shadow PaintBounds formula, arc->cubic, trim & morph
│   ├── codesign-layout/    # Taffy 0.7.7 Flex/Grid solver + real fontdue text measurement (Latin + CJK), ComputedBox & overlay anchors
│   ├── codesign-linter/    # Single-pass DFS + Alpha-compositing WCAG AA + Sweep-and-Prune: 8 static + shadow/boolean + 5 motion rules + suggestedPatch
│   ├── codesign-engine/    # 6-step Clone-on-Write apply_patch, lockedByHuman interception/relock, evaluate_at(t), auto-heal, VLM 5-dim gate
│   ├── codesign-renderer/  # Headless SVG & resvg/tiny-skia PNG renderer, Set-of-Mark (#1/#2, S1..S18) 4-slot avoidance, >1600px 1440/120px slicing, filmstrip
│   ├── codesign-exporter/  # Deterministic compilers: React + Tailwind v4 (with desktop+mobile responsive diff), motion/react, Lottie JSON 5.7+
│   ├── codesign-mcp/       # JSON-RPC 2.0 MCP handler + Stdio server (`codesign-mcp`) with 6 transactional tools
│   ├── codesign-bench/     # 20-page x 3-run (60 runs) Pass^3 MVP gate benchmark runner
│   └── codesign-server/    # Axum 0.8 HTTP + WS (`/ws/collab`) + Streamable HTTP MCP (`/mcp`) + AI Command planner + static editor serving
└── apps/
    └── editor/             # React 19 + TypeScript + Vite 6 + Yjs 5-zone studio workbench (Vanilla CSS)
```

## Quick Start

### 1. Run All Rust Tests & 60-Run Benchmark Gate
```bash
cargo test --workspace
cargo run -p codesign-bench
```

### 2. Build Frontend & Launch Full-Stack Studio Server
```bash
cd apps/editor
npm install
npm run build

cd ../..
cargo run -p codesign-server -- --port 3001 --static-dir ./apps/editor/dist
```
Then open `http://localhost:3001`.

### 3. Run Standalone Stdio MCP Server
```bash
cargo run -p codesign-mcp
```
Supports `get_design_system`, `inspect_tree`, `apply_patch`, `validate_design`, `render_snapshot`, and `render_filmstrip` over Stdio or `POST http://localhost:3001/mcp`.
