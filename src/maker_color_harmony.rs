//! Palette generation for the Maker parameter editor. No rendering or graph dependencies.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Harmony {
    Achromatic,
    Analogous,
    Complementary,
    Glasbey,
    Monochromatic,
    Random,
    SplitComplementary,
    Square,
    Tetradic,
    Triadic,
}

impl Harmony {
    const ALL: [Self; 10] = [
        Self::Achromatic,
        Self::Analogous,
        Self::Complementary,
        Self::Glasbey,
        Self::Monochromatic,
        Self::Random,
        Self::SplitComplementary,
        Self::Square,
        Self::Tetradic,
        Self::Triadic,
    ];

    pub(super) fn compatible(self, count: usize) -> bool {
        // Fixed-size hue arrangements require exactly their fundamental color count.
        match self {
            Self::Complementary => count == 2,
            Self::SplitComplementary | Self::Triadic => count == 3,
            Self::Square | Self::Tetradic => count == 4,
            Self::Achromatic | Self::Analogous | Self::Glasbey | Self::Monochromatic | Self::Random => count >= 2,
        }
    }

    pub(super) fn choices(count: usize) -> impl Iterator<Item = Self> {
        Self::ALL.into_iter().filter(move |harmony| harmony.compatible(count))
    }

    fn offsets(self, count: usize) -> &'static [f32] {
        match self {
            Self::Analogous if count == 2 => &[0.0, 30.0],
            Self::Analogous => &[0.0, 30.0, -30.0],
            Self::Complementary => &[0.0, 180.0],
            Self::Monochromatic => &[0.0],
            Self::SplitComplementary => &[0.0, 150.0, 210.0],
            Self::Square => &[0.0, 90.0, 180.0, 270.0],
            // Two complementary pairs forming a non-square rectangle.
            Self::Tetradic => &[0.0, 60.0, 180.0, 240.0],
            Self::Triadic => &[0.0, 120.0, 240.0],
            Self::Achromatic | Self::Glasbey | Self::Random => &[],
        }
    }
}

// SplitMix64: deterministic when seeded by a test, fresh random seed per UI click.
struct PaletteRng(u64);

impl PaletteRng {
    fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^= z >> 31;
        // 24 bits give an exactly representable value in [0, 1).
        ((z >> 40) as f32) / 16_777_216.0
    }

    fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }
}

fn hsv_to_rgb(hue: f32, saturation: f32, value: f32) -> [f32; 3] {
    let h = hue.rem_euclid(1.0) * 6.0;
    let chroma = value * saturation;
    let x = chroma * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
    let m = value - chroma;
    let rgb = match h.floor() as u32 {
        0 => [chroma, x, 0.0],
        1 => [x, chroma, 0.0],
        2 => [0.0, chroma, x],
        3 => [0.0, x, chroma],
        4 => [x, 0.0, chroma],
        5 => [chroma, 0.0, x],
        // Rounding a hue extremely near 1 can put it at the wrap boundary.
        _ => [chroma, 0.0, 0.0],
    };
    rgb.map(|component| (component + m).clamp(0.0, 1.0))
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

// Maker color3 stores linear RGB. Transform it through D65 XYZ to CIELAB
// before comparing distances, rather than treating raw RGB as perceptually uniform.
fn rgb_to_lab([r, g, b]: [f32; 3]) -> [f32; 3] {
    let x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047;
    let y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b;
    let z = (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / 1.08883;
    let f = |t: f32| {
        if t > 216.0 / 24389.0 { t.cbrt() } else { ((24389.0 / 27.0) * t + 16.0) / 116.0 }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

fn lab_distance_squared(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dl = a[0] - b[0];
    let da = a[1] - b[1];
    let db = a[2] - b[2];
    dl * dl + da * da + db * db
}

// A randomized, chromatic candidate set spanning the full hue circle.
// Saturation/value limits retain Maker's anti-washout brightness headroom.
// Partitioning the hue circle prevents random clusters from leaving gaps.
fn glasbey_candidates(count: usize, rng: &mut PaletteRng) -> Vec<([f32; 3], [f32; 3])> {
    let pool_size = count.saturating_mul(12).max(384);
    let offset = rng.unit();
    (0..pool_size).map(|index| {
        let hue = offset + (index as f32 + rng.unit()) / pool_size as f32;
        let rgb = hsv_to_rgb(hue, rng.range(0.68, 0.98), rng.range(0.38, 0.79));
        (rgb, rgb_to_lab(rgb))
    }).collect()
}

// Glasbey-style greedy maximin selection in CIELAB. Start with a random
// candidate, then select the color with the greatest distance from its
// nearest already-selected color. Maintain those nearest distances
// incrementally, avoiding repeated pairwise scans of the whole palette.
fn generate_glasbey(count: usize, rng: &mut PaletteRng) -> Vec<[f32; 3]> {
    let candidates = glasbey_candidates(count, rng);
    let mut next = ((rng.unit() * candidates.len() as f32) as usize).min(candidates.len() - 1);
    let mut nearest = vec![f32::INFINITY; candidates.len()];
    let mut palette = Vec::with_capacity(count);
    for _ in 0..count {
        let (rgb, lab) = candidates[next];
        palette.push(rgb);
        // A negative sentinel excludes already selected candidate indices.
        nearest[next] = -1.0;
        if palette.len() == count { break; }
        let mut best_index = 0;
        let mut best_distance = -1.0;
        for (i, &(_, candidate_lab)) in candidates.iter().enumerate() {
            if nearest[i] < 0.0 { continue; }
            nearest[i] = nearest[i].min(lab_distance_squared(lab, candidate_lab));
            if nearest[i] > best_distance {
                best_distance = nearest[i];
                best_index = i;
            }
        }
        next = best_index;
    }
    palette
}

pub(super) fn generate(harmony: Harmony, count: usize, seed: u64) -> Option<Vec<[f32; 3]>> {
    if !harmony.compatible(count) {
        return None;
    }
    let mut rng = PaletteRng(seed);
    if harmony == Harmony::Glasbey {
        return Some(generate_glasbey(count, &mut rng));
    }
    if harmony == Harmony::Random {
        // Independent random hues, with saturation and value headroom. Uniform
        // random RGB can produce pale, low-chroma colors and excessive brightness.
        return Some((0..count).map(|_| {
            hsv_to_rgb(rng.unit(), rng.range(0.68, 0.98), rng.range(0.38, 0.79))
        }).collect());
    }
    if harmony == Harmony::Achromatic {
        // Deliberately neutral; keep light shades light gray rather than white.
        let start = rng.range(0.10, 0.64);
        let end = if start < 0.37 { rng.range(0.66, 0.76) } else { rng.range(0.04, 0.17) };
        return Some((0..count).map(|i| {
            let gray = lerp(start, end, i as f32 / (count - 1) as f32);
            [gray; 3]
        }).collect());
    }

    let offsets = harmony.offsets(count);
    let hue = rng.unit();
    // Keep RGB values in the existing Maker parameter space, but reserve
    // headroom for shader blending, lighting and accumulation. In particular,
    // avoid a bright endpoint with low saturation, which looks nearly white.
    let start_s = rng.range(0.72, 0.98);
    let start_v = rng.range(0.45, 0.79);
    let end_s = rng.range(0.68, 0.90);
    let end_v = if start_v < 0.60 { rng.range(0.70, 0.79) } else { rng.range(0.25, 0.43) };
    // Analogous and monochromatic palettes can have extra tonal variants;
    // fixed-size arrangements cannot reach this branch with extra slots.
    let last_group = (count - 1) / offsets.len();
    Some((0..count).map(|i| {
        let t = if last_group == 0 { 0.0 } else { (i / offsets.len()) as f32 / last_group as f32 };
        hsv_to_rgb(
            hue + offsets[i % offsets.len()] / 360.0,
            lerp(start_s, end_s, t),
            lerp(start_v, end_v, t),
        )
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hue(rgb: [f32; 3]) -> f32 {
        let [r, g, b] = rgb;
        let max = r.max(g).max(b);
        let delta = max - r.min(g).min(b);
        let h = if max == r { (g - b) / delta }
            else if max == g { (b - r) / delta + 2.0 }
            else { (r - g) / delta + 4.0 };
        (h / 6.0).rem_euclid(1.0)
    }

    #[test]
    fn filters_by_palette_size_and_preserves_order() {
        use Harmony::*;
        let two = vec![Achromatic, Analogous, Complementary, Glasbey, Monochromatic, Random];
        assert_eq!(Harmony::choices(0).count(), 0);
        assert_eq!(Harmony::choices(1).count(), 0);
        assert_eq!(Harmony::choices(2).collect::<Vec<_>>(), two);
        assert_eq!(Harmony::choices(3).collect::<Vec<_>>(),
            vec![Achromatic, Analogous, Glasbey, Monochromatic, Random, SplitComplementary, Triadic]);
        assert_eq!(Harmony::choices(4).collect::<Vec<_>>(),
            vec![Achromatic, Analogous, Glasbey, Monochromatic, Random, Square, Tetradic]);
        let flexible = vec![Achromatic, Analogous, Glasbey, Monochromatic, Random];
        for count in 5..=32 {
            assert_eq!(Harmony::choices(count).collect::<Vec<_>>(), flexible);
        }
        for (harmony, exact_count) in [
            (Complementary, 2), (SplitComplementary, 3), (Triadic, 3),
            (Square, 4), (Tetradic, 4),
        ] {
            for count in 0..=32 {
                assert_eq!(generate(harmony, count, 1).is_some(), count == exact_count);
            }
        }
        assert!(generate(Random, 1, 1).is_none());
        assert!(generate(Glasbey, 1, 1).is_none());
        assert!(generate(Glasbey, 0, 1).is_none());
    }

    #[test]
    fn seeded_palettes_are_repeatable_bounded_and_distinct() {
        for count in 2..=32 {
            for harmony in Harmony::choices(count) {
                for seed in 0..if harmony == Harmony::Glasbey { 16 } else { 64 } {
                    let palette = generate(harmony, count, seed).unwrap();
                    assert_eq!(palette.len(), count);
                    assert_eq!(palette, generate(harmony, count, seed).unwrap());
                    assert_ne!(palette, generate(harmony, count, seed + 10000).unwrap());
                    for (i, rgb) in palette.iter().enumerate() {
                        assert!(rgb.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)));
                        assert!(!palette[..i].contains(rgb));
                        if harmony == Harmony::Achromatic {
                            assert_eq!(rgb[0], rgb[1]);
                            assert_eq!(rgb[1], rgb[2]);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn chromatic_harmonies_preserve_hue_offsets() {
        use Harmony::*;
        let cases: &[(Harmony, usize, &[f32])] = &[
            (Analogous, 2, &[0.0, 30.0]),
            (Analogous, 8, &[0.0, 30.0, -30.0]),
            (Complementary, 2, &[0.0, 180.0]),
            (Monochromatic, 6, &[0.0]),
            (SplitComplementary, 3, &[0.0, 150.0, 210.0]),
            (Square, 4, &[0.0, 90.0, 180.0, 270.0]),
            (Tetradic, 4, &[0.0, 60.0, 180.0, 240.0]),
            (Triadic, 3, &[0.0, 120.0, 240.0]),
        ];
        for &(harmony, count, offsets) in cases {
            for seed in 0..256 {
                let palette = generate(harmony, count, seed).unwrap();
                let base = hue(palette[0]);
                for (i, rgb) in palette.into_iter().enumerate() {
                    let difference = (hue(rgb) - base - offsets[i % offsets.len()] / 360.0 + 0.5)
                        .rem_euclid(1.0) - 0.5;
                    assert!(difference.abs() < 0.00001, "{harmony:?}: {difference}");
                }
            }
        }
    }

    #[test]
    fn generated_colors_have_headroom_and_chromatic_contrast() {
        for count in 2..=16 {
            for harmony in Harmony::choices(count) {
                for seed in 0..if harmony == Harmony::Glasbey { 32 } else { 512 } {
                    let palette = generate(harmony, count, seed).unwrap();
                    for rgb in &palette {
                        let max = rgb.iter().copied().fold(0.0_f32, f32::max);
                        let min = rgb.iter().copied().fold(1.0_f32, f32::min);
                        assert!(max <= 0.791, "{harmony:?}: {rgb:?}");
                        if harmony != Harmony::Achromatic {
                            assert!((max - min) / max >= 0.679, "{harmony:?}: {rgb:?}");
                        } else {
                            assert!(max <= 0.761, "{rgb:?}");
                        }
                    }
                    // The Cosine Palette only interpolates adjacent colors,
                    // including the closing edge: it cannot create a brighter
                    // channel than the endpoints. Check actual interpolation.
                    if count == 5 {
                        for (i, a) in palette.iter().enumerate() {
                            let b = palette[(i + 1) % count];
                            for step in 0..=16 {
                                let t = 0.5 - 0.5 * (std::f32::consts::PI * step as f32 / 16.0).cos();
                                for channel in 0..3 {
                                    assert!(lerp(a[channel], b[channel], t) <= 0.791);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn glasbey_selects_the_farthest_available_candidate_at_each_step() {
        // Recreate the candidate pool and starting point using the same seed;
        // independently validate the greedy choice against *all* candidates.
        for count in [2, 3, 5, 12, 32] {
            for seed in 0..12 {
                let mut rng = PaletteRng(seed);
                let candidates = glasbey_candidates(count, &mut rng);
                let first = ((rng.unit() * candidates.len() as f32) as usize).min(candidates.len() - 1);
                let palette = generate(Harmony::Glasbey, count, seed).unwrap();
                assert_eq!(palette[0], candidates[first].0);
                assert_eq!(palette.len(), count);
                for index in 1..count {
                    let selected_labs: Vec<_> = palette[..index].iter().copied().map(rgb_to_lab).collect();
                    let nearest_distance = |lab: [f32; 3]| {
                        selected_labs.iter().map(|&other| lab_distance_squared(lab, other))
                            .fold(f32::INFINITY, f32::min)
                    };
                    let actual = nearest_distance(rgb_to_lab(palette[index]));
                    let best = candidates.iter().map(|&(_, lab)| nearest_distance(lab))
                        .fold(0.0f32, f32::max);
                    assert!((actual - best).abs() < 0.001, "{count} {seed} {index}: {actual} != {best}");
                    assert!(actual > 0.0);
                }
            }
        }
    }

    #[test]
    fn glasbey_improves_typical_minimum_perceptual_separation() {
        let closest = |palette: &[[f32; 3]]| {
            let labs: Vec<_> = palette.iter().copied().map(rgb_to_lab).collect();
            let mut minimum = f32::INFINITY;
            for (i, &lab) in labs.iter().enumerate() {
                for &other in &labs[..i] {
                    minimum = minimum.min(lab_distance_squared(lab, other));
                }
            }
            minimum.sqrt()
        };
        for count in [3, 5, 8, 16] {
            let mut glasbey_total = 0.0;
            let mut random_total = 0.0;
            for seed in 0..64 {
                glasbey_total += closest(&generate(Harmony::Glasbey, count, seed).unwrap());
                random_total += closest(&generate(Harmony::Random, count, seed).unwrap());
            }
            assert!(glasbey_total > 1.5 * random_total, "count {count}: {glasbey_total} / {random_total}");
        }
    }
}
