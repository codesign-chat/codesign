export type ThemeMode = "light" | "dark";
export type ViewportPreset = "mobile" | "tablet" | "desktop";
export type InteractionState = "default" | "hover" | "press" | "focus" | "active";
export type EditorMode = "design" | "motion" | "code";
export type BreakpointView = "desktop" | "tablet" | "mobile" | "multi";

export type SizingConstraint =
  | { mode: "hug" }
  | { mode: "fill" }
  | { mode: "fixed"; value: number };

export interface PaddingTokens {
  top: string;
  right: string;
  bottom: string;
  left: string;
}

export interface OverlayPosition {
  anchor: "topRight" | "topLeft" | "bottomRight" | "bottomLeft" | "center";
  offsetXToken: string;
  offsetYToken: string;
}

export interface LayoutStyle {
  mode: "flex" | "grid";
  direction: "row" | "column";
  wrap: boolean;
  gapToken: string;
  padding: PaddingTokens;
  width: SizingConstraint;
  height: SizingConstraint;
  minWidth?: number | null;
  maxWidth?: number | null;
  minHeight?: number | null;
  maxHeight?: number | null;
  alignItems: "start" | "center" | "end" | "stretch";
  justifyContent: "start" | "center" | "end" | "spaceBetween";
  gridColumns?: number | null;
  overflow: "visible" | "clip" | "scroll";
  overlay?: OverlayPosition | null;
}

export interface SurfaceStyle {
  backgroundToken?: string | null;
  backgroundImage?: string | null;
  borderToken?: string | null;
  borderWidth?: number | null;
  radiusToken?: string | null;
  shadowToken?: string | null;
  blurToken?: string | null;
  opacity?: number | null;
}

export interface StateStyleOverride {
  backgroundToken?: string | null;
  borderToken?: string | null;
  textColorToken?: string | null;
  shadowToken?: string | null;
  scale?: number | null;
  translateX?: number | null;
  translateY?: number | null;
  rotateDeg?: number | null;
  opacity?: number | null;
}

export interface NodeInteraction {
  states: Record<string, StateStyleOverride>;
  onClick?: Record<string, unknown> | null;
  transition: { durationToken: string; easingToken: string };
}

export type PrimitiveShape =
  | { shape: "rect"; x: number; y: number; width: number; height: number; rx?: number }
  | { shape: "circle"; cx: number; cy: number; r: number }
  | { shape: "ellipse"; cx: number; cy: number; rx: number; ry: number }
  | { shape: "polygon"; cx: number; cy: number; radius: number; sides: number }
  | { shape: "star"; cx: number; cy: number; outerRadius: number; innerRadius: number; points: number };

export type BooleanOp = "union" | "subtract" | "intersect" | "exclude";

export type NodeKind =
  | {
      type: "screen";
      viewport: ViewportPreset;
      width: number;
      minHeight: number;
      responsiveGroup?: string | null;
      children: string[];
    }
  | { type: "container"; children: string[] }
  | {
      type: "componentInstance";
      component: string;
      variant: string;
      props: Record<string, unknown>;
      slots: Record<string, string[]>;
    }
  | {
      type: "text";
      content: string;
      typographyToken: string;
      colorToken: string;
      maxLines?: number | null;
      align?: string | null;
    }
  | {
      type: "media";
      mediaKind: "image" | "avatar";
      aspectRatio: "1:1" | "16:9" | "4:3" | "3:2";
      alt: string;
      src?: string | null;
      initials?: string | null;
      accentToken?: string | null;
      radiusToken?: string | null;
    }
  | {
      type: "vector";
      assetKey: string;
      size: number;
      colorToken?: string | null;
    }
  | {
      type: "booleanGroup";
      op: BooleanOp;
      shapes: PrimitiveShape[];
      fillToken: string;
      strokeToken?: string | null;
      width: number;
      height: number;
    };

export interface DesignNode {
  id: string;
  name: string;
  semanticRole: string;
  lockedByHuman: boolean;
  sharedId?: string | null;
  layout: LayoutStyle;
  surface: SurfaceStyle;
  interaction?: NodeInteraction | null;
  kind: NodeKind;
}

export interface ChoreographyItem {
  nodeId: string;
  preset: string;
  durationToken: string;
  easingToken: string;
  delayMs: number;
  loopInfinite: boolean;
}

export interface ChoreographyTrack {
  id: string;
  screenId: string;
  name: string;
  mode: "parallel" | "sequence" | "stagger";
  staggerToken?: string | null;
  items: ChoreographyItem[];
}

export interface VectorPartKeyframe {
  at: number;
  rotateDeg?: number | null;
  scale?: number | null;
  translateX?: number | null;
  translateY?: number | null;
  opacity?: number | null;
  trimStart?: number | null;
  trimEnd?: number | null;
  morphTo?: string | null;
}

export interface VectorPartTrack {
  partId: string;
  keyframes: VectorPartKeyframe[];
  durationToken: string;
  easingToken: string;
  loopInfinite: boolean;
}

export interface VectorRigAnimation {
  nodeId: string;
  tracks: VectorPartTrack[];
}

export interface DesignDocument {
  id: string;
  name: string;
  version: string;
  revision: number;
  theme: ThemeMode;
  tokenOverrides?: Record<string, string>;
  rootScreenIds: string[];
  nodes: Record<string, DesignNode>;
  motion: {
    choreographyTracks: ChoreographyTrack[];
    vectorAnimations: VectorRigAnimation[];
  };
}

export interface RectBox {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface ComputedBox extends RectBox {
  paintBounds: RectBox;
  screenId: string;
  parentId?: string | null;
  depth: number;
}

export interface BakedBooleanPath {
  svgPath: string;
  area: number;
  bounds: RectBox;
  isEmpty: boolean;
  contentHash: number;
  contourCount: number;
}

export interface TextLayoutMetrics {
  lines: string[];
  lineCount: number;
  naturalWidth: number;
  naturalHeight: number;
  width: number;
  height: number;
  clipped: boolean;
}

export interface LayoutResult {
  boxes: Record<string, ComputedBox>;
  textMetrics: Record<string, TextLayoutMetrics>;
  bakedBooleans: Record<string, BakedBooleanPath>;
  screenBounds: Record<string, RectBox>;
}

export interface LintIssue {
  id: string;
  ruleId: string;
  severity: "info" | "warn" | "error";
  nodeId: string;
  screenId: string;
  message: string;
  details: Record<string, unknown>;
  suggestedPatch?: Record<string, unknown>[];
}

export interface LintReport {
  errorCount: number;
  warnCount: number;
  infoCount: number;
  issues: LintIssue[];
}

export interface RevisionEntry {
  revision: number;
  summary: string;
  ops: Record<string, unknown>[];
  lintSummary: {
    errorCount: number;
    warnCount: number;
    infoCount: number;
  };
}

export interface DocumentBundle {
  document: DesignDocument;
  layout: LayoutResult;
  lint: LintReport;
  history: RevisionEntry[];
  designSystem: {
    tokens: Record<string, unknown>;
    breakpoints: Record<string, number>;
    componentSummaries: string[];
    icons: unknown;
    vectorRigs: string[];
  };
}

export interface NodeFrameTransform {
  translateX: number;
  translateY: number;
  scale: number;
  rotateDeg: number;
  opacity: number;
  overrideBackgroundToken?: string | null;
  overrideBorderToken?: string | null;
  overrideTextColorToken?: string | null;
  overrideShadowToken?: string | null;
}

export interface VectorPartFrame {
  partId: string;
  pivot: [number, number];
  pathD: string;
  rotateDeg: number;
  scale: number;
  translateX: number;
  translateY: number;
  opacity: number;
  trimStart: number;
  trimEnd: number;
}

export interface EvaluatedFrame {
  t: number;
  activeState: InteractionState;
  reducedMotion: boolean;
  nodeTransforms: Record<string, NodeFrameTransform>;
  vectorParts: Record<string, VectorPartFrame[]>;
}

export interface ExportedFile {
  path: string;
  language: string;
  content: string;
}

export interface SnapshotResult {
  width: number;
  height: number;
  svg: string;
  pngBase64: string;
  slices: {
    index: number;
    offsetY: number;
    width: number;
    height: number;
    pngBase64: string;
  }[];
  annotations: {
    markerId: string;
    mode: string;
    nodeId: string;
    label: string;
    severity?: string | null;
    targetBox: RectBox;
    badgeBox: RectBox;
    slotUsed: string;
  }[];
}

export interface FilmstripResult {
  width: number;
  height: number;
  pngBase64: string;
  frames: { t: number; offsetX: number; width: number; height: number }[];
}

export interface BenchmarkReport {
  totalCases: number;
  runsPerCase: number;
  totalRuns: number;
  gates: {
    schemaFirstPassRate: number;
    schemaGatePassed: boolean;
    initialLintZeroRate: number;
    initialLintGatePassed: boolean;
    finalLintZeroRate: number;
    finalLintGatePassed: boolean;
    astCoverageRate: number;
    astGatePassed: boolean;
    visualMeanScore: number;
    visualGatePassed: boolean;
    lockViolationRate: number;
    lockGatePassed: boolean;
    passCubedRate: number;
    passCubedGatePassed: boolean;
    allGatesPassed: boolean;
  };
  cases: {
    id: string;
    title: string;
    category: string;
    passCubed: boolean;
    runs: {
      runIndex: number;
      schemaFirstPassValid: boolean;
      initialLintZero: boolean;
      finalLintZero: boolean;
      astCoverage: number;
      visualScore: number;
      lockViolation: boolean;
      passed: boolean;
    }[];
  }[];
}
