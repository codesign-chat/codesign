# @codesign/style-extractor

Reference-image style fingerprint extraction + OKLCH deterministic token synthesis with guaranteed WCAG AA contrast clamping.

## Architecture
1. **`fingerprintSchema.ts`**: Strict 6-dimension `StyleFingerprint` Zod schema (`themeMode`, `density`, `radiusProfile`, `elevationStyle`, `typeScale`, `paletteSeeds`).
2. **`vlmExtractor.ts`**: Visual style extraction System Prompt + injectable `VlmClient` for Structured Outputs and unit-test mocking.
3. **`tokenSynthesizer.ts`**: Pure OKLCH synthesis of 18+ semantic `$color.*` tokens (Light + Dark), `clampContrastToWcagAA(fg, bg, 4.6)`, `density` spacing scaling (`0.85x / 1.0x / 1.25x`), `radiusProfile`, and `elevationStyle`.

## Usage

```ts
import { extractStyleFromReference } from "@codesign/style-extractor";

const result = await extractStyleFromReference({
  imagePath: "./sec-01.png",
  themeOverride: "dark",
});
```
