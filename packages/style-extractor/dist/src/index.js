import path from "node:path";
import { synthesizeDesignSystem, } from "./tokenSynthesizer.js";
import { extractStyleFingerprint } from "./vlmExtractor.js";
export * from "./fingerprintSchema.js";
export * from "./vlmExtractor.js";
export * from "./tokenSynthesizer.js";
export async function extractStyleFromReference(opts) {
    const extractOpts = {
        preserveBrandHex: opts.preserveBrandHex,
        themeOverride: opts.themeOverride,
    };
    const fingerprint = await extractStyleFingerprint(opts.imagePath, opts.vlmClient, extractOpts);
    const slug = path
        .basename(opts.imagePath, path.extname(opts.imagePath))
        .replace(/[^a-zA-Z0-9_-]/g, "_");
    const { designSystemSpec, contrastAdjustments } = synthesizeDesignSystem(fingerprint, slug || "ref");
    return { fingerprint, designSystemSpec, contrastAdjustments };
}
