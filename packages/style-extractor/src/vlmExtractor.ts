import path from "node:path";
import { StyleFingerprint, StyleFingerprintSchema } from "./fingerprintSchema.js";

export const STYLE_EXTRACTION_SYSTEM_PROMPT = `You are a deterministic visual style fingerprint extractor.
Inspect the provided UI reference screenshot and output ONLY valid JSON matching this strict 6-dimension schema:
{
  "themeMode": "light" | "dark",
  "density": "compact" | "balanced" | "airy",
  "radiusProfile": "sharp" | "subtle" | "rounded" | "pill",
  "elevationStyle": "flat-border" | "soft-shadow" | "glass",
  "typeScale": {
    "fontCategory": "sans" | "serif" | "mono" | "editorial",
    "ratio": 1.15 | 1.25 | 1.33,
    "basePx": 14
  },
  "paletteSeeds": {
    "canvas": "#RRGGBB",
    "surface": "#RRGGBB",
    "brand": "#RRGGBB",
    "accent": "#RRGGBB"
  }
}
Do NOT output markdown fences, commentary, or extra keys.`;

export interface VlmExtractRequest {
  imagePath: string;
  systemPrompt: string;
  userPrompt: string;
}

export interface VlmClient {
  extractFingerprintJson(request: VlmExtractRequest): Promise<string>;
}

export interface ExtractStyleOptions {
  preserveBrandHex?: string;
  themeOverride?: "light" | "dark";
}

function deterministicFallbackFingerprint(
  imagePath: string,
  options?: ExtractStyleOptions
): StyleFingerprint {
  const lower = path.basename(imagePath).toLowerCase();
  const isDark = options?.themeOverride === "dark" || lower.includes("dark") || lower.includes("obsidian");
  const isCompact = lower.includes("compact") || lower.includes("dense");
  const isAigocy = lower.includes("aigocy") || lower.includes("sec-");

  const themeMode: "light" | "dark" = options?.themeOverride ?? (isDark ? "dark" : "light");

  const defaultSeeds = isAigocy
    ? {
        canvas: themeMode === "dark" ? "#09090B" : "#EDECEC",
        surface: themeMode === "dark" ? "#111114" : "#FFFFFF",
        brand: options?.preserveBrandHex ?? "#FD3A25",
        accent: "#272727",
      }
    : themeMode === "dark"
    ? {
        canvas: "#09090B",
        surface: "#18181B",
        brand: options?.preserveBrandHex ?? "#3B82F6",
        accent: "#10B981",
      }
    : {
        canvas: "#F8FAFC",
        surface: "#FFFFFF",
        brand: options?.preserveBrandHex ?? "#1D4ED8",
        accent: "#0EA5E9",
      };

  return StyleFingerprintSchema.parse({
    themeMode,
    density: isCompact ? "compact" : isAigocy ? "airy" : "balanced",
    radiusProfile: isAigocy ? "pill" : lower.includes("sharp") ? "sharp" : "rounded",
    elevationStyle: lower.includes("glass") ? "glass" : lower.includes("flat") ? "flat-border" : "soft-shadow",
    typeScale: {
      fontCategory: isAigocy ? "editorial" : "sans",
      ratio: isCompact ? 1.15 : isAigocy ? 1.33 : 1.25,
      basePx: isCompact ? 13 : isAigocy ? 16 : 14,
    },
    paletteSeeds: defaultSeeds,
  });
}

export async function extractStyleFingerprint(
  imagePath: string,
  vlmClient?: VlmClient,
  options?: ExtractStyleOptions
): Promise<StyleFingerprint> {
  let fingerprint: StyleFingerprint;

  if (vlmClient) {
    const raw = await vlmClient.extractFingerprintJson({
      imagePath,
      systemPrompt: STYLE_EXTRACTION_SYSTEM_PROMPT,
      userPrompt: `Extract the 6-dimension StyleFingerprint JSON for reference image: ${imagePath}`,
    });
    const cleaned = raw.trim().replace(/^```json\s*/i, "").replace(/```$/i, "").trim();
    const parsed: unknown = JSON.parse(cleaned);
    fingerprint = StyleFingerprintSchema.parse(parsed);
  } else {
    fingerprint = deterministicFallbackFingerprint(imagePath, options);
  }

  if (options?.themeOverride) {
    fingerprint = { ...fingerprint, themeMode: options.themeOverride };
  }
  if (options?.preserveBrandHex) {
    fingerprint = {
      ...fingerprint,
      paletteSeeds: {
        ...fingerprint.paletteSeeds,
        brand: options.preserveBrandHex,
      },
    };
  }

  return StyleFingerprintSchema.parse(fingerprint);
}
