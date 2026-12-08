import path from "node:path";
import { ingestComponentsFromDirectory } from "./componentIngestor.js";
import { ingestTokensFromContent, ingestTokensFromFile } from "./tokenIngestor.js";
import { DesignSystemSpec, IngestReport } from "./types.js";

export * from "./types.js";
export {
  clampTextContrast,
  ingestTokensFromContent,
  ingestTokensFromFile,
  wcagContrastRatio,
} from "./tokenIngestor.js";
export {
  buildDynamicComponentValidator,
  extractComponentsFromSourceFiles,
  ingestComponentsFromDirectory,
} from "./componentIngestor.js";

export function ingestDesignSystem(opts: {
  sourceKind: "figma_json" | "tailwind_css" | "react_repo";
  sourcePath: string;
}): { spec: DesignSystemSpec; report: IngestReport } {
  if (opts.sourceKind === "react_repo") {
    const components = ingestComponentsFromDirectory(opts.sourcePath);
    const base = ingestTokensFromContent("tailwind_css", "", path.basename(opts.sourcePath));
    const spec: DesignSystemSpec = {
      ...base.spec,
      id: `ds_react_${path.basename(opts.sourcePath).replace(/[^a-zA-Z0-9_-]/g, "_")}`,
      name: `React Repo (${path.basename(opts.sourcePath)})`,
      components,
    };
    const report: IngestReport = {
      ...base.report,
      sourceKind: "react_repo",
      sourceName: opts.sourcePath,
      componentCount: components.length,
    };
    return { spec, report };
  }

  return ingestTokensFromFile(opts.sourceKind, opts.sourcePath);
}
