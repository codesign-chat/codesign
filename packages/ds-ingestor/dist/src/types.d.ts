import { z } from "zod";
export declare const ColorTokenPairSchema: z.ZodObject<{
    key: z.ZodString;
    light: z.ZodString;
    dark: z.ZodString;
    role: z.ZodEnum<["background", "surface", "overlay", "border", "text", "brand", "status", "extended"]>;
}, "strict", z.ZodTypeAny, {
    key: string;
    light: string;
    dark: string;
    role: "status" | "background" | "surface" | "overlay" | "border" | "text" | "brand" | "extended";
}, {
    key: string;
    light: string;
    dark: string;
    role: "status" | "background" | "surface" | "overlay" | "border" | "text" | "brand" | "extended";
}>;
export type ColorTokenPair = z.infer<typeof ColorTokenPairSchema>;
export declare const PropKindSchema: z.ZodDiscriminatedUnion<"kind", [z.ZodObject<{
    kind: z.ZodLiteral<"string">;
}, "strict", z.ZodTypeAny, {
    kind: "string";
}, {
    kind: "string";
}>, z.ZodObject<{
    kind: z.ZodLiteral<"boolean">;
}, "strict", z.ZodTypeAny, {
    kind: "boolean";
}, {
    kind: "boolean";
}>, z.ZodObject<{
    kind: z.ZodLiteral<"number">;
}, "strict", z.ZodTypeAny, {
    kind: "number";
}, {
    kind: "number";
}>, z.ZodObject<{
    kind: z.ZodLiteral<"enum">;
    values: z.ZodArray<z.ZodString, "many">;
}, "strict", z.ZodTypeAny, {
    values: string[];
    kind: "enum";
}, {
    values: string[];
    kind: "enum";
}>, z.ZodObject<{
    kind: z.ZodLiteral<"stringArray">;
}, "strict", z.ZodTypeAny, {
    kind: "stringArray";
}, {
    kind: "stringArray";
}>]>;
export type PropKindSpec = z.infer<typeof PropKindSchema>;
export declare const PropFieldSpecSchema: z.ZodObject<{
    name: z.ZodString;
    required: z.ZodBoolean;
    propKind: z.ZodDiscriminatedUnion<"kind", [z.ZodObject<{
        kind: z.ZodLiteral<"string">;
    }, "strict", z.ZodTypeAny, {
        kind: "string";
    }, {
        kind: "string";
    }>, z.ZodObject<{
        kind: z.ZodLiteral<"boolean">;
    }, "strict", z.ZodTypeAny, {
        kind: "boolean";
    }, {
        kind: "boolean";
    }>, z.ZodObject<{
        kind: z.ZodLiteral<"number">;
    }, "strict", z.ZodTypeAny, {
        kind: "number";
    }, {
        kind: "number";
    }>, z.ZodObject<{
        kind: z.ZodLiteral<"enum">;
        values: z.ZodArray<z.ZodString, "many">;
    }, "strict", z.ZodTypeAny, {
        values: string[];
        kind: "enum";
    }, {
        values: string[];
        kind: "enum";
    }>, z.ZodObject<{
        kind: z.ZodLiteral<"stringArray">;
    }, "strict", z.ZodTypeAny, {
        kind: "stringArray";
    }, {
        kind: "stringArray";
    }>]>;
    defaultValue: z.ZodOptional<z.ZodUnion<[z.ZodString, z.ZodBoolean, z.ZodNumber, z.ZodArray<z.ZodString, "many">]>>;
}, "strict", z.ZodTypeAny, {
    name: string;
    required: boolean;
    propKind: {
        kind: "string";
    } | {
        kind: "boolean";
    } | {
        kind: "number";
    } | {
        values: string[];
        kind: "enum";
    } | {
        kind: "stringArray";
    };
    defaultValue?: string | number | boolean | string[] | undefined;
}, {
    name: string;
    required: boolean;
    propKind: {
        kind: "string";
    } | {
        kind: "boolean";
    } | {
        kind: "number";
    } | {
        values: string[];
        kind: "enum";
    } | {
        kind: "stringArray";
    };
    defaultValue?: string | number | boolean | string[] | undefined;
}>;
export type PropFieldSpec = z.infer<typeof PropFieldSpecSchema>;
export declare const SlotSpecSchema: z.ZodObject<{
    name: z.ZodString;
    maxChildren: z.ZodOptional<z.ZodNumber>;
}, "strict", z.ZodTypeAny, {
    name: string;
    maxChildren?: number | undefined;
}, {
    name: string;
    maxChildren?: number | undefined;
}>;
export type SlotSpec = z.infer<typeof SlotSpecSchema>;
export declare const ComponentSpecSchema: z.ZodObject<{
    name: z.ZodString;
    variants: z.ZodArray<z.ZodString, "many">;
    props: z.ZodArray<z.ZodObject<{
        name: z.ZodString;
        required: z.ZodBoolean;
        propKind: z.ZodDiscriminatedUnion<"kind", [z.ZodObject<{
            kind: z.ZodLiteral<"string">;
        }, "strict", z.ZodTypeAny, {
            kind: "string";
        }, {
            kind: "string";
        }>, z.ZodObject<{
            kind: z.ZodLiteral<"boolean">;
        }, "strict", z.ZodTypeAny, {
            kind: "boolean";
        }, {
            kind: "boolean";
        }>, z.ZodObject<{
            kind: z.ZodLiteral<"number">;
        }, "strict", z.ZodTypeAny, {
            kind: "number";
        }, {
            kind: "number";
        }>, z.ZodObject<{
            kind: z.ZodLiteral<"enum">;
            values: z.ZodArray<z.ZodString, "many">;
        }, "strict", z.ZodTypeAny, {
            values: string[];
            kind: "enum";
        }, {
            values: string[];
            kind: "enum";
        }>, z.ZodObject<{
            kind: z.ZodLiteral<"stringArray">;
        }, "strict", z.ZodTypeAny, {
            kind: "stringArray";
        }, {
            kind: "stringArray";
        }>]>;
        defaultValue: z.ZodOptional<z.ZodUnion<[z.ZodString, z.ZodBoolean, z.ZodNumber, z.ZodArray<z.ZodString, "many">]>>;
    }, "strict", z.ZodTypeAny, {
        name: string;
        required: boolean;
        propKind: {
            kind: "string";
        } | {
            kind: "boolean";
        } | {
            kind: "number";
        } | {
            values: string[];
            kind: "enum";
        } | {
            kind: "stringArray";
        };
        defaultValue?: string | number | boolean | string[] | undefined;
    }, {
        name: string;
        required: boolean;
        propKind: {
            kind: "string";
        } | {
            kind: "boolean";
        } | {
            kind: "number";
        } | {
            values: string[];
            kind: "enum";
        } | {
            kind: "stringArray";
        };
        defaultValue?: string | number | boolean | string[] | undefined;
    }>, "many">;
    slots: z.ZodArray<z.ZodObject<{
        name: z.ZodString;
        maxChildren: z.ZodOptional<z.ZodNumber>;
    }, "strict", z.ZodTypeAny, {
        name: string;
        maxChildren?: number | undefined;
    }, {
        name: string;
        maxChildren?: number | undefined;
    }>, "many">;
    sourceFile: z.ZodOptional<z.ZodString>;
}, "strict", z.ZodTypeAny, {
    name: string;
    variants: string[];
    props: {
        name: string;
        required: boolean;
        propKind: {
            kind: "string";
        } | {
            kind: "boolean";
        } | {
            kind: "number";
        } | {
            values: string[];
            kind: "enum";
        } | {
            kind: "stringArray";
        };
        defaultValue?: string | number | boolean | string[] | undefined;
    }[];
    slots: {
        name: string;
        maxChildren?: number | undefined;
    }[];
    sourceFile?: string | undefined;
}, {
    name: string;
    variants: string[];
    props: {
        name: string;
        required: boolean;
        propKind: {
            kind: "string";
        } | {
            kind: "boolean";
        } | {
            kind: "number";
        } | {
            values: string[];
            kind: "enum";
        } | {
            kind: "stringArray";
        };
        defaultValue?: string | number | boolean | string[] | undefined;
    }[];
    slots: {
        name: string;
        maxChildren?: number | undefined;
    }[];
    sourceFile?: string | undefined;
}>;
export type ComponentSpec = z.infer<typeof ComponentSpecSchema>;
export declare const DesignSystemSpecSchema: z.ZodObject<{
    id: z.ZodString;
    name: z.ZodString;
    themeMode: z.ZodEnum<["light", "dark"]>;
    colors: z.ZodArray<z.ZodObject<{
        key: z.ZodString;
        light: z.ZodString;
        dark: z.ZodString;
        role: z.ZodEnum<["background", "surface", "overlay", "border", "text", "brand", "status", "extended"]>;
    }, "strict", z.ZodTypeAny, {
        key: string;
        light: string;
        dark: string;
        role: "status" | "background" | "surface" | "overlay" | "border" | "text" | "brand" | "extended";
    }, {
        key: string;
        light: string;
        dark: string;
        role: "status" | "background" | "surface" | "overlay" | "border" | "text" | "brand" | "extended";
    }>, "many">;
    extendedColors: z.ZodRecord<z.ZodString, z.ZodObject<{
        light: z.ZodString;
        dark: z.ZodString;
    }, "strict", z.ZodTypeAny, {
        light: string;
        dark: string;
    }, {
        light: string;
        dark: string;
    }>>;
    spacePx: z.ZodRecord<z.ZodString, z.ZodNumber>;
    radiusPx: z.ZodRecord<z.ZodString, z.ZodNumber>;
    typography: z.ZodRecord<z.ZodString, z.ZodObject<{
        fontSize: z.ZodNumber;
        lineHeight: z.ZodNumber;
        fontWeight: z.ZodNumber;
    }, "strict", z.ZodTypeAny, {
        fontSize: number;
        lineHeight: number;
        fontWeight: number;
    }, {
        fontSize: number;
        lineHeight: number;
        fontWeight: number;
    }>>;
    shadows: z.ZodRecord<z.ZodString, z.ZodString>;
    components: z.ZodArray<z.ZodObject<{
        name: z.ZodString;
        variants: z.ZodArray<z.ZodString, "many">;
        props: z.ZodArray<z.ZodObject<{
            name: z.ZodString;
            required: z.ZodBoolean;
            propKind: z.ZodDiscriminatedUnion<"kind", [z.ZodObject<{
                kind: z.ZodLiteral<"string">;
            }, "strict", z.ZodTypeAny, {
                kind: "string";
            }, {
                kind: "string";
            }>, z.ZodObject<{
                kind: z.ZodLiteral<"boolean">;
            }, "strict", z.ZodTypeAny, {
                kind: "boolean";
            }, {
                kind: "boolean";
            }>, z.ZodObject<{
                kind: z.ZodLiteral<"number">;
            }, "strict", z.ZodTypeAny, {
                kind: "number";
            }, {
                kind: "number";
            }>, z.ZodObject<{
                kind: z.ZodLiteral<"enum">;
                values: z.ZodArray<z.ZodString, "many">;
            }, "strict", z.ZodTypeAny, {
                values: string[];
                kind: "enum";
            }, {
                values: string[];
                kind: "enum";
            }>, z.ZodObject<{
                kind: z.ZodLiteral<"stringArray">;
            }, "strict", z.ZodTypeAny, {
                kind: "stringArray";
            }, {
                kind: "stringArray";
            }>]>;
            defaultValue: z.ZodOptional<z.ZodUnion<[z.ZodString, z.ZodBoolean, z.ZodNumber, z.ZodArray<z.ZodString, "many">]>>;
        }, "strict", z.ZodTypeAny, {
            name: string;
            required: boolean;
            propKind: {
                kind: "string";
            } | {
                kind: "boolean";
            } | {
                kind: "number";
            } | {
                values: string[];
                kind: "enum";
            } | {
                kind: "stringArray";
            };
            defaultValue?: string | number | boolean | string[] | undefined;
        }, {
            name: string;
            required: boolean;
            propKind: {
                kind: "string";
            } | {
                kind: "boolean";
            } | {
                kind: "number";
            } | {
                values: string[];
                kind: "enum";
            } | {
                kind: "stringArray";
            };
            defaultValue?: string | number | boolean | string[] | undefined;
        }>, "many">;
        slots: z.ZodArray<z.ZodObject<{
            name: z.ZodString;
            maxChildren: z.ZodOptional<z.ZodNumber>;
        }, "strict", z.ZodTypeAny, {
            name: string;
            maxChildren?: number | undefined;
        }, {
            name: string;
            maxChildren?: number | undefined;
        }>, "many">;
        sourceFile: z.ZodOptional<z.ZodString>;
    }, "strict", z.ZodTypeAny, {
        name: string;
        variants: string[];
        props: {
            name: string;
            required: boolean;
            propKind: {
                kind: "string";
            } | {
                kind: "boolean";
            } | {
                kind: "number";
            } | {
                values: string[];
                kind: "enum";
            } | {
                kind: "stringArray";
            };
            defaultValue?: string | number | boolean | string[] | undefined;
        }[];
        slots: {
            name: string;
            maxChildren?: number | undefined;
        }[];
        sourceFile?: string | undefined;
    }, {
        name: string;
        variants: string[];
        props: {
            name: string;
            required: boolean;
            propKind: {
                kind: "string";
            } | {
                kind: "boolean";
            } | {
                kind: "number";
            } | {
                values: string[];
                kind: "enum";
            } | {
                kind: "stringArray";
            };
            defaultValue?: string | number | boolean | string[] | undefined;
        }[];
        slots: {
            name: string;
            maxChildren?: number | undefined;
        }[];
        sourceFile?: string | undefined;
    }>, "many">;
}, "strict", z.ZodTypeAny, {
    name: string;
    id: string;
    themeMode: "light" | "dark";
    colors: {
        key: string;
        light: string;
        dark: string;
        role: "status" | "background" | "surface" | "overlay" | "border" | "text" | "brand" | "extended";
    }[];
    extendedColors: Record<string, {
        light: string;
        dark: string;
    }>;
    spacePx: Record<string, number>;
    radiusPx: Record<string, number>;
    typography: Record<string, {
        fontSize: number;
        lineHeight: number;
        fontWeight: number;
    }>;
    shadows: Record<string, string>;
    components: {
        name: string;
        variants: string[];
        props: {
            name: string;
            required: boolean;
            propKind: {
                kind: "string";
            } | {
                kind: "boolean";
            } | {
                kind: "number";
            } | {
                values: string[];
                kind: "enum";
            } | {
                kind: "stringArray";
            };
            defaultValue?: string | number | boolean | string[] | undefined;
        }[];
        slots: {
            name: string;
            maxChildren?: number | undefined;
        }[];
        sourceFile?: string | undefined;
    }[];
}, {
    name: string;
    id: string;
    themeMode: "light" | "dark";
    colors: {
        key: string;
        light: string;
        dark: string;
        role: "status" | "background" | "surface" | "overlay" | "border" | "text" | "brand" | "extended";
    }[];
    extendedColors: Record<string, {
        light: string;
        dark: string;
    }>;
    spacePx: Record<string, number>;
    radiusPx: Record<string, number>;
    typography: Record<string, {
        fontSize: number;
        lineHeight: number;
        fontWeight: number;
    }>;
    shadows: Record<string, string>;
    components: {
        name: string;
        variants: string[];
        props: {
            name: string;
            required: boolean;
            propKind: {
                kind: "string";
            } | {
                kind: "boolean";
            } | {
                kind: "number";
            } | {
                values: string[];
                kind: "enum";
            } | {
                kind: "stringArray";
            };
            defaultValue?: string | number | boolean | string[] | undefined;
        }[];
        slots: {
            name: string;
            maxChildren?: number | undefined;
        }[];
        sourceFile?: string | undefined;
    }[];
}>;
export type DesignSystemSpec = z.infer<typeof DesignSystemSpecSchema>;
export interface ContrastAdjustmentRecord {
    token: string;
    theme: "light" | "dark";
    backgroundToken: string;
    originalHex: string;
    adjustedHex: string;
    originalRatio: number;
    finalRatio: number;
}
export interface IngestWarning {
    code: string;
    message: string;
    token?: string;
}
export interface IngestReport {
    sourceKind: "figma_json" | "tailwind_css" | "react_repo";
    sourceName: string;
    mappedCount: number;
    extendedCount: number;
    componentCount: number;
    warnings: IngestWarning[];
    contrastAdjustments: ContrastAdjustmentRecord[];
}
