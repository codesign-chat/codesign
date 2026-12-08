import path from "node:path";
import { ingestComponentsFromDirectory } from "./componentIngestor.js";
import { ingestTokensFromContent, ingestTokensFromFile } from "./tokenIngestor.js";
export * from "./types.js";
export { clampTextContrast, ingestTokensFromContent, ingestTokensFromFile, wcagContrastRatio, } from "./tokenIngestor.js";
export { buildDynamicComponentValidator, extractComponentsFromSourceFiles, ingestComponentsFromDirectory, } from "./componentIngestor.js";
export function ingestDesignSystem(opts) {
    if (opts.sourceKind === "react_repo") {
        const components = ingestComponentsFromDirectory(opts.sourcePath);
        const base = ingestTokensFromContent("tailwind_css", "", path.basename(opts.sourcePath));
        const spec = {
            ...base.spec,
            id: `ds_react_${path.basename(opts.sourcePath).replace(/[^a-zA-Z0-9_-]/g, "_")}`,
            name: `React Repo (${path.basename(opts.sourcePath)})`,
            components,
        };
        const report = {
            ...base.report,
            sourceKind: "react_repo",
            sourceName: opts.sourcePath,
            componentCount: components.length,
        };
        return { spec, report };
    }
    return ingestTokensFromFile(opts.sourceKind, opts.sourcePath);
}
