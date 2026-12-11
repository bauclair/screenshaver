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
