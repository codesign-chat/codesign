import fs from "node:fs";
import path from "node:path";
import { DesignSystemSpecSchema, } from "./types.js";
const DEFAULT_LIGHT_COLORS = {
    "$color.bg.canvas": { hex: "#F8FAFC", role: "background" },
    "$color.surface.card": { hex: "#FFFFFF", role: "surface" },
    "$color.surface.subtle": { hex: "#F1F5F9", role: "surface" },
    "$color.surface.elevated": { hex: "#FFFFFF", role: "surface" },
    "$color.surface.inverse": { hex: "#0F172A", role: "surface" },
    "$color.surface.glass": { hex: "#FFFFFFCC", role: "surface" },
    "$color.overlay.scrim": { hex: "#0F172A80", role: "overlay" },
    "$color.border.default": { hex: "#E2E8F0", role: "border" },
    "$color.border.strong": { hex: "#CBD5E1", role: "border" },
    "$color.text.primary": { hex: "#0F172A", role: "text" },
    "$color.text.secondary": { hex: "#334155", role: "text" },
    "$color.text.muted": { hex: "#475569", role: "text" },
    "$color.text.onBrand": { hex: "#FFFFFF", role: "text" },
    "$color.text.inverse": { hex: "#F8FAFC", role: "text" },
    "$color.brand.primary": { hex: "#1D4ED8", role: "brand" },
    "$color.brand.hover": { hex: "#1E40AF", role: "brand" },
    "$color.brand.soft": { hex: "#DBEAFE", role: "brand" },
    "$color.brand.text": { hex: "#1E40AF", role: "text" },
    "$color.status.success": { hex: "#047857", role: "status" },
    "$color.status.successSoft": { hex: "#D1FAE5", role: "status" },
    "$color.status.successText": { hex: "#065F46", role: "text" },
    "$color.status.warning": { hex: "#B45309", role: "status" },
    "$color.status.warningSoft": { hex: "#FEF3C7", role: "status" },
    "$color.status.warningText": { hex: "#92400E", role: "text" },
    "$color.status.danger": { hex: "#B91C1C", role: "status" },
    "$color.status.dangerSoft": { hex: "#FEE2E2", role: "status" },
    "$color.status.dangerText": { hex: "#991B1B", role: "text" },
    "$color.status.info": { hex: "#0369A1", role: "status" },
    "$color.status.infoSoft": { hex: "#E0F2FE", role: "status" },
    "$color.status.infoText": { hex: "#075985", role: "text" },
};
const DEFAULT_DARK_COLORS = {
    "$color.bg.canvas": "#0B1120",
    "$color.surface.card": "#111827",
    "$color.surface.subtle": "#1E293B",
    "$color.surface.elevated": "#1A2333",
    "$color.surface.inverse": "#F8FAFC",
    "$color.surface.glass": "#111827CC",
    "$color.overlay.scrim": "#020617B3",
    "$color.border.default": "#263244",
    "$color.border.strong": "#3B4A61",
    "$color.text.primary": "#F8FAFC",
    "$color.text.secondary": "#CBD5E1",
    "$color.text.muted": "#94A3B8",
    "$color.text.onBrand": "#FFFFFF",
    "$color.text.inverse": "#0F172A",
    "$color.brand.primary": "#1D4ED8",
    "$color.brand.hover": "#2563EB",
    "$color.brand.soft": "#172554",
    "$color.brand.text": "#93C5FD",
    "$color.status.success": "#047857",
    "$color.status.successSoft": "#064E3B",
    "$color.status.successText": "#6EE7B7",
    "$color.status.warning": "#B45309",
    "$color.status.warningSoft": "#451A03",
    "$color.status.warningText": "#FCD34D",
    "$color.status.danger": "#B91C1C",
    "$color.status.dangerSoft": "#450A0A",
    "$color.status.dangerText": "#FCA5A5",
    "$color.status.info": "#0369A1",
    "$color.status.infoSoft": "#082F49",
    "$color.status.infoText": "#7DD3FC",
};
const SEMANTIC_NORMALIZATION_MAP = {
    "background": "$color.bg.canvas",
    "bg": "$color.bg.canvas",
    "bg-canvas": "$color.bg.canvas",
    "canvas": "$color.bg.canvas",
    "body": "$color.bg.canvas",
    "card": "$color.surface.card",
    "surface": "$color.surface.card",
    "surface-card": "$color.surface.card",
    "muted": "$color.surface.subtle",
    "surface-subtle": "$color.surface.subtle",
    "secondary": "$color.surface.subtle",
    "popover": "$color.surface.elevated",
    "surface-elevated": "$color.surface.elevated",
    "inverse": "$color.surface.inverse",
    "surface-inverse": "$color.surface.inverse",
    "foreground": "$color.text.primary",
    "text": "$color.text.primary",
    "text-primary": "$color.text.primary",
    "card-foreground": "$color.text.primary",
    "secondary-foreground": "$color.text.secondary",
    "text-secondary": "$color.text.secondary",
    "muted-foreground": "$color.text.muted",
    "text-muted": "$color.text.muted",
    "primary-foreground": "$color.text.onBrand",
    "text-onbrand": "$color.text.onBrand",
    "primary": "$color.brand.primary",
    "brand": "$color.brand.primary",
    "brand-primary": "$color.brand.primary",
    "accent": "$color.brand.soft",
    "brand-soft": "$color.brand.soft",
    "accent-foreground": "$color.brand.text",
    "brand-text": "$color.brand.text",
    "border": "$color.border.default",
    "border-default": "$color.border.default",
    "input": "$color.border.strong",
    "border-strong": "$color.border.strong",
    "destructive": "$color.status.danger",
    "danger": "$color.status.danger",
    "status-danger": "$color.status.danger",
    "success": "$color.status.success",
    "status-success": "$color.status.success",
    "warning": "$color.status.warning",
    "status-warning": "$color.status.warning",
    "info": "$color.status.info",
    "status-info": "$color.status.info",
};
function parseHexRgba(hex) {
    const clean = hex.trim().replace(/^#/, "");
    if (clean.length === 3) {
        const r = parseInt(clean[0] + clean[0], 16);
        const g = parseInt(clean[1] + clean[1], 16);
        const b = parseInt(clean[2] + clean[2], 16);
        if (Number.isNaN(r) || Number.isNaN(g) || Number.isNaN(b))
            return null;
        return { r, g, b, a: 1 };
    }
    if (clean.length === 6 || clean.length === 8) {
        const r = parseInt(clean.slice(0, 2), 16);
        const g = parseInt(clean.slice(2, 4), 16);
        const b = parseInt(clean.slice(4, 6), 16);
        const a = clean.length === 8 ? parseInt(clean.slice(6, 8), 16) / 255 : 1;
        if (Number.isNaN(r) || Number.isNaN(g) || Number.isNaN(b) || Number.isNaN(a))
            return null;
        return { r, g, b, a };
    }
    return null;
}
function normalizeColorValue(raw) {
    const s = raw.trim();
    if (s.startsWith("#")) {
        const parsed = parseHexRgba(s);
        if (!parsed)
            return null;
        const toHex = (n) => Math.round(Math.max(0, Math.min(255, n))).toString(16).padStart(2, "0").toUpperCase();
        if (parsed.a >= 0.999) {
            return `#${toHex(parsed.r)}${toHex(parsed.g)}${toHex(parsed.b)}`;
        }
        return `#${toHex(parsed.r)}${toHex(parsed.g)}${toHex(parsed.b)}${toHex(parsed.a * 255)}`;
    }
    const rgbMatch = s.match(/^rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)(?:\s*,\s*([0-9.]+))?\s*\)$/i);
    if (rgbMatch) {
        const r = Number(rgbMatch[1]);
        const g = Number(rgbMatch[2]);
        const b = Number(rgbMatch[3]);
        const a = rgbMatch[4] !== undefined ? Number(rgbMatch[4]) : 1;
        const toHex = (n) => Math.round(Math.max(0, Math.min(255, n))).toString(16).padStart(2, "0").toUpperCase();
        return a >= 0.999
            ? `#${toHex(r)}${toHex(g)}${toHex(b)}`
            : `#${toHex(r)}${toHex(g)}${toHex(b)}${toHex(a * 255)}`;
    }
    return null;
}
function linearize(c) {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
}
function relativeLuminance(c) {
    return 0.2126 * linearize(c.r) + 0.7152 * linearize(c.g) + 0.0722 * linearize(c.b);
}
function compositeOver(fg, bg) {
    const a = fg.a;
    return {
        r: Math.round(fg.r * a + bg.r * (1 - a)),
        g: Math.round(fg.g * a + bg.g * (1 - a)),
        b: Math.round(fg.b * a + bg.b * (1 - a)),
        a: 1,
    };
}
export function wcagContrastRatio(fgHex, bgHex) {
    const fg = parseHexRgba(fgHex);
    const bg = parseHexRgba(bgHex);
    if (!fg || !bg)
        return 1;
    const effFg = fg.a < 0.999 ? compositeOver(fg, bg) : fg;
    const l1 = relativeLuminance(effFg);
    const l2 = relativeLuminance(bg);
    return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
}
// Pure sRGB <-> OKLCH helpers for deterministic luminance clamping
function srgbToOklch(hex) {
    const rgb = parseHexRgba(hex) ?? { r: 15, g: 23, b: 42, a: 1 };
    const r = linearize(rgb.r);
    const g = linearize(rgb.g);
    const b = linearize(rgb.b);
    const l_ = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
    const m_ = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
    const s_ = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
    const L = 0.2104542553 * l_ + 0.793617785 * m_ - 0.0040720468 * s_;
    const a = 1.9779984951 * l_ - 2.428592205 * m_ + 0.4505937099 * s_;
    const bv = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.808675766 * s_;
    const C = Math.sqrt(a * a + bv * bv);
    let H = (Math.atan2(bv, a) * 180) / Math.PI;
    if (H < 0)
        H += 360;
    return { l: L, c: C, h: H };
}
function oklchToHex(l, c, h) {
    const rad = (h * Math.PI) / 180;
    const a = c * Math.cos(rad);
    const b = c * Math.sin(rad);
    const l_ = l + 0.3963377774 * a + 0.2158037573 * b;
    const m_ = l - 0.1055613458 * a - 0.0638541728 * b;
    const s_ = l - 0.0894841775 * a - 1.291485548 * b;
    const lv = l_ * l_ * l_;
    const mv = m_ * m_ * m_;
    const sv = s_ * s_ * s_;
    const rl = +4.0767416621 * lv - 3.3077115913 * mv + 0.2309699292 * sv;
    const gl = -1.2684380046 * lv + 2.6097574011 * mv - 0.3413193965 * sv;
    const bl = -0.0041960863 * lv - 0.7034186147 * mv + 1.707614701 * sv;
    const toSrgb = (v) => {
        const clamped = Math.max(0, Math.min(1, v));
        const gamma = clamped <= 0.0031308 ? 12.92 * clamped : 1.055 * Math.pow(clamped, 1 / 2.4) - 0.055;
        return Math.round(Math.max(0, Math.min(255, gamma * 255)));
    };
    const hx = (n) => n.toString(16).padStart(2, "0").toUpperCase();
    return `#${hx(toSrgb(rl))}${hx(toSrgb(gl))}${hx(toSrgb(bl))}`;
}
export function clampTextContrast(fgHex, bgHex, minRatio = 4.6) {
    if (wcagContrastRatio(fgHex, bgHex) >= minRatio) {
        return fgHex;
    }
    const bgRgb = parseHexRgba(bgHex) ?? { r: 255, g: 255, b: 255, a: 1 };
    const bgLum = relativeLuminance(bgRgb);
    const { l, c, h } = srgbToOklch(fgHex);
    const goDarker = bgLum > 0.18;
    let bestHex = goDarker ? "#09090B" : "#F8FAFC";
    let bestRatio = wcagContrastRatio(bestHex, bgHex);
    for (let step = 0; step <= 40; step++) {
        const t = step / 40;
        const candL = goDarker ? l * (1 - t) : l + (1 - l) * t;
        const candC = c * (1 - t * 0.45);
        const cand = oklchToHex(candL, candC, h);
        const ratio = wcagContrastRatio(cand, bgHex);
        if (ratio >= minRatio) {
            return cand;
        }
        if (ratio > bestRatio) {
            bestRatio = ratio;
            bestHex = cand;
        }
    }
    return bestHex;
}
function normalizeRawKey(raw) {
    return raw
        .trim()
        .replace(/^--/, "")
        .replace(/^color[-_.]/i, "")
        .replace(/[._\s]+/g, "-")
        .toLowerCase();
}
function mapKeyToSemanticOrExt(rawKey) {
    if (rawKey.startsWith("$color.")) {
        return { key: rawKey, isExt: rawKey.startsWith("$color.ext.") };
    }
    const norm = normalizeRawKey(rawKey);
    const direct = SEMANTIC_NORMALIZATION_MAP[norm];
    if (direct) {
        return { key: direct, isExt: false };
    }
    const cleanExt = norm.replace(/[^a-z0-9-]/g, "-").replace(/-+/g, "-");
    return { key: `$color.ext.${cleanExt}`, isExt: true };
}
function isPlainObject(v) {
    return typeof v === "object" && v !== null && !Array.isArray(v);
}
function parseDtcgFigmaJson(content) {
    const light = {};
    const dark = {};
    const spacePx = {};
    const radiusPx = {};
    const warnings = [];
    const rootUnknown = JSON.parse(content);
    if (!isPlainObject(rootUnknown)) {
        throw new Error("Invalid Figma/DTCG JSON: root must be an object");
    }
    // Build flat raw map first for alias resolution like `{color.neutral.900}`
    const rawIndex = {};
    const collectRaw = (obj, pathParts) => {
        for (const [k, val] of Object.entries(obj)) {
            if (k.startsWith("$"))
                continue;
            if (isPlainObject(val)) {
                const valField = val.$value ?? val.value;
                if (typeof valField === "string" || typeof valField === "number") {
                    rawIndex[[...pathParts, k].join(".")] = String(valField);
                }
                else {
                    collectRaw(val, [...pathParts, k]);
                }
            }
        }
    };
    collectRaw(rootUnknown, []);
    const resolveAlias = (v, depth = 0) => {
        if (depth > 8)
            return v;
        const m = v.trim().match(/^\{([a-zA-Z0-9_.-]+)\}$/);
        if (!m)
            return v;
        const target = rawIndex[m[1]];
        return target !== undefined ? resolveAlias(target, depth + 1) : v;
    };
    const walk = (obj, pathParts, modeHint) => {
        for (const [k, val] of Object.entries(obj)) {
            if (k.startsWith("$"))
                continue;
            if (!isPlainObject(val))
                continue;
            const lowerK = k.toLowerCase();
            const nextMode = lowerK === "dark" ? "dark" : lowerK === "light" ? "light" : modeHint;
            // Figma Variables `valuesByMode` or DTCG `$extensions.mode`
            if (isPlainObject(val.valuesByMode)) {
                for (const [mName, mVal] of Object.entries(val.valuesByMode)) {
                    if (typeof mVal === "string") {
                        const resolved = normalizeColorValue(resolveAlias(mVal));
                        if (resolved) {
                            const joined = [...pathParts, k].join("-");
                            if (mName.toLowerCase().includes("dark"))
                                dark[joined] = resolved;
                            else
                                light[joined] = resolved;
                        }
                    }
                }
                continue;
            }
            const rawVal = val.$value ?? val.value;
            const typeStr = String(val.$type ?? val.type ?? "").toLowerCase();
            if (rawVal !== undefined && (typeof rawVal === "string" || typeof rawVal === "number")) {
                const strVal = resolveAlias(String(rawVal));
                const keyName = [...pathParts, k].join("-");
                if (typeStr === "dimension" || typeStr === "spacing" || strVal.endsWith("px")) {
                    const num = parseFloat(strVal.replace("px", ""));
                    if (!Number.isNaN(num)) {
                        if (keyName.toLowerCase().includes("radius")) {
                            radiusPx[`$radius.${k}`] = num;
                        }
                        else {
                            spacePx[`$space.${k}`] = num;
                        }
                    }
                    continue;
                }
                const hex = normalizeColorValue(strVal);
                if (hex) {
                    if (nextMode === "dark")
                        dark[keyName] = hex;
                    else
                        light[keyName] = hex;
                }
                else if (typeStr === "color") {
                    warnings.push({
                        code: "UNPARSEABLE_COLOR",
                        message: `Skipped unparseable color '${strVal}' for '${keyName}'`,
                        token: keyName,
                    });
                }
            }
            else {
                const nextParts = lowerK === "light" || lowerK === "dark" || lowerK === "modes" ? pathParts : [...pathParts, k];
                walk(val, nextParts, nextMode);
            }
        }
    };
    walk(rootUnknown, []);
    return { light, dark, spacePx, radiusPx, warnings };
}
function parseCssBlockVars(block) {
    const out = {};
    for (const line of block.split(/[\n;]/)) {
        const trimmed = line.trim();
        if (!trimmed.startsWith("--"))
            continue;
        const idx = trimmed.indexOf(":");
        if (idx < 0)
            continue;
        const k = trimmed.slice(0, idx).trim();
        const v = trimmed.slice(idx + 1).trim();
        out[k] = v;
    }
    return out;
}
function parseTailwindCss(content) {
    const light = {};
    const dark = {};
    const spacePx = {};
    const radiusPx = {};
    const warnings = [];
    const blockRe = /(@theme|:root|\[data-theme\s*=\s*["']dark["']\]|\.dark)\s*\{([^}]*)\}/gi;
    let match;
    while ((match = blockRe.exec(content)) !== null) {
        const selector = match[1].toLowerCase();
        const body = match[2];
        const isDark = selector.includes("dark");
        const vars = parseCssBlockVars(body);
        for (const [varName, rawVal] of Object.entries(vars)) {
            const hex = normalizeColorValue(rawVal);
            if (hex) {
                if (isDark)
                    dark[varName] = hex;
                else
                    light[varName] = hex;
                continue;
            }
            if (rawVal.endsWith("px")) {
                const num = parseFloat(rawVal.replace("px", ""));
                if (!Number.isNaN(num)) {
                    const clean = varName.replace(/^--/, "");
                    if (clean.includes("radius"))
                        radiusPx[`$${clean.replace(/-/g, ".")}`] = num;
                    else if (clean.includes("space"))
                        spacePx[`$${clean.replace(/-/g, ".")}`] = num;
                }
            }
        }
    }
    return { light, dark, spacePx, radiusPx, warnings };
}
export function ingestTokensFromContent(sourceKind, content, sourceName = "tokens") {
    const parsed = sourceKind === "figma_json" ? parseDtcgFigmaJson(content) : parseTailwindCss(content);
    const warnings = [...parsed.warnings];
    const contrastAdjustments = [];
    const lightColors = {};
    const darkColors = {};
    const roles = {};
    for (const [k, v] of Object.entries(DEFAULT_LIGHT_COLORS)) {
        lightColors[k] = v.hex;
        roles[k] = v.role;
        darkColors[k] = DEFAULT_DARK_COLORS[k] ?? v.hex;
    }
    const extendedColors = {};
    let mappedCount = 0;
    for (const [rawKey, hex] of Object.entries(parsed.light)) {
        const mapped = mapKeyToSemanticOrExt(rawKey);
        if (mapped.isExt) {
            const prev = extendedColors[mapped.key] ?? { light: hex, dark: hex };
            extendedColors[mapped.key] = { ...prev, light: hex };
        }
        else {
            lightColors[mapped.key] = hex;
            mappedCount++;
        }
    }
    for (const [rawKey, hex] of Object.entries(parsed.dark)) {
        const mapped = mapKeyToSemanticOrExt(rawKey);
        if (mapped.isExt) {
            const prev = extendedColors[mapped.key] ?? { light: hex, dark: hex };
            extendedColors[mapped.key] = { ...prev, dark: hex };
        }
        else {
            darkColors[mapped.key] = hex;
            mappedCount++;
        }
    }
    // Enforce WCAG AA (>= 4.5:1) on all `$color.text.*` over `$color.bg.canvas` and `$color.surface.card`
    const checkAndClamp = (theme, map) => {
        const canvasBg = map["$color.bg.canvas"] ?? "#FFFFFF";
        const cardBg = map["$color.surface.card"] ?? "#FFFFFF";
        for (const [tokKey, role] of Object.entries(roles)) {
            if (role !== "text")
                continue;
            if (tokKey === "$color.text.onBrand" || tokKey === "$color.text.inverse")
                continue;
            const fg = map[tokKey];
            if (!fg)
                continue;
            for (const [bgName, bgHex] of [
                ["$color.bg.canvas", canvasBg],
                ["$color.surface.card", cardBg],
            ]) {
                const origRatio = wcagContrastRatio(fg, bgHex);
                if (origRatio < 4.5) {
                    const clamped = clampTextContrast(map[tokKey], bgHex, 4.6);
                    const finalRatio = wcagContrastRatio(clamped, bgHex);
                    warnings.push({
                        code: "WCAG_CONTRAST_CLAMPED",
                        message: `${tokKey} on ${bgName} (${theme}) had contrast ${origRatio.toFixed(2)}:1 < 4.5:1; clamped ${fg} -> ${clamped} (${finalRatio.toFixed(2)}:1)`,
                        token: tokKey,
                    });
                    contrastAdjustments.push({
                        token: tokKey,
                        theme,
                        backgroundToken: bgName,
                        originalHex: fg,
                        adjustedHex: clamped,
                        originalRatio: Number(origRatio.toFixed(2)),
                        finalRatio: Number(finalRatio.toFixed(2)),
                    });
                    map[tokKey] = clamped;
                }
            }
        }
    };
    checkAndClamp("light", lightColors);
    checkAndClamp("dark", darkColors);
    const colors = Object.entries(roles).map(([key, role]) => ({
        key,
        light: lightColors[key],
        dark: darkColors[key],
        role,
    }));
    const spec = DesignSystemSpecSchema.parse({
        id: `ds_${path.basename(sourceName, path.extname(sourceName)).replace(/[^a-zA-Z0-9_-]/g, "_")}`,
        name: `Ingested (${sourceName})`,
        themeMode: "light",
        colors,
        extendedColors,
        spacePx: {
            "$space.0": 0,
            "$space.1": 4,
            "$space.2": 8,
            "$space.3": 12,
            "$space.4": 16,
            "$space.5": 20,
            "$space.6": 24,
            "$space.8": 32,
            "$space.10": 40,
            "$space.12": 48,
            "$space.16": 64,
            ...parsed.spacePx,
        },
        radiusPx: {
            "$radius.none": 0,
            "$radius.sm": 6,
            "$radius.md": 10,
            "$radius.lg": 16,
            "$radius.xl": 24,
            "$radius.full": 9999,
            ...parsed.radiusPx,
        },
        typography: {
            "$type.display.xl": { fontSize: 64, lineHeight: 68, fontWeight: 500 },
            "$type.display.lg": { fontSize: 40, lineHeight: 48, fontWeight: 700 },
            "$type.heading.lg": { fontSize: 28, lineHeight: 36, fontWeight: 700 },
            "$type.heading.md": { fontSize: 22, lineHeight: 30, fontWeight: 600 },
            "$type.heading.sm": { fontSize: 17, lineHeight: 24, fontWeight: 600 },
            "$type.body.lg": { fontSize: 16, lineHeight: 24, fontWeight: 400 },
            "$type.body.md": { fontSize: 14, lineHeight: 20, fontWeight: 400 },
            "$type.caption": { fontSize: 12, lineHeight: 16, fontWeight: 500 },
        },
        shadows: {
            "$shadow.none": "none",
            "$shadow.sm": "0 1px 2px rgba(15,23,42,0.06)",
            "$shadow.md": "0 4px 8px -2px rgba(15,23,42,0.08)",
            "$shadow.lg": "0 12px 24px -4px rgba(15,23,42,0.12)",
            "$shadow.tactile": "inset 0 -3px 0 0 rgba(0,0,0,0.28), 0 12px 20px rgba(0,0,0,0.14)",
        },
        components: [],
    });
    return {
        spec,
        report: {
            sourceKind,
            sourceName,
            mappedCount,
            extendedCount: Object.keys(extendedColors).length,
            componentCount: 0,
            warnings,
            contrastAdjustments,
        },
    };
}
export function ingestTokensFromFile(sourceKind, filePath) {
    const content = fs.readFileSync(filePath, "utf8");
    return ingestTokensFromContent(sourceKind, content, path.basename(filePath));
}
