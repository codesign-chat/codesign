import React, { useEffect, useState } from "react";
import { ChevronDown, ChevronUp, Film, Pause, Play, RotateCcw } from "lucide-react";
import {
  DesignDocument,
  EvaluatedFrame,
  FilmstripResult,
  InteractionState,
} from "../types/design";

interface MotionDrawerProps {
  doc: DesignDocument;
  expanded: boolean;
  onToggleExpand: () => void;
  activeState: InteractionState;
  onChangeState: (s: InteractionState) => void;
  t: number;
  onChangeT: (t: number) => void;
  reducedMotion: boolean;
  onToggleReducedMotion: () => void;
  frame: EvaluatedFrame | null;
  filmstrip: FilmstripResult | null;
  onRenderFilmstrip: () => void;
  renderingFilmstrip: boolean;
}

const STATES: InteractionState[] = ["default", "hover", "press", "focus", "active"];

export const MotionDrawer: React.FC<MotionDrawerProps> = ({
  doc,
  expanded,
  onToggleExpand,
  activeState,
  onChangeState,
  t,
  onChangeT,
  reducedMotion,
  onToggleReducedMotion,
  frame,
  filmstrip,
  onRenderFilmstrip,
  renderingFilmstrip,
}) => {
  const [playing, setPlaying] = useState(false);

  useEffect(() => {
    if (!playing) return;
    let raf = 0;
    let last = performance.now();
    const tick = (now: number) => {
      const dt = (now - last) / 1000;
      last = now;
      onChangeT(t + dt * 0.75 > 1 ? 0 : t + dt * 0.75);
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [playing, t, onChangeT]);

  return (
    <section className="motion-drawer">
      <div className="motion-drawer-bar">
        <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
          <button
            id="motion-drawer-toggle"
            className="btn"
            style={{ height: 26, fontSize: 11 }}
            onClick={onToggleExpand}
          >
            {expanded ? <ChevronDown size={13} /> : <ChevronUp size={13} />}
            Motion Timeline & States
          </button>

          <div className="segmented">
            {STATES.map((st) => (
              <button
                key={st}
                className={`seg-btn ${activeState === st ? "active" : ""}`}
                style={{ fontSize: 11, padding: "2px 8px" }}
                onClick={() => onChangeState(st)}
              >
                {st}
              </button>
            ))}
          </div>
        </div>

        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <button
            id="motion-play-btn"
            className="btn"
            style={{ height: 26 }}
            onClick={() => setPlaying((p) => !p)}
          >
            {playing ? <Pause size={12} /> : <Play size={12} />}
            {playing ? "Pause" : "Play"}
          </button>
          <button
            className="btn"
            style={{ height: 26 }}
            onClick={() => {
              setPlaying(false);
              onChangeT(0);
            }}
            title="Reset t=0"
          >
            <RotateCcw size={12} />
          </button>
          <input
            id="motion-scrubber"
            type="range"
            min={0}
            max={100}
            value={Math.round(t * 100)}
            onChange={(e) => {
              setPlaying(false);
              onChangeT(Number(e.target.value) / 100);
            }}
            style={{ width: 110 }}
          />
          <span className="tabular-nums" style={{ fontFamily: "var(--ui-font-mono)", fontSize: 11, width: 42 }}>
            {Math.round(t * 100)}%
          </span>
          <label style={{ display: "inline-flex", alignItems: "center", gap: 4, fontSize: 11, cursor: "pointer" }}>
            <input
              id="reduced-motion-chk"
              type="checkbox"
              checked={reducedMotion}
              onChange={onToggleReducedMotion}
            />
            Reduced Motion
          </label>
          <button
            id="render-filmstrip-btn"
            className="btn btn-primary"
            style={{ height: 26 }}
            onClick={onRenderFilmstrip}
            disabled={renderingFilmstrip}
          >
            <Film size={12} /> {renderingFilmstrip ? "Rendering..." : "Filmstrip PNG"}
          </button>
        </div>
      </div>

      {expanded && (
        <div className="motion-drawer-body">
          <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 12 }}>
            <div
              style={{
                padding: 10,
                borderRadius: 8,
                background: "var(--ui-panel-subtle)",
                border: "1px solid var(--ui-border)",
              }}
            >
              <div className="insp-title">
                <span>Layer B · Choreography Tracks ({doc.motion.choreographyTracks.length})</span>
              </div>
              {doc.motion.choreographyTracks.map((tr) => (
                <div key={tr.id} style={{ marginBottom: 8 }}>
                  <div style={{ fontSize: 12, fontWeight: 600 }}>
                    {tr.name} ({tr.mode} · {tr.staggerToken ?? "no-stagger"})
                  </div>
                  <div style={{ display: "flex", gap: 4, marginTop: 4, flexWrap: "wrap" }}>
                    {tr.items.map((item) => {
                      const tf = frame?.nodeTransforms[item.nodeId];
                      return (
                        <span key={item.nodeId} className="token-pill">
                          @{item.nodeId} · {item.preset} · op={tf ? tf.opacity.toFixed(2) : "1.00"}
                        </span>
                      );
                    })}
                  </div>
                </div>
              ))}
            </div>

            <div
              style={{
                padding: 10,
                borderRadius: 8,
                background: "var(--ui-panel-subtle)",
                border: "1px solid var(--ui-border)",
              }}
            >
              <div className="insp-title">
                <span>Layer C · Vector Asset Rigs ({doc.motion.vectorAnimations.length})</span>
              </div>
              {doc.motion.vectorAnimations.map((va) => (
                <div key={va.nodeId} style={{ marginBottom: 6 }}>
                  <div style={{ fontSize: 12, fontWeight: 600 }}>@{va.nodeId}</div>
                  <div style={{ display: "flex", gap: 4, marginTop: 4, flexWrap: "wrap" }}>
                    {va.tracks.map((pt) => {
                      const pf = frame?.vectorParts[va.nodeId]?.find((p) => p.partId === pt.partId);
                      return (
                        <span key={pt.partId} className="token-pill">
                          {pt.partId}: rot={pf ? pf.rotateDeg.toFixed(1) : "0"}° trim={pf ? pf.trimEnd.toFixed(2) : "1.00"}
                        </span>
                      );
                    })}
                  </div>
                </div>
              ))}
            </div>
          </div>

          {filmstrip && (
            <div
              style={{
                padding: 10,
                borderRadius: 8,
                background: "#0B1120",
                border: "1px solid var(--ui-border-strong)",
              }}
            >
              <div style={{ fontSize: 11, color: "#CBD5E1", marginBottom: 6, fontFamily: "var(--ui-font-mono)" }}>
                Rust Filmstrip Render ({filmstrip.width}×{filmstrip.height}px · {filmstrip.frames.length} frames)
              </div>
              <img
                id="filmstrip-img"
                src={`data:image/png;base64,${filmstrip.pngBase64}`}
                alt="Animation Filmstrip"
                style={{ maxWidth: "100%", borderRadius: 6, display: "block" }}
              />
            </div>
          )}
        </div>
      )}
    </section>
  );
};
