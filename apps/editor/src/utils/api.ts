import {
  BenchmarkReport,
  DocumentBundle,
  EvaluatedFrame,
  ExportedFile,
  FilmstripResult,
  InteractionState,
  LintReport,
  SnapshotResult,
} from "../types/design";

export interface PatchApplyResponse {
  result: {
    revision: number;
    dryRun: boolean;
    summary: string;
    lintSummary: { errorCount: number; warnCount: number; infoCount: number };
    appliedOps: number;
    affectedNodeIds: string[];
    relockedNodeIds: string[];
  };
  bundle: DocumentBundle;
}

export interface LockedSubtreeErrorPayload {
  errorType: "LockedSubtree";
  lockedNodeIds: string[];
  attemptedOps: number;
  message: string;
}

export interface AiCommandResponse {
  ai: {
    status: "applied" | "needsLockApproval" | "error";
    summary: string;
    stages: { stage: string; status: string; detail: string }[];
    revision: number;
    affectedNodeIds: string[];
    lockedNodeIds?: string[];
    relockedNodeIds?: string[];
    pendingOps?: Record<string, unknown>[];
    lintErrorCount?: number;
    message?: string;
  };
  bundle: DocumentBundle;
}

async function parseJsonResponse<T>(res: Response): Promise<T> {
  const text = await res.text();
  let parsed: unknown;
  try {
    parsed = text ? JSON.parse(text) : null;
  } catch {
    throw new Error(`HTTP ${res.status}: ${text.slice(0, 200)}`);
  }
  if (!res.ok) {
    if (parsed && typeof parsed === "object" && "errorType" in parsed) {
      throw parsed;
    }
    const msg =
      parsed && typeof parsed === "object" && "message" in parsed
        ? String((parsed as { message: unknown }).message)
        : parsed && typeof parsed === "object" && "error" in parsed
        ? String((parsed as { error: unknown }).error)
        : `HTTP ${res.status}: ${text.slice(0, 200)}`;
    throw new Error(msg);
  }
  return parsed as T;
}

export async function fetchDocument(): Promise<DocumentBundle> {
  const res = await fetch("/api/document");
  return parseJsonResponse<DocumentBundle>(res);
}

export async function applyPatch(payload: {
  baseRevision: number;
  summary: string;
  dryRun?: boolean;
  ops: Record<string, unknown>[];
  approvedLockedNodeIds?: string[];
  autoRelock?: boolean;
}): Promise<PatchApplyResponse> {
  const res = await fetch("/api/patch", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });
  return parseJsonResponse<PatchApplyResponse>(res);
}

export async function rollbackRevision(targetRevision: number): Promise<{ revision: number; bundle: DocumentBundle }> {
  const res = await fetch("/api/rollback", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ targetRevision }),
  });
  return parseJsonResponse<{ revision: number; bundle: DocumentBundle }>(res);
}

export async function runAutoHeal(): Promise<{
  report: { initialErrors: number; finalErrors: number; roundsRun: number; appliedPatches: number; stoppedReason: string };
  bundle: DocumentBundle;
}> {
  const res = await fetch("/api/auto-heal", { method: "POST" });
  return parseJsonResponse<{
    report: { initialErrors: number; finalErrors: number; roundsRun: number; appliedPatches: number; stoppedReason: string };
    bundle: DocumentBundle;
  }>(res);
}

export async function validateDesign(nodeId?: string): Promise<LintReport> {
  const res = await fetch("/api/validate", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ nodeId }),
  });
  return parseJsonResponse<LintReport>(res);
}

export async function evaluateMotion(
  state: InteractionState,
  t: number,
  reducedMotion: boolean
): Promise<EvaluatedFrame> {
  const res = await fetch("/api/evaluate-motion", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ state, t, reducedMotion }),
  });
  return parseJsonResponse<EvaluatedFrame>(res);
}

export async function fetchSnapshot(opts: {
  nodeId?: string;
  annotateIssues?: boolean;
  annotateLandmarks?: boolean;
}): Promise<SnapshotResult> {
  const res = await fetch("/api/snapshot", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(opts),
  });
  return parseJsonResponse<SnapshotResult>(res);
}

export async function fetchFilmstrip(opts: {
  nodeId?: string;
  timestamps?: number[];
  state?: InteractionState;
  reducedMotion?: boolean;
}): Promise<FilmstripResult> {
  const res = await fetch("/api/filmstrip", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(opts),
  });
  return parseJsonResponse<FilmstripResult>(res);
}

export async function fetchExport(target: "all" | "react" | "motion" | "lottie" = "all"): Promise<{
  react: ExportedFile[];
  motion: ExportedFile[];
  lottie: ExportedFile[];
}> {
  const res = await fetch("/api/export", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ target }),
  });
  return parseJsonResponse<{
    react: ExportedFile[];
    motion: ExportedFile[];
    lottie: ExportedFile[];
  }>(res);
}

export async function sendAiCommand(payload: {
  prompt: string;
  selectedNodeId?: string | null;
  mentionedNodeIds?: string[];
  approvedLockedNodeIds?: string[];
  autoRelock?: boolean;
  pendingOps?: Record<string, unknown>[];
}): Promise<AiCommandResponse> {
  const res = await fetch("/api/ai/command", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });
  return parseJsonResponse<AiCommandResponse>(res);
}

export async function runBenchmarks(): Promise<BenchmarkReport> {
  const res = await fetch("/api/benchmarks/run", { method: "POST" });
  return parseJsonResponse<BenchmarkReport>(res);
}
