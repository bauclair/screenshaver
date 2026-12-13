//! Bake an English label into a tightly spaced, high-resolution glyph mask.
use crate::maker_graph::{Graph, Node};

pub(super) const ID: &str = "screenshaver.geometry.bouncing_text_block_3d";
pub(crate) const MAX_CHARS: usize = 24;
const ROWS: usize = 48;
const RECORD: usize = 1 + ROWS * 8;
const FONT: &[u8; 95 * RECORD] =
    include_bytes!("../assets/maker/runtime/text_block/english_sans_masks.bin");
const LICENSE: &str = include_str!("../assets/maker/runtime/text_block/FONT-LICENSE.txt");
const BOUNCE: &str = include_str!("../assets/maker/runtime/text_block/bounce.glsl");
const RENDER: &str = include_str!("../assets/maker/runtime/text_block/render.glsl");

fn glyph(character: char) -> &'static [u8] {
    let character = if (' '..='~').contains(&character) { character } else { '?' };
    let start = (character as usize - ' ' as usize) * RECORD;
    &FONT[start..start + RECORD]
}

fn pack_line(text: &str) -> (usize, Vec<u32>) {
    let glyphs: Vec<_> = text.chars().take(MAX_CHARS).map(glyph).collect();
    let width = glyphs.iter().map(|glyph| usize::from(glyph[0])).sum::<usize>().max(1);
    let mut words = vec![0; (width * ROWS).div_ceil(32)];
    let mut offset = 0;
    for glyph in glyphs {
        let advance = usize::from(glyph[0]);
        for (y, row) in glyph[1..].chunks_exact(8).enumerate() {
            let row = u64::from_le_bytes(row.try_into().expect("glyph row has eight bytes"));
            for x in 0..advance {
                if row & (1 << x) != 0 {
                    let bit = y * width + x + offset;
                    words[bit / 32] |= 1 << (bit % 32);
                }
            }
        }
        offset += advance;
    }
    (width, words)
}

pub(super) fn emit_helpers<'a>(source: &mut String, graph: &Graph, nodes: impl Iterator<Item = &'a Node>) {
    let mut nodes = nodes.peekable();
    if nodes.peek().is_none() { return; }
    source.push_str("\n/*\n");
    source.push_str(LICENSE);
    source.push_str("*/\n");
    source.push_str(BOUNCE);

    for node in nodes {
        let text = node.parameters.get("text").and_then(|value| value.as_str()).unwrap_or("Hello, World!");
        let (width, words) = pack_line(text);
        let len = words.len();
        let packed = words.iter().map(|word| format!("{word}u")).collect::<Vec<_>>().join(",");
        let id = node.id;
        let mask = format!("text_block_mask_{id}");
        let render = format!("text_block_render_{id}");
        source.push_str(&format!("\nconst uint {mask}[{len}] = uint[{len}]({packed});\n"));
        let sample = |port, fallback: &str| graph.input_connection(id, port)
            .map_or_else(|| fallback.to_owned(), |wire|
                format!("{}(p)", super::CallableGenerator::name(wire.from, wire.from_port)));
        let color = sample(1, "base");
        let mask_sample = sample(2, "1.0");
        let distance = sample(3, "-1.0");
        let surface = format!("text_block_surface_{id}");
        source.push_str(&format!(
            "\nvec4 {surface}(vec3 p, vec3 base) {{ return vec4(clamp({color}, 0.0, 1.0), clamp({mask_sample}, 0.0, 1.0) * (1.0 - smoothstep(-0.015, 0.015, {distance}))); }}\n"
        ));
        source.push_str(&RENDER.replace("TEXT_SURFACE", &surface).replace("TEXT_MASK", &mask)
            .replace("TEXT_WIDTH", &width.to_string()).replace("TEXT_RENDER", &render));
        source.push_str(&format!(
            "\nvec4 maker_text_block_{id}(vec2 p) {{ return {render}(p, u_n{id}_speed, u_n{id}_depth, u_n{id}_scale, u_n{id}_seed, u_n{id}_tint, u_n{id}_finish, u_n{id}_roughness, u_n{id}_pattern_scale); }}\n"
        ));
    }
}

pub(super) const CRAWL_ID: &str = "screenshaver.patterns.perspective_text_crawl_2d";
pub(crate) const CRAWL_MAX_CHARS: usize = 768;
const CRAWL_COLUMNS: usize = 32;
const CRAWL_ROWS: usize = 48;
const CRAWL_RENDER: &str = include_str!("../assets/maker/runtime/text_crawl/render.glsl");

fn crawl_lines(text: &str) -> Vec<Vec<u8>> {
    let text: String = text.chars().take(CRAWL_MAX_CHARS).collect();
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = Vec::new();
        for word in paragraph.split_whitespace() {
            let word: Vec<u8> = word.chars()
                .map(|ch| if (' '..='~').contains(&ch) { ch as u8 } else { b'?' })
                .collect();
            if !line.is_empty() && line.len() + 1 + word.len() > CRAWL_COLUMNS {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() { line.push(b' '); }
            for ch in word {
                if line.len() == CRAWL_COLUMNS {
                    lines.push(std::mem::take(&mut line));
                }
                line.push(ch);
            }
        }
        lines.push(line);
    }
    lines.truncate(CRAWL_ROWS);
    lines
}

pub(super) fn emit_crawl_helpers<'a>(source: &mut String, nodes: impl Iterator<Item = &'a Node>) {
    use std::fmt::Write;
    let mut nodes = nodes.peekable();
    if nodes.peek().is_none() { return; }
    let _ = write!(source, "\n/*\n{LICENSE}*/\nconst uint maker_crawl_font[2280] = uint[2280](");
    for ch in ' '..='~' {
        let record = glyph(ch);
        let width = usize::from(record[0]);
        let scaled_width = width.div_ceil(2);
        let offset = (24 - scaled_width) / 2;
        for y in 0..24 {
            let start = 1 + y*16;
            let top = u64::from_le_bytes(record[start..start+8].try_into().expect("glyph row"));
            let bottom = u64::from_le_bytes(record[start+8..start+16].try_into().expect("glyph row"));
            let pair = top | bottom;
            let mut packed = 0u32;
            for x in 0..scaled_width {
                if pair & (3u64 << (2*x)) != 0 { packed |= 1 << (x+offset); }
            }
            if ch!=' ' || y!=0 { source.push(','); }
            let _ = write!(source, "{packed}u");
        }
    }
    source.push_str(");\n");
    source.push_str(CRAWL_RENDER);

    for node in nodes {
        let mut text = node.parameters.get("text").and_then(|value| value.as_str());
        if text.is_none() {
            text = node.definition().parameters.iter().find(|p| p.id == "text")
                .and_then(|p| p.default.as_str());
        }
        let lines = crawl_lines(text.unwrap_or(""));
        let id = node.id;
        let count = lines.len();
        let words = count * (CRAWL_COLUMNS/4);
        let _ = write!(source, "\nconst uint maker_crawl_text_{id}[{words}] = uint[{words}](");
        let mut first = true;
        for line in &lines {
            for start in (0..CRAWL_COLUMNS).step_by(4) {
                let mut word = 0u32;
                for i in 0..4 {
                    let ch = line.get(start+i).copied().unwrap_or(b' ');
                    word |= u32::from(ch-b' ') << (8*i);
                }
                if !first { source.push(','); }
                first = false;
                let _ = write!(source, "{word}u");
            }
        }
        let _ = write!(source, r#");
float maker_crawl_ink_{id}(vec2 pos, float time, float speed, float width,
        float perspective, float horizon, float hold, float playback) {{
    vec4 point = maker_crawl_coordinates(pos,time,{count},speed,width,perspective,horizon,hold,playback);
    if (point.z<=0.0) return 0.0;
    int column = int(point.x);
    int row = int(point.y);
    uint packedText = maker_crawl_text_{id}[row*8+column/4];
    int glyph = int((packedText>>uint(8*(column%4)))&255u);
    if (glyph==0) return 0.0;
    vec2 tile = vec2(fract(point.x),1.0-fract(point.y));
    return point.z*maker_crawl_glyph(glyph,tile);
}}
"#);
    }
}
