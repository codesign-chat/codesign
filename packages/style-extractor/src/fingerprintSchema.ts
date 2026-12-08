import { z } from "zod";

export const HexColorSchema = z
  .string()
  .regex(/^#[0-9A-Fa-f]{6}$/, "Expected 6-digit hex color like #1D4ED8");

export const StyleFingerprintSchema = z
  .object({
    themeMode: z.enum(["light", "dark"]),
    density: z.enum(["compact", "balanced", "airy"]),
    radiusProfile: z.enum(["sharp", "subtle", "rounded", "pill"]),
    elevationStyle: z.enum(["flat-border", "soft-shadow", "glass"]),
    typeScale: z
      .object({
        fontCategory: z.enum(["sans", "serif", "mono", "editorial"]),
        ratio: z.union([z.literal(1.15), z.literal(1.25), z.literal(1.33)]),
        basePx: z.number().min(12).max(18).default(14),
      })
      .strict(),
    paletteSeeds: z
      .object({
        canvas: HexColorSchema,
        surface: HexColorSchema,
        brand: HexColorSchema,
        accent: HexColorSchema,
      })
      .strict(),
  })
  .strict();

export type StyleFingerprint = z.infer<typeof StyleFingerprintSchema>;
export type ThemeMode = StyleFingerprint["themeMode"];
export type DensityProfile = StyleFingerprint["density"];
export type RadiusProfile = StyleFingerprint["radiusProfile"];
export type ElevationStyle = StyleFingerprint["elevationStyle"];
