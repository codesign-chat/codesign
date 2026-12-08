import assert from "node:assert/strict";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { buildDynamicComponentValidator, ingestDesignSystem, wcagContrastRatio, } from "../src/index.js";
const __dirname = path.dirname(fileURLToPath(import.meta.url));
const fixturesDir = path.resolve(__dirname, "../../fixtures");
test("ingests Figma Variables JSON, normalizes tokens, preserves $color.ext.*, and clamps WCAG AA contrast", () => {
    const { spec, report } = ingestDesignSystem({
        sourceKind: "figma_json",
        sourcePath: path.join(fixturesDir, "figma-variables.json"),
    });
    assert.equal(report.sourceKind, "figma_json");
    assert.ok(report.mappedCount >= 8);
    assert.ok(spec.extendedColors["$color.ext.brand-accent-gold"]);
    assert.equal(spec.extendedColors["$color.ext.brand-accent-gold"]?.light, "#F59E0B");
    // Fixture intentionally had light-gray #D1D5DB muted-foreground on #FAFAF9; must be clamped >= 4.5:1
    assert.ok(report.contrastAdjustments.length >= 1);
    const canvas = spec.colors.find((c) => c.key === "$color.bg.canvas");
    const card = spec.colors.find((c) => c.key === "$color.surface.card");
    assert.ok(canvas && card);
    for (const c of spec.colors) {
        if (c.role === "text" && c.key !== "$color.text.onBrand" && c.key !== "$color.text.inverse") {
            assert.ok(wcagContrastRatio(c.light, canvas.light) >= 4.5, `${c.key} light contrast on canvas failed`);
            assert.ok(wcagContrastRatio(c.light, card.light) >= 4.5, `${c.key} light contrast on card failed`);
            assert.ok(wcagContrastRatio(c.dark, canvas.dark) >= 4.5, `${c.key} dark contrast on canvas failed`);
        }
    }
});
test("ingests Tailwind v4 tokens.css with @theme and [data-theme=dark]", () => {
    const { spec, report } = ingestDesignSystem({
        sourceKind: "tailwind_css",
        sourcePath: path.join(fixturesDir, "tokens.css"),
    });
    assert.equal(report.sourceKind, "tailwind_css");
    const brand = spec.colors.find((c) => c.key === "$color.brand.primary");
    const canvas = spec.colors.find((c) => c.key === "$color.bg.canvas");
    assert.equal(brand?.light, "#FD3A25");
    assert.equal(canvas?.light, "#EDECEC");
    assert.equal(canvas?.dark, "#09090B");
    assert.ok(spec.extendedColors["$color.ext.cobalt-accent"]);
});
test("extracts shadcn Button, Card, Badge via ts-morph and filters runtime props (onClick, className, aria-*)", () => {
    const { spec, report } = ingestDesignSystem({
        sourceKind: "react_repo",
        sourcePath: path.join(fixturesDir, "ui"),
    });
    assert.equal(report.componentCount, 3);
    const btn = spec.components.find((c) => c.name === "Button");
    const card = spec.components.find((c) => c.name === "Card");
    const badge = spec.components.find((c) => c.name === "Badge");
    assert.ok(btn && card && badge);
    // Filtered runtime props must not appear
    for (const forbidden of ["onClick", "className", "style", "aria-label", "data-testid"]) {
        assert.ok(!btn.props.some((p) => p.name === forbidden), `Button leaked runtime prop ${forbidden}`);
    }
    // Variants & cva size enum extracted
    assert.deepEqual(btn.variants, ["default", "destructive", "outline", "ghost"]);
    const sizeProp = btn.props.find((p) => p.name === "size");
    assert.equal(sizeProp?.propKind.kind, "enum");
    // ReactNode props mapped to slots
    assert.ok(btn.slots.some((s) => s.name === "icon"));
    assert.ok(card.slots.some((s) => s.name === "headerAction"));
    assert.ok(card.slots.some((s) => s.name === "body"));
    assert.ok(card.slots.some((s) => s.name === "footer"));
    // Dynamic Zod validator
    const validator = buildDynamicComponentValidator(spec.components);
    assert.ok(validator.safeParse({ component: "Button", variant: "destructive", props: { label: "Delete", size: "lg" } }).success);
    assert.ok(!validator.safeParse({ component: "Button", variant: "nonexistent", props: { label: "Delete" } }).success);
});
