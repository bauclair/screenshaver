//! Serialized multipass exports for the live flock.
use crate::maker_graph::{Graph, Node};
use super::{GravitySettings, LIVE_FISH_SCHOOL_ID, LIVE_GRAVITY_ID, is_live_flock};
use std::io::{Cursor, Write};

pub(super) const FEEDBACK_CLOCK: &str = include_str!("../assets/maker/runtime/feedback_clock.glsl");
const LAYOUT: &str = include_str!("../assets/maker/runtime/murmuration/export/layout.glsl");
const STATE: &str = include_str!("../assets/maker/runtime/murmuration/export/state.glsl");
const TILES: &str = include_str!("../assets/maker/runtime/murmuration/export/tiles.glsl");
const FISH_SPRITE: &str = include_str!("../assets/maker/runtime/murmuration/fish_sprite.glsl");
const MASK: &str = include_str!("../assets/maker/runtime/murmuration/export/mask.glsl");
const STEERING: &str = include_str!("../assets/maker/runtime/murmuration/steering.glsl");

pub(super) fn flocks(graph: &Graph) -> impl Iterator<Item = &Node> {
    let reachable = graph.output_reachable_ids();
    graph.nodes.iter().filter(move |node| is_live_flock(&node.module_id) && reachable.contains(&node.id))
}

fn constants(node: &Node) -> String {
    let number = |key, fallback, min, max| number_parameter(node, key, fallback, min, max);
    let fish = node.module_id == LIVE_FISH_SCHOOL_ID;
    let gravity = node.module_id == LIVE_GRAVITY_ID;
    let gravity_mode = u8::from(gravity);
    let GravitySettings { center: [x, y, z], strength, softening, loop_seconds } = GravitySettings::from_node(node);
    let count = number("member_count", if fish || gravity { 256.0 } else { 512.0 }, 8.0, 1024.0).round() as u32;
    let mut appearance = number("appearance", 1.0, 0.0, 1.0).round() as u32;
    if gravity { appearance = 0; }
    if fish && appearance != 0 { appearance = 2; }
    let fish_mode = u8::from(fish);
    let perception = number("perception", 0.8, 0.18, 2.5);
    let milling = number("milling", 0.55, -1.5, 1.5);
    let seed = number("seed", 0.0, 0.0, 65535.0).round() as u32;
    let speed = number("speed", 1.0, 0.0, 2.0);
    let yaw = number("yaw", 17.0, -180.0, 180.0);
    let radius = number("radius", if fish { 0.048 } else { 0.024 }, 0.006, 0.1);
    format!("const int FLOCK_COUNT={count};\nconst int FLOCK_APPEARANCE={appearance};\n\
             const uint FLOCK_SEED={seed}u;\nconst float FLOCK_SPEED={speed:e};\n\
             const float FLOCK_YAW={yaw:e};\nconst float FLOCK_RADIUS={radius:e};\n\
             const int flock_fish_school={fish_mode};\nconst float flock_fish_perception={perception:e}, flock_fish_milling={milling:e};\n\
             const int flock_gravity={gravity_mode}, flock_gravity_seed={seed};\n\
             const vec3 flock_gravity_center=vec3({x:e},{y:e},{z:e});\n\
             const float flock_gravity_strength={strength:e}, flock_gravity_softening={softening:e};\n\
             const float flock_gravity_loop={loop_seconds:e};\n")
}

pub(super) fn mask(node: &Node, shape: bool) -> String {
    format!("#define FLOCK_CUSTOM_SHAPE {}\n{}\n{LAYOUT}\n{FISH_SPRITE}\n{MASK}\nvec4 {}(vec2 p) {{ return maker_sample_exported_flock(p); }}\n",
            u8::from(shape), constants(node), sampler_function(node.id))
}

pub(super) fn isf_header(node: &Node, shape: bool) -> String {
    let count = isf_member_count(node);
    let groups = count.div_ceil(32);
    let mut passes = vec![
        serde_json::json!({"TARGET": "makerFlockState", "WIDTH": "128", "HEIGHT": "32", "PERSISTENT": true}),
        serde_json::json!({"TARGET": "makerFlockTiles", "WIDTH": (64 * groups).to_string(), "HEIGHT": "16"}),
    ];
    if shape {
        passes.push(serde_json::json!({"TARGET": "makerFlockStamp", "WIDTH": "128", "HEIGHT": "128"}));
    }
    passes.push(serde_json::json!({}));
    let metadata = serde_json::json!({
        "ISFVSN": "2.0",
        "DESCRIPTION": "Created using Screenshaver Maker",
        "CATEGORIES": ["Generator"],
        "INPUTS": [],
        "PASSES": passes,
    });
    format!("/*{metadata}*/\n")
}

fn number_parameter(node: &Node, key: &str, fallback: f32, min: f32, max: f32) -> f32 {
    node.parameters.get(key).and_then(|value| value.as_f64())
        .map(|value| value as f32).filter(|value| value.is_finite())
        .unwrap_or(fallback).clamp(min, max)
}

fn isf_member_count(node: &Node) -> u32 {
    let fallback = if node.module_id == LIVE_FISH_SCHOOL_ID || node.module_id == LIVE_GRAVITY_ID { 256.0 } else { 512.0 };
    number_parameter(node, "member_count", fallback, 8.0, 1024.0).round() as u32
}

pub(super) fn isf_helpers(node: &Node, shape: bool) -> String {
    let count = isf_member_count(node);
    let groups = count.div_ceil(32);
    let fish = node.module_id == LIVE_FISH_SCHOOL_ID;
    let gravity = node.module_id == LIVE_GRAVITY_ID;
    let appearance = number_parameter(node, "appearance", 1.0, 0.0, 1.0).round() as u32;
    let appearance = if gravity { 0 } else if fish && appearance != 0 { 2 } else { appearance };
    let fish_mode = u8::from(fish);
    let gravity_mode = u8::from(gravity);
    let perception = number_parameter(node, "perception", 0.8, 0.18, 2.5);
    let milling = number_parameter(node, "milling", 0.55, -1.5, 1.5);
    let GravitySettings { center: [x,y,z], strength, softening, loop_seconds } = GravitySettings::from_node(node);
    let seed = number_parameter(node, "seed", 0.0, 0.0, 65535.0).round() as u32;
    let seed_hi = (seed / 256) as f32;
    let seed_lo = (seed % 256) as f32;
    let speed = number_parameter(node, "speed", 1.0, 0.0, 2.0);
    let yaw = number_parameter(node, "yaw", 17.0, -180.0, 180.0);
    let radius = number_parameter(node, "radius", if fish { 0.048 } else { 0.024 }, 0.006, 0.1);
    let shape = u8::from(shape);
    let source = include_str!("../assets/maker/runtime/murmuration/export/isf.glsl");
    let sampler = sampler_function(node.id);
    format!(r#"
#ifdef GL_ES
precision highp float;
precision highp int;
#endif
#define FLOCK_CUSTOM_SHAPE {shape}
#define FLOCK_FISH {fish_mode}
#define FLOCK_GRAVITY {gravity_mode}
const float flock_fish_perception={perception:e}, flock_fish_milling={milling:e};
const vec3 flock_gravity_center=vec3({x:e},{y:e},{z:e});
const float flock_gravity_strength={strength:e}, flock_gravity_softening={softening:e};
const float flock_gravity_loop={loop_seconds:e};
{FISH_SPRITE}
const int FLOCK_COUNT = {count};
const int FLOCK_GROUPS = {groups};
const int FLOCK_APPEARANCE = {appearance};
const float FLOCK_SEED_HI = {seed_hi:e};
const float FLOCK_SEED_LO = {seed_lo:e};
const float FLOCK_SPEED = {speed:e};
const float FLOCK_YAW = {yaw:e};
const float FLOCK_RADIUS = {radius:e};
{source}
vec4 {sampler}(vec2 p) {{ return maker_isf_flock_sample(p); }}
"#)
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

pub(super) fn native_pass(source: &str) -> String {
    format!("#version 330 core\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime, iTimeDelta;\nuniform int iFrame;\nuniform sampler2D iChannel0, iChannel1;\n{source}\nvoid main() {{ mainImage(fragColor, gl_FragCoord.xy); }}\n")
}

pub(super) fn native_feedback_pass(source: &str) -> String {
    native_pass(&format!("#define SCREENSHAVER_NATIVE_FEEDBACK\n{FEEDBACK_CLOCK}\n{source}"))
}

pub(super) fn native_manifest(node: &Node, shape: Option<&str>) -> serde_json::Value {
    let (state, tiles) = buffer_sources(node, shape.is_some());
    let mut buffers = vec![
        serde_json::json!({"source": native_feedback_pass(&state), "channels": [{"buffer":0,"previous":true},null,null,null]}),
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
        ("Buffer_A.glsl", format!("{precision}{FEEDBACK_CLOCK}\n{state}")),
        ("Buffer_B.glsl", format!("{precision}{tiles}")),
        ("Image.glsl", format!("{precision}{image}")),
        ("README.txt", if shape.is_some() {
            format!("{wiring}Create Buffer C, paste Buffer_C.glsl, and set Image iChannel2 to Buffer C with linear filtering and clamp wrapping.\n")
        } else { wiring.to_owned() }),
    ];
    if let Some(shape) = shape { files.push(("Buffer_C.glsl", format!("{precision}{shape}"))); }
    archive(files)
}

pub(super) fn archive(files: Vec<(&str, String)>) -> Result<Vec<u8>, String> {
    let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, source) in files {
        archive.start_file(name, zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
        archive.write_all(source.as_bytes()).map_err(|e| e.to_string())?;
    }
    archive.finish().map(Cursor::into_inner).map_err(|e| e.to_string())
}
