import fs from "node:fs";
import { extractStyleFromReference } from "./index.js";
async function main() {
    const raw = fs.readFileSync(0, "utf8").trim();
    const input = JSON.parse(raw);
    const result = await extractStyleFromReference({
        imagePath: input.imagePath,
        preserveBrandHex: input.preserveBrandHex,
        themeOverride: input.themeOverride,
    });
    process.stdout.write(JSON.stringify(result));
}
main().catch((err) => {
    process.stderr.write(String(err));
    process.exit(1);
});
