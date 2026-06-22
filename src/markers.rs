/// A GPX waypoint marker type.
/// `sym` is the final OSM `<sym>` value used in the output GPX file.
#[derive(Clone, Copy)]
pub struct MarkerType {
    /// OSM symbol name (used verbatim as <sym> element).
    pub sym: &'static str,
    /// Unicode emoji shown in the picker UI.
    pub icon: &'static str,
    /// Human-readable display name for menus.
    pub label: &'static str,
}

/// All available OSM marker symbols with corresponding emoji icons.
pub const MARKERS: &[MarkerType] = &[
    // Shapes
    MarkerType {
        sym: "Circle",
        icon: "⊙",
        label: "Circle",
    },
    MarkerType {
        sym: "Square",
        icon: "◻",
        label: "Square",
    },
    MarkerType {
        sym: "Diamond",
        icon: "◇",
        label: "Diamond",
    },
    MarkerType {
        sym: "CrossHorizontal",
        icon: "˖",
        label: "Cross-Horizontal",
    },
    MarkerType {
        sym: "CrossDiagonal",
        icon: "˟",
        label: "Cross-Diagonal",
    },
    // Dots
    MarkerType {
        sym: "RedDot",
        icon: "🔴",
        label: "Red Dot",
    },
    MarkerType {
        sym: "BlueDot",
        icon: "🔵",
        label: "Blue Dot",
    },
    MarkerType {
        sym: "GreenDot",
        icon: "🟢",
        label: "Green Dot",
    },
    MarkerType {
        sym: "WhiteDot",
        icon: "⚪️",
        label: "White Dot",
    },
    MarkerType {
        sym: "YellowDot",
        icon: "🟡",
        label: "Yellow Dot",
    },
    MarkerType {
        sym: "PurpleDot",
        icon: "🟣",
        label: "Purple Dot",
    },
    MarkerType {
        sym: "OrangeDot",
        icon: "🟠",
        label: "Orange Dot",
    },
    // Flags
    MarkerType {
        sym: "BlueFlag",
        icon: "🟦🏳️",
        label: "Blue Flag",
    },
    MarkerType {
        sym: "RedFlag",
        icon: "🟥🏳️",
        label: "Red Flag",
    },
    MarkerType {
        sym: "GreenFlag",
        icon: "🟩🏳️",
        label: "Green Flag",
    },
    MarkerType {
        sym: "WhiteFlag",
        icon: "⬜️🏳️",
        label: "White Flag",
    },
    MarkerType {
        sym: "YellowFlag",
        icon: "🟨🏳️",
        label: "Yellow Flag",
    },
    MarkerType {
        sym: "PurpleFlag",
        icon: "🟪🏳️",
        label: "Purple Flag",
    },
    MarkerType {
        sym: "OrangeFlag",
        icon: "🟧🏳️",
        label: "Orange Flag",
    },
];
