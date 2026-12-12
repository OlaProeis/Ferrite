//! Björn Ottosson's OKLCH → linear sRGB conversion.
//!
//! Path: OKLCH → OKLab → LMS → linear-light sRGB. Hue `0` is the positive `a`
//! axis, matching palette 0.7.

/// Convert OKLCH (`lightness`, `chroma`, `hue_degrees`) to three linear-light
/// sRGB channels, each clamped to `0.0..=1.0`.
#[must_use]
pub fn oklch_to_linear_srgb(lightness: f32, chroma: f32, hue_degrees: f32) -> [f32; 3] {
    let hue = hue_degrees.to_radians();
    let chroma = chroma.max(0.0);
    let a = chroma * hue.cos();
    let b = chroma * hue.sin();

    let l_ = lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b;
    let m_ = lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b;
    let s_ = lightness - 0.089_484_177_5 * a - 1.291_485_548_0 * b;

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    let red = 4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s;
    let green = -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s;
    let blue = -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701_0 * s;

    [
        red.clamp(0.0, 1.0),
        green.clamp(0.0, 1.0),
        blue.clamp(0.0, 1.0),
    ]
}

#[cfg(test)]
mod tests {
    use super::oklch_to_linear_srgb;

    #[test]
    fn out_of_gamut_hue_clamps_channels() {
        let [r, g, b] = oklch_to_linear_srgb(0.7, 0.4, 30.0);
        for channel in [r, g, b] {
            assert!(channel.is_finite());
            assert!((0.0..=1.0).contains(&channel));
        }
        assert!(r == 0.0 || r == 1.0 || g == 0.0 || g == 1.0 || b == 0.0 || b == 1.0);
    }
}
