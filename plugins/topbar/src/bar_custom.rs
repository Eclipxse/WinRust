//! Bounded layout preferences, independent of Windows APIs.
pub(super) fn spacing(value: u32, default: i32) -> i32 {
    match value { 2 | 4 | 6 | 8 => value as i32, _ => default }
}

pub(super) fn padding(value: u32, default: i32) -> i32 {
    match value { 4 | 6 | 8 | 10 => value as i32, _ => default }
}

pub(super) fn seconds(value: u32, theme: bool) -> bool {
    match value { 1 => true, 2 => false, _ => theme }
}

/// Duration scale; zero disables app motion (the default is unchanged).
pub(super) fn motion(value: u32) -> f32 {
    match value { 1 => 0.0, 2 => 0.65, 3 => 1.45, _ => 1.0 }
}

pub(super) fn lift(value: u32, default: i32) -> i32 {
    match value { 1 => 0, 2 => 2, 3 => 4, _ => default }
}

/// Multipliers for the existing material, not a second drawing engine.
pub(super) fn glass_effects(values: [u8; 4]) -> [f32; 4] {
    let [blur, bend, saturation, rim] = values;
    [match blur { 1 => 0.7, 2 => 1.4, _ => 1.0 },
     match bend { 1 => 0.0, 2 => 0.5, 3 => 1.25, _ => 1.0 },
     match saturation { 1 => 0.65, 2 => 1.25, _ => 1.0 },
     match rim { 1 => 0.0, 2 => 1.4, _ => 1.0 }]
}

/// 0 = follow the configured opacity, 1 = clear, 2 = solid, 3 = 80%.
pub(super) fn effective_opacity(base: u8, override_when_maximized: u32, maximized: bool) -> u8 {
    if !maximized { return base; }
    match override_when_maximized { 1 => 0, 2 => 100, 3 => 80, _ => base }
}

/// Win32 sends mouse input through fully transparent layered pixels. One alpha step
/// keeps the empty bar clickable and visually indistinguishable from clear.
pub(super) fn hit_alpha(percent: u8) -> u8 {
    ((255 * percent.min(100) as u32 / 100) as u8).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_opacity_preserves_hit_targets() {
        assert_eq!(hit_alpha(0), 1);
        assert_eq!(hit_alpha(100), 255);
        assert_eq!(effective_opacity(0, 2, true), 100);
        assert_eq!(effective_opacity(0, 2, false), 0);
        assert_eq!(effective_opacity(70, 1, true), 0);
        assert_eq!(effective_opacity(100, 3, true), 80);
    }

    #[test]
    fn motion_and_glass_defaults_preserve_existing_appearance() {
        assert_eq!(motion(0), 1.0);
        assert_eq!(motion(1), 0.0);
        assert_eq!(lift(0, 1), 1);
        assert_eq!(lift(1, 1), 0);
        assert_eq!(glass_effects([0; 4]), [1.0; 4]);
        assert_eq!(glass_effects([1, 1, 1, 1]), [0.7, 0.0, 0.65, 0.0]);
        assert_eq!(glass_effects([255; 4]), [1.0; 4]);
    }

    #[test]
    fn unset_or_invalid_spacing_preserves_defaults() {
        assert_eq!(spacing(0, 4), 4);
        assert_eq!(spacing(0, 2), 2);
        assert_eq!(spacing(8, 4), 8);
        assert_eq!(spacing(u32::MAX, 4), 4);
        assert_eq!(padding(0, 8), 8);
        assert_eq!(padding(4, 8), 4);
        assert_eq!(padding(10, 8), 10);
        assert_eq!(padding(255, 8), 8);
    }

    #[test]
    fn seconds_can_override_either_theme_default() {
        assert!(!seconds(0, false));
        assert!(seconds(0, true));
        assert!(seconds(1, false));
        assert!(!seconds(2, true));
        assert!(!seconds(99, false));
    }
}
