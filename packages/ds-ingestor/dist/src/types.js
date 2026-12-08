import { z } from "zod";
export const ColorTokenPairSchema = z
    .object({
    key: z.string().min(1),
    light: z.string().regex(/^#[0-9A-Fa-f]{6}([0-9A-Fa-f]{2})?$/),
    dark: z.string().regex(/^#[0-9A-Fa-f]{6}([0-9A-Fa-f]{2})?$/),
    role: z.enum(["background", "surface", "overlay", "border", "text", "brand", "status", "extended"]),
})
    .strict();
export const PropKindSchema = z.discriminatedUnion("kind", [
    z.object({ kind: z.literal("string") }).strict(),
    z.object({ kind: z.literal("boolean") }).strict(),
    z.object({ kind: z.literal("number") }).strict(),
    z.object({ kind: z.literal("enum"), values: z.array(z.string().min(1)).min(1) }).strict(),
    z.object({ kind: z.literal("stringArray") }).strict(),
]);
export const PropFieldSpecSchema = z
    .object({
    name: z.string().min(1),
    required: z.boolean(),
    propKind: PropKindSchema,
    defaultValue: z.union([z.string(), z.boolean(), z.number(), z.array(z.string())]).optional(),
})
    .strict();
export const SlotSpecSchema = z
    .object({
    name: z.string().min(1),
    maxChildren: z.number().int().positive().optional(),
})
    .strict();
export const ComponentSpecSchema = z
    .object({
    name: z.string().min(1),
    variants: z.array(z.string().min(1)),
    props: z.array(PropFieldSpecSchema),
    slots: z.array(SlotSpecSchema),
    sourceFile: z.string().optional(),
})
    .strict();
export const DesignSystemSpecSchema = z
    .object({
    id: z.string().min(1),
    name: z.string().min(1),
    themeMode: z.enum(["light", "dark"]),
    colors: z.array(ColorTokenPairSchema),
    extendedColors: z.record(z.string(), z.object({ light: z.string(), dark: z.string() }).strict()),
    spacePx: z.record(z.string(), z.number()),
    radiusPx: z.record(z.string(), z.number()),
    typography: z.record(z.string(), z
        .object({
        fontSize: z.number(),
        lineHeight: z.number(),
        fontWeight: z.number(),
    })
        .strict()),
    shadows: z.record(z.string(), z.string()),
    components: z.array(ComponentSpecSchema),
})
    .strict();
