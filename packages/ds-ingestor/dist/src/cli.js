import fs from "node:fs";
import { ingestDesignSystem } from "./index.js";
const raw = fs.readFileSync(0, "utf8").trim();
const input = JSON.parse(raw);
const result = ingestDesignSystem({
    sourceKind: input.sourceKind,
    sourcePath: input.sourcePath,
});
process.stdout.write(JSON.stringify(result));
