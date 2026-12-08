import { StyleFingerprint } from "./fingerprintSchema.js";
export declare const STYLE_EXTRACTION_SYSTEM_PROMPT = "You are a deterministic visual style fingerprint extractor.\nInspect the provided UI reference screenshot and output ONLY valid JSON matching this strict 6-dimension schema:\n{\n  \"themeMode\": \"light\" | \"dark\",\n  \"density\": \"compact\" | \"balanced\" | \"airy\",\n  \"radiusProfile\": \"sharp\" | \"subtle\" | \"rounded\" | \"pill\",\n  \"elevationStyle\": \"flat-border\" | \"soft-shadow\" | \"glass\",\n  \"typeScale\": {\n    \"fontCategory\": \"sans\" | \"serif\" | \"mono\" | \"editorial\",\n    \"ratio\": 1.15 | 1.25 | 1.33,\n    \"basePx\": 14\n  },\n  \"paletteSeeds\": {\n    \"canvas\": \"#RRGGBB\",\n    \"surface\": \"#RRGGBB\",\n    \"brand\": \"#RRGGBB\",\n    \"accent\": \"#RRGGBB\"\n  }\n}\nDo NOT output markdown fences, commentary, or extra keys.";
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
export declare function extractStyleFingerprint(imagePath: string, vlmClient?: VlmClient, options?: ExtractStyleOptions): Promise<StyleFingerprint>;
