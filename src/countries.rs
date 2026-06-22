/// ISO3166-1 alpha-2 code + display name + unicode flag emoji for a European country.
#[derive(Clone, Copy)]
pub struct Country {
    pub iso: &'static str,
    pub name: &'static str,
    pub flag: &'static str,
}

/// All European countries (~50 sovereign states + key dependencies).
pub const COUNTRIES: &[Country] = &[
    // Most relevant
    Country { iso: "DE", name: "Germany", flag: "\u{1F1E9}\u{1F1EA}" },
    Country { iso: "FR", name: "France", flag: "\u{1F1EB}\u{1F1F7}" },
    Country { iso: "IT", name: "Italy", flag: "\u{1F1EE}\u{1F1F9}" },
    Country { iso: "ES", name: "Spain", flag: "\u{1F1EA}\u{1F1F8}" },
    Country { iso: "AT", name: "Austria", flag: "\u{1F1E6}\u{1F1F9}" },
    Country { iso: "CZ", name: "Czechia", flag: "\u{1F1E8}\u{1F1FF}" },
    Country { iso: "PL", name: "Poland", flag: "\u{1F1F5}\u{1F1F1}" },
    Country { iso: "CH", name: "Switzerland", flag: "\u{1F1E8}\u{1F1ED}" },
    // Western Europe
    Country { iso: "MC", name: "Monaco", flag: "\u{1F1F2}\u{1F1E8}" },
    Country { iso: "NL", name: "Netherlands", flag: "\u{1F1F3}\u{1F1F1}" },
    Country { iso: "BE", name: "Belgium", flag: "\u{1F1E7}\u{1F1EA}" },
    Country { iso: "LU", name: "Luxembourg", flag: "\u{1F1F1}\u{1F1FA}" },
    Country { iso: "LI", name: "Liechtenstein", flag: "\u{1F1EE}\u{1F1EE}" },
    // Northern Europe
    Country { iso: "GB", name: "United Kingdom", flag: "\u{1F1EC}\u{1F1E7}" },
    Country { iso: "IE", name: "Ireland", flag: "\u{1F1EE}\u{1F1EA}" },
    Country { iso: "DK", name: "Denmark", flag: "\u{1F1E9}\u{1F1F0}" },
    Country { iso: "NO", name: "Norway", flag: "\u{1F1F3}\u{1F1F4}" },
    Country { iso: "SE", name: "Sweden", flag: "\u{1F1F8}\u{1F1EA}" },
    Country { iso: "FI", name: "Finland", flag: "\u{1F1EB}\u{1F1EE}" },
    Country { iso: "IS", name: "Iceland", flag: "\u{1F1EE}\u{1F1F8}" },
    Country { iso: "EE", name: "Estonia", flag: "\u{1F1EA}\u{1F1EA}" },
    Country { iso: "LV", name: "Latvia", flag: "\u{1F1F1}\u{1F1FB}" },
    Country { iso: "LT", name: "Lithuania", flag: "\u{1F1F1}\u{1F1F9}" },
    // Central Europe
    Country { iso: "SK", name: "Slovakia", flag: "\u{1F1F8}\u{1F1F0}" },
    Country { iso: "HU", name: "Hungary", flag: "\u{1F1ED}\u{1F1FA}" },
    // Southern Europe
    Country { iso: "PT", name: "Portugal", flag: "\u{1F1F5}\u{1F1F9}" },
    Country { iso: "GR", name: "Greece", flag: "\u{1F1EC}\u{1F1F7}" },
    Country { iso: "CY", name: "Cyprus", flag: "\u{1F1E8}\u{1F1FE}" },
    Country { iso: "MT", name: "Malta", flag: "\u{1F1F2}\u{1F1F9}" },
    // Eastern Europe & Balkans
    Country { iso: "UA", name: "Ukraine", flag: "\u{1F1FA}\u{1F1E6}" },
    Country { iso: "BY", name: "Belarus", flag: "\u{1F1FE}\u{1F1FF}" },
    Country { iso: "RU", name: "Russia", flag: "\u{1F1F7}\u{1F1FA}" },
    Country { iso: "MD", name: "Moldova", flag: "\u{1F1F2}\u{1F1E9}" },
    Country { iso: "BG", name: "Bulgaria", flag: "\u{1F1E7}\u{1F1EC}" },
    Country { iso: "RO", name: "Romania", flag: "\u{1F1F7}\u{1F1F4}" },
    Country { iso: "HR", name: "Croatia", flag: "\u{1F1ED}\u{1F1F7}" },
    Country { iso: "SI", name: "Slovenia", flag: "\u{1F1F8}\u{1F1EE}" },
    Country { iso: "BA", name: "Bosnia and Herzegovina", flag: "\u{1F1E7}\u{1F1E6}" },
    Country { iso: "RS", name: "Serbia", flag: "\u{1F1F7}\u{1F1F8}" },
    Country { iso: "ME", name: "Montenegro", flag: "\u{1F1F2}\u{1F1EA}" },
    Country { iso: "XK", name: "Kosovo", flag: "\u{1F1FD}\u{1F1F0}" },
    Country { iso: "MK", name: "North Macedonia", flag: "\u{1F1F2}\u{1F1F0}" },
    Country { iso: "AL", name: "Albania", flag: "\u{1F1E6}\u{1F1F1}" },
    // Microstates & dependencies
    Country { iso: "AD", name: "Andorra", flag: "\u{1F1E6}\u{1F1E9}" },
    Country { iso: "SM", name: "San Marino", flag: "\u{1F1F8}\u{1F1F2}" },
    Country { iso: "GI", name: "Gibraltar", flag: "\u{1F1EC}\u{1F1EE}" },
];
