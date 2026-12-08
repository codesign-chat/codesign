import { DesignSystemSpec, IngestReport } from "./types.js";
export declare function wcagContrastRatio(fgHex: string, bgHex: string): number;
export declare function clampTextContrast(fgHex: string, bgHex: string, minRatio?: number): string;
export declare function ingestTokensFromContent(sourceKind: "figma_json" | "tailwind_css", content: string, sourceName?: string): {
    spec: DesignSystemSpec;
    report: IngestReport;
};
export declare function ingestTokensFromFile(sourceKind: "figma_json" | "tailwind_css", filePath: string): {
    spec: DesignSystemSpec;
    report: IngestReport;
};
