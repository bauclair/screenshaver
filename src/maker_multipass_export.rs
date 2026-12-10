//! Serialized multipass exports for the live flock.
use crate::maker_graph::{Graph, Node};
use super::LIVE_MURMURATION_ID;
use std::io::{Cursor, Write};

const LAYOUT: &str = include_str!("../assets/maker/runtime/murmuration/export/layout.glsl");
const STATE: &str = include_str!("../assets/maker/runtime/murmuration/export/state.glsl");
const TILES: &str = include_str!("../assets/maker/runtime/murmuration/export/tiles.glsl");
const MASK: &str = include_str!("../assets/maker/runtime/murmuration/export/mask.glsl");
const STEERING: &str = include_str!("../assets/maker/runtime/murmuration/steering.glsl");

pub(super) fn flocks(graph: &Graph) -> impl Iterator<Item = &Node> {
    let reachable = graph.output_reachable_ids();
    graph.nodes.iter().filter(move |node| node.module_id == LIVE_MURMURATION_ID && reachable.contains(&node.id))
}

fn constants(node: &Node) -> String {
    let number = |key, fallback: f32, min, max| {
        node.parameters.get(key).and_then(|v| v.as_f64()).map(|v| v as f32)
            .filter(|v| v.is_finite()).unwrap_or(fallback).clamp(min, max)
    };
    let count = number("member_count", 512.0, 8.0, 1024.0).round() as u32;
    let appearance = number("appearance", 1.0, 0.0, 1.0).round() as u32;
    let seed = number("seed", 0.0, 0.0, 65535.0).round() as u32;
    let speed = number("speed", 1.0, 0.0, 2.0);
    let yaw = number("yaw", 17.0, -180.0, 180.0);
    let radius = number("radius", 0.024, 0.006, 0.1);
    format!("const int FLOCK_COUNT={count};\nconst int FLOCK_APPEARANCE={appearance};\n\
             const uint FLOCK_SEED={seed}u;\nconst float FLOCK_SPEED={speed:e};\n\
             const float FLOCK_YAW={yaw:e};\nconst float FLOCK_RADIUS={radius:e};\n")
}

pub(super) fn mask(node: &Node, shape: bool) -> String {
    format!("#define FLOCK_CUSTOM_SHAPE {}\n{}\n{LAYOUT}\n{MASK}\nvec4 {}(vec2 p) {{ return maker_sample_exported_flock(p); }}\n",
            u8::from(shape), constants(node), sampler_function(node.id))
}

pub(super) fn sampler_function(id: crate::maker_graph::NodeId) -> String {
    format!("maker_flock_sample_{id}")
}

fn buffer_sources(node: &Node, shape: bool) -> (String, String) {
    let constants = format!("#define FLOCK_CUSTOM_SHAPE {}\n{}", u8::from(shape), constants(node));
    let accessor = r#"
vec3 flockPosition(int member) {
    return texelFetch(iChannel0, flockAddress(member, int(iResolution.x)), 0).xyz;
}
vec3 flockVelocity(int member) {
    return texelFetch(iChannel0, flockAddress(member + FLOCK_COUNT, int(iResolution.x)), 0).xyz;
}
"#;
    (
        format!("{constants}\n{LAYOUT}\n{accessor}\n{STEERING}\n{STATE}"),
        format!("{constants}\n{LAYOUT}\n{TILES}"),
    )
}

fn native_pass(source: &str) -> String {
    format!("#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0;\n{source}\nvoid main() {{ mainImage(fragColor, gl_FragCoord.xy); }}\n")
}

pub(super) fn native_manifest(node: &Node, shape: Option<&str>) -> serde_json::Value {
    let (state, tiles) = buffer_sources(node, shape.is_some());
    let mut buffers = vec![
        serde_json::json!({"source": native_pass(&state), "channels": [{"buffer":0,"previous":true},null,null,null]}),
        serde_json::json!({"source": native_pass(&tiles), "channels": [{"buffer":0},null,null,null]}),
    ];
    if let Some(source) = shape {
        buffers.push(serde_json::json!({"source": source}));
    }
    let shape_channel = shape.map_or(serde_json::Value::Null, |_| serde_json::json!({"buffer":2}));
    serde_json::json!({"buffers": buffers, "image": [{"buffer":0},{"buffer":1},shape_channel,null]})
}

pub(super) fn shadertoy_archive(node: &Node, image: &str, shape: Option<&str>) -> Result<Vec<u8>, String> {
    let (state, tiles) = buffer_sources(node, shape.is_some());
    let wiring = "\
Shadertoy setup\n\n1. Create a shader with Buffer A and Buffer B. Paste Buffer_A.glsl and Buffer_B.glsl into those tabs.\n2. Paste Image.glsl into Image. Leave Common empty.\n3. Buffer A: set iChannel0 to Buffer A (feedback).\n4. Buffer B: set iChannel0 to Buffer A.\n5. Image: set iChannel0 to Buffer A and iChannel1 to Buffer B.\nUse nearest filtering and clamp wrapping for these data channels.\nUse full-precision floating-point buffers. The tile pass stores exact 16-bit masks.\n";
    let precision = "precision highp float;\nprecision highp int;\n";
    let mut files = vec![
        ("Buffer_A.glsl", format!("{precision}{state}")),
        ("Buffer_B.glsl", format!("{precision}{tiles}")),
        ("Image.glsl", format!("{precision}{image}")),
        ("README.txt", if shape.is_some() {
            format!("{wiring}Create Buffer C, paste Buffer_C.glsl, and set Image iChannel2 to Buffer C with linear filtering and clamp wrapping.\n")
        } else { wiring.to_owned() }),
    ];
    if let Some(shape) = shape { files.push(("Buffer_C.glsl", format!("{precision}{shape}"))); }
    let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, source) in files {
        archive.start_file(name, zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
        archive.write_all(source.as_bytes()).map_err(|e| e.to_string())?;
    }
    archive.finish().map(Cursor::into_inner).map_err(|e| e.to_string())
}
