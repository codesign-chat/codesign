# @codesign/ds-ingestor

Deterministic enterprise design-system ingestor for **codesign** (100% AST & parser driven, zero LLM).

## Features
- **Token Ingestor (`tokenIngestor.ts`)**: Parses W3C DTCG / Figma Variables JSON and Tailwind v4 CSS (`@theme`, `:root`, `[data-theme="dark"]`), normalizes semantic keys (`--primary` -> `$color.brand.primary`, `--background` -> `$color.bg.canvas`, etc.), preserves unmapped colors under `$color.ext.*`, and clamps any failing text contrast to WCAG AA (`>= 4.5:1`) along OKLCH `L`.
- **Component AST Ingestor (`componentIngestor.ts`)**: Uses `ts-morph` to extract exported React components, Props interfaces, union literal enums, `cva(...)` variants, and `ReactNode` slots while filtering runtime props (`on*`, `ref`, `className`, `style`, `aria-*`, `data-*`).

## Usage

```ts
import { ingestDesignSystem, buildDynamicComponentValidator } from "@codesign/ds-ingestor";

const { spec, report } = ingestDesignSystem({
  sourceKind: "figma_json",
  sourcePath: "./fixtures/figma-variables.json",
});

const repo = ingestDesignSystem({
  sourceKind: "react_repo",
  sourcePath: "./fixtures/components/ui",
});

const validator = buildDynamicComponentValidator(repo.spec.components);
```
