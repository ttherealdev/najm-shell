use super::hex;
use material_colors::scheme::Scheme;
use serde_json::{Map, Value};

pub fn to_json(s: &Scheme) -> Value {
    let roles = [
        ("primary", s.primary),
        ("textOnPrimary", s.on_primary),
        ("primaryContainer", s.primary_container),
        ("textOnPrimaryContainer", s.on_primary_container),
        ("inversePrimary", s.inverse_primary),
        ("primaryFixed", s.primary_fixed),
        ("primaryFixedDim", s.primary_fixed_dim),
        ("textOnPrimaryFixed", s.on_primary_fixed),
        ("textOnPrimaryFixedVariant", s.on_primary_fixed_variant),
        ("secondary", s.secondary),
        ("textOnSecondary", s.on_secondary),
        ("secondaryContainer", s.secondary_container),
        ("textOnSecondaryContainer", s.on_secondary_container),
        ("secondaryFixed", s.secondary_fixed),
        ("secondaryFixedDim", s.secondary_fixed_dim),
        ("textOnSecondaryFixed", s.on_secondary_fixed),
        ("textOnSecondaryFixedVariant", s.on_secondary_fixed_variant),
        ("tertiary", s.tertiary),
        ("textOnTertiary", s.on_tertiary),
        ("tertiaryContainer", s.tertiary_container),
        ("textOnTertiaryContainer", s.on_tertiary_container),
        ("tertiaryFixed", s.tertiary_fixed),
        ("tertiaryFixedDim", s.tertiary_fixed_dim),
        ("textOnTertiaryFixed", s.on_tertiary_fixed),
        ("textOnTertiaryFixedVariant", s.on_tertiary_fixed_variant),
        ("error", s.error),
        ("textOnError", s.on_error),
        ("errorContainer", s.error_container),
        ("textOnErrorContainer", s.on_error_container),
        ("surfaceDim", s.surface_dim),
        ("surface", s.surface),
        ("surfaceTint", s.surface_tint),
        ("surfaceBright", s.surface_bright),
        ("surfaceContainerLowest", s.surface_container_lowest),
        ("surfaceContainerLow", s.surface_container_low),
        ("surfaceContainer", s.surface_container),
        ("surfaceContainerHigh", s.surface_container_high),
        ("surfaceContainerHighest", s.surface_container_highest),
        ("textOnSurface", s.on_surface),
        ("textOnSurfaceVariant", s.on_surface_variant),
        ("outline", s.outline),
        ("outlineVariant", s.outline_variant),
        ("inverseSurface", s.inverse_surface),
        ("inverseOnSurface", s.inverse_on_surface),
        ("surfaceVariant", s.surface_variant),
        ("background", s.background),
        ("textOnBackground", s.on_background),
        ("shadow", s.shadow),
        ("scrim", s.scrim),
    ];
    let mut map = Map::new();
    for (k, v) in roles {
        map.insert(k.into(), Value::String(hex(v)));
    }
    Value::Object(map)
}
