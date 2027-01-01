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

pub(super) fn emit_helpers<'a>(source: &mut String, graph: &Graph, isf: bool, nodes: impl Iterator<Item = &'a Node>) {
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
        if isf {
            let entries = words.iter().enumerate().flat_map(|(index, word)| {
                [(index * 2, word & 65535), (index * 2 + 1, word >> 16)]
            });
            emit_lookup(source, &mask, entries);
        } else {
            source.push_str(&format!("\nconst uint {mask}[{len}] = uint[{len}]({packed});\n"));
        }
        let sample = |port, fallback: &str| {
            if super::resources::buffered_input(graph,id,port).is_some(){
                // The capture is a finite planar image, explicitly projected
                // along local model Z. The existing pattern scale applies.
                format!("{}(p.xy)",super::resources::value_sampler_name(id,port))
            }else{
                graph.input_connection(id, port).map_or_else(|| fallback.to_owned(), |wire|
                    format!("{}(p)", super::CallableGenerator::name(wire.from, wire.from_port)))
            }
        };
        let color = sample(1, "base");
        let mask_sample = sample(2, "1.0");
        let distance = sample(3, "-1.0");
        let surface = format!("text_block_surface_{id}");
        source.push_str(&format!(
            "\nvec4 {surface}(vec3 p, vec3 base) {{ return vec4(clamp({color}, 0.0, 1.0), clamp({mask_sample}, 0.0, 1.0) * (1.0 - smoothstep(-0.015, 0.015, {distance}))); }}\n"
        ));
        if isf { source.push_str("#define MAKER_ISF_TEXT_BLOCK 1\n"); }
        source.push_str(&RENDER.replace("TEXT_SURFACE", &surface).replace("TEXT_MASK", &mask)
            .replace("TEXT_WIDTH", &width.to_string()).replace("TEXT_RENDER", &render));
        if isf { source.push_str("#undef MAKER_ISF_TEXT_BLOCK\n"); }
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

pub(super) fn emit_crawl_helpers<'a>(source: &mut String, isf: bool, nodes: impl Iterator<Item = &'a Node>) {
    use std::fmt::Write;
    let mut nodes = nodes.peekable();
    if nodes.peek().is_none() { return; }
    if isf {
        emit_isf_crawl(source, nodes);
        return;
    }
    let _ = write!(source, "\n/*\n{LICENSE}*/\nconst uint maker_crawl_font[2280] = uint[2280](");
    for ch in ' '..='~' {
        for y in 0..24 {
            if ch!=' ' || y!=0 { source.push(','); }
            let packed = crawl_glyph_row(ch, y);
            let _ = write!(source, "{packed}u");
        }
    }
    source.push_str(");\n");
    source.push_str(CRAWL_RENDER);

    for node in nodes {
        let lines = crawl_lines(crawl_text(node));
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

fn crawl_text(node: &Node) -> &str {
    node.parameters.get("text").and_then(|value| value.as_str())
        .or_else(|| node.definition().parameters.iter().find(|p| p.id == "text")
            .and_then(|p| p.default.as_str()))
        .unwrap_or("")
}

fn crawl_glyph_row(character: char, y: usize) -> u32 {
    let record = glyph(character);
    let scaled_width = usize::from(record[0]).div_ceil(2);
    let offset = (24 - scaled_width) / 2;
    let start = 1 + y * 16;
    let top = u64::from_le_bytes(record[start..start+8].try_into().expect("glyph row"));
    let bottom = u64::from_le_bytes(record[start+8..start+16].try_into().expect("glyph row"));
    let mut packed = 0;
    for x in 0..scaled_width {
        if (top | bottom) & (3u64 << (2*x)) != 0 { packed |= 1 << (x+offset); }
    }
    packed
}

// ES 1.00 cannot dynamically index a constant array. A balanced lookup keeps
// the per-pixel work logarithmic and omits entries whose value is zero.
fn emit_lookup(source: &mut String, name: &str, entries: impl Iterator<Item = (usize, u32)>) {
    use std::fmt::Write;
    fn branch(source: &mut String, entries: &[(usize,[u32;4])]) {
        match entries {
            [] => source.push_str("return 0.0;\n"),
            [(key,[a,b,c,d])] => {
                let _ = writeln!(source,
                    "return group == {key}.0 ? dot(lane, vec4({a}.0,{b}.0,{c}.0,{d}.0)) : 0.0;");
            }
            _ => {
                let (left,right) = entries.split_at(entries.len()/2);
                let _ = writeln!(source, "if (group < {}.0) {{", right[0].0);
                branch(source,left);
                source.push_str("} else {\n");
                branch(source,right);
                source.push_str("}\n");
            }
        }
    }
    let mut groups: Vec<(usize,[u32;4])> = Vec::new();
    for (key,value) in entries.filter(|&(_,value)| value != 0) {
        let group = key / 4;
        if groups.last().is_none_or(|&(previous,_)| previous != group) {
            groups.push((group,[0;4]));
        }
        groups.last_mut().expect("lookup group").1[key % 4] = value;
    }
    let _ = writeln!(source, "\nfloat {name}(float key) {{");
    source.push_str("float group = floor(key * 0.25);\n");
    source.push_str("vec4 lane = vec4(equal(vec4(mod(key,4.0)), vec4(0.0,1.0,2.0,3.0)));\n");
    branch(source, &groups);
    source.push_str("}\n");
}

fn emit_isf_crawl<'a>(source: &mut String, nodes: impl Iterator<Item = &'a Node>) {
    use std::fmt::Write;
    let layouts: Vec<_> = nodes.map(|node| (node.id, crawl_lines(crawl_text(node)))).collect();
    let mut used = [false; 95];
    for (_, lines) in &layouts {
        for &ch in lines.iter().flatten() { used[usize::from(ch-b' ')] = true; }
    }
    emit_lookup(source, "maker_crawl_font_word", used.into_iter().enumerate()
        .filter(|&(_, present)| present)
        .flat_map(|(index, _)| (0..24).map(move |y|
            (index * 24 + y, crawl_glyph_row(char::from(b' ' + index as u8), y)))));
    source.push_str("#define MAKER_ISF_TEXT_CRAWL 1\n");
    source.push_str(CRAWL_RENDER);
    source.push_str("#undef MAKER_ISF_TEXT_CRAWL\n");
    for (id, lines) in layouts {
        let count = lines.len();
        emit_lookup(source, &format!("maker_crawl_text_{id}"), lines.iter().enumerate()
            .flat_map(|(row, line)| line.chunks(3).enumerate().map(move |(column, group)| {
                let word = group.iter().enumerate().fold(0, |word,(i,&ch)| word | (u32::from(ch-b' ') << (7*i)));
                (row * CRAWL_COLUMNS.div_ceil(3) + column, word)
            })));
        let stride = CRAWL_COLUMNS.div_ceil(3);
        let _ = write!(source, r#"
float maker_crawl_ink_{id}(vec2 pos, float time, float speed, float width,
        float perspective, float horizon, float hold, float playback) {{
    vec4 point = maker_crawl_coordinates(pos,time,{count},speed,width,perspective,horizon,hold,playback);
    if (point.z<=0.0) return 0.0;
    float column = floor(point.x);
    float row = floor(point.y);
    float packedText = maker_crawl_text_{id}(row*{stride}.0+floor(column/3.0));
    int glyph = int(mod(floor(packedText / exp2(7.0*mod(column,3.0))),128.0));
    if (glyph==0) return 0.0;
    vec2 tile = vec2(fract(point.x),1.0-fract(point.y));
    return point.z*maker_crawl_glyph(glyph,tile);
}}
"#);
    }
}
