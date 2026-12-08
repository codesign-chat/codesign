import React, { useState } from "react";
import {
  Box,
  ChevronDown,
  ChevronRight,
  Component,
  LayoutGrid,
  Lock,
  Plus,
  Shapes,
  Type,
  Unlock,
} from "lucide-react";
import { DesignDocument, DesignNode } from "../types/design";
import { COLOR_TOKENS, COMPONENT_PRESETS, resolveColorHex, SPACE_LADDER } from "../utils/tokens";

interface LeftPanelProps {
  doc: DesignDocument;
  selectedId: string | null;
  onSelect: (id: string) => void;
  onToggleLock: (id: string) => void;
  onMoveNode: (nodeId: string, newParentId: string, index: number) => void;
  onInsertComponent: (componentName: string) => void;
  onInsertVectorRig: (rigKey: string) => void;
  onInsertBooleanGroup: () => void;
}

export const LeftPanel: React.FC<LeftPanelProps> = ({
  doc,
  selectedId,
  onSelect,
  onToggleLock,
  onMoveNode,
  onInsertComponent,
  onInsertVectorRig,
  onInsertBooleanGroup,
}) => {
  const [tab, setTab] = useState<"layers" | "system">("layers");
  const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});
  const [dragId, setDragId] = useState<string | null>(null);
  const [dropTargetId, setDropTargetId] = useState<string | null>(null);

  const renderNodeRow = (
    nodeId: string,
    parentId: string | null,
    indexInParent: number,
    depth: number
  ): React.ReactNode => {
    const node = doc.nodes[nodeId];
    if (!node) return null;

    let children: { id: string; slot?: string }[] = [];
    if (node.kind.type === "screen" || node.kind.type === "container") {
      children = node.kind.children.map((id) => ({ id }));
    } else if (node.kind.type === "componentInstance") {
      for (const [slotName, list] of Object.entries(node.kind.slots)) {
        for (const id of list) {
          children.push({ id, slot: slotName });
        }
      }
    }

    const isExpanded = !collapsed[nodeId];
    const hasKids = children.length > 0;

    return (
      <div key={nodeId}>
        <div
          className={`tree-row ${selectedId === nodeId ? "selected" : ""} ${
            dropTargetId === nodeId ? "drop-target" : ""
          }`}
          style={{ paddingLeft: 8 + depth * 14 }}
          draggable={node.kind.type !== "screen" && !node.lockedByHuman}
          onDragStart={(e) => {
            e.stopPropagation();
            setDragId(nodeId);
          }}
          onDragOver={(e) => {
            if (dragId && dragId !== nodeId && parentId) {
              e.preventDefault();
              setDropTargetId(nodeId);
            }
          }}
          onDragLeave={() => {
            if (dropTargetId === nodeId) setDropTargetId(null);
          }}
          onDrop={(e) => {
            e.preventDefault();
            setDropTargetId(null);
            if (dragId && dragId !== nodeId && parentId) {
              onMoveNode(dragId, parentId, indexInParent);
            }
            setDragId(null);
          }}
          onClick={() => onSelect(nodeId)}
        >
          {hasKids ? (
            <span
              onClick={(e) => {
                e.stopPropagation();
                setCollapsed((prev) => ({ ...prev, [nodeId]: !prev[nodeId] }));
              }}
              style={{ display: "inline-flex", opacity: 0.7 }}
            >
              {isExpanded ? <ChevronDown size={12} /> : <ChevronRight size={12} />}
            </span>
          ) : (
            <span style={{ width: 12 }} />
          )}

          <NodeTypeIcon node={node} />
          <span
            style={{
              overflow: "hidden",
              textOverflow: "ellipsis",
              whiteSpace: "nowrap",
            }}
          >
            {node.name}
          </span>

          <button
            className={`lock-btn ${node.lockedByHuman ? "locked" : ""}`}
            title={node.lockedByHuman ? "Locked by Human (Cmd+L to unlock)" : "Lock Subtree (Cmd+L)"}
            onClick={(e) => {
              e.stopPropagation();
              onToggleLock(nodeId);
            }}
          >
            {node.lockedByHuman ? <Lock size={12} /> : <Unlock size={11} style={{ opacity: 0.4 }} />}
          </button>
        </div>

        {hasKids &&
          isExpanded &&
          children.map((ch, idx) => renderNodeRow(ch.id, nodeId, idx, depth + 1))}
      </div>
    );
  };

  return (
    <aside className="side-panel">
      <div className="panel-tabs">
        <button
          id="left-tab-layers"
          className={`panel-tab ${tab === "layers" ? "active" : ""}`}
          onClick={() => setTab("layers")}
        >
          Semantic Tree
        </button>
        <button
          id="left-tab-system"
          className={`panel-tab ${tab === "system" ? "active" : ""}`}
          onClick={() => setTab("system")}
        >
          Tokens & UI (15)
        </button>
      </div>

      <div className="panel-scroll">
        {tab === "layers" ? (
          <div>
            {doc.rootScreenIds.map((sid, idx) => renderNodeRow(sid, null, idx, 0))}
          </div>
        ) : (
          <div>
            <div className="insp-section">
              <div className="insp-title">
                <span>15 UI Components (Insert)</span>
              </div>
              <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 6 }}>
                {COMPONENT_PRESETS.map((comp) => (
                  <button
                    key={comp.name}
                    className="btn"
                    style={{ justifyContent: "space-between", padding: "0 8px", fontSize: 11 }}
                    onClick={() => onInsertComponent(comp.name)}
                    title={`Insert ${comp.name} into selected container`}
                  >
                    <span style={{ overflow: "hidden", textOverflow: "ellipsis" }}>{comp.name}</span>
                    <Plus size={11} />
                  </button>
                ))}
              </div>
            </div>

            <div className="insp-section">
              <div className="insp-title">
                <span>Vector Rigs & Booleans</span>
              </div>
              <div className="pill-grid">
                {[
                  "$vector.check-circle",
                  "$vector.bell",
                  "$vector.spinner",
                  "$vector.menu-close",
                  "$vector.heart-like",
                ].map((vk) => (
                  <button
                    key={vk}
                    className="token-pill"
                    onClick={() => onInsertVectorRig(vk)}
                  >
                    + {vk.replace("$vector.", "")}
                  </button>
                ))}
                <button className="token-pill" onClick={onInsertBooleanGroup}>
                  + BooleanGroup
                </button>
              </div>
            </div>

            <div className="insp-section">
              <div className="insp-title">
                <span>Semantic Color Tokens</span>
              </div>
              <div className="swatch-grid">
                {COLOR_TOKENS.slice(0, 18).map((tok) => {
                  const hex = resolveColorHex(tok.key, doc.theme) ?? tok.light;
                  return (
                    <div
                      key={tok.key}
                      className="swatch-btn"
                      style={{ background: hex }}
                      title={`${tok.key} (${hex})`}
                    />
                  );
                })}
              </div>
            </div>

            <div>
              <div className="insp-title">
                <span>4px Space Ladder</span>
              </div>
              <div className="pill-grid">
                {SPACE_LADDER.map((s) => (
                  <span key={s.key} className="token-pill">
                    {s.key}: {s.px}px
                  </span>
                ))}
              </div>
            </div>
          </div>
        )}
      </div>
    </aside>
  );
};

const NodeTypeIcon: React.FC<{ node: DesignNode }> = ({ node }) => {
  switch (node.kind.type) {
    case "screen":
      return <LayoutGrid size={12} />;
    case "container":
      return <Box size={12} />;
    case "componentInstance":
      return <Component size={12} />;
    case "text":
      return <Type size={12} />;
    case "booleanGroup":
    case "vector":
      return <Shapes size={12} />;
    default:
      return <Box size={12} />;
  }
};
