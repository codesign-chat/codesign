import React, { useState } from "react";
import { Lock, RotateCcw, Trash2, Unlock } from "lucide-react";
import {
  BooleanOp,
  DesignDocument,
  DesignNode,
  LintReport,
  RevisionEntry,
} from "../types/design";
import {
  COLOR_TOKENS,
  computeContrastRatio,
  effectiveBackgroundHex,
  RADIUS_LADDER,
  resolveColorHex,
  SHADOW_LADDER,
  SPACE_LADDER,
  TYPOGRAPHY_LADDER,
} from "../utils/tokens";

interface RightInspectorProps {
  doc: DesignDocument;
  selectedNode: DesignNode | null;
  lint: LintReport;
  history: RevisionEntry[];
  onPatchNode: (nodeId: string, patch: Partial<DesignNode>) => void;
  onToggleLock: (nodeId: string) => void;
  onDeleteNode: (nodeId: string) => void;
  onRollback: (rev: number) => void;
}

export const RightInspector: React.FC<RightInspectorProps> = ({
  doc,
  selectedNode,
  lint,
  history,
  onPatchNode,
  onToggleLock,
  onDeleteNode,
  onRollback,
}) => {
  const [tab, setTab] = useState<"inspect" | "diff">("inspect");

  const theme = doc.theme;
  const effBg = selectedNode
    ? effectiveBackgroundHex(doc.nodes, selectedNode.id, theme)
    : resolveColorHex("$color.bg.canvas", theme) ?? "#F8FAFC";

  const textFgHex =
    selectedNode?.kind.type === "text"
      ? resolveColorHex(selectedNode.kind.colorToken, theme)
      : undefined;
  const contrast = textFgHex ? computeContrastRatio(textFgHex, effBg) : null;
  const nodeIssues = selectedNode
    ? lint.issues.filter((i) => i.nodeId === selectedNode.id && i.severity !== "info")
    : [];

  return (
    <aside className="side-panel right">
      <div className="panel-tabs">
        <button
          id="right-tab-inspect"
          className={`panel-tab ${tab === "inspect" ? "active" : ""}`}
          onClick={() => setTab("inspect")}
        >
          Inspector
        </button>
        <button
          id="right-tab-diff"
          className={`panel-tab ${tab === "diff" ? "active" : ""}`}
          onClick={() => setTab("diff")}
        >
          AI Diff ({history.length})
        </button>
      </div>

      <div className="panel-scroll">
        {tab === "diff" ? (
          <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
            {[...history].reverse().map((h) => (
              <div
                key={h.revision}
                style={{
                  padding: 10,
                  borderRadius: 8,
                  border: "1px solid var(--ui-border)",
                  background: "var(--ui-panel-subtle)",
                  display: "flex",
                  flexDirection: "column",
                  gap: 5,
                }}
              >
                <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
                  <span style={{ fontFamily: "var(--ui-font-mono)", fontWeight: 700, fontSize: 11 }}>
                    r{h.revision}
                  </span>
                  <span style={{ fontSize: 11, color: h.lintSummary.errorCount > 0 ? "var(--ui-danger)" : "var(--ui-success)" }}>
                    {h.lintSummary.errorCount} err · {h.ops.length} ops
                  </span>
                </div>
                <div style={{ fontSize: 12, color: "var(--ui-text)" }}>{h.summary}</div>
                {h.revision !== doc.revision && (
                  <button
                    className="btn"
                    style={{ height: 24, fontSize: 11, alignSelf: "flex-start" }}
                    onClick={() => onRollback(h.revision)}
                  >
                    <RotateCcw size={11} /> Rollback to r{h.revision}
                  </button>
                )}
              </div>
            ))}
          </div>
        ) : !selectedNode ? (
          <div style={{ color: "var(--ui-text-muted)", padding: 12 }}>
            Select any node on the canvas or tree to inspect Semantic Tokens and WCAG contrast.
          </div>
        ) : (
          <div>
            {/* Node Identity & Lock */}
            <div className="insp-section">
              <div className="insp-title">
                <span>@{selectedNode.id}</span>
                <div style={{ display: "flex", gap: 4 }}>
                  <button
                    id="insp-lock-btn"
                    className="btn"
                    style={{
                      height: 24,
                      padding: "0 8px",
                      fontSize: 11,
                      color: selectedNode.lockedByHuman ? "var(--ui-warning)" : undefined,
                    }}
                    onClick={() => onToggleLock(selectedNode.id)}
                  >
                    {selectedNode.lockedByHuman ? <Lock size={11} /> : <Unlock size={11} />}
                    {selectedNode.lockedByHuman ? "Locked" : "Lock"}
                  </button>
                  {selectedNode.kind.type !== "screen" && (
                    <button
                      id="insp-delete-btn"
                      className="btn"
                      style={{ height: 24, padding: "0 6px", color: "var(--ui-danger)" }}
                      onClick={() => onDeleteNode(selectedNode.id)}
                      title="Delete Node"
                    >
                      <Trash2 size={11} />
                    </button>
                  )}
                </div>
              </div>
              <div style={{ fontSize: 13, fontWeight: 700 }}>{selectedNode.name}</div>
              <div style={{ fontSize: 11, color: "var(--ui-text-muted)", marginTop: 2 }}>
                Kind: {selectedNode.kind.type} · Role: {selectedNode.semanticRole}
              </div>
            </div>

            {nodeIssues.length > 0 && (
              <div className="insp-section">
                <div className="insp-title" style={{ color: "var(--ui-danger)" }}>
                  <span>Active Lint Alerts ({nodeIssues.length})</span>
                </div>
                {nodeIssues.map((iss) => (
                  <div
                    key={iss.id}
                    style={{
                      padding: 7,
                      borderRadius: 6,
                      background: "var(--ui-danger-soft)",
                      color: "var(--ui-danger)",
                      fontSize: 11,
                      marginBottom: 4,
                    }}
                  >
                    <strong>{iss.ruleId}</strong>: {iss.message}
                  </div>
                ))}
              </div>
            )}

            {/* Text Props & WCAG 2.1 Live Contrast Readout */}
            {selectedNode.kind.type === "text" && (
              <div className="insp-section">
                <div className="insp-title">
                  <span>Text & WCAG 2.1 Contrast</span>
                  {contrast !== null && (
                    <span
                      id="wcag-contrast-badge"
                      className="tabular-nums"
                      style={{
                        padding: "1px 6px",
                        borderRadius: 999,
                        background: contrast >= 4.5 ? "var(--ui-success-soft)" : "var(--ui-danger-soft)",
                        color: contrast >= 4.5 ? "var(--ui-success)" : "var(--ui-danger)",
                        fontSize: 10,
                      }}
                    >
                      {contrast.toFixed(1)}:1 {contrast >= 7 ? "AAA" : contrast >= 4.5 ? "AA" : "FAIL"}
                    </span>
                  )}
                </div>

                <textarea
                  className="field-input"
                  rows={3}
                  value={selectedNode.kind.content}
                  onChange={(e) => {
                    if (selectedNode.kind.type !== "text") return;
                    onPatchNode(selectedNode.id, {
                      kind: { ...selectedNode.kind, content: e.target.value },
                    });
                  }}
                />

                <div style={{ marginTop: 8, fontSize: 11, color: "var(--ui-text-muted)" }}>Typography Token</div>
                <div className="pill-grid" style={{ marginTop: 4 }}>
                  {TYPOGRAPHY_LADDER.map((t) => (
                    <button
                      key={t.key}
                      className={`token-pill ${
                        selectedNode.kind.type === "text" && selectedNode.kind.typographyToken === t.key
                          ? "active"
                          : ""
                      }`}
                      onClick={() => {
                        if (selectedNode.kind.type !== "text") return;
                        onPatchNode(selectedNode.id, {
                          kind: { ...selectedNode.kind, typographyToken: t.key },
                        });
                      }}
                    >
                      {t.key.replace("$type.", "")} ({t.size})
                    </button>
                  ))}
                </div>

                <div style={{ marginTop: 8, fontSize: 11, color: "var(--ui-text-muted)" }}>Text Color Token</div>
                <div className="swatch-grid" style={{ marginTop: 4 }}>
                  {COLOR_TOKENS.filter((c) => c.role === "text").map((c) => {
                    const hex = resolveColorHex(c.key, theme) ?? c.light;
                    return (
                      <button
                        key={c.key}
                        className={`swatch-btn ${
                          selectedNode.kind.type === "text" && selectedNode.kind.colorToken === c.key ? "active" : ""
                        }`}
                        style={{ background: hex }}
                        title={`${c.key} (${hex})`}
                        onClick={() => {
                          if (selectedNode.kind.type !== "text") return;
                          onPatchNode(selectedNode.id, {
                            kind: { ...selectedNode.kind, colorToken: c.key },
                          });
                        }}
                      />
                    );
                  })}
                </div>
              </div>
            )}

            {/* ComponentInstance Variant & Strict Props Form */}
            {selectedNode.kind.type === "componentInstance" && (
              <div className="insp-section">
                <div className="insp-title">
                  <span>Component: {selectedNode.kind.component}</span>
                </div>
                <div style={{ marginBottom: 8 }}>
                  <div style={{ fontSize: 11, color: "var(--ui-text-muted)", marginBottom: 4 }}>Variant</div>
                  <input
                    className="field-input"
                    value={selectedNode.kind.variant}
                    onChange={(e) => {
                      if (selectedNode.kind.type !== "componentInstance") return;
                      onPatchNode(selectedNode.id, {
                        kind: { ...selectedNode.kind, variant: e.target.value },
                      });
                    }}
                  />
                </div>
                {Object.entries(selectedNode.kind.props).map(([pk, pv]) => {
                  if (typeof pv !== "string" && typeof pv !== "boolean") return null;
                  return (
                    <div key={pk} style={{ marginBottom: 8 }}>
                      <div style={{ fontSize: 11, color: "var(--ui-text-muted)", marginBottom: 3 }}>{pk}</div>
                      {typeof pv === "boolean" ? (
                        <button
                          className="token-pill active"
                          onClick={() => {
                            if (selectedNode.kind.type !== "componentInstance") return;
                            onPatchNode(selectedNode.id, {
                              kind: {
                                ...selectedNode.kind,
                                props: { ...selectedNode.kind.props, [pk]: !pv },
                              },
                            });
                          }}
                        >
                          {String(pv)}
                        </button>
                      ) : (
                        <input
                          className="field-input"
                          value={pv}
                          onChange={(e) => {
                            if (selectedNode.kind.type !== "componentInstance") return;
                            onPatchNode(selectedNode.id, {
                              kind: {
                                ...selectedNode.kind,
                                props: { ...selectedNode.kind.props, [pk]: e.target.value },
                              },
                            });
                          }}
                        />
                      )}
                    </div>
                  );
                })}
              </div>
            )}

            {/* BooleanGroup Op Switcher */}
            {selectedNode.kind.type === "booleanGroup" && (
              <div className="insp-section">
                <div className="insp-title">
                  <span>Boolean Group Op</span>
                </div>
                <div className="pill-grid">
                  {(["union", "subtract", "intersect", "exclude"] as BooleanOp[]).map((op) => (
                    <button
                      key={op}
                      className={`token-pill ${
                        selectedNode.kind.type === "booleanGroup" && selectedNode.kind.op === op ? "active" : ""
                      }`}
                      onClick={() => {
                        if (selectedNode.kind.type !== "booleanGroup") return;
                        onPatchNode(selectedNode.id, {
                          kind: { ...selectedNode.kind, op },
                        });
                      }}
                    >
                      {op}
                    </button>
                  ))}
                </div>
              </div>
            )}

            {/* Spacing Token Ladder */}
            <div className="insp-section">
              <div className="insp-title">
                <span>Gap Token ($space.*)</span>
              </div>
              <div className="pill-grid">
                {SPACE_LADDER.slice(0, 8).map((sp) => (
                  <button
                    key={sp.key}
                    className={`token-pill ${selectedNode.layout.gapToken === sp.key ? "active" : ""}`}
                    onClick={() =>
                      onPatchNode(selectedNode.id, {
                        layout: { ...selectedNode.layout, gapToken: sp.key },
                      })
                    }
                  >
                    {sp.px}px
                  </button>
                ))}
              </div>
            </div>

            {/* Surface Color, Radius, Shadow Tokens */}
            <div>
              <div className="insp-title">
                <span>Surface Tokens</span>
              </div>
              <div className="swatch-grid" style={{ marginBottom: 10 }}>
                {COLOR_TOKENS.filter((c) => ["background", "surface", "brand"].includes(c.role)).map((c) => {
                  const hex = resolveColorHex(c.key, theme) ?? c.light;
                  return (
                    <button
                      key={c.key}
                      className={`swatch-btn ${selectedNode.surface.backgroundToken === c.key ? "active" : ""}`}
                      style={{ background: hex }}
                      title={`${c.key} (${hex})`}
                      onClick={() =>
                        onPatchNode(selectedNode.id, {
                          surface: { ...selectedNode.surface, backgroundToken: c.key },
                        })
                      }
                    />
                  );
                })}
              </div>

              <div className="pill-grid" style={{ marginBottom: 8 }}>
                {RADIUS_LADDER.map((r) => (
                  <button
                    key={r.key}
                    className={`token-pill ${selectedNode.surface.radiusToken === r.key ? "active" : ""}`}
                    onClick={() =>
                      onPatchNode(selectedNode.id, {
                        surface: { ...selectedNode.surface, radiusToken: r.key },
                      })
                    }
                  >
                    {r.key.replace("$radius.", "r:")}
                  </button>
                ))}
              </div>

              <div className="pill-grid">
                {SHADOW_LADDER.map((sh) => (
                  <button
                    key={sh}
                    className={`token-pill ${selectedNode.surface.shadowToken === sh ? "active" : ""}`}
                    onClick={() =>
                      onPatchNode(selectedNode.id, {
                        surface: { ...selectedNode.surface, shadowToken: sh },
                      })
                    }
                  >
                    {sh.replace("$shadow.", "sh:")}
                  </button>
                ))}
              </div>
            </div>
          </div>
        )}
      </div>
    </aside>
  );
};
