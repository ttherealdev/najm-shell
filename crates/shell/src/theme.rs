//! najm's look in numbers: `theme/Theme.qml` and `theme/Colors.qml`

use najm_core::config::Config;
use najm_ui::anim::{self, Curve, Id, Tween};
use najm_ui::el::Ui;
use najm_ui::paint::Color;
use najm_ui::text::Type;
use serde_json::Value;

macro_rules! palette {
    ($($name:ident $json:literal $default:literal),* $(,)?) => {
        /// The colour roles. `scheme.json` has them; these are what they are without one.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Palette { $(pub $name: Color),* }
        impl Palette {
            /// Light letters on a dark ground
            pub fn dark(&self) -> bool {
                let [r, g, b, _] = self.surface.0;
                r * 0.3 + g * 0.6 + b * 0.1 < 0.5
            }
            pub fn read(scheme: &Value) -> Self {
                let c = |name: &str, default: &str| {
                    scheme["colors"][name].as_str().and_then(Color::hex).or(Color::hex(default)).unwrap_or_default()
                };
                Self { $($name: c($json, $default)),* }
            }
            /// Every role on its own way to a new colour
            pub fn tinted<A>(&self, ui: &mut Ui<A>, id: Id, ms: f32) -> Self {
                Self { $($name: ui.tint(id.with($json), self.$name, ms)),* }
            }
            /// Every role `k` of the way to another palette
            pub fn mix(&self, to: &Self, k: f32) -> Self {
                Self { $($name: self.$name.mix(to.$name, k)),* }
            }
        }
    };
}
palette! {
    primary "primary" "#cdc0ec",
    on_primary "textOnPrimary" "#443a5f",
    primary_container "primaryContainer" "#574d72",
    on_primary_container "textOnPrimaryContainer" "#e9deff",
    secondary "secondary" "#cbc2db",
    secondary_container "secondaryContainer" "#3e384c",
    on_secondary_container "textOnSecondaryContainer" "#c4bbd4",
    tertiary "tertiary" "#ffcfef",
    tertiary_container "tertiaryContainer" "#f4bfe3",
    on_tertiary_container "textOnTertiaryContainer" "#5f3956",
    error "error" "#f97386",
    error_container "errorContainer" "#871c34",
    on_error_container "textOnErrorContainer" "#ff97a3",
    surface "surface" "#0f0d12",
    surface_container_low "surfaceContainerLow" "#141218",
    surface_container "surfaceContainer" "#1b181f",
    surface_container_high "surfaceContainerHigh" "#211e26",
    surface_container_highest "surfaceContainerHighest" "#27242d",
    text "textOnSurface" "#eae3ef",
    text_quiet "textOnSurfaceVariant" "#aea9b4",
    outline "outline" "#78737e",
    outline_quiet "outlineVariant" "#4a4650",
}

/// How the bar is built
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Islands,
    Band,
    Pills,
}

/// Sizes that follow from the settings
#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    pub frame: f32,
    pub frame_radius: f32,
    pub style: Style,
    pub height: f32,
    pub radius: f32,
    pub flare: f32,
    /// Pills float this far off the frame
    pub lift: f32,
    /// How much slower (or faster) everything moves
    pub pace: f32,
}
impl Metrics {
    pub fn new(c: &Config) -> Self {
        let framed = c.frame.enabled && c.frame.size > 0;
        let style = match c.bar.style.as_str() {
            "band" => Style::Band,
            "pills" => Style::Pills,
            _ => Style::Islands,
        };
        Self {
            frame: if framed { c.frame.size as f32 } else { 0.0 },
            frame_radius: if framed { c.frame.radius as f32 } else { 0.0 },
            style,
            height: c.bar.height as f32,
            radius: c.bar.radius as f32,
            flare: c.bar.flare as f32,
            lift: if style == Style::Pills { c.bar.gap.max(0) as f32 } else { 0.0 },
            pace: c.motion.speed.max(0.3),
        }
    }
    /// Where the islands start, from the top and the sides
    pub fn edge(&self) -> f32 {
        self.frame + self.lift
    }
    /// The room windows leave at the top
    pub fn reserve(&self) -> f32 {
        self.frame + self.lift * 2.0 + self.height
    }

    fn tween(&self, ms: f32, c: Curve) -> Tween {
        Tween::new(ms * self.pace, c)
    }
    pub fn fast(&self) -> Tween {
        self.tween(150.0, anim::STANDARD)
    }
    pub fn emphasized(&self) -> Tween {
        self.tween(300.0, anim::EMPHASIZED)
    }
    pub fn island(&self) -> Tween {
        self.tween(550.0, anim::ISLAND)
    }
    /// `k` times as long as a normal move through space
    pub fn spatial(&self, k: f32) -> Tween {
        self.tween(500.0 * k, anim::EXPRESSIVE)
    }
    pub fn fast_ms(&self) -> f32 {
        150.0 * self.pace
    }
    pub fn medium_ms(&self) -> f32 {
        300.0 * self.pace
    }
}

/// Body text; [`Type`]'s other fields are set where they differ
pub const BODY: Type = Type::new(14.0);
pub const SMALL: Type = Type::new(12.0);
