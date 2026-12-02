//! Standalone Maker category palette evaluation (AK-02A).
use okpalette::{BackgroundContrast, CandidateConstraints, ChromaRange,
    ColorblindMode, GridSize, LightnessRange, PaletteGenerator, Rgb8};
use std::io::{self, Write};

fn setting(key: &str, default: &str) -> Result<String, String> {
    match std::env::var(key) {
        Ok(value) => Ok(value),
        Err(std::env::VarError::NotPresent) => Ok(default.to_owned()),
        Err(e) => Err(format!("{key}: {e}")),
    }
}

fn luminance(c: Rgb8) -> f64 {
    fn linear(v: u8) -> f64 {
        let x = f64::from(v) / 255.0;
        if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
    }
    0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
}
fn contrast(a: f64, b: f64) -> f64 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
fn distance(a: Rgb8, b: Rgb8) -> f64 {
    let a = a.to_oklab();
    let b = b.to_oklab();
    let dl = (a.l - b.l) as f64;
    let da = (a.a - b.a) as f64;
    let db = (a.b - b.b) as f64;
    (dl*dl + da*da + db*db).sqrt()
}

pub fn run() -> Result<(), String> {
    let size = setting("SCREENSHAVER_MAKER_PALETTE_SIZE", "32")?
        .parse::<usize>().map_err(|_| "Palette size must be an integer".to_owned())?;
    if !(22..=128).contains(&size) {
        return Err("Palette size must be between 22 and 128".to_owned());
    }
    let mode = setting("SCREENSHAVER_MAKER_PALETTE_MODE", "all")?;
    if !matches!(mode.as_str(), "all" | "separation" | "rich" | "accessible") {
        return Err(format!("Unknown palette mode: {mode}"));
    }
    let bg = Rgb8::new(23,23,23);
    let mut out = io::BufWriter::new(io::stdout().lock());
    let report = (|| -> Result<(), Box<dyn std::error::Error>> {
        writeln!(out, "[MAKER PALETTE] size={size} active=22 reserved={} background=#171717", size-22)?;
        for (name, chroma, accessible) in [("separation", 0.04, false), ("rich", 0.10, false), ("accessible", 0.04, true)] {
            if mode != "all" && mode != name { continue; }
            let mut generator = PaletteGenerator::new()
                .grid_size(GridSize::Fine)
                .constraints(CandidateConstraints::new()
                    .with_lightness(LightnessRange::new(0.35, 0.85)?)
                    .with_chroma(ChromaRange::new(Some(chroma), None)?))
                .backgrounds([bg], BackgroundContrast::Normal)?;
            if accessible { generator = generator.colorblind_mode(ColorblindMode::All); }
            let colors = generator.generate(size)?;
            if colors.len() != size { return Err("Unexpected palette length".into()); }
            let mut minimum = f64::INFINITY;
            let mut total = 0.0;
            let mut pairs = 0usize;
            let mut closest = (0,0);
            for i in 0..size {
                for j in i+1..size {
                    if colors[i] == colors[j] { return Err("Duplicate palette color".into()); }
                    let d = distance(colors[i], colors[j]);
                    if d < minimum { minimum = d; closest = (i+1,j+1); }
                    total += d;
                    pairs += 1;
                }
            }
            writeln!(out, "\n[PALETTE {name}] min_chroma={chroma} colorblind_optimization={accessible}")?;
            writeln!(out, "normal_OKLab_pairs={pairs} min={minimum:.6} mean={:.6} closest={},{}", total / pairs as f64, closest.0, closest.1)?;
            writeln!(out, "index,allocation,background,foreground,text_contrast,workspace_contrast")?;
            let mut min_text = f64::INFINITY;
            for (i, &c) in colors.iter().enumerate() {
                let l = luminance(c);
                let black = contrast(l, 0.0);
                let white = contrast(l, 1.0);
                let (fg, ratio) = if black >= white { ("#000000", black) } else { ("#FFFFFF", white) };
                min_text = min_text.min(ratio);
                writeln!(out, "{},{},{},{},{:.4},{:.4}", i+1, if i<22 {"active"} else {"reserved"}, c.to_hex(), fg, ratio, contrast(l,luminance(bg)))?;
            }
            writeln!(out, "minimum_text_contrast={min_text:.4} status={}", if min_text>=4.5 {"PASS"} else {"FAIL"})?;
            if min_text < 4.5 { return Err("Text contrast check failed".into()); }
            out.flush()?;
        }
        Ok(())
    })();
    report.map_err(|e| e.to_string())
}
