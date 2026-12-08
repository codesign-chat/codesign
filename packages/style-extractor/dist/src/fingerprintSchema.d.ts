import { z } from "zod";
export declare const HexColorSchema: z.ZodString;
export declare const StyleFingerprintSchema: z.ZodObject<{
    themeMode: z.ZodEnum<["light", "dark"]>;
    density: z.ZodEnum<["compact", "balanced", "airy"]>;
    radiusProfile: z.ZodEnum<["sharp", "subtle", "rounded", "pill"]>;
    elevationStyle: z.ZodEnum<["flat-border", "soft-shadow", "glass"]>;
    typeScale: z.ZodObject<{
        fontCategory: z.ZodEnum<["sans", "serif", "mono", "editorial"]>;
        ratio: z.ZodUnion<[z.ZodLiteral<1.15>, z.ZodLiteral<1.25>, z.ZodLiteral<1.33>]>;
        basePx: z.ZodDefault<z.ZodNumber>;
    }, "strict", z.ZodTypeAny, {
        fontCategory: "sans" | "serif" | "mono" | "editorial";
        ratio: 1.15 | 1.25 | 1.33;
        basePx: number;
    }, {
        fontCategory: "sans" | "serif" | "mono" | "editorial";
        ratio: 1.15 | 1.25 | 1.33;
        basePx?: number | undefined;
    }>;
    paletteSeeds: z.ZodObject<{
        canvas: z.ZodString;
        surface: z.ZodString;
        brand: z.ZodString;
        accent: z.ZodString;
    }, "strict", z.ZodTypeAny, {
        canvas: string;
        surface: string;
        brand: string;
        accent: string;
    }, {
        canvas: string;
        surface: string;
        brand: string;
        accent: string;
    }>;
}, "strict", z.ZodTypeAny, {
    themeMode: "light" | "dark";
    density: "compact" | "balanced" | "airy";
    radiusProfile: "sharp" | "subtle" | "rounded" | "pill";
    elevationStyle: "flat-border" | "soft-shadow" | "glass";
    typeScale: {
        fontCategory: "sans" | "serif" | "mono" | "editorial";
        ratio: 1.15 | 1.25 | 1.33;
        basePx: number;
    };
    paletteSeeds: {
        canvas: string;
        surface: string;
        brand: string;
        accent: string;
    };
}, {
    themeMode: "light" | "dark";
    density: "compact" | "balanced" | "airy";
    radiusProfile: "sharp" | "subtle" | "rounded" | "pill";
    elevationStyle: "flat-border" | "soft-shadow" | "glass";
    typeScale: {
        fontCategory: "sans" | "serif" | "mono" | "editorial";
        ratio: 1.15 | 1.25 | 1.33;
        basePx?: number | undefined;
    };
    paletteSeeds: {
        canvas: string;
        surface: string;
        brand: string;
        accent: string;
    };
}>;
export type StyleFingerprint = z.infer<typeof StyleFingerprintSchema>;
export type ThemeMode = StyleFingerprint["themeMode"];
export type DensityProfile = StyleFingerprint["density"];
export type RadiusProfile = StyleFingerprint["radiusProfile"];
export type ElevationStyle = StyleFingerprint["elevationStyle"];
