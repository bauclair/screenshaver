//! Stateful feedback simulations for Maker preview and export.
use crate::maker_graph::{Graph, Node};
use super::multipass_export::{FEEDBACK_CLOCK, native_feedback_pass};

pub(super) const MODULE_ID: &str = "screenshaver.fields.reaction_diffusion_field_2d";
pub(super) const TRAIL_ID: &str = "screenshaver.compositing.persistent_trail_accumulation_2d";
const CHAMBER_ID: &str = "screenshaver.compositing.optical_feedback_chamber_2d";
const CHAMBER_DEMO: &str = include_str!("../assets/maker/runtime/optical_feedback/demo.glsl");
const CHAMBER_UPDATE: &str = include_str!("../assets/maker/runtime/optical_feedback/update.glsl");
const TRAIL_DEMO: &str = include_str!("../assets/maker/runtime/persistent_trail/demo.glsl");
const TRAIL_UPDATE: &str = include_str!("../assets/maker/runtime/persistent_trail/accumulate.glsl");
pub(super) const SLIME_ID: &str = "screenshaver.fields.slime_trail_network_2d";
const SLIME_AGENTS: &str = include_str!("../assets/maker/runtime/slime_trail/agents.glsl");
const SLIME_TRAILS: &str = include_str!("../assets/maker/runtime/slime_trail/trails.glsl");
const CAPILLARY_ID: &str = "screenshaver.fields.capillary_ink_on_paper_2d";
const CAPILLARY_UPDATE: &str = include_str!("../assets/maker/runtime/capillary_ink/update.glsl");
const MAGNETIC_ID: &str = "screenshaver.fields.magnetic_domain_mosaic_2d";
const MAGNETIC_UPDATE: &str = include_str!("../assets/maker/runtime/magnetic_domain/update.glsl");
const FROST_ID: &str = "screenshaver.fields.crystal_frost_growth_2d";
const FROST_UPDATE: &str = include_str!("../assets/maker/runtime/crystal_frost/update.glsl");
const EROSION_ID: &str = "screenshaver.fields.erosion_sediment_field_2d";
const EROSION_UPDATE: &str = include_str!("../assets/maker/runtime/erosion_sediment/update.glsl");
const RIPPLE_ID: &str = "screenshaver.fields.damped_ripple_field_2d";
const RIPPLE_UPDATE: &str = include_str!("../assets/maker/runtime/damped_ripple/update.glsl");
const INK_ID: &str = "screenshaver.fields.flow_advected_ink_2d";
const INK_UPDATE: &str = include_str!("../assets/maker/runtime/flow_advected_ink/update.glsl");
const UPDATE: &str = include_str!("../assets/maker/runtime/reaction_diffusion/update.glsl");

pub(super) fn is_feedback_module(id: &str) -> bool {
    matches!(id, MODULE_ID | INK_ID | RIPPLE_ID | SLIME_ID | TRAIL_ID
        | EROSION_ID | FROST_ID | MAGNETIC_ID | CHAMBER_ID | CAPILLARY_ID)
}

pub(super) fn nodes(graph: &Graph) -> impl Iterator<Item = &Node> {
    let reachable = graph.output_reachable_ids();
    graph.nodes.iter().filter(move |node| {
        is_feedback_module(&node.module_id) && reachable.contains(&node.id)
    })
}

fn number(node: &Node, name: &str, default: f32, min: f32, max: f32) -> f32 {
    node.parameters.get(name).and_then(|value| value.as_f64())
        .map(|value| value as f32).filter(|value| value.is_finite())
        .unwrap_or(default).clamp(min, max)
}

fn slime_sources(node: &Node) -> (String, String) {
    let speed = number(node, "speed", 0.012, 0.004, 0.025);
    let sensor = number(node, "sensor", 0.035, 0.012, 0.09);
    let turn = number(node, "turn", 0.48, 0.05, 1.1);
    let retention = number(node, "retention", 0.975, 0.9, 0.998);
    let diffusion = number(node, "diffusion", 0.16, 0.02, 0.45);
    let seed = number(node, "seed", 0.0, 0.0, 65535.0).round() as u32;
    (
        format!("const float SLIME_SPEED={speed:e}, SLIME_SENSOR={sensor:e}, SLIME_TURN={turn:e};\nconst uint SLIME_SEED={seed}u;\n{SLIME_AGENTS}"),
        format!("const float SLIME_RETENTION={retention:e}, SLIME_DIFFUSION={diffusion:e};\n{SLIME_TRAILS}"),
    )
}

fn source(node: &Node) -> String {
    let parameter = |name, default, min, max| number(node, name, default, min, max);
    if node.module_id == INK_ID {
        let speed = parameter("speed", 1.0, 0.0, 2.0);
        let swirl = parameter("swirl", 0.8, 0.0, 2.0);
        let retention = parameter("retention", 0.985, 0.9, 0.999);
        let width = parameter("width", 0.024, 0.008, 0.09);
        let phase = parameter("phase", 0.0, 0.0, 6.283185);
        return format!("const float INK_SPEED={speed:e}, INK_SWIRL={swirl:e}, INK_RETENTION={retention:e}, INK_WIDTH={width:e}, INK_PHASE={phase:e};\n{INK_UPDATE}");
    }
    if node.module_id == RIPPLE_ID {
        let speed = parameter("speed", 0.58, 0.12, 0.69);
        let damping = parameter("damping", 0.986, 0.9, 0.999);
        let interval = parameter("interval", 54.0, 12.0, 240.0);
        let width = parameter("width", 0.022, 0.008, 0.07);
        let strength = parameter("strength", 0.9, 0.1, 1.4);
        return format!("const float RIPPLE_SPEED={speed:e}, RIPPLE_DAMPING={damping:e}, RIPPLE_INTERVAL={interval:e}, RIPPLE_WIDTH={width:e}, RIPPLE_STRENGTH={strength:e};\n{RIPPLE_UPDATE}");
    }
    if node.module_id == CAPILLARY_ID {
        let wick = parameter("wick", 0.21, 0.0, 0.24);
        let dry = parameter("dry", 0.0017, 0.0003, 0.009);
        let grain = parameter("grain", 0.72, 0.0, 1.0);
        let angle = parameter("angle", 22.0, -180.0, 180.0).to_radians();
        let ring = parameter("ring", 1.1, 0.0, 2.0);
        let drops = parameter("drop_rate", 1.5, 0.0, 12.0);
        let vanish = u8::from(parameter("vanishing", 1.0, 0.0, 1.0) >= 0.5);
        let half_life = parameter("fadeout", 7.0, 0.5, 60.0);
        let capillary = parameter("capillary_branching", 0.55, 0.0, 1.0);
        return format!("const float PAPER_WICK={wick:e}, PAPER_DRY={dry:e}, PAPER_GRAIN={grain:e};\nconst float PAPER_ANGLE={angle:e}, PAPER_RING={ring:e};\nconst float PAPER_DROPS={drops:e}, PAPER_HALF_LIFE={half_life:e}, PAPER_CAPILLARY={capillary:e};\nconst int PAPER_VANISH={vanish};\n{CAPILLARY_UPDATE}");
    }
    if node.module_id == MAGNETIC_ID {
        let reach = parameter("reach", 7.0, 3.0, 14.0).round() as u32;
        let bias = parameter("bias", 0.0, -1.0, 1.0);
        let sweep = parameter("sweep", 0.65, 0.0, 1.0);
        return format!("const int MAGNETIC_REACH={reach};\nconst float MAGNETIC_BIAS={bias:e}, MAGNETIC_SWEEP={sweep:e};\n{MAGNETIC_UPDATE}");
    }
    if node.module_id == FROST_ID {
        let speed = parameter("speed", 0.8, 0.0, 1.6);
        let spacing = parameter("spacing", 0.048, 0.025, 0.11);
        let seeds = parameter("seeds", 3.0, 1.0, 6.0).round() as u32;
        return format!("const float FROST_SPEED={speed:e}, FROST_SPACING={spacing:e};\nconst int FROST_SEEDS={seeds};\n{FROST_UPDATE}");
    }
    if node.module_id == EROSION_ID {
        let rain = parameter("rain", 0.008, 0.0, 0.024);
        let evaporation = parameter("evaporation", 0.047, 0.01, 0.18);
        let erosion = parameter("erosion", 0.55, 0.0, 1.0);
        let deposition = parameter("deposition", 0.30, 0.03, 0.9);
        let seed = parameter("seed", 0.0, 0.0, 6.283185);
        return format!("const float EROSION_RAIN={rain:e}, EROSION_EVAPORATION={evaporation:e}, EROSION_STRENGTH={erosion:e}, EROSION_DEPOSITION={deposition:e}, EROSION_SEED={seed:e};\n{EROSION_UPDATE}");
    }
    let feed = parameter("feed", 0.0367, 0.01, 0.08);
    let kill = parameter("kill", 0.0649, 0.03, 0.075);
    let step = parameter("step", 1.0, 0.1, 1.0);
    let seed = parameter("seed", 0.0, 0.0, 65535.0).round() as u32;
    format!("const float RD_FEED={feed:e}, RD_KILL={kill:e}, RD_STEP={step:e};\nconst uint RD_SEED={seed}u;\n{UPDATE}")
}

pub(super) fn uses_emitter(module: &str) -> bool {
    matches!(module, TRAIL_ID | CHAMBER_ID)
}

fn emitter_demo(node: &Node) -> &'static str {
    if node.module_id == CHAMBER_ID { CHAMBER_DEMO } else { TRAIL_DEMO }
}

fn emitter_feedback(node: &Node) -> String {
    if node.module_id == CHAMBER_ID {
        let mirrors = number(node, "mirrors", 7.0, 1.0, 16.0).round();
        let twist = number(node, "twist", 1.15, -5.0, 5.0);
        let zoom = number(node, "zoom", 1.026, 0.94, 1.08);
        let retention = number(node, "retention", 0.962, 0.75, 0.995);
        let hue = number(node, "hue", 2.4, -12.0, 12.0);
        let gain = number(node, "gain", 0.38, 0.0, 1.0);
        return format!("const float CHAMBER_MIRRORS={mirrors:e}, CHAMBER_TWIST={twist:e}, CHAMBER_ZOOM={zoom:e};\nconst float CHAMBER_RETENTION={retention:e}, CHAMBER_HUE={hue:e}, CHAMBER_GAIN={gain:e};\n{CHAMBER_UPDATE}");
    }
    let retention = number(node, "retention", 0.965, 0.7, 0.995);
    let black = number(node, "black_level", 0.02, 0.0, 0.8);
    format!("const float TRAIL_RETENTION={retention:e}, TRAIL_BLACK={black:e};\n{TRAIL_UPDATE}")
}

pub(super) fn slime_isf_header() -> String {
    let metadata = serde_json::json!({
        "ISFVSN": "2.0",
        "DESCRIPTION": "Created using Screenshaver Maker",
        "CATEGORIES": ["Generator"],
        "INPUTS": [],
        "PASSES": [
            {"TARGET": "makerSlimeAgents", "WIDTH": "8", "HEIGHT": "8", "PERSISTENT": true},
            {"TARGET": "makerSlimeTrails", "WIDTH": "128", "HEIGHT": "128", "PERSISTENT": true},
            {}
        ]
    });
    format!("/*{metadata}*/\n")
}

pub(super) fn slime_isf_helpers(node: &Node) -> String {
    let speed = number(node, "speed", 0.012, 0.004, 0.025);
    let sensor = number(node, "sensor", 0.035, 0.012, 0.09);
    let turn = number(node, "turn", 0.48, 0.05, 1.1);
    let retention = number(node, "retention", 0.975, 0.9, 0.998);
    let diffusion = number(node, "diffusion", 0.16, 0.02, 0.45);
    let seed = number(node, "seed", 0.0, 0.0, 65535.0).round();
    let source = include_str!("../assets/maker/runtime/slime_trail/isf.glsl");
    format!(r#"
#define MAKER_ISF_SLIME_TRAIL
#ifdef GL_ES
precision highp float;
precision highp int;
#endif
const float makerSlimeSpeed = {speed:e};
const float makerSlimeSensor = {sensor:e};
const float makerSlimeTurn = {turn:e};
const float makerSlimeRetention = {retention:e};
const float makerSlimeDiffusion = {diffusion:e};
const float makerSlimeSeed = {seed:e};
{source}
"#)
}

pub(super) fn native_manifest(node: &Node, emitter: Option<&str>) -> serde_json::Value {
    if uses_emitter(&node.module_id) {
        let emitter = emitter.map_or_else(|| super::multipass_export::native_pass(emitter_demo(node)), str::to_owned);
        return serde_json::json!({
            "buffers": [
                {"source": emitter},
                {"source": native_feedback_pass(&emitter_feedback(node)),
                 "channels": [{"buffer": 0}, {"buffer": 1, "previous": true}, null, null]}
            ],
            "image": [{"buffer": 1}, null, null, null]
        });
    }
    if node.module_id == SLIME_ID {
        let (agents, trails) = slime_sources(node);
        return serde_json::json!({
            "buffers": [
                {"source": native_feedback_pass(&agents),
                 "channels": [{"buffer": 0, "previous": true}, {"buffer": 1, "previous": true}, null, null]},
                {"source": native_feedback_pass(&trails),
                 "channels": [{"buffer": 0}, {"buffer": 1, "previous": true}, null, null]}
            ],
            "image": [{"buffer": 1}, null, null, null]
        });
    }
    let source = native_feedback_pass(&source(node));
    serde_json::json!({
        "buffers": [{"source": source, "channels": [{"buffer": 0, "previous": true}, null, null, null]}],
        "image": [{"buffer": 0}, null, null, null]
    })
}

pub(super) fn shadertoy_archive(node: &Node, image: &str, emitter: Option<&str>) -> Result<Vec<u8>, String> {
    let precision = "precision highp float;\nprecision highp int;\n";
    if uses_emitter(&node.module_id) {
        return super::multipass_export::archive(vec![
            ("Buffer_A.glsl", format!("{precision}{}", emitter.unwrap_or_else(|| emitter_demo(node)))),
            ("Buffer_B.glsl", format!("{precision}{FEEDBACK_CLOCK}\n{}", emitter_feedback(node))),
            ("Image.glsl", format!("{precision}{image}")),
            ("README.txt", "Paste the three GLSL files into their corresponding tabs. Leave Common empty.\nBuffer A: leave all channels empty.\nBuffer B: iChannel0 = Buffer A; iChannel1 = Buffer B.\nImage: iChannel0 = Buffer B.\nUse nearest filtering and clamp wrapping. Leave other channels empty. Restart playback to clear history.\n".into()),
        ]);
    }
    if node.module_id == SLIME_ID {
        let (agents, trails) = slime_sources(node);
        return super::multipass_export::archive(vec![
            ("Buffer_A.glsl", format!("{precision}{FEEDBACK_CLOCK}\n{agents}")),
            ("Buffer_B.glsl", format!("{precision}{FEEDBACK_CLOCK}\n{trails}")),
            ("Image.glsl", format!("{precision}{image}")),
            ("README.txt", "Paste each file into its corresponding tab. Leave Common empty.\nBuffer A: iChannel0 = Buffer A; iChannel1 = Buffer B.\nBuffer B: iChannel0 = Buffer A; iChannel1 = Buffer B.\nImage: iChannel0 = Buffer B.\nUse nearest filtering and clamp wrapping. Leave other channels empty. Restart playback to reseed.\n".into()),
        ]);
    }
    super::multipass_export::archive(vec![
        ("Buffer_A.glsl", format!("{precision}{FEEDBACK_CLOCK}\n{}", source(node))),
        ("Image.glsl", format!("{precision}{image}")),
        ("README.txt", "Paste Buffer_A.glsl into Buffer A and Image.glsl into Image.\nSet iChannel0 in both tabs to Buffer A. Use nearest filtering and clamp wrapping. Leave the other channels empty. Restart playback to reseed.\n".into()),
    ])
}
