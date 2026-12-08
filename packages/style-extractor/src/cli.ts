import fs from "node:fs";
import { extractStyleFromReference } from "./index.js";

interface CliInput {
  imagePath: string;
  preserveBrandHex?: string;
  themeOverride?: "light" | "dark";
}

async function main(): Promise<void> {
  const raw = fs.readFileSync(0, "utf8").trim();
  const input = JSON.parse(raw) as CliInput;
  const result = await extractStyleFromReference({
    imagePath: input.imagePath,
    preserveBrandHex: input.preserveBrandHex,
    themeOverride: input.themeOverride,
  });
  process.stdout.write(JSON.stringify(result));
}

main().catch((err: unknown) => {
  process.stderr.write(String(err));
  process.exit(1);
});
