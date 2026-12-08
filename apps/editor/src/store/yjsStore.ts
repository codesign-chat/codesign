import * as Y from "yjs";
import { DesignDocument, DesignNode } from "../types/design";

/**
 * Yjs Flat Graph & Atomic AI Undo Store (Section 9.1):
 * - Uses flat `nodes` (Y.Map) and `childrenMap` (Y.Map<string[]>) to avoid deep-clone overhead.
 * - Wraps every AI `apply_patch` batch inside a single `ydoc.transact(..., 'ai-mcp-tx')`
 *   bracketed by `undoManager.stopCapturing()` so an entire AI generation undoes in ONE Cmd+Z!
 */
export class CodesignYjsStore {
  public readonly ydoc: Y.Doc;
  public readonly meta: Y.Map<unknown>;
  public readonly nodes: Y.Map<string>;
  public readonly childrenMap: Y.Map<string>;
  public readonly undoManager: Y.UndoManager;
  private ws: WebSocket | null = null;

  constructor() {
    this.ydoc = new Y.Doc();
    this.meta = this.ydoc.getMap("meta");
    this.nodes = this.ydoc.getMap("nodes");
    this.childrenMap = this.ydoc.getMap("childrenMap");
    this.undoManager = new Y.UndoManager([this.meta, this.nodes, this.childrenMap], {
      trackedOrigins: new Set(["editor-tx", "ai-mcp-tx"]),
      captureTimeout: 400,
    });
  }

  public syncFromDocument(doc: DesignDocument, origin: "init" | "editor-tx" | "ai-mcp-tx" = "init"): void {
    const isAi = origin === "ai-mcp-tx";
    if (isAi) {
      this.undoManager.stopCapturing();
    }

    this.ydoc.transact(() => {
      this.meta.set("revision", doc.revision);
      this.meta.set("theme", doc.theme);
      this.meta.set("rootScreenIds", JSON.stringify(doc.rootScreenIds));

      const docIds = new Set(Object.keys(doc.nodes));
      for (const existingKey of Array.from(this.nodes.keys())) {
        if (!docIds.has(existingKey)) {
          this.nodes.delete(existingKey);
          this.childrenMap.delete(existingKey);
        }
      }

      for (const [id, node] of Object.entries(doc.nodes)) {
        const serialized = JSON.stringify(node);
        if (this.nodes.get(id) !== serialized) {
          this.nodes.set(id, serialized);
        }
        const childList = extractChildIds(node);
        const childSer = JSON.stringify(childList);
        if (this.childrenMap.get(id) !== childSer) {
          this.childrenMap.set(id, childSer);
        }
      }
    }, origin);

    if (isAi) {
      this.undoManager.stopCapturing();
    }
  }

  public getRevisionFromYjs(): number {
    return (this.meta.get("revision") as number) ?? 1;
  }

  public canUndo(): boolean {
    return this.undoManager.undoStack.length > 0;
  }

  public canRedo(): boolean {
    return this.undoManager.redoStack.length > 0;
  }

  public connectWebSocket(onServerRevision: (rev: number, source: string) => void): () => void {
    const proto = window.location.protocol === "https:" ? "wss:" : "ws:";
    const url = `${proto}//${window.location.host}/ws/collab`;
    const ws = new WebSocket(url);
    ws.binaryType = "arraybuffer";
    this.ws = ws;

    const updateHandler = (update: Uint8Array, origin: unknown) => {
      if (origin !== "remote" && ws.readyState === WebSocket.OPEN) {
        ws.send(update);
      }
    };
    this.ydoc.on("update", updateHandler);

    ws.onmessage = (ev) => {
      if (typeof ev.data === "string") {
        try {
          const parsed = JSON.parse(ev.data);
          if (parsed.type === "engine_revision") {
            onServerRevision(parsed.revision, parsed.source ?? "remote");
          }
        } catch {
          // ignore
        }
      } else if (ev.data instanceof ArrayBuffer) {
        Y.applyUpdate(this.ydoc, new Uint8Array(ev.data), "remote");
      }
    };

    return () => {
      this.ydoc.off("update", updateHandler);
      if (this.ws === ws) {
        this.ws = null;
      }
      ws.close();
    };
  }
}

function extractChildIds(node: DesignNode): string[] {
  if (node.kind.type === "screen" || node.kind.type === "container") {
    return node.kind.children;
  }
  if (node.kind.type === "componentInstance") {
    return Object.values(node.kind.slots).flat();
  }
  return [];
}
