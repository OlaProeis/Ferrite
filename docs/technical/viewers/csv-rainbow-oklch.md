# CSV rainbow column colors (OKLCH)

Rainbow column tints are generated in-tree. The `palette` crate is not a dependency.

`src/util/oklch.rs` (`oklch_to_linear_srgb`) follows Björn Ottosson's path: OKLCH → OKLab → LMS → linear-light sRGB. Hue `0` is the positive `a` axis (same as palette 0.7). Each returned channel is clamped to `0.0..=1.0`.

`generate_rainbow_colors` in `src/markdown/csv_viewer.rs` keeps 12 hues at 30° steps, chroma `0.04`, and lightness `0.32` (dark) / `0.94` (light). `Color32` is the IEC 61966-2-1 encoding of those linear channels, truncated to `u8`. The 24 palette 0.7 colors are the fixture `PALETTE_RAINBOW_FIXTURE`; each R/G/B channel must stay within 1.

Tests: `cargo test --bin ferrite oklch`.
