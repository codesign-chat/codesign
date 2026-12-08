import { StyleFingerprint } from "./fingerprintSchema.js";
import { ContrastAdjustment, SynthesizedDesignSystem } from "./tokenSynthesizer.js";
import { VlmClient } from "./vlmExtractor.js";
export * from "./fingerprintSchema.js";
export * from "./vlmExtractor.js";
export * from "./tokenSynthesizer.js";
export declare function extractStyleFromReference(opts: {
    imagePath: string;
    preserveBrandHex?: string;
    themeOverride?: "light" | "dark";
    vlmClient?: VlmClient;
}): Promise<{
    fingerprint: StyleFingerprint;
    designSystemSpec: SynthesizedDesignSystem;
    contrastAdjustments: ContrastAdjustment[];
}>;
