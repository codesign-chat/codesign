import { DesignSystemSpec, IngestReport } from "./types.js";
export * from "./types.js";
export { clampTextContrast, ingestTokensFromContent, ingestTokensFromFile, wcagContrastRatio, } from "./tokenIngestor.js";
export { buildDynamicComponentValidator, extractComponentsFromSourceFiles, ingestComponentsFromDirectory, } from "./componentIngestor.js";
export declare function ingestDesignSystem(opts: {
    sourceKind: "figma_json" | "tailwind_css" | "react_repo";
    sourcePath: string;
}): {
    spec: DesignSystemSpec;
    report: IngestReport;
};
