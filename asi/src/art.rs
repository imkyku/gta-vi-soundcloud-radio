use crate::icon::PIXELS;

pub const HEX_LEN: usize = PIXELS * 2;

/// The WebView2 player sends a square of RGBA8 pixels in row order.
pub fn cover_pixels(hex: &str) -> Option<Vec<u8>> {
    if hex.len() != HEX_LEN {
        return None;
    }
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let high = (pair[0] as char).to_digit(16)? as u8;
            let low = (pair[1] as char).to_digit(16)? as u8;
            Some(high << 4 | low)
        })
        .collect()
}

pub fn hash(pixels: &[u8]) -> u64 {
    // FNV-1a over the pixels, including alpha.
    let mut hash = 0xcbf29ce484222325u64;
    for &byte in pixels {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cover_requires_a_complete_rgba_square() {
        let mut valid = "12aB00ff".repeat(PIXELS / 4);
        let pixels = cover_pixels(&valid).unwrap();
        assert_eq!(pixels.len(), PIXELS);
        assert!(pixels.chunks_exact(4).all(|p| p == [0x12, 0xAB, 0, 0xFF]));
        assert!(cover_pixels(&valid[..valid.len() - 2]).is_none());
        valid.replace_range(0..2, "à");
        assert!(cover_pixels(&valid).is_none());
    }

    #[test]
    fn hash_changes_with_alpha() {
        let pixels = vec![0u8; PIXELS];
        let mut other = pixels.clone();
        other[3] = 255;
        assert_ne!(hash(&pixels), hash(&other));
    }
}
