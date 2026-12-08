import React, { useEffect, useState } from "react";
import { Check, Copy, Download } from "lucide-react";
import { ExportedFile } from "../types/design";
import { fetchExport } from "../utils/api";

interface CodeExportViewProps {
  revision: number;
}

export const CodeExportView: React.FC<CodeExportViewProps> = ({ revision }) => {
  const [target, setTarget] = useState<"react" | "motion" | "lottie">("react");
  const [files, setFiles] = useState<{ react: ExportedFile[]; motion: ExportedFile[]; lottie: ExportedFile[] }>({
    react: [],
    motion: [],
    lottie: [],
  });
  const [selectedPath, setSelectedPath] = useState<string>("");
  const [copied, setCopied] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    setError(null);
    fetchExport("all")
      .then((data) => {
        if (!active) return;
        setFiles(data);
        const list = data[target];
        if (list.length > 0 && !list.some((f) => f.path === selectedPath)) {
          setSelectedPath(list[0].path);
        }
      })
      .catch((e) => {
        if (active) setError(e instanceof Error ? e.message : String(e));
      });
    return () => {
      active = false;
    };
  }, [revision]);

  const currentList = files[target] ?? [];
  const activeFile = currentList.find((f) => f.path === selectedPath) ?? currentList[0];

  const handleCopy = () => {
    if (!activeFile) return;
    navigator.clipboard?.writeText(activeFile.content);
    setCopied(true);
    setTimeout(() => setCopied(false), 1200);
  };

  const handleDownloadBundle = () => {
    const blob = new Blob([JSON.stringify(files, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `codesign-export-r${revision}.json`;
    a.click();
    URL.revokeObjectURL(url);
  };

  return (
    <div style={{ flex: 1, minHeight: 0, display: "flex", flexDirection: "column", background: "var(--ui-bg)" }}>
      <div
        style={{
          padding: "10px 16px",
          borderBottom: "1px solid var(--ui-border)",
          background: "var(--ui-panel)",
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
        }}
      >
        <div className="segmented">
          <button
            id="export-tab-react"
            className={`seg-btn ${target === "react" ? "active" : ""}`}
            onClick={() => {
              setTarget("react");
              if (files.react[0]) setSelectedPath(files.react[0].path);
            }}
          >
            React + Tailwind v4 ({files.react.length})
          </button>
          <button
            id="export-tab-motion"
            className={`seg-btn ${target === "motion" ? "active" : ""}`}
            onClick={() => {
              setTarget("motion");
              if (files.motion[0]) setSelectedPath(files.motion[0].path);
            }}
          >
            motion/react ({files.motion.length})
          </button>
          <button
            id="export-tab-lottie"
            className={`seg-btn ${target === "lottie" ? "active" : ""}`}
            onClick={() => {
              setTarget("lottie");
              if (files.lottie[0]) setSelectedPath(files.lottie[0].path);
            }}
          >
            Lottie JSON 5.7+ ({files.lottie.length})
          </button>
        </div>

        <div style={{ display: "flex", gap: 8 }}>
          <button className="btn" onClick={handleCopy} disabled={!activeFile}>
            {copied ? <Check size={13} /> : <Copy size={13} />}
            {copied ? "Copied" : "Copy File"}
          </button>
          <button className="btn btn-primary" onClick={handleDownloadBundle}>
            <Download size={13} /> Download Bundle JSON
          </button>
        </div>
      </div>

      <div style={{ flex: 1, minHeight: 0, display: "flex" }}>
        <div
          style={{
            width: 280,
            borderRight: "1px solid var(--ui-border)",
            background: "var(--ui-panel)",
            padding: 10,
            overflowY: "auto",
          }}
        >
          <div className="insp-title">
            <span>Compiled AST Artifacts (Zero LLM)</span>
          </div>
          {currentList.map((f) => (
            <button
              key={f.path}
              className={`tree-row ${activeFile?.path === f.path ? "selected" : ""}`}
              style={{ width: "100%", textAlign: "left", background: activeFile?.path === f.path ? undefined : "transparent" }}
              onClick={() => setSelectedPath(f.path)}
            >
              <span style={{ fontFamily: "var(--ui-font-mono)", fontSize: 11 }}>{f.path}</span>
            </button>
          ))}
        </div>

        <div style={{ flex: 1, minWidth: 0, overflow: "auto", padding: 16, background: "#0B1120", color: "#E2E8F0" }}>
          {error ? (
            <div style={{ padding: 14, borderRadius: 8, background: "rgba(185, 28, 28, 0.25)", color: "#FECACA", fontSize: 12 }}>
              Export failed: {error}
            </div>
          ) : activeFile ? (
            <pre
              id="exported-code-pre"
              style={{
                margin: 0,
                fontFamily: "var(--ui-font-mono)",
                fontSize: 12,
                lineHeight: 1.55,
                whiteSpace: "pre-wrap",
              }}
            >
              {activeFile.content}
            </pre>
          ) : (
            <div>No artifacts for selected target.</div>
          )}
        </div>
      </div>
    </div>
  );
};
