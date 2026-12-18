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

#[cfg(test)]
mod tests {
    use super::*;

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
