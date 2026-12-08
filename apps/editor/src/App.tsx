import React, { useCallback, useEffect, useRef, useState } from "react";
import { AiCommandBar } from "./components/AiCommandBar";
import { CodeExportView } from "./components/CodeExportView";
import { ConstrainedCanvas } from "./components/ConstrainedCanvas";
import { LeftPanel } from "./components/LeftPanel";
import { BenchmarkModal, SnapshotPreviewModal } from "./components/Modals";
import { MotionDrawer } from "./components/MotionDrawer";
import { RightInspector } from "./components/RightInspector";
import { TopBar } from "./components/TopBar";
import { CodesignYjsStore } from "./store/yjsStore";
import {
  BreakpointView,
  DesignNode,
  DocumentBundle,
  EditorMode,
  EvaluatedFrame,
  FilmstripResult,
  InteractionState,
} from "./types/design";
import {
  applyPatch,
  evaluateMotion,
  fetchDocument,
  fetchFilmstrip,
  LockedSubtreeErrorPayload,
  rollbackRevision,
  runAutoHeal,
  sendAiCommand,
} from "./utils/api";

export const App: React.FC = () => {
  const [bundle, setBundle] = useState<DocumentBundle | null>(null);
  const [selectedId, setSelectedId] = useState<string | null>("kpi_1");
  const [mode, setMode] = useState<EditorMode>("design");
  const [breakpoint, setBreakpoint] = useState<BreakpointView>("desktop");
  const [showSomIssues, setShowSomIssues] = useState(false);
  const [showSomLandmarks, setShowSomLandmarks] = useState(false);
  const [drawerExpanded, setDrawerExpanded] = useState(false);

  // Motion state
  const [activeState, setActiveState] = useState<InteractionState>("default");
  const [motionT, setMotionT] = useState(1.0);
  const [reducedMotion, setReducedMotion] = useState(false);
  const [frame, setFrame] = useState<EvaluatedFrame | null>(null);
  const [filmstrip, setFilmstrip] = useState<FilmstripResult | null>(null);
  const [renderingFilmstrip, setRenderingFilmstrip] = useState(false);

  // AI & Modals
  const [aiBusy, setAiBusy] = useState(false);
  const [aiStages, setAiStages] = useState<{ stage: string; status: string; detail: string }[]>([]);
  const [aiPulseIds, setAiPulseIds] = useState<string[]>([]);
  const [lockFlashIds, setLockFlashIds] = useState<string[]>([]);
  const [pendingLockApproval, setPendingLockApproval] = useState<{
    prompt: string;
    lockedNodeIds: string[];
    pendingOps: Record<string, unknown>[];
  } | null>(null);
  const [showSnapshotModal, setShowSnapshotModal] = useState(false);
  const [showBenchmarkModal, setShowBenchmarkModal] = useState(false);
  const [toast, setToast] = useState<string | null>(null);

  // Yjs flat-graph store & atomic undo history pointer
  const yjsRef = useRef<CodesignYjsStore | null>(null);
  if (!yjsRef.current) {
    yjsRef.current = new CodesignYjsStore();
  }
  const [undoRedoState, setUndoRedoState] = useState({ canUndo: false, canRedo: false });
  const revisionStackRef = useRef<number[]>([]);
  const redoStackRef = useRef<number[]>([]);

  const showToastMsg = useCallback((msg: string) => {
    setToast(msg);
    setTimeout(() => setToast((cur) => (cur === msg ? null : cur)), 3200);
  }, []);

  const syncBundle = useCallback(
    (next: DocumentBundle, origin: "init" | "editor-tx" | "ai-mcp-tx" = "init") => {
      setBundle(next);
      const store = yjsRef.current!;
      store.syncFromDocument(next.document, origin);
      setUndoRedoState({
        canUndo: revisionStackRef.current.length > 0 || store.canUndo(),
        canRedo: redoStackRef.current.length > 0 || store.canRedo(),
      });
    },
    []
  );

  // Initial load + WS collab subscription
  useEffect(() => {
    fetchDocument().then((b) => syncBundle(b, "init"));
    const disconnect = yjsRef.current!.connectWebSocket((_rev, source) => {
      if (source === "mcp") {
        fetchDocument().then((b) => syncBundle(b, "ai-mcp-tx"));
      }
    });
    return disconnect;
  }, [syncBundle]);

  // Sync UI chrome theme with Document theme
  useEffect(() => {
    if (bundle?.document.theme) {
      document.documentElement.setAttribute("data-ui-theme", bundle.document.theme);
    }
  }, [bundle?.document.theme]);

  // Evaluate motion frame when in motion mode or scrubbing
  useEffect(() => {
    if (!bundle) return;
    let alive = true;
    evaluateMotion(activeState, motionT, reducedMotion).then((f) => {
      if (alive) setFrame(f);
    });
    return () => {
      alive = false;
    };
  }, [bundle?.document.revision, activeState, motionT, reducedMotion]);

  const handleModeChange = (nextMode: EditorMode) => {
    setMode(nextMode);
    if (nextMode === "motion") {
      setDrawerExpanded(true);
      if (motionT === 1) setMotionT(0.6);
    } else if (nextMode === "design") {
      setDrawerExpanded(false);
    }
  };

  const runDirectPatch = useCallback(
    async (
      summary: string,
      ops: Record<string, unknown>[],
      origin: "editor-tx" | "ai-mcp-tx" = "editor-tx",
      approvedLockedNodeIds: string[] = []
    ) => {
      if (!bundle) return;
      const prevRev = bundle.document.revision;
      try {
        const res = await applyPatch({
          baseRevision: prevRev,
          summary,
          ops,
          approvedLockedNodeIds,
          autoRelock: true,
        });
        revisionStackRef.current.push(prevRev);
        redoStackRef.current = [];
        syncBundle(res.bundle, origin);
        if (res.result.lintSummary.errorCount > 0) {
          setShowSomIssues(true);
        }
      } catch (err: unknown) {
        const payload = err as LockedSubtreeErrorPayload & { message?: string };
        if (payload?.errorType === "LockedSubtree") {
          setLockFlashIds(payload.lockedNodeIds);
          setTimeout(() => setLockFlashIds([]), 2200);
          setPendingLockApproval({
            prompt: summary,
            lockedNodeIds: payload.lockedNodeIds,
            pendingOps: ops,
          });
          showToastMsg(`已拦截对锁定节点 ${payload.lockedNodeIds.join(", ")} 的修改`);
        } else {
          showToastMsg(payload?.message ?? "Patch failed");
        }
      }
    },
    [bundle, syncBundle, showToastMsg]
  );

  const handleUndo = useCallback(async () => {
    const store = yjsRef.current!;
    const targetRev = revisionStackRef.current.pop();
    if (targetRev !== undefined && bundle) {
      redoStackRef.current.push(bundle.document.revision);
      if (store.canUndo()) {
        store.undoManager.undo();
      }
      const res = await rollbackRevision(targetRev);
      syncBundle(res.bundle, "init");
      showToastMsg(`Undo -> 恢复至 r${targetRev}`);
    }
  }, [bundle, syncBundle, showToastMsg]);

  const handleRedo = useCallback(async () => {
    const store = yjsRef.current!;
    const targetRev = redoStackRef.current.pop();
    if (targetRev !== undefined && bundle) {
      revisionStackRef.current.push(bundle.document.revision);
      if (store.canRedo()) {
        store.undoManager.redo();
      }
      const res = await rollbackRevision(targetRev);
      syncBundle(res.bundle, "init");
      showToastMsg(`Redo -> 前进至 r${targetRev}`);
    }
  }, [bundle, syncBundle, showToastMsg]);

  const handleToggleLock = useCallback(
    async (nodeId: string) => {
      if (!bundle) return;
      const n = bundle.document.nodes[nodeId];
      if (!n) return;
      await runDirectPatch(`${n.lockedByHuman ? "Unlock" : "Lock"} @${nodeId}`, [
        { op: "setLock", nodeId, locked: !n.lockedByHuman },
      ]);
    },
    [bundle, runDirectPatch]
  );

  // Keyboard shortcuts: Cmd+Z / Cmd+Shift+Z / Cmd+L
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const inInput =
        target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA");
      if (inInput) return;

      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "z") {
        e.preventDefault();
        if (e.shiftKey) {
          handleRedo();
        } else {
          handleUndo();
        }
      } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "l" && selectedId) {
        e.preventDefault();
        handleToggleLock(selectedId);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [handleUndo, handleRedo, handleToggleLock, selectedId]);

  const handlePatchNode = (nodeId: string, patch: Partial<DesignNode>) => {
    const op: Record<string, unknown> = { op: "updateNode", nodeId };
    if (patch.layout) op.layout = patch.layout;
    if (patch.surface) op.surface = patch.surface;
    if (patch.kind) op.kind = patch.kind;
    if (patch.name) op.name = patch.name;
    runDirectPatch(`Update @${nodeId}`, [op]);
  };

  const handleMoveNode = (nodeId: string, newParentId: string, index: number) => {
    runDirectPatch(`Move @${nodeId}`, [{ op: "moveNode", nodeId, newParentId, index }]);
  };

  const handleSnapGapToken = (nodeId: string, gapToken: string) => {
    if (!bundle) return;
    const node = bundle.document.nodes[nodeId];
    if (!node) return;
    runDirectPatch(`Snap gap ${gapToken} on @${nodeId}`, [
      { op: "updateNode", nodeId, layout: { ...node.layout, gapToken } },
    ]);
  };

  const handleDeleteNode = (nodeId: string) => {
    runDirectPatch(`Delete @${nodeId}`, [{ op: "removeNode", nodeId }]);
    setSelectedId(bundle?.document.rootScreenIds[0] ?? null);
  };

  const handleAutoHeal = async () => {
    if (!bundle) return;
    const prevRev = bundle.document.revision;
    try {
      const res = await runAutoHeal();
      if (res.report.appliedPatches > 0) {
        revisionStackRef.current.push(prevRev);
      }
      syncBundle(res.bundle, "ai-mcp-tx");
      showToastMsg(
        `Linter Auto-Heal: ${res.report.initialErrors} -> ${res.report.finalErrors} errors (${res.report.roundsRun} round)`
      );
    } catch (e) {
      showToastMsg(e instanceof Error ? e.message : String(e));
    }
  };

  const handleAiPrompt = async (prompt: string, mentionedIds: string[]) => {
    if (!bundle) return;
    setAiBusy(true);
    const prevRev = bundle.document.revision;
    try {
      const resp = await sendAiCommand({
        prompt,
        selectedNodeId: selectedId,
        mentionedNodeIds: mentionedIds,
      });
      setAiStages(resp.ai.stages);
      if (resp.ai.status === "needsLockApproval") {
        const locked = resp.ai.lockedNodeIds ?? [];
        setLockFlashIds(locked);
        setTimeout(() => setLockFlashIds([]), 2400);
        setPendingLockApproval({
          prompt,
          lockedNodeIds: locked,
          pendingOps: resp.ai.pendingOps ?? [],
        });
      } else if (resp.ai.status === "applied") {
        revisionStackRef.current.push(prevRev);
        redoStackRef.current = [];
        syncBundle(resp.bundle, "ai-mcp-tx");
        setAiPulseIds(resp.ai.affectedNodeIds);
        setTimeout(() => setAiPulseIds([]), 2400);
        if ((resp.ai.lintErrorCount ?? 0) > 0) {
          setShowSomIssues(true);
        }
        showToastMsg(`AI 已应用 (r${resp.ai.revision}): ${resp.ai.summary}`);
      } else {
        showToastMsg(resp.ai.message ?? "AI 执行失败");
      }
    } catch (e) {
      showToastMsg(e instanceof Error ? e.message : String(e));
    } finally {
      setAiBusy(false);
    }
  };

  const handleApproveLock = async () => {
    if (!pendingLockApproval || !bundle) return;
    setAiBusy(true);
    const prevRev = bundle.document.revision;
    try {
      const resp = await sendAiCommand({
        prompt: pendingLockApproval.prompt,
        approvedLockedNodeIds: pendingLockApproval.lockedNodeIds,
        autoRelock: true,
        pendingOps: pendingLockApproval.pendingOps,
      });
      setAiStages(resp.ai.stages);
      setPendingLockApproval(null);
      if (resp.ai.status === "applied") {
        revisionStackRef.current.push(prevRev);
        syncBundle(resp.bundle, "ai-mcp-tx");
        setAiPulseIds(resp.ai.affectedNodeIds);
        setTimeout(() => setAiPulseIds([]), 2400);
        showToastMsg(`已授权修改并自动重锁: ${resp.ai.relockedNodeIds?.join(", ")}`);
      }
    } finally {
      setAiBusy(false);
    }
  };

  const getInsertTargetParent = (): string => {
    if (!bundle) return "main_col";
    if (selectedId && bundle.document.nodes[selectedId]) {
      const n = bundle.document.nodes[selectedId];
      if (n.kind.type === "container" || n.kind.type === "screen") return n.id;
    }
    return bundle.document.nodes["main_col"] ? "main_col" : bundle.document.rootScreenIds[0];
  };

  const handleInsertComponent = (componentName: string) => {
    if (!bundle) return;
    const parentId = getInsertTargetParent();
    const id = `comp_${componentName.toLowerCase()}_${bundle.document.revision + 1}`;
    const defaultProps: Record<string, Record<string, unknown>> = {
      Button: { label: "Action Button", size: "md" },
      IconButton: { icon: "$icon.sparkle", size: "md" },
      Badge: { label: "Verified", dot: true },
      StatCard: { label: "New Metric", value: "98.6%", delta: "+3.2%", deltaTrend: "up" },
      InputField: { label: "Field Label", placeholder: "Enter value..." },
      SelectField: { label: "Select Option", value: "Option A" },
      ToggleControl: { label: "Enable Feature", checked: true },
      AlertBanner: { title: "System Notice", description: "Inserted from semantic component palette." },
      Tabs: { items: ["Tab One", "Tab Two", "Tab Three"], activeKey: "Tab One" },
      ListItem: { title: "New List Row", subtitle: "Subtitle metadata" },
      DataTable: { columns: ["Name", "Role", "Status"], rows: [["Alice", "Editor", "Active"]] },
      Card: { title: "New Card", subtitle: "Semantic card container" },
      Navbar: { brandTitle: "New Navbar" },
      Sidebar: { brandTitle: "New Sidebar" },
      ModalDialog: { title: "Confirm Action", description: "Dialog body text" },
    };
    const defaultVariant: Record<string, string> = {
      Button: "primary",
      Badge: "info",
      Card: "elevated",
      AlertBanner: "info",
      Tabs: "underline",
      ToggleControl: "switch",
    };

    runDirectPatch(`Insert ${componentName}`, [
      {
        op: "addNode",
        parentId,
        node: {
          id,
          name: `${componentName} #${bundle.document.revision + 1}`,
          semanticRole: "generic",
          lockedByHuman: false,
          layout: {
            mode: "flex",
            direction: "column",
            wrap: false,
            gapToken: "$space.2",
            padding: { top: "$space.0", right: "$space.0", bottom: "$space.0", left: "$space.0" },
            width: { mode: "hug" },
            height: { mode: "hug" },
            alignItems: "stretch",
            justifyContent: "start",
            overflow: "visible",
          },
          surface: {
            backgroundToken: componentName === "Card" || componentName === "StatCard" ? "$color.surface.card" : null,
            borderToken: componentName === "Card" || componentName === "StatCard" ? "$color.border.default" : null,
            borderWidth: componentName === "Card" || componentName === "StatCard" ? 1 : null,
            radiusToken: "$radius.lg",
          },
          kind: {
            type: "componentInstance",
            component: componentName,
            variant: defaultVariant[componentName] ?? "default",
            props: defaultProps[componentName] ?? { label: componentName },
            slots: {},
          },
        },
      },
    ]);
  };

  const handleInsertVectorRig = (rigKey: string) => {
    if (!bundle) return;
    const parentId = getInsertTargetParent();
    const id = `rig_${bundle.document.revision + 1}`;
    runDirectPatch(`Insert ${rigKey}`, [
      {
        op: "addNode",
        parentId,
        node: {
          id,
          name: rigKey,
          semanticRole: "generic",
          lockedByHuman: false,
          layout: {
            mode: "flex",
            direction: "column",
            wrap: false,
            gapToken: "$space.0",
            padding: { top: "$space.0", right: "$space.0", bottom: "$space.0", left: "$space.0" },
            width: { mode: "hug" },
            height: { mode: "hug" },
            alignItems: "stretch",
            justifyContent: "start",
            overflow: "visible",
          },
          surface: {},
          kind: { type: "vector", assetKey: rigKey, size: 32, colorToken: "$color.brand.primary" },
        },
      },
    ]);
  };

  const handleInsertBooleanGroup = () => {
    if (!bundle) return;
    const parentId = getInsertTargetParent();
    const id = `bool_${bundle.document.revision + 1}`;
    runDirectPatch("Insert BooleanGroup", [
      {
        op: "addNode",
        parentId,
        node: {
          id,
          name: "Boolean Badge Shape",
          semanticRole: "generic",
          lockedByHuman: false,
          layout: {
            mode: "flex",
            direction: "column",
            wrap: false,
            gapToken: "$space.0",
            padding: { top: "$space.0", right: "$space.0", bottom: "$space.0", left: "$space.0" },
            width: { mode: "hug" },
            height: { mode: "hug" },
            alignItems: "stretch",
            justifyContent: "start",
            overflow: "visible",
          },
          surface: {},
          kind: {
            type: "booleanGroup",
            op: "subtract",
            shapes: [
              { shape: "circle", cx: 24, cy: 24, r: 18 },
              { shape: "circle", cx: 34, cy: 24, r: 10 },
            ],
            fillToken: "$color.brand.primary",
            width: 52,
            height: 48,
          },
        },
      },
    ]);
  };

  const handleRenderFilmstrip = async () => {
    setRenderingFilmstrip(true);
    setDrawerExpanded(true);
    try {
      const target =
        selectedId && bundle?.document.nodes[selectedId]?.kind.type === "vector"
          ? selectedId
          : "hero_check_rig";
      const strip = await fetchFilmstrip({
        nodeId: target,
        timestamps: [0, 0.25, 0.5, 0.75, 1],
        state: activeState,
        reducedMotion,
      });
      setFilmstrip(strip);
    } finally {
      setRenderingFilmstrip(false);
    }
  };

  if (!bundle) {
    return (
      <div style={{ display: "flex", alignItems: "center", justifyContent: "center", height: "100vh" }}>
        Loading Codesign Deterministic Engine...
      </div>
    );
  }

  const selectedNode = selectedId ? bundle.document.nodes[selectedId] ?? null : null;
  const activeScreenForSnapshot =
    breakpoint === "mobile"
      ? bundle.document.rootScreenIds.find((id) => bundle.document.nodes[id]?.kind.type === "screen" && (bundle.document.nodes[id].kind as { viewport?: string }).viewport === "mobile")
      : bundle.document.rootScreenIds[0];

  return (
    <div className="workbench-shell">
      <TopBar
        projectName={bundle.document.name}
        revision={bundle.document.revision}
        mode={mode}
        setMode={handleModeChange}
        breakpoint={breakpoint}
        setBreakpoint={setBreakpoint}
        theme={bundle.document.theme}
        onToggleTheme={() =>
          runDirectPatch("Toggle Theme", [
            { op: "updateTheme", theme: bundle.document.theme === "light" ? "dark" : "light" },
          ])
        }
        lint={bundle.lint}
        showSomIssues={showSomIssues}
        onToggleSomIssues={() => setShowSomIssues((v) => !v)}
        showSomLandmarks={showSomLandmarks}
        onToggleSomLandmarks={() => setShowSomLandmarks((v) => !v)}
        onAutoHeal={handleAutoHeal}
        canUndo={undoRedoState.canUndo}
        canRedo={undoRedoState.canRedo}
        onUndo={handleUndo}
        onRedo={handleRedo}
        onOpenSnapshot={() => setShowSnapshotModal(true)}
        onOpenBenchmark={() => setShowBenchmarkModal(true)}
      />

      {mode === "code" ? (
        <CodeExportView revision={bundle.document.revision} />
      ) : (
        <div className="workspace-main">
          <LeftPanel
            doc={bundle.document}
            selectedId={selectedId}
            onSelect={setSelectedId}
            onToggleLock={handleToggleLock}
            onMoveNode={handleMoveNode}
            onInsertComponent={handleInsertComponent}
            onInsertVectorRig={handleInsertVectorRig}
            onInsertBooleanGroup={handleInsertBooleanGroup}
          />

          <div className="center-column">
            <div className="canvas-stage-area">
              <ConstrainedCanvas
                doc={bundle.document}
                layout={bundle.layout}
                lint={bundle.lint}
                frame={frame}
                breakpoint={breakpoint}
                selectedId={selectedId}
                onSelect={setSelectedId}
                showSomIssues={showSomIssues}
                showSomLandmarks={showSomLandmarks}
                aiPulseIds={aiPulseIds}
                lockFlashIds={lockFlashIds}
                onSnapGapToken={handleSnapGapToken}
                onMoveNode={handleMoveNode}
              />

              <AiCommandBar
                doc={bundle.document}
                selectedId={selectedId}
                busy={aiBusy}
                stages={aiStages}
                pendingLockApproval={pendingLockApproval}
                onSubmitPrompt={handleAiPrompt}
                onApproveLock={handleApproveLock}
                onKeepLocked={() => {
                  setPendingLockApproval(null);
                  showToastMsg("已保持人类锁定区域不变");
                }}
              />
            </div>

            <MotionDrawer
              doc={bundle.document}
              expanded={drawerExpanded}
              onToggleExpand={() => setDrawerExpanded((e) => !e)}
              activeState={activeState}
              onChangeState={setActiveState}
              t={motionT}
              onChangeT={setMotionT}
              reducedMotion={reducedMotion}
              onToggleReducedMotion={() => setReducedMotion((r) => !r)}
              frame={frame}
              filmstrip={filmstrip}
              onRenderFilmstrip={handleRenderFilmstrip}
              renderingFilmstrip={renderingFilmstrip}
            />
          </div>

          <RightInspector
            doc={bundle.document}
            selectedNode={selectedNode}
            lint={bundle.lint}
            history={bundle.history}
            onPatchNode={handlePatchNode}
            onToggleLock={handleToggleLock}
            onDeleteNode={handleDeleteNode}
            onRollback={async (rev) => {
              const res = await rollbackRevision(rev);
              syncBundle(res.bundle, "init");
              showToastMsg(`已回滚至 r${rev}`);
            }}
          />
        </div>
      )}

      {showSnapshotModal && (
        <SnapshotPreviewModal
          screenId={activeScreenForSnapshot}
          onClose={() => setShowSnapshotModal(false)}
        />
      )}

      {showBenchmarkModal && <BenchmarkModal onClose={() => setShowBenchmarkModal(false)} />}

      {toast && (
        <div
          style={{
            position: "fixed",
            top: 58,
            left: "50%",
            transform: "translateX(-50%)",
            background: "#0F172A",
            color: "#F8FAFC",
            padding: "8px 14px",
            borderRadius: 8,
            fontSize: 12,
            fontWeight: 600,
            boxShadow: "0 10px 28px rgba(2,6,23,0.3)",
            zIndex: 80,
          }}
        >
          {toast}
        </div>
      )}
    </div>
  );
};
