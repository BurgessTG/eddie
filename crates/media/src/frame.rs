//! A decoded picture and the size it scales to.

#[derive(Clone, Debug)]
pub struct RawFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Height for a target width, preserving aspect, always even (encoders and
/// many scalers require even dimensions).
pub fn scaled_height(src_w: u32, src_h: u32, target_w: u32) -> u32 {
    let h = if src_w == 0 || src_h == 0 {
        target_w * 9 / 16
    } else {
        (src_h as f64 * target_w as f64 / src_w as f64).round() as u32
    };
    (h / 2 * 2).max(2)
}

#[cfg(test)]
mod tests {
    use super::scaled_height;

    #[test]
    fn scaled_height_is_always_even_and_nonzero() {
        assert_eq!(scaled_height(0, 0, 144), 80);
        assert_eq!(scaled_height(0, 0, 2), 2);
        assert_eq!(scaled_height(1920, 1080, 960), 540);
        for w in 1..=300 {
            let h = scaled_height(0, 0, w);
            assert!(h >= 2 && h.is_multiple_of(2), "w={w} -> h={h}");
        }
    }
}
