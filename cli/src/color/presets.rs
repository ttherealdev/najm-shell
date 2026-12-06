use super::hex;
use material_colors::color::Rgb;
use serde_json::{Map, Value, json};

pub struct Preset {
    pub key: &'static str,
    pub name: &'static str,
    pub dark: bool,

    pub ladder: [u32; 11],

    pub accents: &'static [(&'static str, u32)],
    pub secondary: &'static str,
    pub tertiary: &'static str,
    pub red: &'static str,
}

const CATPPUCCIN_MOCHA: &[(&str, u32)] = &[
    ("mauve", 0xcba6f7),
    ("rosewater", 0xf5e0dc),
    ("flamingo", 0xf2cdcd),
    ("pink", 0xf5c2e7),
    ("red", 0xf38ba8),
    ("maroon", 0xeba0ac),
    ("peach", 0xfab387),
    ("yellow", 0xf9e2af),
    ("green", 0xa6e3a1),
    ("teal", 0x94e2d5),
    ("sky", 0x89dceb),
    ("sapphire", 0x74c7ec),
    ("blue", 0x89b4fa),
    ("lavender", 0xb4befe),
];
const CATPPUCCIN_MACCHIATO: &[(&str, u32)] = &[
    ("mauve", 0xc6a0f6),
    ("rosewater", 0xf4dbd6),
    ("flamingo", 0xf0c6c6),
    ("pink", 0xf5bde6),
    ("red", 0xed8796),
    ("maroon", 0xee99a0),
    ("peach", 0xf5a97f),
    ("yellow", 0xeed49f),
    ("green", 0xa6da95),
    ("teal", 0x8bd5ca),
    ("sky", 0x91d7e3),
    ("sapphire", 0x7dc4e4),
    ("blue", 0x8aadf4),
    ("lavender", 0xb7bdf8),
];
const CATPPUCCIN_FRAPPE: &[(&str, u32)] = &[
    ("mauve", 0xca9ee6),
    ("rosewater", 0xf2d5cf),
    ("flamingo", 0xeebebe),
    ("pink", 0xf4b8e4),
    ("red", 0xe78284),
    ("maroon", 0xea999c),
    ("peach", 0xef9f76),
    ("yellow", 0xe5c890),
    ("green", 0xa6d189),
    ("teal", 0x81c8be),
    ("sky", 0x99d1db),
    ("sapphire", 0x85c1dc),
    ("blue", 0x8caaee),
    ("lavender", 0xbabbf1),
];
const CATPPUCCIN_LATTE: &[(&str, u32)] = &[
    ("mauve", 0x8839ef),
    ("rosewater", 0xdc8a78),
    ("flamingo", 0xdd7878),
    ("pink", 0xea76cb),
    ("red", 0xd20f39),
    ("maroon", 0xe64553),
    ("peach", 0xfe640b),
    ("yellow", 0xdf8e1d),
    ("green", 0x40a02b),
    ("teal", 0x179299),
    ("sky", 0x04a5e5),
    ("sapphire", 0x209fb5),
    ("blue", 0x1e66f5),
    ("lavender", 0x7287fd),
];

pub const PRESETS: &[Preset] = &[
    Preset {
        key: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        dark: true,
        ladder: [0x11111b, 0x181825, 0x1e1e2e, 0x313244, 0x45475a, 0x585b70, 0x6c7086, 0x7f849c, 0xa6adc8, 0xbac2de, 0xcdd6f4],
        accents: CATPPUCCIN_MOCHA,
        secondary: "lavender",
        tertiary: "pink",
        red: "red",
    },
    Preset {
        key: "catppuccin-macchiato",
        name: "Catppuccin Macchiato",
        dark: true,
        ladder: [0x181926, 0x1e2030, 0x24273a, 0x363a4f, 0x494d64, 0x5b6078, 0x6e738d, 0x8087a2, 0xa5adcb, 0xb8c0e0, 0xcad3f5],
        accents: CATPPUCCIN_MACCHIATO,
        secondary: "lavender",
        tertiary: "pink",
        red: "red",
    },
    Preset {
        key: "catppuccin-frappe",
        name: "Catppuccin Frappé",
        dark: true,
        ladder: [0x232634, 0x292c3c, 0x303446, 0x414559, 0x51576d, 0x626880, 0x737994, 0x838ba7, 0xa5adce, 0xb5bfe2, 0xc6d0f5],
        accents: CATPPUCCIN_FRAPPE,
        secondary: "lavender",
        tertiary: "pink",
        red: "red",
    },
    Preset {
        key: "catppuccin-latte",
        name: "Catppuccin Latte",
        dark: false,
        ladder: [0xdce0e8, 0xe6e9ef, 0xeff1f5, 0xccd0da, 0xbcc0cc, 0xacb0be, 0x9ca0b0, 0x8c8fa1, 0x6c6f85, 0x5c5f77, 0x4c4f69],
        accents: CATPPUCCIN_LATTE,
        secondary: "lavender",
        tertiary: "pink",
        red: "red",
    },
    Preset {
        key: "gruvbox-dark",
        name: "Gruvbox Dark",
        dark: true,
        ladder: [0x1d2021, 0x232526, 0x282828, 0x3c3836, 0x504945, 0x665c54, 0x7c6f64, 0x928374, 0xa89984, 0xbdae93, 0xebdbb2],
        accents: &[
            ("yellow", 0xfabd2f),
            ("orange", 0xfe8019),
            ("red", 0xfb4934),
            ("green", 0xb8bb26),
            ("aqua", 0x8ec07c),
            ("blue", 0x83a598),
            ("purple", 0xd3869b),
        ],
        secondary: "aqua",
        tertiary: "orange",
        red: "red",
    },
    Preset {
        key: "gruvbox-light",
        name: "Gruvbox Light",
        dark: false,
        ladder: [0xebdbb2, 0xf2e5bc, 0xfbf1c7, 0xd5c4a1, 0xbdae93, 0xa89984, 0x928374, 0x7c6f64, 0x665c54, 0x504945, 0x3c3836],
        accents: &[
            ("yellow", 0xb57614),
            ("orange", 0xaf3a03),
            ("red", 0x9d0006),
            ("green", 0x79740e),
            ("aqua", 0x427b58),
            ("blue", 0x076678),
            ("purple", 0x8f3f71),
        ],
        secondary: "aqua",
        tertiary: "orange",
        red: "red",
    },
    Preset {
        key: "nord",
        name: "Nord",
        dark: true,
        ladder: [0x242933, 0x292e39, 0x2e3440, 0x3b4252, 0x434c5e, 0x4c566a, 0x616e88, 0x7b88a1, 0xaeb7c7, 0xd8dee9, 0xeceff4],
        accents: &[
            ("frost", 0x88c0d0),
            ("teal", 0x8fbcbb),
            ("blue", 0x81a1c1),
            ("deep", 0x5e81ac),
            ("red", 0xbf616a),
            ("orange", 0xd08770),
            ("yellow", 0xebcb8b),
            ("green", 0xa3be8c),
            ("purple", 0xb48ead),
        ],
        secondary: "blue",
        tertiary: "purple",
        red: "red",
    },
    Preset {
        key: "tokyo-night",
        name: "Tokyo Night",
        dark: true,
        ladder: [0x13131a, 0x16161e, 0x1a1b26, 0x24283b, 0x292e42, 0x414868, 0x565f89, 0x737aa2, 0x9aa5ce, 0xa9b1d6, 0xc0caf5],
        accents: &[
            ("blue", 0x7aa2f7),
            ("cyan", 0x7dcfff),
            ("purple", 0xbb9af7),
            ("teal", 0x73daca),
            ("green", 0x9ece6a),
            ("yellow", 0xe0af68),
            ("orange", 0xff9e64),
            ("red", 0xf7768e),
        ],
        secondary: "cyan",
        tertiary: "purple",
        red: "red",
    },
    Preset {
        key: "rose-pine",
        name: "Rosé Pine",
        dark: true,
        ladder: [0x121019, 0x16141f, 0x191724, 0x1f1d2e, 0x26233a, 0x403d52, 0x524f67, 0x6e6a86, 0x908caa, 0xb9b5d2, 0xe0def4],
        accents: &[("iris", 0xc4a7e7), ("rose", 0xebbcba), ("love", 0xeb6f92), ("gold", 0xf6c177), ("pine", 0x31748f), ("foam", 0x9ccfd8)],
        secondary: "foam",
        tertiary: "rose",
        red: "love",
    },
    Preset {
        key: "dracula",
        name: "Dracula",
        dark: true,
        ladder: [0x191a21, 0x21222c, 0x282a36, 0x343746, 0x44475a, 0x525569, 0x6272a4, 0x7a86b6, 0xbdc1d6, 0xe0e2ea, 0xf8f8f2],
        accents: &[
            ("purple", 0xbd93f9),
            ("pink", 0xff79c6),
            ("cyan", 0x8be9fd),
            ("green", 0x50fa7b),
            ("orange", 0xffb86c),
            ("red", 0xff5555),
            ("yellow", 0xf1fa8c),
        ],
        secondary: "cyan",
        tertiary: "pink",
        red: "red",
    },
    Preset {
        key: "everforest",
        name: "Everforest",
        dark: true,
        ladder: [0x1e2326, 0x232a2e, 0x2d353b, 0x343f44, 0x3d484d, 0x475258, 0x7a8478, 0x859289, 0x9da9a0, 0xb8b09a, 0xd3c6aa],
        accents: &[
            ("green", 0xa7c080),
            ("aqua", 0x83c092),
            ("blue", 0x7fbbb3),
            ("purple", 0xd699b6),
            ("red", 0xe67e80),
            ("orange", 0xe69875),
            ("yellow", 0xdbbc7f),
        ],
        secondary: "aqua",
        tertiary: "orange",
        red: "red",
    },
];

pub fn find(key: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.key == key)
}

fn rgb(v: u32) -> Rgb {
    Rgb::new((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let m = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round().clamp(0.0, 255.0) as u8;
    Rgb::new(m(a.red, b.red), m(a.green, b.green), m(a.blue, b.blue))
}

impl Preset {
    fn accent(&self, name: &str) -> Rgb {
        rgb(self.accents.iter().find(|(n, _)| *n == name).map(|(_, c)| *c).unwrap_or(self.accents[0].1))
    }

    pub fn roles(&self, accent: Option<&str>) -> (Rgb, Value) {
        let l = self.ladder.map(rgb);
        let [crust, mantle, base, s0, s1, s2, o0, o1, sub0, _sub1, text] = l;
        let primary = accent.map(|a| self.accent(a)).unwrap_or(rgb(self.accents[0].1));
        let secondary = self.accent(self.secondary);
        let tertiary = self.accent(self.tertiary);
        let red = self.accent(self.red);

        let ink = if self.dark { crust } else { base };

        let container = |c: Rgb| mix(c, base, if self.dark { 0.68 } else { 0.72 });
        let on_container = |c: Rgb| mix(c, text, if self.dark { 0.45 } else { 0.55 });

        let roles: [(&str, Rgb); 49] = [
            ("primary", primary),
            ("textOnPrimary", ink),
            ("primaryContainer", container(primary)),
            ("textOnPrimaryContainer", on_container(primary)),
            ("inversePrimary", mix(primary, base, 0.4)),
            ("primaryFixed", mix(primary, text, 0.5)),
            ("primaryFixedDim", primary),
            ("textOnPrimaryFixed", crust),
            ("textOnPrimaryFixedVariant", container(primary)),
            ("secondary", secondary),
            ("textOnSecondary", ink),
            ("secondaryContainer", mix(s1, secondary, 0.22)),
            ("textOnSecondaryContainer", on_container(secondary)),
            ("secondaryFixed", mix(secondary, text, 0.5)),
            ("secondaryFixedDim", secondary),
            ("textOnSecondaryFixed", crust),
            ("textOnSecondaryFixedVariant", container(secondary)),
            ("tertiary", tertiary),
            ("textOnTertiary", ink),
            ("tertiaryContainer", container(tertiary)),
            ("textOnTertiaryContainer", on_container(tertiary)),
            ("tertiaryFixed", mix(tertiary, text, 0.5)),
            ("tertiaryFixedDim", tertiary),
            ("textOnTertiaryFixed", crust),
            ("textOnTertiaryFixedVariant", container(tertiary)),
            ("error", red),
            ("textOnError", ink),
            ("errorContainer", container(red)),
            ("textOnErrorContainer", on_container(red)),
            ("surfaceDim", mantle),
            ("surface", base),
            ("surfaceTint", primary),
            ("surfaceBright", s1),
            ("surfaceContainerLowest", crust),
            ("surfaceContainerLow", mantle),
            ("surfaceContainer", s0),
            ("surfaceContainerHigh", s1),
            ("surfaceContainerHighest", s2),
            ("textOnSurface", text),
            ("textOnSurfaceVariant", sub0),
            ("outline", o1),
            ("outlineVariant", s2),
            ("inverseSurface", text),
            ("inverseOnSurface", base),
            ("surfaceVariant", s1),
            ("background", base),
            ("textOnBackground", text),
            ("shadow", Rgb::new(0, 0, 0)),
            ("scrim", Rgb::new(0, 0, 0)),
        ];
        let _ = o0;
        let mut map = Map::new();
        for (k, v) in roles {
            map.insert(k.into(), Value::String(hex(v)));
        }
        (primary, Value::Object(map))
    }
}

pub fn list() -> Value {
    Value::Array(
        PRESETS
            .iter()
            .map(|p| {
                let l = p.ladder.map(rgb);
                json!({
                    "key": p.key, "name": p.name, "dark": p.dark,
                    "accents": p.accents.iter().map(|(n, c)| json!({ "name": n, "color": hex(rgb(*c)) })).collect::<Vec<_>>(),
                    "preview": [hex(l[2]), hex(l[4]), hex(rgb(p.accents[0].1)), hex(l[10])],
                })
            })
            .collect(),
    )
}
