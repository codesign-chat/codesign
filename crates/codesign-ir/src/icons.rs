use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IconSpec {
    pub key: &'static str,
    pub paths: &'static [&'static str],
    pub view_box: &'static str,
}

/// Standard icon size steps (in px).
pub const ALLOWED_ICON_SIZES: &[f32] = &[12.0, 16.0, 20.0, 24.0, 32.0, 48.0];

/// 26 high-frequency crisp 24x24 stroke icons (`$icon.*`).
pub const ICON_REGISTRY: &[IconSpec] = &[
    IconSpec {
        key: "$icon.home",
        view_box: "0 0 24 24",
        paths: &["M3 10.5L12 3L21 10.5V20C21 20.55 20.55 21 20 21H15V14H9V21H4C3.45 21 3 20.55 3 20V10.5Z"],
    },
    IconSpec {
        key: "$icon.dashboard",
        view_box: "0 0 24 24",
        paths: &[
            "M3 3H10V10H3V3Z",
            "M14 3H21V10H14V3Z",
            "M14 14H21V21H14V14Z",
            "M3 14H10V21H3V14Z",
        ],
    },
    IconSpec {
        key: "$icon.search",
        view_box: "0 0 24 24",
        paths: &[
            "M11 4C7.13 4 4 7.13 4 11C4 14.87 7.13 18 11 18C14.87 18 18 14.87 18 11C18 7.13 14.87 4 11 4Z",
            "M21 21L16.65 16.65",
        ],
    },
    IconSpec {
        key: "$icon.settings",
        view_box: "0 0 24 24",
        paths: &[
            "M12 8C9.79 8 8 9.79 8 12C8 14.21 9.79 16 12 16C14.21 16 16 14.21 16 12C16 9.79 14.21 8 12 8Z",
            "M12 2V4M12 20V22M4.93 4.93L6.34 6.34M17.66 17.66L19.07 19.07M2 12H4M20 12H22M4.93 19.07L6.34 17.66M17.66 6.34L19.07 4.93",
        ],
    },
    IconSpec {
        key: "$icon.user",
        view_box: "0 0 24 24",
        paths: &[
            "M12 4C9.79 4 8 5.79 8 8C8 10.21 9.79 12 12 12C14.21 12 16 10.21 16 8C16 5.79 14.21 4 12 4Z",
            "M4 20C4 16.69 7.58 14 12 14C16.42 14 20 16.69 20 20",
        ],
    },
    IconSpec {
        key: "$icon.users",
        view_box: "0 0 24 24",
        paths: &[
            "M9 5C7.34 5 6 6.34 6 8C6 9.66 7.34 11 9 11C10.66 11 12 9.66 12 8C12 6.34 10.66 5 9 5Z",
            "M3 19C3 16.24 5.69 14 9 14C12.31 14 15 16.24 15 19",
            "M16 6C17.1 6 18 6.9 18 8C18 9.1 17.1 10 16 10",
            "M17 14C19.21 14.46 21 16.41 21 19",
        ],
    },
    IconSpec {
        key: "$icon.bell",
        view_box: "0 0 24 24",
        paths: &[
            "M18 8C18 4.69 15.31 2 12 2C8.69 2 6 4.69 6 8C6 15 3 17 3 17H21C21 17 18 15 18 8Z",
            "M13.73 21C13.38 21.6 12.73 22 12 22C11.27 22 10.62 21.6 10.27 21",
        ],
    },
    IconSpec {
        key: "$icon.mail",
        view_box: "0 0 24 24",
        paths: &[
            "M4 4H20C21.1 4 22 4.9 22 6V18C22 19.1 21.1 20 20 20H4C2.9 20 2 19.1 2 18V6C2 4.9 2.9 4 4 4Z",
            "M22 6L12 13L2 6",
        ],
    },
    IconSpec {
        key: "$icon.calendar",
        view_box: "0 0 24 24",
        paths: &[
            "M4 5H20C20.55 5 21 5.45 21 6V20C21 20.55 20.55 21 20 21H4C3.45 21 3 20.55 3 20V6C3 5.45 3.45 5 4 5Z",
            "M16 2V6M8 2V6M3 10H21",
        ],
    },
    IconSpec {
        key: "$icon.check",
        view_box: "0 0 24 24",
        paths: &["M20 6L9 17L4 12"],
    },
    IconSpec {
        key: "$icon.close",
        view_box: "0 0 24 24",
        paths: &["M18 6L6 18", "M6 6L18 18"],
    },
    IconSpec {
        key: "$icon.plus",
        view_box: "0 0 24 24",
        paths: &["M12 5V19", "M5 12H19"],
    },
    IconSpec {
        key: "$icon.minus",
        view_box: "0 0 24 24",
        paths: &["M5 12H19"],
    },
    IconSpec {
        key: "$icon.chevron-right",
        view_box: "0 0 24 24",
        paths: &["M9 18L15 12L9 6"],
    },
    IconSpec {
        key: "$icon.chevron-down",
        view_box: "0 0 24 24",
        paths: &["M6 9L12 15L18 9"],
    },
    IconSpec {
        key: "$icon.arrow-right",
        view_box: "0 0 24 24",
        paths: &["M5 12H19", "M12 5L19 12L12 19"],
    },
    IconSpec {
        key: "$icon.arrow-up",
        view_box: "0 0 24 24",
        paths: &["M12 19V5", "M5 12L12 5L19 12"],
    },
    IconSpec {
        key: "$icon.arrow-down",
        view_box: "0 0 24 24",
        paths: &["M12 5V19", "M19 12L12 19L5 12"],
    },
    IconSpec {
        key: "$icon.edit",
        view_box: "0 0 24 24",
        paths: &[
            "M11 4H4C3.45 4 3 4.45 3 5V20C3 20.55 3.45 21 4 21H19C19.55 21 20 20.55 20 20V13",
            "M18.5 2.5C19.33 1.67 20.67 1.67 21.5 2.5C22.33 3.33 22.33 4.67 21.5 5.5L12 15L8 16L9 12L18.5 2.5Z",
        ],
    },
    IconSpec {
        key: "$icon.trash",
        view_box: "0 0 24 24",
        paths: &[
            "M3 6H21",
            "M8 6V4C8 3.45 8.45 3 9 3H15C15.55 3 16 3.45 16 4V6",
            "M19 6V20C19 20.55 18.55 21 18 21H6C5.45 21 5 20.55 5 20V6",
        ],
    },
    IconSpec {
        key: "$icon.download",
        view_box: "0 0 24 24",
        paths: &[
            "M21 15V19C21 20.1 20.1 21 19 21H5C3.9 21 3 20.1 3 19V15",
            "M7 10L12 15L17 10",
            "M12 15V3",
        ],
    },
    IconSpec {
        key: "$icon.upload",
        view_box: "0 0 24 24",
        paths: &[
            "M21 15V19C21 20.1 20.1 21 19 21H5C3.9 21 3 20.1 3 19V15",
            "M17 8L12 3L7 8",
            "M12 3V15",
        ],
    },
    IconSpec {
        key: "$icon.filter",
        view_box: "0 0 24 24",
        paths: &["M22 3H2L10 12.46V19L14 21V12.46L22 3Z"],
    },
    IconSpec {
        key: "$icon.lock",
        view_box: "0 0 24 24",
        paths: &[
            "M5 11H19C20.1 11 21 11.9 21 13V20C21 21.1 20.1 22 19 22H5C3.9 22 3 21.1 3 20V13C3 11.9 3.9 11 5 11Z",
            "M7 11V7C7 4.24 9.24 2 12 2C14.76 2 17 4.24 17 7V11",
        ],
    },
    IconSpec {
        key: "$icon.star",
        view_box: "0 0 24 24",
        paths: &["M12 2L15.09 8.26L22 9.27L17 14.14L18.18 21.02L12 17.77L5.82 21.02L7 14.14L2 9.27L8.91 8.26L12 2Z"],
    },
    IconSpec {
        key: "$icon.sparkle",
        view_box: "0 0 24 24",
        paths: &[
            "M12 2L14.4 9.6L22 12L14.4 14.4L12 22L9.6 14.4L2 12L9.6 9.6L12 2Z",
            "M19 3V6M17.5 4.5H20.5",
        ],
    },
];

pub fn resolve_icon(key: &str) -> Option<&'static IconSpec> {
    ICON_REGISTRY.iter().find(|i| i.key == key)
}

pub fn all_icon_keys() -> Vec<&'static str> {
    ICON_REGISTRY.iter().map(|i| i.key).collect()
}

pub fn is_valid_icon_size(size: f32) -> bool {
    ALLOWED_ICON_SIZES
        .iter()
        .any(|s| (*s - size).abs() < 0.01)
}
