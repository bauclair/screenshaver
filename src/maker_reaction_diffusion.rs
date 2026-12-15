//! One-buffer Gray–Scott feedback for Maker preview and export.
use crate::maker_graph::{Graph, Node};

pub(super) const MODULE_ID: &str = "screenshaver.fields.reaction_diffusion_field_2d";
const UPDATE: &str = include_str!("../assets/maker/runtime/reaction_diffusion/update.glsl");

pub(super) fn nodes(graph: &Graph) -> impl Iterator<Item = &Node> {
    let reachable = graph.output_reachable_ids();
    graph.nodes.iter().filter(move |node| {
        node.module_id == MODULE_ID && reachable.contains(&node.id)
    })
}

fn source(node: &Node) -> String {
    let parameter = |name, default: f32, min, max| {
        node.parameters.get(name).and_then(|value| value.as_f64())
            .map(|value| value as f32).filter(|value| value.is_finite())
            .unwrap_or(default).clamp(min, max)
    };
    let feed = parameter("feed", 0.0367, 0.01, 0.08);
    let kill = parameter("kill", 0.0649, 0.03, 0.075);
    let step = parameter("step", 1.0, 0.1, 1.0);
    let seed = parameter("seed", 0.0, 0.0, 65535.0).round() as u32;
    format!("const float RD_FEED={feed:e}, RD_KILL={kill:e}, RD_STEP={step:e};\nconst uint RD_SEED={seed}u;\n{UPDATE}")
}

pub(super) fn native_manifest(node: &Node) -> serde_json::Value {
    let source = super::multipass_export::native_pass(&source(node));
    serde_json::json!({
        "buffers": [{"source": source, "channels": [{"buffer": 0, "previous": true}, null, null, null]}],
        "image": [{"buffer": 0}, null, null, null]
    })
}

pub(super) fn shadertoy_archive(node: &Node, image: &str) -> Result<Vec<u8>, String> {
    let precision = "precision highp float;\nprecision highp int;\n";
    super::multipass_export::archive(vec![
        ("Buffer_A.glsl", format!("{precision}{}", source(node))),
        ("Image.glsl", format!("{precision}{image}")),
        ("README.txt", "Paste Buffer_A.glsl into Buffer A and Image.glsl into Image.\nSet iChannel0 in both tabs to Buffer A. Use nearest filtering and clamp wrapping. Leave the other channels empty. Restart playback to reseed.\n".into()),
    ])
}
