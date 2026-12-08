import React, { useEffect, useState } from "react";
import { CheckCircle2, Play, X, XCircle } from "lucide-react";
import { BenchmarkReport, SnapshotResult } from "../types/design";
import { fetchSnapshot, runBenchmarks } from "../utils/api";

export const SnapshotPreviewModal: React.FC<{
  screenId?: string;
  onClose: () => void;
}> = ({ screenId, onClose }) => {
  const [annotateIssues, setAnnotateIssues] = useState(true);
  const [annotateLandmarks, setAnnotateLandmarks] = useState(true);
  const [snap, setSnap] = useState<SnapshotResult | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setLoading(true);
    setError(null);
    fetchSnapshot({ nodeId: screenId, annotateIssues, annotateLandmarks })
      .then((res) => setSnap(res))
      .catch((e) => setError(e instanceof Error ? e.message : String(e)))
      .finally(() => setLoading(false));
  }, [screenId, annotateIssues, annotateLandmarks]);

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="modal-card" onClick={(e) => e.stopPropagation()}>
        <div className="modal-head">
          <div style={{ display: "flex", alignItems: "center", gap: 14 }}>
            <strong>Headless Rust PNG Snapshot (resvg + tiny-skia)</strong>
            <label style={{ fontSize: 12, display: "inline-flex", alignItems: "center", gap: 4 }}>
              <input
                type="checkbox"
                checked={annotateIssues}
                onChange={(e) => setAnnotateIssues(e.target.checked)}
              />
              SoM Issues (#1/#2)
            </label>
            <label style={{ fontSize: 12, display: "inline-flex", alignItems: "center", gap: 4 }}>
              <input
                type="checkbox"
                checked={annotateLandmarks}
                onChange={(e) => setAnnotateLandmarks(e.target.checked)}
              />
              SoM Landmarks (S1..Sn)
            </label>
          </div>
          <button className="btn" onClick={onClose}>
            <X size={14} /> Close
          </button>
        </div>

        <div className="modal-body">
          {error ? (
            <div style={{ padding: 16, borderRadius: 8, background: "var(--ui-danger-soft)", color: "var(--ui-danger)", fontSize: 12 }}>
              Snapshot failed: {error}
            </div>
          ) : loading || !snap ? (
            <div style={{ padding: 24, color: "var(--ui-text-muted)" }}>Rasterizing PNG via resvg...</div>
          ) : (
            <div style={{ display: "flex", flexDirection: "column", gap: 14 }}>
              <div style={{ fontSize: 12, fontFamily: "var(--ui-font-mono)", color: "var(--ui-text-muted)" }}>
                {snap.width}×{snap.height}px · {snap.slices.length} slice(s) · {snap.annotations.length} SoM markers
              </div>
              <img
                id="snapshot-preview-img"
                src={`data:image/png;base64,${snap.pngBase64}`}
                alt="Snapshot PNG"
                style={{
                  maxWidth: "100%",
                  borderRadius: 8,
                  border: "1px solid var(--ui-border-strong)",
                }}
              />
              {snap.annotations.length > 0 && (
                <div>
                  <div className="insp-title">Set-of-Mark Annotations</div>
                  <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fill, minmax(240px, 1fr))", gap: 6 }}>
                    {snap.annotations.map((a) => (
                      <div
                        key={`${a.mode}-${a.markerId}`}
                        style={{
                          padding: 6,
                          borderRadius: 6,
                          border: "1px solid var(--ui-border)",
                          background: "var(--ui-panel-subtle)",
                          fontSize: 11,
                        }}
                      >
                        <strong>{a.markerId}</strong> · @{a.nodeId} ({a.slotUsed})
                        <div style={{ color: "var(--ui-text-muted)" }}>{a.label}</div>
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};

export const BenchmarkModal: React.FC<{ onClose: () => void }> = ({ onClose }) => {
  const [report, setReport] = useState<BenchmarkReport | null>(null);
  const [running, setRunning] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const run = () => {
    setRunning(true);
    setError(null);
    runBenchmarks()
      .then((r) => setReport(r))
      .catch((e) => setError(e instanceof Error ? e.message : String(e)))
      .finally(() => setRunning(false));
  };

  useEffect(() => {
    run();
  }, []);

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="modal-card" onClick={(e) => e.stopPropagation()}>
        <div className="modal-head">
          <strong>20-Page × 3-Run (60 Runs) Automated MVP Gate Benchmark</strong>
          <div style={{ display: "flex", gap: 8 }}>
            <button className="btn btn-primary" onClick={run} disabled={running}>
              <Play size={13} /> {running ? "Running 60 Runs..." : "Re-run Suite"}
            </button>
            <button className="btn" onClick={onClose}>
              <X size={14} /> Close
            </button>
          </div>
        </div>

        <div className="modal-body">
          {error ? (
            <div style={{ padding: 16, borderRadius: 8, background: "var(--ui-danger-soft)", color: "var(--ui-danger)", fontSize: 12 }}>
              Benchmark failed: {error}
            </div>
          ) : running || !report ? (
            <div style={{ padding: 24, color: "var(--ui-text-muted)" }}>
              Executing 20 canonical pages × 3 runs (60 runs) through Taffy, Linter auto-heal, and 5-Dim Gate...
            </div>
          ) : (
            <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
              <div
                style={{
                  display: "grid",
                  gridTemplateColumns: "repeat(auto-fit, minmax(170px, 1fr))",
                  gap: 10,
                }}
              >
                <GateMetricCard
                  label="Schema First-Pass"
                  value={`${(report.gates.schemaFirstPassRate * 100).toFixed(1)}%`}
                  gate=">= 95%"
                  ok={report.gates.schemaGatePassed}
                />
                <GateMetricCard
                  label="Linter 0-Err (Init / Final)"
                  value={`${(report.gates.initialLintZeroRate * 100).toFixed(0)}% / ${(report.gates.finalLintZeroRate * 100).toFixed(0)}%`}
                  gate=">= 75% / >= 95%"
                  ok={report.gates.initialLintGatePassed && report.gates.finalLintGatePassed}
                />
                <GateMetricCard
                  label="AST Coverage"
                  value={`${(report.gates.astCoverageRate * 100).toFixed(1)}%`}
                  gate=">= 95%"
                  ok={report.gates.astGatePassed}
                />
                <GateMetricCard
                  label="Visual 5-Dim Mean"
                  value={`${report.gates.visualMeanScore.toFixed(2)} / 5`}
                  gate=">= 4.20"
                  ok={report.gates.visualGatePassed}
                />
                <GateMetricCard
                  label="Lock Violations"
                  value={`${(report.gates.lockViolationRate * 100).toFixed(1)}%`}
                  gate="== 0%"
                  ok={report.gates.lockGatePassed}
                />
                <GateMetricCard
                  label="Pass^3 Stability"
                  value={`${(report.gates.passCubedRate * 100).toFixed(1)}%`}
                  gate=">= 85%"
                  ok={report.gates.passCubedGatePassed}
                />
              </div>

              <div style={{ border: "1px solid var(--ui-border)", borderRadius: 8, overflow: "hidden" }}>
                <div
                  style={{
                    display: "grid",
                    gridTemplateColumns: "1.8fr 1fr 0.7fr 0.7fr 0.7fr 0.7fr",
                    padding: "8px 12px",
                    background: "var(--ui-panel-subtle)",
                    fontSize: 11,
                    fontWeight: 700,
                    color: "var(--ui-text-muted)",
                  }}
                >
                  <div>Case</div>
                  <div>Category</div>
                  <div>Init 0</div>
                  <div>Final 0</div>
                  <div>VLM</div>
                  <div>Pass^3</div>
                </div>
                {report.cases.map((c) => (
                  <div
                    key={c.id}
                    style={{
                      display: "grid",
                      gridTemplateColumns: "1.8fr 1fr 0.7fr 0.7fr 0.7fr 0.7fr",
                      padding: "8px 12px",
                      borderTop: "1px solid var(--ui-border)",
                      fontSize: 12,
                      alignItems: "center",
                    }}
                  >
                    <div>
                      <strong>{c.title}</strong>
                      <div style={{ fontSize: 10, color: "var(--ui-text-muted)", fontFamily: "var(--ui-font-mono)" }}>
                        {c.id}
                      </div>
                    </div>
                    <div style={{ fontSize: 11 }}>{c.category}</div>
                    <div className="tabular-nums">{c.runs.filter((r) => r.initialLintZero).length}/3</div>
                    <div className="tabular-nums">{c.runs.filter((r) => r.finalLintZero).length}/3</div>
                    <div className="tabular-nums">{c.runs[0]?.visualScore.toFixed(2)}</div>
                    <div style={{ color: c.passCubed ? "var(--ui-success)" : "var(--ui-danger)", fontWeight: 700 }}>
                      {c.passCubed ? "PASS" : "FAIL"}
                    </div>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};

const GateMetricCard: React.FC<{ label: string; value: string; gate: string; ok: boolean }> = ({
  label,
  value,
  gate,
  ok,
}) => (
  <div
    style={{
      padding: 12,
      borderRadius: 8,
      border: "1px solid var(--ui-border)",
      background: "var(--ui-panel-subtle)",
    }}
  >
    <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", fontSize: 11, color: "var(--ui-text-muted)" }}>
      <span>{label}</span>
      {ok ? <CheckCircle2 size={14} color="#047857" /> : <XCircle size={14} color="#B91C1C" />}
    </div>
    <div className="tabular-nums" style={{ fontSize: 20, fontWeight: 700, margin: "4px 0" }}>
      {value}
    </div>
    <div style={{ fontSize: 11, color: "var(--ui-text-muted)" }}>Gate: {gate}</div>
  </div>
);
