import { DesignNode, ThemeMode } from "../types/design";

export interface ColorTokenDef {
  key: string;
  light: string;
  dark: string;
  role: "background" | "surface" | "overlay" | "border" | "text" | "brand" | "status";
}

export const COLOR_TOKENS: ColorTokenDef[] = [
  { key: "$color.bg.canvas", light: "#F8FAFC", dark: "#0B1120", role: "background" },
  { key: "$color.surface.card", light: "#FFFFFF", dark: "#111827", role: "surface" },
  { key: "$color.surface.subtle", light: "#F1F5F9", dark: "#1E293B", role: "surface" },
  { key: "$color.surface.elevated", light: "#FFFFFF", dark: "#1A2333", role: "surface" },
  { key: "$color.surface.inverse", light: "#0F172A", dark: "#F8FAFC", role: "surface" },
  { key: "$color.surface.glass", light: "#FFFFFFCC", dark: "#111827CC", role: "surface" },
  { key: "$color.overlay.scrim", light: "#0F172A80", dark: "#020617B3", role: "overlay" },
  { key: "$color.border.default", light: "#E2E8F0", dark: "#263244", role: "border" },
  { key: "$color.border.strong", light: "#CBD5E1", dark: "#3B4A61", role: "border" },
  { key: "$color.text.primary", light: "#0F172A", dark: "#F8FAFC", role: "text" },
  { key: "$color.text.secondary", light: "#334155", dark: "#CBD5E1", role: "text" },
  { key: "$color.text.muted", light: "#475569", dark: "#94A3B8", role: "text" },
  { key: "$color.text.onBrand", light: "#FFFFFF", dark: "#FFFFFF", role: "text" },
  { key: "$color.text.inverse", light: "#F8FAFC", dark: "#0F172A", role: "text" },
  { key: "$color.brand.primary", light: "#1D4ED8", dark: "#1D4ED8", role: "brand" },
  { key: "$color.brand.hover", light: "#1E40AF", dark: "#2563EB", role: "brand" },
  { key: "$color.brand.soft", light: "#DBEAFE", dark: "#172554", role: "brand" },
  { key: "$color.brand.text", light: "#1E40AF", dark: "#93C5FD", role: "text" },
  { key: "$color.status.success", light: "#047857", dark: "#047857", role: "status" },
  { key: "$color.status.successSoft", light: "#D1FAE5", dark: "#064E3B", role: "status" },
  { key: "$color.status.successText", light: "#065F46", dark: "#6EE7B7", role: "text" },
  { key: "$color.status.warning", light: "#B45309", dark: "#B45309", role: "status" },
  { key: "$color.status.warningSoft", light: "#FEF3C7", dark: "#451A03", role: "status" },
  { key: "$color.status.warningText", light: "#92400E", dark: "#FCD34D", role: "text" },
  { key: "$color.status.danger", light: "#B91C1C", dark: "#B91C1C", role: "status" },
  { key: "$color.status.dangerSoft", light: "#FEE2E2", dark: "#450A0A", role: "status" },
  { key: "$color.status.dangerText", light: "#991B1B", dark: "#FCA5A5", role: "text" },
  { key: "$color.status.info", light: "#0369A1", dark: "#0369A1", role: "status" },
  { key: "$color.status.infoSoft", light: "#E0F2FE", dark: "#082F49", role: "status" },
  { key: "$color.status.infoText", light: "#075985", dark: "#7DD3FC", role: "text" },
];

export const SPACE_LADDER: { key: string; px: number }[] = [
  { key: "$space.0", px: 0 },
  { key: "$space.1", px: 4 },
  { key: "$space.2", px: 8 },
  { key: "$space.3", px: 12 },
  { key: "$space.4", px: 16 },
  { key: "$space.5", px: 20 },
  { key: "$space.6", px: 24 },
  { key: "$space.8", px: 32 },
  { key: "$space.10", px: 40 },
  { key: "$space.12", px: 48 },
  { key: "$space.16", px: 64 },
];

export const TYPOGRAPHY_LADDER: { key: string; size: number; lineHeight: number; weight: number }[] = [
  { key: "$type.display.xl", size: 64, lineHeight: 68, weight: 500 },
  { key: "$type.display.lg", size: 40, lineHeight: 48, weight: 700 },
  { key: "$type.heading.lg", size: 28, lineHeight: 36, weight: 700 },
  { key: "$type.heading.md", size: 22, lineHeight: 30, weight: 600 },
  { key: "$type.heading.sm", size: 17, lineHeight: 24, weight: 600 },
  { key: "$type.body.lg", size: 16, lineHeight: 24, weight: 400 },
  { key: "$type.body.md", size: 14, lineHeight: 20, weight: 400 },
  { key: "$type.caption", size: 12, lineHeight: 16, weight: 500 },
];

export const RADIUS_LADDER: { key: string; px: number }[] = [
  { key: "$radius.none", px: 0 },
  { key: "$radius.sm", px: 6 },
  { key: "$radius.md", px: 10 },
  { key: "$radius.lg", px: 16 },
  { key: "$radius.xl", px: 24 },
  { key: "$radius.full", px: 9999 },
];

export const SHADOW_LADDER = ["$shadow.none", "$shadow.sm", "$shadow.md", "$shadow.lg", "$shadow.tactile"] as const;

export function resolveColorHex(
  token: string | null | undefined,
  theme: ThemeMode,
  overrides?: Record<string, string>
): string | undefined {
  if (!token) return undefined;
  if (overrides && overrides[token]) return overrides[token];
  const found = COLOR_TOKENS.find((c) => c.key === token);
  if (!found) return undefined;
  return theme === "dark" ? found.dark : found.light;
}

export function resolveSpacePx(token: string | null | undefined): number {
  if (!token) return 0;
  return SPACE_LADDER.find((s) => s.key === token)?.px ?? 0;
}

export function snapPxToSpaceToken(px: number): { key: string; px: number } {
  let best = SPACE_LADDER[0];
  let bestDist = Infinity;
  for (const s of SPACE_LADDER) {
    const d = Math.abs(s.px - px);
    if (d < bestDist) {
      best = s;
      bestDist = d;
    }
  }
  return best;
}

export function resolveRadiusPx(token: string | null | undefined): number {
  if (!token) return 0;
  return RADIUS_LADDER.find((r) => r.key === token)?.px ?? 0;
}

export function resolveShadowCss(token: string | null | undefined, theme: ThemeMode): string | undefined {
  const dark = theme === "dark";
  switch (token) {
    case "$shadow.sm":
      return dark
        ? "0 1px 2px rgba(2,6,23,0.4), 0 1px 3px rgba(2,6,23,0.5)"
        : "0 1px 2px rgba(15,23,42,0.06), 0 1px 3px rgba(15,23,42,0.08)";
    case "$shadow.md":
      return dark
        ? "0 4px 8px -2px rgba(2,6,23,0.5), 0 2px 4px -1px rgba(2,6,23,0.35)"
        : "0 4px 8px -2px rgba(15,23,42,0.08), 0 2px 4px -1px rgba(15,23,42,0.05)";
    case "$shadow.lg":
      return dark
        ? "0 12px 24px -4px rgba(2,6,23,0.65), 0 4px 10px -2px rgba(2,6,23,0.4)"
        : "0 12px 24px -4px rgba(15,23,42,0.12), 0 4px 10px -2px rgba(15,23,42,0.06)";
    case "$shadow.tactile":
      return "inset 0 -3px 0 0 rgba(0,0,0,0.28), inset 0 1px 0 0 rgba(255,255,255,0.35), 0 3px 4px rgba(0,0,0,0.14), 0 12px 20px rgba(0,0,0,0.14)";
    default:
      return undefined;
  }
}

export function parseHexRgba(hex: string): { r: number; g: number; b: number; a: number } {
  const clean = hex.replace("#", "");
  const r = parseInt(clean.slice(0, 2), 16) || 0;
  const g = parseInt(clean.slice(2, 4), 16) || 0;
  const b = parseInt(clean.slice(4, 6), 16) || 0;
  const a = clean.length === 8 ? parseInt(clean.slice(6, 8), 16) / 255 : 1;
  return { r, g, b, a };
}

export function computeContrastRatio(fgHex: string, bgHex: string): number {
  const fg = parseHexRgba(fgHex);
  const bg = parseHexRgba(bgHex);
  const comp = (cFg: number, cBg: number) => Math.round(cFg * fg.a + cBg * (1 - fg.a));
  const eff = { r: comp(fg.r, bg.r), g: comp(fg.g, bg.g), b: comp(fg.b, bg.b) };
  const lum = (c: { r: number; g: number; b: number }) => {
    const ch = (v: number) => {
      const s = v / 255;
      return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
    };
    return 0.2126 * ch(c.r) + 0.7152 * ch(c.g) + 0.0722 * ch(c.b);
  };
  const l1 = lum(eff);
  const l2 = lum(bg);
  return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
}

export function findParentId(nodes: Record<string, DesignNode>, targetId: string): string | null {
  for (const [id, n] of Object.entries(nodes)) {
    if (n.kind.type === "screen" || n.kind.type === "container") {
      if (n.kind.children.includes(targetId)) return id;
    } else if (n.kind.type === "componentInstance") {
      for (const list of Object.values(n.kind.slots)) {
        if (list.includes(targetId)) return id;
      }
    }
  }
  return null;
}

export function effectiveBackgroundHex(
  nodes: Record<string, DesignNode>,
  nodeId: string,
  theme: ThemeMode
): string {
  const chain: string[] = [];
  let cur: string | null = nodeId;
  let guard = 0;
  while (cur && guard < 32) {
    chain.push(cur);
    cur = findParentId(nodes, cur);
    guard++;
  }
  chain.reverse();
  let bgHex = resolveColorHex("$color.bg.canvas", theme) ?? "#F8FAFC";
  for (const id of chain) {
    const n = nodes[id];
    if (!n) continue;
    const tok = n.surface.backgroundToken;
    const hex = resolveColorHex(tok, theme);
    if (hex && hex.length === 7) {
      bgHex = hex;
    }
  }
  return bgHex;
}

export const ICON_PATHS: Record<string, string[]> = {
  "$icon.home": ["M3 10.5L12 3L21 10.5V20C21 20.55 20.55 21 20 21H15V14H9V21H4C3.45 21 3 20.55 3 20V10.5Z"],
  "$icon.dashboard": ["M3 3H10V10H3V3Z", "M14 3H21V10H14V3Z", "M14 14H21V21H14V14Z", "M3 14H10V21H3V14Z"],
  "$icon.search": ["M11 4C7.13 4 4 7.13 4 11C4 14.87 7.13 18 11 18C14.87 18 18 14.87 18 11C18 7.13 14.87 4 11 4Z", "M21 21L16.65 16.65"],
  "$icon.settings": ["M12 8C9.79 8 8 9.79 8 12C8 14.21 9.79 16 12 16C14.21 16 16 14.21 16 12C16 9.79 14.21 8 12 8Z", "M12 2V4M12 20V22M4.93 4.93L6.34 6.34M17.66 17.66L19.07 19.07M2 12H4M20 12H22"],
  "$icon.bell": ["M18 8C18 4.69 15.31 2 12 2C8.69 2 6 4.69 6 8C6 15 3 17 3 17H21C21 17 18 15 18 8Z", "M13.73 21C13.38 21.6 12.73 22 12 22C11.27 22 10.62 21.6 10.27 21"],
  "$icon.check": ["M20 6L9 17L4 12"],
  "$icon.close": ["M18 6L6 18", "M6 6L18 18"],
  "$icon.plus": ["M12 5V19", "M5 12H19"],
  "$icon.download": ["M21 15V19C21 20.1 20.1 21 19 21H5C3.9 21 3 20.1 3 19V15", "M7 10L12 15L17 10", "M12 15V3"],
  "$icon.filter": ["M22 3H2L10 12.46V19L14 21V12.46L22 3Z"],
  "$icon.lock": ["M5 11H19C20.1 11 21 11.9 21 13V20C21 21.1 20.1 22 19 22H5C3.9 22 3 21.1 3 20V13C3 11.9 3.9 11 5 11Z", "M7 11V7C7 4.24 9.24 2 12 2C14.76 2 17 4.24 17 7V11"],
  "$icon.star": ["M12 2L15.09 8.26L22 9.27L17 14.14L18.18 21.02L12 17.77L5.82 21.02L7 14.14L2 9.27L8.91 8.26L12 2Z"],
  "$icon.sparkle": ["M12 2L14.4 9.6L22 12L14.4 14.4L12 22L9.6 14.4L2 12L9.6 9.6L12 2Z"],
};

export const COMPONENT_PRESETS: { name: string; label: string; category: string }[] = [
  { name: "StatCard", label: "Stat Card", category: "Data" },
  { name: "Card", label: "Card Container", category: "Data" },
  { name: "DataTable", label: "Data Table", category: "Data" },
  { name: "ListItem", label: "List Item", category: "Data" },
  { name: "Badge", label: "Status Badge", category: "Data" },
  { name: "Button", label: "Button", category: "Action" },
  { name: "IconButton", label: "Icon Button", category: "Action" },
  { name: "InputField", label: "Input Field", category: "Form" },
  { name: "SelectField", label: "Select Field", category: "Form" },
  { name: "ToggleControl", label: "Toggle Control", category: "Form" },
  { name: "Tabs", label: "Tabs Bar", category: "Nav" },
  { name: "Navbar", label: "Navbar", category: "Nav" },
  { name: "Sidebar", label: "Sidebar", category: "Nav" },
  { name: "AlertBanner", label: "Alert Banner", category: "Feedback" },
  { name: "ModalDialog", label: "Modal Dialog", category: "Feedback" },
];
