import type { SourceFile } from "ts-morph";
import { z } from "zod";
import { ComponentSpec } from "./types.js";
export declare function extractComponentsFromSourceFiles(sourceFiles: SourceFile[]): ComponentSpec[];
export declare function ingestComponentsFromDirectory(dirPath: string): ComponentSpec[];
export declare function buildDynamicComponentValidator(specs: ComponentSpec[]): z.ZodType<{
    component: string;
    variant: string;
    props: Record<string, unknown>;
}>;
