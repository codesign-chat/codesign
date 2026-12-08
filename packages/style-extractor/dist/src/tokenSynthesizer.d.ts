import { StyleFingerprint } from "./fingerprintSchema.js";
export interface SynthesizedColorPair {
    key: string;
    light: string;
    dark: string;
    role: "background" | "surface" | "overlay" | "border" | "text" | "brand" | "status";
}
export interface ContrastAdjustment {
    token: string;
    theme: "light" | "dark";
    backgroundToken: string;
    originalHex: string;
    adjustedHex: string;
    originalRatio: number;
    finalRatio: number;
}
export interface SynthesizedDesignSystem {
    id: string;
    name: string;
    themeMode: "light" | "dark";
    colors: SynthesizedColorPair[];
    spacePx: Record<string, number>;
    radiusPx: Record<string, number>;
    typography: Record<string, {
        fontSize: number;
        lineHeight: number;
        fontWeight: number;
    }>;
    shadows: Record<string, string>;
}
export declare function relativeLuminance(hex: string): number;
export declare function wcagContrastRatio(fgHex: string, bgHex: string): number;
export interface Oklch {
    l: number;
    c: number;
    h: number;
}
export declare function hexToOklch(hex: string): Oklch;
export declare function oklchToHex(l: number, c: number, h: number): string;
export interface ClampResult {
    hex: string;
    adjusted: boolean;
    originalRatio: number;
    finalRatio: number;
}
export declare function clampContrastToWcagAA(fgHex: string, bgHex: string, minRatio?: number): ClampResult;
export declare function synthesizeDesignSystem(fp: StyleFingerprint, idSuffix?: string): {
    designSystemSpec: SynthesizedDesignSystem;
    contrastAdjustments: ContrastAdjustment[];
};
