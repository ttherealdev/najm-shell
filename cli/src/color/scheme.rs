use crate::cli::Variant;
use material_colors::color::Rgb;
use material_colors::hct::Hct;
use material_colors::scheme::Scheme;
use material_colors::scheme::variant::*;

pub fn build(variant: Variant, source: Rgb, dark: bool, contrast: f64) -> Scheme {
    let hct = Hct::new(source);
    let c = Some(contrast.clamp(-1.0, 1.0));
    let dynamic = match variant {
        Variant::TonalSpot => SchemeTonalSpot::new(hct, dark, c).scheme,
        Variant::Vibrant => SchemeVibrant::new(hct, dark, c).scheme,
        Variant::Expressive => SchemeExpressive::new(hct, dark, c).scheme,
        Variant::Content => SchemeContent::new(hct, dark, c).scheme,
        Variant::Fidelity => SchemeFidelity::new(hct, dark, c).scheme,
        Variant::Neutral => SchemeNeutral::new(hct, dark, c).scheme,
        Variant::Monochrome => SchemeMonochrome::new(hct, dark, c).scheme,
        Variant::Rainbow => SchemeRainbow::new(hct, dark, c).scheme,
        Variant::FruitSalad => SchemeFruitSalad::new(hct, dark, c).scheme,
    };
    Scheme::from(dynamic)
}
