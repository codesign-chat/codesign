import fs from "node:fs";
import { ingestDesignSystem } from "./index.js";

interface CliInput {
  sourceKind: "figma_json" | "tailwind_css" | "react_repo";
  sourcePath: string;
}

const raw = fs.readFileSync(0, "utf8").trim();
const input = JSON.parse(raw) as CliInput;
const result = ingestDesignSystem({
  sourceKind: input.sourceKind,
  sourcePath: input.sourcePath,
});
process.stdout.write(JSON.stringify(result));
