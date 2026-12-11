import { createRequire } from "node:module";
import path from "node:path";
import { z } from "zod";
import { ComponentSpecSchema, } from "./types.js";
const IGNORED_RUNTIME_PROPS = new Set(["ref", "key", "className", "style", "asChild"]);
let tsMorphModule;
function loadTsMorph() {
    if (!tsMorphModule) {
        try {
            tsMorphModule = createRequire(import.meta.url)("ts-morph");
        }
        catch {
            throw new Error("Component ingestion (sourceKind=react_repo) requires the ts-morph package. " +
                "Run npm ci in packages/ds-ingestor to enable it.");
        }
    }
    return tsMorphModule;
}
function isIgnoredRuntimeProp(name) {
    if (IGNORED_RUNTIME_PROPS.has(name))
        return true;
    if (/^on[A-Z]/.test(name))
        return true;
    if (name.startsWith("aria-") || name.startsWith("data-"))
        return true;
    return false;
}
function isReactNodeTypeText(typeText) {
    const clean = typeText.replace(/\s*\|\s*undefined/g, "").replace(/\s*\|\s*null/g, "").trim();
    return (clean === "ReactNode" ||
        clean === "React.ReactNode" ||
        clean === "JSX.Element" ||
        clean === "ReactElement" ||
        clean === "React.ReactElement");
}
function inferPropKind(typeText, typeObj) {
    if (typeObj) {
        if (typeObj.isUnion()) {
            const literals = [];
            for (const u of typeObj.getUnionTypes()) {
                if (u.isUndefined() || u.isNull())
                    continue;
                if (u.isStringLiteral()) {
                    const val = u.getLiteralValue();
                    if (typeof val === "string")
                        literals.push(val);
                }
                else if (u.isBooleanLiteral()) {
                    return { kind: "boolean" };
                }
            }
            if (literals.length > 0) {
                return { kind: "enum", values: Array.from(new Set(literals)) };
            }
        }
        if (typeObj.isBoolean() || typeText.includes("boolean")) {
            return { kind: "boolean" };
        }
        if (typeObj.isNumber() || typeText.includes("number")) {
            return { kind: "number" };
        }
        if (typeObj.isArray() || typeText.includes("string[]") || typeText.includes("Array<string>")) {
            return { kind: "stringArray" };
        }
    }
    // Text fallback for union literals when type checker doesn't expand
    const litMatches = Array.from(typeText.matchAll(/["']([^"']+)["']/g)).map((m) => m[1]);
    if (litMatches.length > 0 && typeText.includes("|")) {
        return { kind: "enum", values: Array.from(new Set(litMatches)) };
    }
    if (typeText.includes("boolean"))
        return { kind: "boolean" };
    if (typeText.includes("number"))
        return { kind: "number" };
    if (typeText.includes("string[]") || typeText.includes("Array<string>"))
        return { kind: "stringArray" };
    return { kind: "string" };
}
function extractCvaVariants(sf) {
    const { Node, SyntaxKind } = loadTsMorph();
    const result = {};
    const calls = sf.getDescendantsOfKind(SyntaxKind.CallExpression);
    for (const call of calls) {
        if (call.getExpression().getText() !== "cva")
            continue;
        const args = call.getArguments();
        const configArg = args[1];
        if (!configArg || !Node.isObjectLiteralExpression(configArg))
            continue;
        const variantsProp = configArg.getProperty("variants");
        if (!variantsProp || !Node.isPropertyAssignment(variantsProp))
            continue;
        const variantsInit = variantsProp.getInitializer();
        if (!variantsInit || !Node.isObjectLiteralExpression(variantsInit))
            continue;
        for (const vGroup of variantsInit.getProperties()) {
            if (!Node.isPropertyAssignment(vGroup))
                continue;
            const groupName = vGroup.getName().replace(/["']/g, "");
            const groupInit = vGroup.getInitializer();
            if (!groupInit || !Node.isObjectLiteralExpression(groupInit))
                continue;
            const keys = groupInit
                .getProperties()
                .filter((p) => Node.isPropertyAssignment(p))
                .map((p) => p.getName().replace(/["']/g, ""));
            if (keys.length > 0) {
                result[groupName] = keys;
            }
        }
    }
    return result;
}
function collectMembersFromPropsDecl(decl) {
    const { Node } = loadTsMorph();
    const members = [];
    if (Node.isInterfaceDeclaration(decl)) {
        for (const prop of decl.getProperties()) {
            members.push({
                name: prop.getName().replace(/["']/g, ""),
                required: !prop.hasQuestionToken(),
                typeText: prop.getTypeNode()?.getText() ?? prop.getType().getText(),
                typeObj: prop.getType(),
            });
        }
    }
    else {
        const tNode = decl.getTypeNode();
        if (tNode && Node.isTypeLiteral(tNode)) {
            for (const prop of tNode.getProperties()) {
                members.push({
                    name: prop.getName().replace(/["']/g, ""),
                    required: !prop.hasQuestionToken(),
                    typeText: prop.getTypeNode()?.getText() ?? prop.getType().getText(),
                    typeObj: prop.getType(),
                });
            }
        }
        else {
            for (const sym of decl.getType().getProperties()) {
                const valDecl = sym.getValueDeclaration() ?? sym.getDeclarations()[0];
                if (!valDecl)
                    continue;
                // Skip inherited DOM attributes from HTMLAttributes<...> if they come from lib.dom
                const sfPath = valDecl.getSourceFile().getFilePath();
                if (sfPath.includes("node_modules/@types/react") || sfPath.includes("lib.dom")) {
                    continue;
                }
                const propType = sym.getTypeAtLocation(decl);
                const optional = sym.isOptional();
                members.push({
                    name: sym.getName(),
                    required: !optional,
                    typeText: propType.getText(decl),
                    typeObj: propType,
                });
            }
        }
    }
    return members;
}
function extractExportedComponentNames(sf) {
    const names = new Set();
    for (const fn of sf.getFunctions()) {
        if (fn.isExported()) {
            const n = fn.getName();
            if (n && /^[A-Z]/.test(n))
                names.add(n);
        }
    }
    for (const vs of sf.getVariableStatements()) {
        if (!vs.isExported())
            continue;
        for (const decl of vs.getDeclarations()) {
            const n = decl.getName();
            if (/^[A-Z]/.test(n))
                names.add(n);
        }
    }
    for (const exp of sf.getExportDeclarations()) {
        for (const named of exp.getNamedExports()) {
            const n = named.getName();
            if (/^[A-Z]/.test(n))
                names.add(n);
        }
    }
    return Array.from(names);
}
export function extractComponentsFromSourceFiles(sourceFiles) {
    const specs = [];
    for (const sf of sourceFiles) {
        const exportedNames = extractExportedComponentNames(sf);
        if (exportedNames.length === 0)
            continue;
        const cvaVariants = extractCvaVariants(sf);
        const interfaces = sf.getInterfaces();
        const typeAliases = sf.getTypeAliases();
        for (const compName of exportedNames) {
            const propsDecl = interfaces.find((i) => i.getName() === `${compName}Props`) ??
                typeAliases.find((t) => t.getName() === `${compName}Props`) ??
                interfaces.find((i) => i.getName().endsWith("Props")) ??
                typeAliases.find((t) => t.getName().endsWith("Props"));
            const props = [];
            const slots = [];
            let variants = cvaVariants["variant"] ? [...cvaVariants["variant"]] : [];
            if (propsDecl) {
                const rawMembers = collectMembersFromPropsDecl(propsDecl);
                for (const m of rawMembers) {
                    if (isIgnoredRuntimeProp(m.name))
                        continue;
                    if (isReactNodeTypeText(m.typeText)) {
                        const slotName = m.name === "children" ? "body" : m.name;
                        if (!slots.some((s) => s.name === slotName)) {
                            slots.push({ name: slotName });
                        }
                        continue;
                    }
                    const propKind = inferPropKind(m.typeText, m.typeObj);
                    if (m.name === "variant" && propKind.kind === "enum") {
                        variants = propKind.values;
                        continue;
                    }
                    props.push({
                        name: m.name,
                        required: m.required,
                        propKind,
                    });
                }
            }
            // Merge any cva variant groups (e.g. `size`) not already covered by explicit Props
            for (const [groupName, values] of Object.entries(cvaVariants)) {
                if (groupName === "variant") {
                    for (const v of values) {
                        if (!variants.includes(v))
                            variants.push(v);
                    }
                    continue;
                }
                if (!props.some((p) => p.name === groupName)) {
                    props.push({
                        name: groupName,
                        required: false,
                        propKind: { kind: "enum", values },
                    });
                }
            }
            if (variants.length === 0) {
                variants = ["default"];
            }
            specs.push(ComponentSpecSchema.parse({
                name: compName,
                variants,
                props,
                slots,
                sourceFile: path.basename(sf.getFilePath()),
            }));
        }
    }
    return specs;
}
export function ingestComponentsFromDirectory(dirPath) {
    const { Project } = loadTsMorph();
    const project = new Project({
        compilerOptions: {
            jsx: 4, // ReactJSX
            strict: true,
            target: 99, // ESNext
            moduleResolution: 99, // Bundler
        },
        skipAddingFilesFromTsConfig: true,
    });
    project.addSourceFilesAtPaths(path.join(dirPath, "**/*.tsx"));
    return extractComponentsFromSourceFiles(project.getSourceFiles());
}
export function buildDynamicComponentValidator(specs) {
    const specMap = new Map(specs.map((s) => [s.name, s]));
    return z
        .object({
        component: z.string(),
        variant: z.string(),
        props: z.record(z.string(), z.unknown()),
    })
        .strict()
        .superRefine((val, ctx) => {
        const spec = specMap.get(val.component);
        if (!spec) {
            ctx.addIssue({
                code: z.ZodIssueCode.custom,
                path: ["component"],
                message: `Unknown component '${val.component}'. Allowed: ${specs.map((s) => s.name).join(", ")}`,
            });
            return;
        }
        if (!spec.variants.includes(val.variant)) {
            ctx.addIssue({
                code: z.ZodIssueCode.custom,
                path: ["variant"],
                message: `Invalid variant '${val.variant}' for ${spec.name}. Allowed: ${spec.variants.join(", ")}`,
            });
        }
        for (const p of spec.props) {
            const pv = val.props[p.name];
            if (pv === undefined) {
                if (p.required) {
                    ctx.addIssue({
                        code: z.ZodIssueCode.custom,
                        path: ["props", p.name],
                        message: `Missing required prop '${p.name}' on ${spec.name}`,
                    });
                }
                continue;
            }
            if (p.propKind.kind === "boolean" && typeof pv !== "boolean") {
                ctx.addIssue({
                    code: z.ZodIssueCode.custom,
                    path: ["props", p.name],
                    message: `Prop '${p.name}' on ${spec.name} must be boolean`,
                });
            }
            else if (p.propKind.kind === "number" && typeof pv !== "number") {
                ctx.addIssue({
                    code: z.ZodIssueCode.custom,
                    path: ["props", p.name],
                    message: `Prop '${p.name}' on ${spec.name} must be number`,
                });
            }
            else if (p.propKind.kind === "enum" && (typeof pv !== "string" || !p.propKind.values.includes(pv))) {
                ctx.addIssue({
                    code: z.ZodIssueCode.custom,
                    path: ["props", p.name],
                    message: `Prop '${p.name}' on ${spec.name} must be one of: ${p.propKind.values.join(", ")}`,
                });
            }
        }
    });
}
