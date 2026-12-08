import { StyleFingerprint } from "./fingerprintSchema.js";

export interface SynthesizedColorPair {
  key: string;
  light: string;
  dark: string;
  role: "background" | "surface" | "overlay" | "border" | "text" | "brand" | "status";
}

export interface ContrastAdjustment {
  token: string;
  theme: "light" | "dark";
  backgroundToken: string;
  originalHex: string;
  adjustedHex: string;
  originalRatio: number;
  finalRatio: number;
}

export interface SynthesizedDesignSystem {
  id: string;
  name: string;
  themeMode: "light" | "dark";
  colors: SynthesizedColorPair[];
  spacePx: Record<string, number>;
  radiusPx: Record<string, number>;
  typography: Record<string, { fontSize: number; lineHeight: number; fontWeight: number }>;
  shadows: Record<string, string>;
}

interface Rgb {
  r: number;
  g: number;
  b: number;
}

function hexToRgb(hex: string): Rgb {
  const clean = hex.trim().replace(/^#/, "");
  return {
    r: parseInt(clean.slice(0, 2), 16) || 0,
    g: parseInt(clean.slice(2, 4), 16) || 0,
    b: parseInt(clean.slice(4, 6), 16) || 0,
  };
}

function rgbToHex(rgb: Rgb): string {
  const hx = (n: number) => Math.round(Math.max(0, Math.min(255, n))).toString(16).padStart(2, "0").toUpperCase();
  return `#${hx(rgb.r)}${hx(rgb.g)}${hx(rgb.b)}`;
}

function linearize(c: number): number {
  const s = c / 255;
  return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
}

export function relativeLuminance(hex: string): number {
  const { r, g, b } = hexToRgb(hex);
  return 0.2126 * linearize(r) + 0.7152 * linearize(g) + 0.0722 * linearize(b);
}

export function wcagContrastRatio(fgHex: string, bgHex: string): number {
  const l1 = relativeLuminance(fgHex);
  const l2 = relativeLuminance(bgHex);
  return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
}

export interface Oklch {
  l: number;
  c: number;
  h: number;
}

export function hexToOklch(hex: string): Oklch {
  const { r, g, b } = hexToRgb(hex);
  const rl = linearize(r);
  const gl = linearize(g);
  const bl = linearize(b);
  const l_ = Math.cbrt(0.4122214708 * rl + 0.5363325363 * gl + 0.0514459929 * bl);
  const m_ = Math.cbrt(0.2119034982 * rl + 0.6806995451 * gl + 0.1073969566 * bl);
  const s_ = Math.cbrt(0.0883024619 * rl + 0.2817188376 * gl + 0.6299787005 * bl);
  const l = 0.2104542553 * l_ + 0.793617785 * m_ - 0.0040720468 * s_;
  const a = 1.9779984951 * l_ - 2.428592205 * m_ + 0.4505937099 * s_;
  const bv = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.808675766 * s_;
  const c = Math.sqrt(a * a + bv * bv);
  let h = (Math.atan2(bv, a) * 180) / Math.PI;
  if (h < 0) h += 360;
  return { l, c, h };
}

export function oklchToHex(l: number, c: number, h: number): string {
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
  const toSrgb = (v: number): number => {
    const cl = Math.max(0, Math.min(1, v));
    const gm = cl <= 0.0031308 ? 12.92 * cl : 1.055 * Math.pow(cl, 1 / 2.4) - 0.055;
    return Math.round(Math.max(0, Math.min(255, gm * 255)));
  };
  return rgbToHex({ r: toSrgb(rl), g: toSrgb(gl), b: toSrgb(bl) });
}

export interface ClampResult {
  hex: string;
  adjusted: boolean;
  originalRatio: number;
  finalRatio: number;
}

export function clampContrastToWcagAA(
  fgHex: string,
  bgHex: string,
  minRatio = 4.6
): ClampResult {
  const origRatio = wcagContrastRatio(fgHex, bgHex);
  if (origRatio >= minRatio) {
    return {
      hex: fgHex.toUpperCase(),
      adjusted: false,
      originalRatio: Number(origRatio.toFixed(2)),
      finalRatio: Number(origRatio.toFixed(2)),
    };
  }

  const bgLum = relativeLuminance(bgHex);
  const { l, c, h } = hexToOklch(fgHex);
  const goDarker = bgLum > 0.18;

  let bestHex = goDarker ? "#09090B" : "#F8FAFC";
  let bestRatio = wcagContrastRatio(bestHex, bgHex);

  for (let step = 1; step <= 48; step++) {
    const t = step / 48;
    const nextL = goDarker ? Math.max(0.05, l * (1 - t)) : Math.min(0.98, l + (0.98 - l) * t);
    const nextC = c * (1 - t * 0.45);
    const cand = oklchToHex(nextL, nextC, h);
    const r = wcagContrastRatio(cand, bgHex);
    if (r >= minRatio) {
      return {
        hex: cand,
        adjusted: true,
        originalRatio: Number(origRatio.toFixed(2)),
        finalRatio: Number(r.toFixed(2)),
      };
    }
    if (r > bestRatio) {
      bestRatio = r;
      bestHex = cand;
    }
  }

  return {
    hex: bestHex,
    adjusted: true,
    originalRatio: Number(origRatio.toFixed(2)),
    finalRatio: Number(bestRatio.toFixed(2)),
  };
}

function deriveThemePalette(
  fp: StyleFingerprint,
  targetTheme: "light" | "dark",
  adjustments: ContrastAdjustment[]
): Record<string, string> {
  const { canvas, surface, brand, accent } = fp.paletteSeeds;
  const brandOklch = hexToOklch(brand);
  const canvasOklch = hexToOklch(canvas);
  const surfaceOklch = hexToOklch(surface);
  const accentOklch = hexToOklch(accent);

  const isSeedLight = relativeLuminance(canvas) > 0.25;

  let bgCanvas: string;
  let bgCard: string;
  let bgSubtle: string;
  let bgElevated: string;
  let bgInverse: string;
  let borderDef: string;
  let borderStrong: string;
  let textPri: string;
  let textSec: string;
  let textMut: string;
  let textInv: string;
  let brandPri: string;
  let brandHover: string;
  let brandSoft: string;
  let brandText: string;

  if (targetTheme === "light") {
    bgCanvas = isSeedLight ? canvas.toUpperCase() : oklchToHex(0.97, Math.min(0.015, canvasOklch.c), canvasOklch.h);
    bgCard = isSeedLight && relativeLuminance(surface) > 0.5 ? surface.toUpperCase() : "#FFFFFF";
    bgSubtle = oklchToHex(0.94, Math.min(0.02, surfaceOklch.c), surfaceOklch.h);
    bgElevated = "#FFFFFF";
    bgInverse = oklchToHex(0.16, Math.min(0.03, canvasOklch.c), canvasOklch.h);
    borderDef = oklchToHex(0.89, Math.min(0.02, canvasOklch.c), canvasOklch.h);
    borderStrong = oklchToHex(0.80, Math.min(0.03, canvasOklch.c), canvasOklch.h);
    textPri = oklchToHex(0.18, Math.min(0.02, accentOklch.c), accentOklch.h);
    textSec = oklchToHex(0.36, Math.min(0.02, accentOklch.c), accentOklch.h);
    textMut = oklchToHex(0.46, Math.min(0.02, accentOklch.c), accentOklch.h);
    textInv = "#F8FAFC";
    brandPri = brand.toUpperCase();
    brandHover = oklchToHex(Math.max(0.25, brandOklch.l - 0.08), brandOklch.c, brandOklch.h);
    brandSoft = oklchToHex(0.93, Math.min(0.06, brandOklch.c), brandOklch.h);
    brandText = oklchToHex(0.40, Math.min(0.16, brandOklch.c), brandOklch.h);
  } else {
    bgCanvas = !isSeedLight ? canvas.toUpperCase() : oklchToHex(0.14, Math.min(0.025, canvasOklch.c), canvasOklch.h);
    bgCard = !isSeedLight && relativeLuminance(surface) < 0.25 ? surface.toUpperCase() : oklchToHex(0.19, Math.min(0.025, surfaceOklch.c), surfaceOklch.h);
    bgSubtle = oklchToHex(0.24, Math.min(0.03, surfaceOklch.c), surfaceOklch.h);
    bgElevated = oklchToHex(0.22, Math.min(0.03, surfaceOklch.c), surfaceOklch.h);
    bgInverse = "#F8FAFC";
    borderDef = oklchToHex(0.30, Math.min(0.03, canvasOklch.c), canvasOklch.h);
    borderStrong = oklchToHex(0.40, Math.min(0.03, canvasOklch.c), canvasOklch.h);
    textPri = "#F8FAFC";
    textSec = "#CBD5E1";
    textMut = "#94A3B8";
    textInv = "#0F172A";
    brandPri = brand.toUpperCase();
    brandHover = oklchToHex(Math.min(0.75, brandOklch.l + 0.08), brandOklch.c, brandOklch.h);
    brandSoft = oklchToHex(0.26, Math.min(0.09, brandOklch.c), brandOklch.h);
    brandText = oklchToHex(0.78, Math.min(0.14, brandOklch.c), brandOklch.h);
  }

  const map: Record<string, string> = {
    "$color.bg.canvas": bgCanvas,
    "$color.surface.card": bgCard,
    "$color.surface.subtle": bgSubtle,
    "$color.surface.elevated": bgElevated,
    "$color.surface.inverse": bgInverse,
    "$color.surface.glass": `${bgCard}CC`,
    "$color.overlay.scrim": targetTheme === "light" ? "#0F172A80" : "#020617B3",
    "$color.border.default": borderDef,
    "$color.border.strong": borderStrong,
    "$color.text.primary": textPri,
    "$color.text.secondary": textSec,
    "$color.text.muted": textMut,
    "$color.text.onBrand": "#FFFFFF",
    "$color.text.inverse": textInv,
    "$color.brand.primary": brandPri,
    "$color.brand.hover": brandHover,
    "$color.brand.soft": brandSoft,
    "$color.brand.text": brandText,
    "$color.status.success": "#047857",
    "$color.status.successSoft": targetTheme === "light" ? "#D1FAE5" : "#064E3B",
    "$color.status.successText": targetTheme === "light" ? "#065F46" : "#6EE7B7",
    "$color.status.warning": "#B45309",
    "$color.status.warningSoft": targetTheme === "light" ? "#FEF3C7" : "#451A03",
    "$color.status.warningText": targetTheme === "light" ? "#92400E" : "#FCD34D",
    "$color.status.danger": "#B91C1C",
    "$color.status.dangerSoft": targetTheme === "light" ? "#FEE2E2" : "#450A0A",
    "$color.status.dangerText": targetTheme === "light" ? "#991B1B" : "#FCA5A5",
    "$color.status.info": "#0369A1",
    "$color.status.infoSoft": targetTheme === "light" ? "#E0F2FE" : "#082F49",
    "$color.status.infoText": targetTheme === "light" ? "#075985" : "#7DD3FC",
  };

  // Clamp every `$color.text.*` (except inverse/onBrand) on both `$color.bg.canvas` and `$color.surface.card`
  const textKeys = [
    "$color.text.primary",
    "$color.text.secondary",
    "$color.text.muted",
    "$color.brand.text",
    "$color.status.successText",
    "$color.status.warningText",
    "$color.status.dangerText",
    "$color.status.infoText",
  ];

  for (const tk of textKeys) {
    for (const bgKey of ["$color.bg.canvas", "$color.surface.card"] as const) {
      const fg = map[tk]!;
      const bg = map[bgKey]!;
      const res = clampContrastToWcagAA(fg, bg, 4.6);
      if (res.adjusted) {
        adjustments.push({
          token: tk,
          theme: targetTheme,
          backgroundToken: bgKey,
          originalHex: fg,
          adjustedHex: res.hex,
          originalRatio: res.originalRatio,
          finalRatio: res.finalRatio,
        });
        map[tk] = res.hex;
      }
    }
  }

  return map;
}

function snapToGrid(px: number, step = 2): number {
  return Math.round(px / step) * step;
}

export function synthesizeDesignSystem(
  fp: StyleFingerprint,
  idSuffix = "ref"
): { designSystemSpec: SynthesizedDesignSystem; contrastAdjustments: ContrastAdjustment[] } {
  const contrastAdjustments: ContrastAdjustment[] = [];
  const lightMap = deriveThemePalette(fp, "light", contrastAdjustments);
  const darkMap = deriveThemePalette(fp, "dark", contrastAdjustments);

  const roleOf = (k: string): SynthesizedColorPair["role"] => {
    if (k.startsWith("$color.bg.")) return "background";
    if (k.startsWith("$color.surface.")) return "surface";
    if (k.startsWith("$color.overlay.")) return "overlay";
    if (k.startsWith("$color.border.")) return "border";
    if (k.startsWith("$color.brand.") && k !== "$color.brand.text") return "brand";
    if (k.includes("Text") || k.startsWith("$color.text.")) return "text";
    return "status";
  };

  const colors: SynthesizedColorPair[] = Object.keys(lightMap).map((key) => ({
    key,
    light: lightMap[key]!,
    dark: darkMap[key]!,
    role: roleOf(key),
  }));

  const densityFactor = fp.density === "compact" ? 0.85 : fp.density === "airy" ? 1.25 : 1.0;
  const baseSpaces: [string, number][] = [
    ["$space.0", 0],
    ["$space.1", 4],
    ["$space.2", 8],
    ["$space.3", 12],
    ["$space.4", 16],
    ["$space.5", 20],
    ["$space.6", 24],
    ["$space.8", 32],
    ["$space.10", 40],
    ["$space.12", 48],
    ["$space.16", 64],
  ];
  const spacePx: Record<string, number> = {};
  for (const [k, v] of baseSpaces) {
    spacePx[k] = v === 0 ? 0 : Math.max(2, snapToGrid(v * densityFactor, 2));
  }

  const radiusPx: Record<string, number> =
    fp.radiusProfile === "sharp"
      ? { "$radius.none": 0, "$radius.sm": 0, "$radius.md": 2, "$radius.lg": 4, "$radius.xl": 6, "$radius.full": 9999 }
      : fp.radiusProfile === "subtle"
      ? { "$radius.none": 0, "$radius.sm": 4, "$radius.md": 6, "$radius.lg": 10, "$radius.xl": 14, "$radius.full": 9999 }
      : fp.radiusProfile === "pill"
      ? { "$radius.none": 0, "$radius.sm": 8, "$radius.md": 14, "$radius.lg": 20, "$radius.xl": 28, "$radius.full": 9999 }
      : { "$radius.none": 0, "$radius.sm": 6, "$radius.md": 10, "$radius.lg": 16, "$radius.xl": 24, "$radius.full": 9999 };

  const shadows: Record<string, string> =
    fp.elevationStyle === "flat-border"
      ? {
          "$shadow.none": "none",
          "$shadow.sm": "none",
          "$shadow.md": "none",
          "$shadow.lg": "none",
          "$shadow.tactile": "inset 0 -2px 0 0 rgba(0,0,0,0.2)",
        }
      : fp.elevationStyle === "glass"
      ? {
          "$shadow.none": "none",
          "$shadow.sm": "0 4px 16px rgba(15,23,42,0.08)",
          "$shadow.md": "0 10px 30px rgba(15,23,42,0.14)",
          "$shadow.lg": "0 20px 48px rgba(15,23,42,0.22)",
          "$shadow.tactile": "inset 0 -3px 0 0 rgba(0,0,0,0.28), 0 12px 24px rgba(0,0,0,0.18)",
        }
      : {
          "$shadow.none": "none",
          "$shadow.sm": "0 1px 2px rgba(15,23,42,0.06)",
          "$shadow.md": "0 4px 8px -2px rgba(15,23,42,0.08)",
          "$shadow.lg": "0 12px 24px -4px rgba(15,23,42,0.12)",
          "$shadow.tactile": "inset 0 -3px 0 0 rgba(0,0,0,0.28), 0 12px 20px rgba(0,0,0,0.14)",
        };

  const b = fp.typeScale.basePx;
  const r = fp.typeScale.ratio;
  const rnd = (n: number) => Math.round(n);
  const typography: Record<string, { fontSize: number; lineHeight: number; fontWeight: number }> = {
    "$type.caption": { fontSize: rnd(b * 0.85), lineHeight: rnd(b * 1.15), fontWeight: 500 },
    "$type.body.md": { fontSize: rnd(b), lineHeight: rnd(b * 1.45), fontWeight: 400 },
    "$type.body.lg": { fontSize: rnd(b * r), lineHeight: rnd(b * r * 1.45), fontWeight: 400 },
    "$type.heading.sm": { fontSize: rnd(b * Math.pow(r, 1.5)), lineHeight: rnd(b * Math.pow(r, 1.5) * 1.35), fontWeight: 600 },
    "$type.heading.md": { fontSize: rnd(b * Math.pow(r, 2)), lineHeight: rnd(b * Math.pow(r, 2) * 1.3), fontWeight: 600 },
    "$type.heading.lg": { fontSize: rnd(b * Math.pow(r, 3)), lineHeight: rnd(b * Math.pow(r, 3) * 1.25), fontWeight: 700 },
    "$type.display.lg": { fontSize: rnd(b * Math.pow(r, 4)), lineHeight: rnd(b * Math.pow(r, 4) * 1.15), fontWeight: 700 },
    "$type.display.xl": { fontSize: rnd(b * Math.pow(r, 5)), lineHeight: rnd(b * Math.pow(r, 5) * 1.08), fontWeight: 500 },
  };

  return {
    designSystemSpec: {
      id: `ds_style_${idSuffix}`,
      name: `Extracted Style (${fp.themeMode} · ${fp.density} · ${fp.radiusProfile})`,
      themeMode: fp.themeMode,
      colors,
      spacePx,
      radiusPx,
      typography,
      shadows,
    },
    contrastAdjustments,
  };
}
