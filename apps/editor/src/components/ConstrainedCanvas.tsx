import React, { useMemo, useRef, useState } from "react";
import { Lock } from "lucide-react";
import {
  BreakpointView,
  ComputedBox,
  DesignDocument,
  DesignNode,
  EvaluatedFrame,
  LayoutResult,
  LintReport,
} from "../types/design";
import {
  ICON_PATHS,
  resolveColorHex,
  resolveRadiusPx,
  resolveShadowCss,
  resolveSpacePx,
  snapPxToSpaceToken,
  TYPOGRAPHY_LADDER,
} from "../utils/tokens";

interface ConstrainedCanvasProps {
  doc: DesignDocument;
  layout: LayoutResult;
  lint: LintReport;
  frame: EvaluatedFrame | null;
  breakpoint: BreakpointView;
  selectedId: string | null;
  onSelect: (id: string) => void;
  showSomIssues: boolean;
  showSomLandmarks: boolean;
  aiPulseIds: string[];
  lockFlashIds: string[];
  onSnapGapToken: (nodeId: string, gapToken: string) => void;
  onMoveNode: (nodeId: string, newParentId: string, index: number) => void;
}

const RIG_PARTS: Record<
  string,
  { partId: string; pivot: [number, number]; d: string; filled: boolean; strokeWidth: number; color: string }[]
> = {
  "$vector.check-circle": [
    {
      partId: "circle_ring",
      pivot: [0.5, 0.5],
      d: "M 12 2 C 17.523 2 22 6.477 22 12 C 22 17.523 17.523 22 12 22 C 6.477 22 2 17.523 2 12 C 2 6.477 6.477 2 12 2",
      filled: false,
      strokeWidth: 2,
      color: "$color.status.success",
    },
    {
      partId: "check_stroke",
      pivot: [0.5, 0.5],
      d: "M 7.5 12.5 L 10.5 15.5 L 16.5 9.0",
      filled: false,
      strokeWidth: 2.2,
      color: "$color.status.success",
    },
  ],
  "$vector.bell": [
    {
      partId: "bell_body",
      pivot: [0.5, 0.12],
      d: "M 18 8 C 18 4.686 15.314 2 12 2 C 8.686 2 6 4.686 6 8 C 6 15 3 17 3 17 L 21 17 C 21 17 18 15 18 8",
      filled: false,
      strokeWidth: 2,
      color: "$color.text.primary",
    },
    {
      partId: "bell_clapper",
      pivot: [0.5, 0.12],
      d: "M 10.27 20.5 C 10.62 21.38 11.27 22 12 22 C 12.73 22 13.38 21.38 13.73 20.5",
      filled: false,
      strokeWidth: 2,
      color: "$color.text.primary",
    },
    {
      partId: "badge_dot",
      pivot: [0.75, 0.25],
      d: "M 18 4 C 19.38 4 20.5 5.12 20.5 6.5 C 20.5 7.88 19.38 9 18 9 C 16.62 9 15.5 7.88 15.5 6.5 C 15.5 5.12 16.62 4 18 4",
      filled: true,
      strokeWidth: 0,
      color: "$color.status.danger",
    },
  ],
  "$vector.spinner": [
    {
      partId: "track_ring",
      pivot: [0.5, 0.5],
      d: "M 12 3 C 16.97 3 21 7.03 21 12 C 21 16.97 16.97 21 12 21 C 7.03 21 3 16.97 3 12 C 3 7.03 7.03 3 12 3",
      filled: false,
      strokeWidth: 2.2,
      color: "$color.border.default",
    },
    {
      partId: "arc_head",
      pivot: [0.5, 0.5],
      d: "M 12 3 C 16.97 3 21 7.03 21 12",
      filled: false,
      strokeWidth: 2.2,
      color: "$color.brand.primary",
    },
  ],
  "$vector.menu-close": [
    { partId: "bar_top", pivot: [0.5, 0.5], d: "M 4 6 L 12 6 L 20 6", filled: false, strokeWidth: 2.2, color: "$color.text.primary" },
    { partId: "bar_mid", pivot: [0.5, 0.5], d: "M 4 12 L 12 12 L 20 12", filled: false, strokeWidth: 2.2, color: "$color.text.primary" },
    { partId: "bar_bottom", pivot: [0.5, 0.5], d: "M 4 18 L 12 18 L 20 18", filled: false, strokeWidth: 2.2, color: "$color.text.primary" },
  ],
  "$vector.heart-like": [
    {
      partId: "heart_shape",
      pivot: [0.5, 0.52],
      d: "M 12 20 C 12 20 4 14.5 4 9.2 C 4 6.4 6.2 4.5 8.6 4.5 C 10.2 4.5 11.4 5.4 12 6.5 C 12.6 5.4 13.8 4.5 15.4 4.5 C 17.8 4.5 20 6.4 20 9.2 C 20 14.5 12 20 12 20",
      filled: true,
      strokeWidth: 1.8,
      color: "$color.status.danger",
    },
  ],
};

export const ConstrainedCanvas: React.FC<ConstrainedCanvasProps> = ({
  doc,
  layout,
  lint,
  frame,
  breakpoint,
  selectedId,
  onSelect,
  showSomIssues,
  showSomLandmarks,
  aiPulseIds,
  lockFlashIds,
  onSnapGapToken,
  onMoveNode,
}) => {
  const [hoverId, setHoverId] = useState<string | null>(null);
  const [dragNodeId, setDragNodeId] = useState<string | null>(null);
  const [dropTargetId, setDropTargetId] = useState<string | null>(null);
  const [gapDragPreview, setGapDragPreview] = useState<{ nodeId: string; key: string; px: number } | null>(null);
  const dragStartRef = useRef<{ x: number; startPx: number } | null>(null);

  const visibleScreens = useMemo(() => {
    const all = doc.rootScreenIds
      .map((id) => doc.nodes[id])
      .filter((n): n is DesignNode => Boolean(n && n.kind.type === "screen"));
    if (breakpoint === "multi") return all;
    if (breakpoint === "mobile") {
      const m = all.filter((n) => n.kind.type === "screen" && n.kind.viewport === "mobile");
      return m.length ? m : all.slice(0, 1);
    }
    const d = all.filter((n) => n.kind.type === "screen" && n.kind.viewport === "desktop");
    return d.length ? d : all.slice(0, 1);
  }, [doc, breakpoint]);

  const landmarksByScreen = useMemo(() => {
    const map: Record<string, { marker: string; nodeId: string; box: ComputedBox }[]> = {};
    for (const scr of visibleScreens) {
      const list: { marker: string; nodeId: string; box: ComputedBox }[] = [];
      let idx = 0;
      for (const [nid, node] of Object.entries(doc.nodes)) {
        if (idx >= 18) break;
        const box = layout.boxes[nid];
        if (!box || box.screenId !== scr.id || box.width < 24 || box.height < 24) continue;
        const isLandmark =
          ["header", "nav", "main", "aside", "section", "footer", "card", "form", "list", "dialog"].includes(
            node.semanticRole
          ) ||
          (node.kind.type === "componentInstance" &&
            ["Navbar", "Sidebar", "Card", "DataTable", "AlertBanner", "ModalDialog"].includes(
              node.kind.component
            ));
        if (!isLandmark) continue;
        idx += 1;
        list.push({ marker: `S${idx}`, nodeId: nid, box });
      }
      map[scr.id] = list;
    }
    return map;
  }, [doc, layout, visibleScreens]);

  const theme = doc.theme;
  const canvasBg = resolveColorHex("$color.bg.canvas", theme, doc.tokenOverrides) ?? "#F8FAFC";

  return (
    <div className="canvas-viewport">
      <div className="screens-stage">
        {visibleScreens.map((scr) => {
          const scrBox = layout.boxes[scr.id];
          if (!scrBox) return null;
          const isTabletScale = breakpoint === "tablet" && scr.kind.type === "screen" && scr.kind.viewport === "desktop";
          const scale =
            breakpoint === "multi" && scrBox.width > 1000
              ? 0.56
              : isTabletScale
              ? 0.62
              : scrBox.width > 1200
              ? 0.72
              : 1.0;

          const screenNodes = Object.values(doc.nodes).filter(
            (n) => layout.boxes[n.id]?.screenId === scr.id
          );

          return (
            <div
              key={scr.id}
              className="screen-frame-wrap"
              style={{
                width: scrBox.width * scale,
              }}
            >
              <div className="screen-header-tag">
                <span>
                  {scr.name} ({breakpoint === "tablet" ? "768px preview" : `${scrBox.width}×${Math.round(scrBox.height)}px`})
                </span>
                <span>{theme.toUpperCase()}</span>
              </div>

              <div
                className="screen-artboard"
                style={{
                  width: scrBox.width,
                  height: scrBox.height,
                  background: resolveColorHex(scr.surface.backgroundToken ?? "$color.bg.canvas", theme, doc.tokenOverrides) ?? canvasBg,
                  transform: `scale(${scale})`,
                  marginBottom: -(scrBox.height * (1 - scale)),
                }}
                onClick={(e) => {
                  e.stopPropagation();
                  onSelect(scr.id);
                }}
              >
                {/* Bottom Render Layer */}
                {renderTreeRecursive(doc, layout, frame, scr.id, scrBox.x, scrBox.y)}

                {/* Top Overlay Layer (Selection, Hover, Insertion Lines, Space-Snapping Handles, SoM) */}
                <div
                  style={{
                    position: "absolute",
                    inset: 0,
                    pointerEvents: "none",
                  }}
                >
                  {screenNodes.map((n) => {
                    const b = layout.boxes[n.id];
                    if (!b) return null;
                    const rx = b.x - scrBox.x;
                    const ry = b.y - scrBox.y;
                    const isSel = selectedId === n.id;
                    const isHover = hoverId === n.id && !isSel;
                    const isPulsed = aiPulseIds.includes(n.id);
                    const isFlashed = lockFlashIds.includes(n.id);
                    const isDrop = dropTargetId === n.id;

                    return (
                      <div
                        key={`ov-${n.id}`}
                        className={`${isPulsed ? "overlay-ai-pulse" : ""} ${
                          isFlashed ? "overlay-lock-flash" : ""
                        }`}
                        style={{
                          position: "absolute",
                          left: rx,
                          top: ry,
                          width: b.width,
                          height: b.height,
                          pointerEvents: "auto",
                          cursor: "pointer",
                          outline: isSel
                            ? "2px solid #1D4ED8"
                            : isHover
                            ? "1px dashed #60A5FA"
                            : isDrop
                            ? "2px solid #047857"
                            : "none",
                          borderRadius: 4,
                        }}
                        draggable={n.kind.type !== "screen" && !n.lockedByHuman}
                        onMouseEnter={(e) => {
                          e.stopPropagation();
                          setHoverId(n.id);
                        }}
                        onMouseLeave={() => {
                          if (hoverId === n.id) setHoverId(null);
                        }}
                        onDragStart={(e) => {
                          e.stopPropagation();
                          setDragNodeId(n.id);
                        }}
                        onDragOver={(e) => {
                          if (dragNodeId && dragNodeId !== n.id) {
                            e.preventDefault();
                            setDropTargetId(n.id);
                          }
                        }}
                        onDragLeave={() => {
                          if (dropTargetId === n.id) setDropTargetId(null);
                        }}
                        onDrop={(e) => {
                          e.preventDefault();
                          e.stopPropagation();
                          setDropTargetId(null);
                          if (dragNodeId && dragNodeId !== n.id && b.parentId) {
                            onMoveNode(dragNodeId, b.parentId, 0);
                          }
                          setDragNodeId(null);
                        }}
                        onClick={(e) => {
                          e.stopPropagation();
                          onSelect(n.id);
                        }}
                      >
                        {isDrop && (
                          <div
                            style={{
                              position: "absolute",
                              left: 0,
                              right: 0,
                              top: -2,
                              height: 3,
                              background: "#047857",
                              borderRadius: 2,
                            }}
                          />
                        )}

                        {isSel && (
                          <>
                            <div
                              style={{
                                position: "absolute",
                                left: 0,
                                top: -22,
                                background: n.lockedByHuman ? "#B45309" : "#1D4ED8",
                                color: "#FFFFFF",
                                fontSize: 10,
                                fontWeight: 700,
                                padding: "2px 6px",
                                borderRadius: 4,
                                display: "inline-flex",
                                alignItems: "center",
                                gap: 4,
                                whiteSpace: "nowrap",
                                fontFamily: "var(--ui-font-mono)",
                                zIndex: 10,
                              }}
                            >
                              {n.lockedByHuman && <Lock size={9} />}
                              <span>@{n.id}</span>
                              <span style={{ opacity: 0.8 }}>
                                {Math.round(b.width)}×{Math.round(b.height)}
                              </span>
                            </div>

                            {/* Token-Snapped Spacing Drag Handle for Containers/Screens */}
                            {(n.kind.type === "container" || n.kind.type === "screen") && (
                              <div
                                title="Drag horizontally to snap container gap to $space.* 4px ladder"
                                style={{
                                  position: "absolute",
                                  right: -6,
                                  top: b.height * 0.5 - 10,
                                  width: 12,
                                  height: 20,
                                  borderRadius: 6,
                                  background: "#1D4ED8",
                                  border: "2px solid #FFFFFF",
                                  cursor: "ew-resize",
                                  pointerEvents: "auto",
                                  zIndex: 15,
                                }}
                                onMouseDown={(e) => {
                                  e.stopPropagation();
                                  const startPx = resolveSpacePx(n.layout.gapToken);
                                  dragStartRef.current = { x: e.clientX, startPx };
                                  const onMove = (me: MouseEvent) => {
                                    if (!dragStartRef.current) return;
                                    const dx = me.clientX - dragStartRef.current.x;
                                    const snapped = snapPxToSpaceToken(dragStartRef.current.startPx + dx * 0.5);
                                    setGapDragPreview({ nodeId: n.id, key: snapped.key, px: snapped.px });
                                  };
                                  const onUp = (ue: MouseEvent) => {
                                    window.removeEventListener("mousemove", onMove);
                                    window.removeEventListener("mouseup", onUp);
                                    if (dragStartRef.current) {
                                      const dx = ue.clientX - dragStartRef.current.x;
                                      const snapped = snapPxToSpaceToken(dragStartRef.current.startPx + dx * 0.5);
                                      onSnapGapToken(n.id, snapped.key);
                                    }
                                    dragStartRef.current = null;
                                    setGapDragPreview(null);
                                  };
                                  window.addEventListener("mousemove", onMove);
                                  window.addEventListener("mouseup", onUp);
                                }}
                              />
                            )}
                            {gapDragPreview?.nodeId === n.id && (
                              <div
                                style={{
                                  position: "absolute",
                                  right: 12,
                                  top: b.height * 0.5 - 11,
                                  background: "#0F172A",
                                  color: "#FFFFFF",
                                  fontSize: 10,
                                  fontFamily: "var(--ui-font-mono)",
                                  padding: "2px 6px",
                                  borderRadius: 4,
                                  zIndex: 20,
                                }}
                              >
                                {gapDragPreview.key} ({gapDragPreview.px}px)
                              </div>
                            )}
                          </>
                        )}
                      </div>
                    );
                  })}

                  {/* Set-of-Mark Landmarks S1..S18 */}
                  {showSomLandmarks &&
                    (landmarksByScreen[scr.id] ?? []).map((lm) => (
                      <div
                        key={lm.marker}
                        style={{
                          position: "absolute",
                          left: lm.box.x - scrBox.x,
                          top: lm.box.y - scrBox.y,
                          width: lm.box.width,
                          height: lm.box.height,
                          border: "1px dashed #475569",
                          background: "rgba(100,116,139,0.04)",
                          borderRadius: 4,
                        }}
                      >
                        <span
                          style={{
                            position: "absolute",
                            left: 4,
                            top: 4,
                            background: "#475569",
                            color: "#FFFFFF",
                            fontSize: 10,
                            fontWeight: 700,
                            padding: "1px 5px",
                            borderRadius: 4,
                          }}
                        >
                          {lm.marker}
                        </span>
                      </div>
                    ))}

                  {/* Set-of-Mark Issue Boxes (#1/#2) */}
                  {showSomIssues &&
                    lint.issues
                      .filter((i) => i.severity !== "info" && i.screenId === scr.id)
                      .map((issue, idx) => {
                        const b = layout.boxes[issue.nodeId];
                        if (!b) return null;
                        const col = issue.severity === "error" ? "#DC2626" : "#D97706";
                        return (
                          <div
                            key={issue.id}
                            title={`${issue.ruleId}: ${issue.message}`}
                            style={{
                              position: "absolute",
                              left: b.x - scrBox.x,
                              top: b.y - scrBox.y,
                              width: Math.max(b.width, 16),
                              height: Math.max(b.height, 16),
                              border: `1.5px solid ${col}`,
                              background:
                                issue.severity === "error"
                                  ? "rgba(220,38,38,0.08)"
                                  : "rgba(217,119,6,0.08)",
                              borderRadius: 4,
                            }}
                          >
                            <span
                              style={{
                                position: "absolute",
                                right: 2,
                                top: -18,
                                background: col,
                                color: "#FFFFFF",
                                fontSize: 10,
                                fontWeight: 700,
                                padding: "1px 5px",
                                borderRadius: 4,
                              }}
                            >
                              #{idx + 1}
                            </span>
                          </div>
                        );
                      })}
                </div>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
};

function renderTreeRecursive(
  doc: DesignDocument,
  layout: LayoutResult,
  frame: EvaluatedFrame | null,
  nodeId: string,
  originX: number,
  originY: number
): React.ReactNode {
  const node = doc.nodes[nodeId];
  const box = layout.boxes[nodeId];
  if (!node || !box) return null;

  const theme = doc.theme;
  const tf = frame?.nodeTransforms[nodeId];
  const bg = resolveColorHex(tf?.overrideBackgroundToken ?? node.surface.backgroundToken, theme, doc.tokenOverrides);
  const border = resolveColorHex(tf?.overrideBorderToken ?? node.surface.borderToken, theme, doc.tokenOverrides);
  const radius = resolveRadiusPx(node.surface.radiusToken);
  const shadow = resolveShadowCss(tf?.overrideShadowToken ?? node.surface.shadowToken, theme);
  const opacity = (node.surface.opacity ?? 1) * (tf?.opacity ?? 1);

  const transformParts: string[] = [];
  if (tf) {
    if (Math.abs(tf.translateX) > 0.05 || Math.abs(tf.translateY) > 0.05) {
      transformParts.push(`translate(${tf.translateX.toFixed(1)}px, ${tf.translateY.toFixed(1)}px)`);
    }
    if (Math.abs(tf.scale - 1) > 0.005) {
      transformParts.push(`scale(${tf.scale.toFixed(3)})`);
    }
    if (Math.abs(tf.rotateDeg) > 0.05) {
      transformParts.push(`rotate(${tf.rotateDeg.toFixed(1)}deg)`);
    }
  }

  const baseStyle: React.CSSProperties = {
    position: "absolute",
    left: box.x - originX,
    top: box.y - originY,
    width: box.width,
    height: box.height,
    background: bg,
    backgroundImage: node.surface.backgroundImage ? `url(${node.surface.backgroundImage})` : undefined,
    backgroundSize: node.surface.backgroundImage ? "cover" : undefined,
    backgroundPosition: node.surface.backgroundImage ? "center" : undefined,
    border: border ? `${node.surface.borderWidth ?? 1}px solid ${border}` : undefined,
    borderRadius: radius > 0 ? Math.min(radius, Math.min(box.width, box.height) / 2) : undefined,
    boxShadow: shadow,
    opacity,
    transform: transformParts.length ? transformParts.join(" ") : undefined,
    overflow:
      node.layout.overflow === "clip" ||
      node.layout.overflow === "scroll" ||
      Boolean(node.surface.backgroundImage)
        ? "hidden"
        : "visible",
    boxSizing: "border-box",
  };

  const renderKids = () => {
    if (node.kind.type === "screen" || node.kind.type === "container") {
      return node.kind.children.map((cid) => renderTreeRecursive(doc, layout, frame, cid, box.x, box.y));
    }
    if (node.kind.type === "componentInstance") {
      return Object.values(node.kind.slots)
        .flat()
        .map((cid) => renderTreeRecursive(doc, layout, frame, cid, box.x, box.y));
    }
    return null;
  };

  if (node.kind.type === "screen" || node.kind.type === "container") {
    return (
      <div key={node.id} style={baseStyle}>
        {renderKids()}
      </div>
    );
  }

  if (node.kind.type === "text") {
    const tk = node.kind;
    const spec = TYPOGRAPHY_LADDER.find((t) => t.key === tk.typographyToken);
    const col = resolveColorHex(tf?.overrideTextColorToken ?? tk.colorToken, theme, doc.tokenOverrides) ?? "#0F172A";
    const metrics = layout.textMetrics[node.id];
    return (
      <div
        key={node.id}
        style={{
          ...baseStyle,
          color: col,
          fontSize: spec?.size ?? 14,
          lineHeight: `${spec?.lineHeight ?? 20}px`,
          fontWeight: spec?.weight ?? 400,
          textAlign: (node.kind.align as React.CSSProperties["textAlign"]) ?? "left",
          whiteSpace: "pre-wrap",
          wordBreak: "break-word",
        }}
      >
        {metrics ? metrics.lines.join("\n") : node.kind.content}
      </div>
    );
  }

  if (node.kind.type === "booleanGroup") {
    const baked = layout.bakedBooleans[node.id];
    const fill = resolveColorHex(node.kind.fillToken, theme, doc.tokenOverrides) ?? "#1D4ED8";
    return (
      <div key={node.id} style={baseStyle}>
        <svg width={box.width} height={box.height} viewBox={`0 0 ${box.width} ${box.height}`}>
          {baked && !baked.isEmpty && <path d={baked.svgPath} fill={fill} fillRule="evenodd" />}
        </svg>
      </div>
    );
  }

  if (node.kind.type === "vector") {
    const col = resolveColorHex(node.kind.colorToken ?? "$color.text.primary", theme, doc.tokenOverrides) ?? "#0F172A";
    const iconPaths = ICON_PATHS[node.kind.assetKey];
    const rigParts = RIG_PARTS[node.kind.assetKey];
    const evalParts = frame?.vectorParts[node.id];

    return (
      <div key={node.id} style={{ ...baseStyle, display: "flex", alignItems: "center", justifyContent: "center" }}>
        <svg width={box.width} height={box.height} viewBox="0 0 24 24">
          {iconPaths &&
            iconPaths.map((d, i) => (
              <path key={i} d={d} fill="none" stroke={col} strokeWidth={2} strokeLinecap="round" strokeLinejoin="round" />
            ))}
          {rigParts &&
            rigParts.map((part) => {
              const ep = evalParts?.find((p) => p.partId === part.partId);
              const pcol = resolveColorHex(node.kind.type === "vector" && node.kind.colorToken ? node.kind.colorToken : part.color, theme, doc.tokenOverrides) ?? col;
              const px = part.pivot[0] * 24;
              const py = part.pivot[1] * 24;
              const rot = ep?.rotateDeg ?? 0;
              const sc = ep?.scale ?? 1;
              const op = ep?.opacity ?? 1;
              const trimEnd = ep?.trimEnd ?? 1;
              const trimStart = ep?.trimStart ?? 0;
              return (
                <path
                  key={part.partId}
                  d={ep?.pathD ?? part.d}
                  fill={part.filled ? pcol : "none"}
                  stroke={part.filled && part.strokeWidth <= 0.1 ? "none" : pcol}
                  strokeWidth={part.strokeWidth}
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  opacity={op}
                  pathLength={100}
                  strokeDasharray={trimStart > 0.001 || trimEnd < 0.999 ? `${(trimEnd - trimStart) * 100} 100` : undefined}
                  strokeDashoffset={trimStart > 0.001 ? `${-trimStart * 100}` : undefined}
                  transform={`translate(${px} ${py}) rotate(${rot}) scale(${sc}) translate(${-px} ${-py})`}
                />
              );
            })}
        </svg>
      </div>
    );
  }

  if (node.kind.type === "media") {
    const bgM = resolveColorHex(node.kind.accentToken ?? "$color.brand.soft", theme, doc.tokenOverrides) ?? "#DBEAFE";
    const fgM = resolveColorHex("$color.brand.text", theme, doc.tokenOverrides) ?? "#1E40AF";
    const rad = node.kind.mediaKind === "avatar" ? "9999px" : resolveRadiusPx(node.kind.radiusToken ?? "$radius.md") || 10;
    return (
      <div
        key={node.id}
        style={{
          ...baseStyle,
          background: bgM,
          color: fgM,
          borderRadius: rad,
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          fontWeight: 600,
          fontSize: 13,
          overflow: "hidden",
        }}
      >
        {node.kind.src ? (
          <img
            src={node.kind.src}
            alt={node.kind.alt}
            style={{ width: "100%", height: "100%", objectFit: "cover", borderRadius: rad }}
          />
        ) : (
          node.kind.initials || node.kind.alt || "MEDIA"
        )}
      </div>
    );
  }

  // ComponentInstance rendering
  const { component, variant, props } = node.kind;
  const textPri = resolveColorHex("$color.text.primary", theme, doc.tokenOverrides) ?? "#0F172A";
  const textSec = resolveColorHex("$color.text.secondary", theme, doc.tokenOverrides) ?? "#334155";
  const textMut = resolveColorHex("$color.text.muted", theme, doc.tokenOverrides) ?? "#64748B";
  const borderDef = resolveColorHex("$color.border.default", theme, doc.tokenOverrides) ?? "#E2E8F0";
  const cardBg = resolveColorHex("$color.surface.card", theme, doc.tokenOverrides) ?? "#FFFFFF";
  const subBg = resolveColorHex("$color.surface.subtle", theme, doc.tokenOverrides) ?? "#F1F5F9";
  const brandPri = resolveColorHex(tf?.overrideBackgroundToken ?? "$color.brand.primary", theme, doc.tokenOverrides) ?? "#1D4ED8";

  if (component === "Navbar" || component === "Sidebar") {
    const brand = String(props.brandTitle ?? "Studio");
    return (
      <div key={node.id} style={baseStyle}>
        <div
          style={{
            position: "absolute",
            left: component === "Navbar" ? 24 : 16,
            top: component === "Navbar" ? Math.max(0, box.height * 0.5 - 11) : 20,
            fontSize: 16,
            fontWeight: 700,
            color: textPri,
          }}
        >
          {brand}
        </div>
        {renderKids()}
      </div>
    );
  }

  if (component === "Tabs") {
    const items = Array.isArray(props.items) ? (props.items as string[]) : [];
    const active = String(props.activeKey ?? "");
    return (
      <div
        key={node.id}
        style={{
          ...baseStyle,
          display: "flex",
          alignItems: "center",
          gap: 6,
          borderBottom: `1px solid ${borderDef}`,
        }}
      >
        {items.map((item) => {
          const isAct = item === active;
          return (
            <div
              key={item}
              style={{
                padding: "6px 12px",
                fontSize: 13,
                fontWeight: isAct ? 600 : 500,
                color: isAct ? resolveColorHex("$color.brand.text", theme, doc.tokenOverrides) : textSec,
                background: isAct && variant === "pill" ? resolveColorHex("$color.brand.soft", theme, doc.tokenOverrides) : "transparent",
                borderBottom: isAct && variant !== "pill" ? `2px solid ${brandPri}` : "2px solid transparent",
                borderRadius: variant === "pill" ? 8 : 0,
              }}
            >
              {item}
            </div>
          );
        })}
      </div>
    );
  }

  if (component === "Button") {
    const isTactile = node.surface.shadowToken === "$shadow.tactile";
    const isDarkOverride = node.surface.backgroundToken === "$color.surface.inverse";
    const bgBtn = isDarkOverride
      ? "#272727"
      : variant === "primary"
      ? brandPri
      : variant === "danger"
      ? resolveColorHex("$color.status.danger", theme, doc.tokenOverrides) ?? "#B91C1C"
      : variant === "secondary"
      ? isTactile
        ? "#F5F5F5"
        : subBg
      : "transparent";
    const fgBtn =
      isDarkOverride || variant === "primary" || variant === "danger"
        ? "#FFFFFF"
        : variant === "secondary"
        ? textPri
        : textSec;
    const lipCol = isDarkOverride ? "#080808" : variant === "secondary" ? "#E2E2E2" : "rgba(0,0,0,0.34)";
    const tactileBg =
      isTactile && bgBtn !== "transparent"
        ? `radial-gradient(62.56% 62.56% at 28.14% -10.42%, rgba(255,255,255,${variant === "secondary" && !isDarkOverride ? "0.7" : "0.26"}) 0%, rgba(255,255,255,0) 100%), ${bgBtn}`
        : bgBtn;
    const tactileShadow = isTactile
      ? `inset 0 -3px 0 0 ${lipCol}, inset 0 1px 0 0 rgba(255,255,255,${variant === "secondary" && !isDarkOverride ? "0.8" : "0.3"}), 0 3px 4px rgba(0,0,0,0.14), 0 14px 24px rgba(0,0,0,0.14)`
      : baseStyle.boxShadow;
    return (
      <div
        key={node.id}
        style={{
          ...baseStyle,
          background: tactileBg,
          color: fgBtn,
          border: variant === "secondary" && !isDarkOverride ? `1px solid ${borderDef}` : undefined,
          borderRadius: node.surface.radiusToken ? resolveRadiusPx(node.surface.radiusToken) : 8,
          boxShadow: tactileShadow,
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          fontWeight: 600,
          fontSize: 13,
          padding: "0 16px",
          whiteSpace: "nowrap",
        }}
      >
        {String(props.label ?? "Button")}
      </div>
    );
  }

  if (component === "IconButton") {
    const iconKey = String(props.icon ?? "$icon.sparkle");
    const paths = ICON_PATHS[iconKey] ?? ICON_PATHS["$icon.sparkle"];
    return (
      <div
        key={node.id}
        style={{
          ...baseStyle,
          background: variant === "primary" ? brandPri : subBg,
          border: `1px solid ${borderDef}`,
          borderRadius: 8,
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
        }}
      >
        <svg width={18} height={18} viewBox="0 0 24 24">
          {paths.map((d, i) => (
            <path key={i} d={d} fill="none" stroke={variant === "primary" ? "#FFFFFF" : textPri} strokeWidth={2} />
          ))}
        </svg>
      </div>
    );
  }

  if (component === "Badge") {
    const tokMap: Record<string, [string, string]> = {
      success: ["$color.status.successSoft", "$color.status.successText"],
      warning: ["$color.status.warningSoft", "$color.status.warningText"],
      danger: ["$color.status.dangerSoft", "$color.status.dangerText"],
      info: ["$color.status.infoSoft", "$color.status.infoText"],
    };
    const [bTok, fTok] = tokMap[variant] ?? ["$color.surface.subtle", "$color.text.secondary"];
    const bBg = resolveColorHex(bTok, theme, doc.tokenOverrides) ?? subBg;
    const bFg = resolveColorHex(fTok, theme, doc.tokenOverrides) ?? textSec;
    return (
      <div
        key={node.id}
        style={{
          ...baseStyle,
          background: bBg,
          color: bFg,
          borderRadius: 999,
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          gap: 6,
          padding: "0 10px",
          fontSize: 11,
          fontWeight: 600,
          whiteSpace: "nowrap",
        }}
      >
        {Boolean(props.dot) && (
          <span style={{ width: 6, height: 6, borderRadius: "50%", background: bFg }} />
        )}
        {String(props.label ?? "Badge")}
      </div>
    );
  }

  if (component === "StatCard") {
    const trend = String(props.deltaTrend ?? "flat");
    const deltaCol =
      trend === "up"
        ? resolveColorHex("$color.status.successText", theme, doc.tokenOverrides)
        : trend === "down"
        ? resolveColorHex("$color.status.dangerText", theme, doc.tokenOverrides)
        : textMut;
    return (
      <div
        key={node.id}
        style={{
          ...baseStyle,
          background: bg ?? (variant === "highlighted" ? resolveColorHex("$color.brand.soft", theme, doc.tokenOverrides) : cardBg),
          padding: 16,
          display: "flex",
          flexDirection: "column",
          justifyContent: "space-between",
        }}
      >
        <div style={{ fontSize: 12, fontWeight: 500, color: textMut }}>{String(props.label ?? "")}</div>
        <div className="tabular-nums" style={{ fontSize: 26, fontWeight: 700, color: textPri }}>
          {String(props.value ?? "")}
        </div>
        {props.delta ? (
          <div style={{ fontSize: 12, fontWeight: 600, color: deltaCol }}>{String(props.delta)}</div>
        ) : null}
      </div>
    );
  }

  if (component === "DataTable") {
    const cols = Array.isArray(props.columns) ? (props.columns as string[]) : [];
    const rows = Array.isArray(props.rows) ? (props.rows as string[][]) : [];
    const hasToolbar = (node.kind.slots.toolbar?.length ?? 0) > 0;
    return (
      <div key={node.id} style={{ ...baseStyle, padding: 16 }}>
        {renderKids()}
        <div style={{ marginTop: hasToolbar ? 44 : 0, width: "100%" }}>
          <div
            style={{
              display: "grid",
              gridTemplateColumns: `repeat(${Math.max(cols.length, 1)}, 1fr)`,
              background: subBg,
              borderRadius: 6,
              padding: "9px 12px",
              fontSize: 12,
              fontWeight: 700,
              color: textSec,
            }}
          >
            {cols.map((c, i) => (
              <div key={i}>{c}</div>
            ))}
          </div>
          {rows.map((r, ri) => (
            <div
              key={ri}
              style={{
                display: "grid",
                gridTemplateColumns: `repeat(${Math.max(cols.length, 1)}, 1fr)`,
                borderBottom: `1px solid ${borderDef}`,
                padding: "10px 12px",
                fontSize: 13,
                color: textPri,
              }}
            >
              {r.map((cell, ci) => (
                <div key={ci}>{cell}</div>
              ))}
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (component === "InputField" || component === "SelectField") {
    return (
      <div key={node.id} style={{ ...baseStyle, display: "flex", flexDirection: "column", gap: 5 }}>
        <div style={{ fontSize: 12, fontWeight: 600, color: textPri }}>{String(props.label ?? "Field")}</div>
        <div
          style={{
            height: 38,
            borderRadius: 8,
            border: `1px solid ${variant === "error" ? resolveColorHex("$color.status.danger", theme, doc.tokenOverrides) : borderDef}`,
            background: cardBg,
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            padding: "0 11px",
            fontSize: 13,
            color: textSec,
          }}
        >
          <span>{String(props.value ?? props.placeholder ?? "")}</span>
          {component === "SelectField" && <span style={{ fontSize: 10 }}>▼</span>}
        </div>
        {props.helperText ? <div style={{ fontSize: 11, color: textMut }}>{String(props.helperText)}</div> : null}
      </div>
    );
  }

  if (component === "ToggleControl") {
    const checked = Boolean(props.checked);
    return (
      <div key={node.id} style={{ ...baseStyle, display: "flex", alignItems: "flex-start", gap: 10 }}>
        <div
          style={{
            width: 38,
            height: 22,
            borderRadius: 999,
            background: checked ? brandPri : borderDef,
            position: "relative",
            flexShrink: 0,
            marginTop: 2,
          }}
        >
          <div
            style={{
              width: 16,
              height: 16,
              borderRadius: "50%",
              background: "#FFFFFF",
              position: "absolute",
              top: 3,
              left: checked ? 19 : 3,
            }}
          />
        </div>
        <div>
          <div style={{ fontSize: 13, fontWeight: 600, color: textPri }}>{String(props.label ?? "")}</div>
          {props.description ? <div style={{ fontSize: 11, color: textMut }}>{String(props.description)}</div> : null}
        </div>
      </div>
    );
  }

  if (component === "AlertBanner") {
    const tokMap: Record<string, [string, string, string]> = {
      success: ["$color.status.successSoft", "$color.status.success", "$color.status.successText"],
      warning: ["$color.status.warningSoft", "$color.status.warning", "$color.status.warningText"],
      danger: ["$color.status.dangerSoft", "$color.status.danger", "$color.status.dangerText"],
    };
    const [bTok, sTok, fTok] = tokMap[variant] ?? [
      "$color.status.infoSoft",
      "$color.status.info",
      "$color.status.infoText",
    ];
    const hasActionSlot =
      (node.kind.slots.action?.length ?? 0) > 0 ||
      Object.values(node.kind.slots).some((arr) => arr.length > 0);
    return (
      <div
        key={node.id}
        style={{
          ...baseStyle,
          background: resolveColorHex(bTok, theme, doc.tokenOverrides),
          border: `1px solid ${resolveColorHex(sTok, theme, doc.tokenOverrides)}`,
          borderRadius: 10,
          padding: "12px 16px",
          paddingRight: hasActionSlot ? 110 : 16,
          color: resolveColorHex(fTok, theme, doc.tokenOverrides),
        }}
      >
        <div style={{ fontSize: 14, fontWeight: 700 }}>{String(props.title ?? "Notice")}</div>
        {props.description ? <div style={{ fontSize: 12, marginTop: 2 }}>{String(props.description)}</div> : null}
        {renderKids()}
      </div>
    );
  }

  if (component === "ListItem") {
    const hasSlot = Object.values(node.kind.slots).some((arr) => arr.length > 0);
    return (
      <div
        key={node.id}
        style={{
          ...baseStyle,
          padding: "10px 14px",
          paddingRight: hasSlot ? 110 : 14,
        }}
      >
        <div style={{ fontSize: 13, fontWeight: 600, color: textPri }}>{String(props.title ?? "")}</div>
        {props.subtitle ? <div style={{ fontSize: 11, color: textMut }}>{String(props.subtitle)}</div> : null}
        {renderKids()}
      </div>
    );
  }

  // Card / ModalDialog / Generic slotted container
  return (
    <div key={node.id} style={{ ...baseStyle, background: bg ?? cardBg }}>
      {props.title ? (
        <div style={{ position: "absolute", left: 20, top: 18 }}>
          <div style={{ fontSize: 16, fontWeight: 700, color: textPri }}>{String(props.title)}</div>
          {props.subtitle ? <div style={{ fontSize: 12, color: textMut }}>{String(props.subtitle)}</div> : null}
        </div>
      ) : null}
      {renderKids()}
    </div>
  );
}
