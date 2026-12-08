import assert from "node:assert/strict";
import test from "node:test";
import { clampContrastToWcagAA, extractStyleFromReference, StyleFingerprintSchema, synthesizeDesignSystem, wcagContrastRatio, } from "../src/index.js";
test("clamps extreme low-contrast seeds (bright yellow #FFEE55 + light gray #CCCCCC) to >= 4.5:1 WCAG AA", () => {
    const clamped = clampContrastToWcagAA("#CCCCCC", "#FFEE55", 4.6);
    assert.equal(clamped.adjusted, true);
    assert.ok(clamped.originalRatio < 2.0);
    assert.ok(clamped.finalRatio >= 4.5, `Expected >= 4.5, got ${clamped.finalRatio}`);
    const fp = StyleFingerprintSchema.parse({
        themeMode: "light",
        density: "balanced",
        radiusProfile: "rounded",
        elevationStyle: "soft-shadow",
        typeScale: { fontCategory: "sans", ratio: 1.25, basePx: 14 },
        paletteSeeds: {
            canvas: "#FFEE55",
            surface: "#FFF7AA",
            brand: "#FACC15",
            accent: "#E5E7EB",
        },
    });
    const { designSystemSpec } = synthesizeDesignSystem(fp, "yellow_stress");
    const canvas = designSystemSpec.colors.find((c) => c.key === "$color.bg.canvas");
    const card = designSystemSpec.colors.find((c) => c.key === "$color.surface.card");
    for (const c of designSystemSpec.colors) {
        if (c.role === "text" && c.key !== "$color.text.onBrand" && c.key !== "$color.text.inverse") {
            assert.ok(wcagContrastRatio(c.light, canvas.light) >= 4.5, `${c.key} light on canvas < 4.5`);
            assert.ok(wcagContrastRatio(c.light, card.light) >= 4.5, `${c.key} light on card < 4.5`);
            assert.ok(wcagContrastRatio(c.dark, canvas.dark) >= 4.5, `${c.key} dark on canvas < 4.5`);
            assert.ok(wcagContrastRatio(c.dark, card.dark) >= 4.5, `${c.key} dark on card < 4.5`);
        }
    }
});
test("extracts dark minimal rounded style via mock VlmClient and scales compact density", async () => {
    const mockVlm = {
        async extractFingerprintJson() {
            return JSON.stringify({
                themeMode: "dark",
                density: "compact",
                radiusProfile: "rounded",
                elevationStyle: "flat-border",
                typeScale: { fontCategory: "sans", ratio: 1.15, basePx: 13 },
                paletteSeeds: {
                    canvas: "#09090B",
                    surface: "#18181B",
                    brand: "#6366F1",
                    accent: "#22D3EE",
                },
            });
        },
    };
    const result = await extractStyleFromReference({
        imagePath: "/tmp/dark-minimal-reference.png",
        vlmClient: mockVlm,
    });
    assert.equal(result.fingerprint.themeMode, "dark");
    assert.equal(result.fingerprint.density, "compact");
    assert.equal(result.designSystemSpec.spacePx["$space.4"], 14); // 16 * 0.85 = 13.6 -> snapped to 14
    assert.equal(result.designSystemSpec.shadows["$shadow.md"], "none");
    assert.equal(result.designSystemSpec.radiusPx["$radius.lg"], 16);
});
