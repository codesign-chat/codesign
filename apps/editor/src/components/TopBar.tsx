import React from "react";
import {
  Activity,
  AlertTriangle,
  Camera,
  CheckCircle2,
  Code2,
  Columns2,
  Monitor,
  Moon,
  Redo2,
  Smartphone,
  Sparkles,
  Sun,
  Tablet,
  Undo2,
  Wand2,
} from "lucide-react";
import { BreakpointView, EditorMode, LintReport, ThemeMode } from "../types/design";

interface TopBarProps {
  projectName: string;
  revision: number;
  mode: EditorMode;
  setMode: (m: EditorMode) => void;
  breakpoint: BreakpointView;
  setBreakpoint: (b: BreakpointView) => void;
  theme: ThemeMode;
  onToggleTheme: () => void;
  lint: LintReport;
  showSomIssues: boolean;
  onToggleSomIssues: () => void;
  showSomLandmarks: boolean;
  onToggleSomLandmarks: () => void;
  onAutoHeal: () => void;
  canUndo: boolean;
  canRedo: boolean;
  onUndo: () => void;
  onRedo: () => void;
  onOpenSnapshot: () => void;
  onOpenBenchmark: () => void;
}

export const TopBar: React.FC<TopBarProps> = ({
  projectName,
  revision,
  mode,
  setMode,
  breakpoint,
  setBreakpoint,
  theme,
  onToggleTheme,
  lint,
  showSomIssues,
  onToggleSomIssues,
  showSomLandmarks,
  onToggleSomLandmarks,
  onAutoHeal,
  canUndo,
  canRedo,
  onUndo,
  onRedo,
  onOpenSnapshot,
  onOpenBenchmark,
}) => {
  const lintClass =
    lint.errorCount > 0 ? "dirty" : lint.warnCount > 0 ? "warn" : "clean";

  return (
    <header className="topbar">
      <div className="topbar-group">
        <div className="brand-chip" title={projectName}>
          <span className="brand-mark">C</span>
          <span>Codesign Studio</span>
        </div>
        <span className="rev-pill tabular-nums" title="Current Semantic IR Revision">
          r{revision}
        </span>

        <div className="segmented" role="tablist" aria-label="Editor Mode">
          <button
            id="mode-design-btn"
            className={`seg-btn ${mode === "design" ? "active" : ""}`}
            onClick={() => setMode("design")}
          >
            <Sparkles size={13} /> Design
          </button>
          <button
            id="mode-motion-btn"
            className={`seg-btn ${mode === "motion" ? "active" : ""}`}
            onClick={() => setMode("motion")}
          >
            <Activity size={13} /> Motion
          </button>
          <button
            id="mode-code-btn"
            className={`seg-btn ${mode === "code" ? "active" : ""}`}
            onClick={() => setMode("code")}
          >
            <Code2 size={13} /> Code
          </button>
        </div>
      </div>

      <div className="topbar-group">
        <div className="segmented" aria-label="Breakpoint Switcher">
          <button
            id="bp-mobile-btn"
            className={`seg-btn ${breakpoint === "mobile" ? "active" : ""}`}
            onClick={() => setBreakpoint("mobile")}
            title="Mobile 390px"
          >
            <Smartphone size={13} /> 390
          </button>
          <button
            id="bp-tablet-btn"
            className={`seg-btn ${breakpoint === "tablet" ? "active" : ""}`}
            onClick={() => setBreakpoint("tablet")}
            title="Tablet 768px"
          >
            <Tablet size={13} /> 768
          </button>
          <button
            id="bp-desktop-btn"
            className={`seg-btn ${breakpoint === "desktop" ? "active" : ""}`}
            onClick={() => setBreakpoint("desktop")}
            title="Desktop 1440px"
          >
            <Monitor size={13} /> 1440
          </button>
          <button
            id="bp-multi-btn"
            className={`seg-btn ${breakpoint === "multi" ? "active" : ""}`}
            onClick={() => setBreakpoint("multi")}
            title="Multi-Breakpoint Side-by-Side"
          >
            <Columns2 size={13} /> Multi
          </button>
        </div>

        <button
          id="theme-toggle-btn"
          className="btn"
          onClick={onToggleTheme}
          title="Switch Light / Dark Design Tokens"
        >
          {theme === "dark" ? <Sun size={14} /> : <Moon size={14} />}
          {theme === "dark" ? "Dark" : "Light"}
        </button>

        <button
          id="som-landmarks-btn"
          className="btn"
          style={showSomLandmarks ? { borderColor: "var(--ui-accent)", color: "var(--ui-accent)" } : undefined}
          onClick={onToggleSomLandmarks}
          title="Toggle Set-of-Mark Landmarks S1..S18"
        >
          SoM
        </button>
      </div>

      <div className="topbar-group">
        <button
          id="lint-gate-capsule"
          className={`lint-capsule ${lintClass}`}
          onClick={onToggleSomIssues}
          title="Toggle Set-of-Mark Issue Boxes (#1/#2)"
        >
          {lint.errorCount > 0 ? <AlertTriangle size={14} /> : <CheckCircle2 size={14} />}
          <span className="tabular-nums">
            {lint.errorCount}E · {lint.warnCount}W
          </span>
          {showSomIssues && <span style={{ opacity: 0.75 }}>· SoM</span>}
        </button>

        {lint.errorCount > 0 && (
          <button id="auto-heal-btn" className="btn btn-primary" onClick={onAutoHeal}>
            <Wand2 size={13} /> Heal
          </button>
        )}

        <button
          id="undo-btn"
          className="btn"
          disabled={!canUndo}
          onClick={onUndo}
          title="Undo (Cmd+Z)"
        >
          <Undo2 size={14} />
        </button>
        <button
          id="redo-btn"
          className="btn"
          disabled={!canRedo}
          onClick={onRedo}
          title="Redo (Cmd+Shift+Z)"
        >
          <Redo2 size={14} />
        </button>

        <button id="snapshot-btn" className="btn" onClick={onOpenSnapshot} title="Render Headless Rust PNG Snapshot">
          <Camera size={14} /> Snap
        </button>

        <button id="benchmark-btn" className="btn" onClick={onOpenBenchmark} title="Run 20-Page × 3-Run (60 Runs) Pass^3 Benchmark">
          Bench
        </button>

        <button id="export-btn" className="btn btn-primary" onClick={() => setMode("code")}>
          Export
        </button>
      </div>
    </header>
  );
};
