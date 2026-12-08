import React, { useEffect, useMemo, useRef, useState } from "react";
import { Lock, Send, Sparkles } from "lucide-react";
import { DesignDocument } from "../types/design";

interface AiCommandBarProps {
  doc: DesignDocument;
  selectedId: string | null;
  busy: boolean;
  stages: { stage: string; status: string; detail: string }[];
  pendingLockApproval: {
    prompt: string;
    lockedNodeIds: string[];
    pendingOps: Record<string, unknown>[];
  } | null;
  onSubmitPrompt: (prompt: string, mentionedIds: string[]) => void;
  onApproveLock: () => void;
  onKeepLocked: () => void;
}

const QUICK_COMMANDS = [
  { label: "仿照 Aigocy 输出 Design System", prompt: "仿照 https://wpriverthemes.com/HTML/aigocy/index.html 输出 design system" },
  { label: "+ 新增统计卡片", prompt: "在 KPI 区域新增一个统计卡片 StatCard" },
  { label: "修改锁定导航栏 (锁协商)", prompt: "修改锁定导航栏 @desktop_navbar 品牌标题" },
  { label: "注入长文案压测 Linter", prompt: "注入超长文案和低对比度测试Linter" },
  { label: "+ 添加矢量动效", prompt: "添加加载旋转矢量动效" },
  { label: "切换暗色主题", prompt: "切换到暗色主题" },
];

export const AiCommandBar: React.FC<AiCommandBarProps> = ({
  doc,
  selectedId,
  busy,
  stages,
  pendingLockApproval,
  onSubmitPrompt,
  onApproveLock,
  onKeepLocked,
}) => {
  const [prompt, setPrompt] = useState("");
  const [showMentions, setShowMentions] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        inputRef.current?.focus();
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, []);

  const mentionCandidates = useMemo(() => {
    const allIds = Object.keys(doc.nodes);
    const atMatch = prompt.match(/@([a-zA-Z0-9_-]*)$/);
    if (!atMatch) return [];
    const q = atMatch[1].toLowerCase();
    return allIds
      .filter((id) => id.toLowerCase().includes(q) || doc.nodes[id].name.toLowerCase().includes(q))
      .slice(0, 6);
  }, [prompt, doc.nodes]);

  const extractMentions = (text: string): string[] => {
    const found: string[] = [];
    const re = /@([a-zA-Z0-9_-]+)/g;
    let m: RegExpExecArray | null;
    while ((m = re.exec(text)) !== null) {
      if (doc.nodes[m[1]]) found.push(m[1]);
    }
    return found;
  };

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!prompt.trim() || busy) return;
    const mentions = extractMentions(prompt);
    onSubmitPrompt(prompt.trim(), mentions);
    setPrompt("");
    setShowMentions(false);
  };

  const insertMention = (id: string) => {
    const replaced = prompt.replace(/@([a-zA-Z0-9_-]*)$/, `@${id} `);
    setPrompt(replaced);
    setShowMentions(false);
    inputRef.current?.focus();
  };

  return (
    <div className="ai-command-dock">
      {pendingLockApproval && (
        <div className="lock-negotiation-bar" id="lock-negotiation-bar">
          <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
            <Lock size={14} />
            AI 试图修改人类锁定子树：{pendingLockApproval.lockedNodeIds.map((i) => `@${i}`).join(", ")}
          </span>
          <div style={{ display: "flex", gap: 6 }}>
            <button id="approve-relock-btn" className="btn btn-primary" onClick={onApproveLock}>
              本次允许并自动重锁
            </button>
            <button id="keep-locked-btn" className="btn" onClick={onKeepLocked}>
              保持锁定
            </button>
          </div>
        </div>
      )}

      {stages.length > 0 && (
        <div style={{ display: "flex", flexWrap: "wrap", gap: 6, fontSize: 11, color: "var(--ui-text-muted)" }}>
          {stages.map((st, idx) => (
            <span
              key={idx}
              style={{
                padding: "2px 7px",
                borderRadius: 999,
                background: "var(--ui-panel-subtle)",
                border: "1px solid var(--ui-border)",
              }}
              title={st.detail}
            >
              <strong>{st.stage}</strong>: {st.status}
            </span>
          ))}
        </div>
      )}

      {showMentions && mentionCandidates.length > 0 && (
        <div
          style={{
            display: "flex",
            flexWrap: "wrap",
            gap: 4,
            padding: "4px 6px",
            background: "var(--ui-panel-subtle)",
            borderRadius: 8,
            border: "1px solid var(--ui-border)",
          }}
        >
          {mentionCandidates.map((id) => (
            <button
              key={id}
              type="button"
              className="token-pill"
              onClick={() => insertMention(id)}
            >
              @{id} · {doc.nodes[id].name}
            </button>
          ))}
        </div>
      )}

      <form className="ai-input-row" onSubmit={handleSubmit}>
        <Sparkles size={16} style={{ color: "var(--ui-accent)", flexShrink: 0 }} />
        <input
          id="ai-command-input"
          ref={inputRef}
          className="ai-input"
          value={prompt}
          placeholder={`Cmd+K AI 指令 (支持 @节点 如 @${selectedId ?? "kpi_grid"})...`}
          onChange={(e) => {
            setPrompt(e.target.value);
            setShowMentions(/@[a-zA-Z0-9_-]*$/.test(e.target.value));
          }}
          disabled={busy}
        />
        <button id="ai-send-btn" type="submit" className="btn btn-primary" disabled={busy || !prompt.trim()}>
          <Send size={13} /> {busy ? "执行中..." : "执行"}
        </button>
      </form>

      <div className="quick-chips">
        {QUICK_COMMANDS.map((cmd) => (
          <button
            key={cmd.label}
            type="button"
            className="chip-btn"
            disabled={busy}
            onClick={() => onSubmitPrompt(cmd.prompt, extractMentions(cmd.prompt))}
          >
            {cmd.label}
          </button>
        ))}
      </div>
    </div>
  );
};
