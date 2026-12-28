//! Stateful feedback simulations for Maker preview and export.
use crate::maker_graph::{Graph, Node};
use super::multipass_export::{FEEDBACK_CLOCK, native_feedback_pass};

pub(super) const MODULE_ID: &str = "screenshaver.fields.reaction_diffusion_field_2d";
pub(super) const TRAIL_ID: &str = "screenshaver.compositing.persistent_trail_accumulation_2d";
const CHAMBER_ID: &str = "screenshaver.compositing.optical_feedback_chamber_2d";
const CHAMBER_DEMO: &str = include_str!("../assets/maker/runtime/optical_feedback/demo.glsl");
const CHAMBER_UPDATE: &str = include_str!("../assets/maker/runtime/optical_feedback/update.glsl");
const RADV_ID: &str = "screenshaver.fields.nonlinear_reaction_advection_feedback_field_2d";
const RADV_KERNEL: &str = include_str!("../assets/maker/runtime/reaction_advection/kernel.glsl");
const RADV_UPDATE: &str = include_str!("../assets/maker/runtime/reaction_advection/update.glsl");
const VSF_ID: &str = "screenshaver.fields.vorticity_streamfunction_fluid_simulation_field_2d";
const VSF_GRID_KERNEL: &str = include_str!("../assets/maker/runtime/streamfunction_fluid/grid.glsl");
const VSF_TRANSPORT: &str = include_str!("../assets/maker/runtime/streamfunction_fluid/transport.glsl");
const VSF_RELAX: &str = include_str!("../assets/maker/runtime/streamfunction_fluid/relax.glsl");

fn vsf_grid(node: &Node) -> u32 {
    number(node, "grid", 128.0, 64.0, 256.0).round() as u32
}

fn vsf_sources(node: &Node) -> (String, String) {
    let p = |key, default, min, max| number(node, key, default, min, max);
    let grid = vsf_grid(node);
    let boundary = p("boundary",0.0,0.0,1.0).round() as u32;
    let seed = p("seed",17.0,0.0,65535.0).round() as u32;
    let speed = p("speed",1.0,0.0,2.0);
    let viscosity = p("viscosity",0.045,0.0,0.2);
    let turbulence = p("turbulence",0.75,0.0,2.0);
    let dissipation = p("dissipation",0.005,0.0,0.05);
    let buoyancy = p("buoyancy",0.3,-1.0,1.0);
    let diffusion = p("diffusion",0.012,0.0,0.2);
    let sharpness = p("sharpness",0.9,0.0,1.0);
    let renewal = p("renewal",0.8,0.0,1.5);
    let constants = format!("const int VSF_GRID={grid}, VSF_BOUNDARY={boundary};\nconst uint VSF_SEED={seed}u;\nconst float VSF_SPEED={speed:e}, VSF_VISCOSITY={viscosity:e}, VSF_TURBULENCE={turbulence:e}, VSF_DISSIPATION={dissipation:e}, VSF_BUOYANCY={buoyancy:e}, VSF_DIFFUSION={diffusion:e}, VSF_SHARPNESS={sharpness:e}, VSF_RENEWAL={renewal:e};\n");
    (format!("{constants}{VSF_GRID_KERNEL}\n{VSF_TRANSPORT}"),
     format!("{constants}{VSF_GRID_KERNEL}\n{VSF_RELAX}"))
}
const TRAIL_DEPOSITION: &str = include_str!("../assets/maker/runtime/persistent_trail/deposition.glsl");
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
pub(super) const VORTEX_ID: &str = "screenshaver.particles.interactive_vortex_particles_2d";
const VORTEX_UPDATE: &str = include_str!("../assets/maker/runtime/vortex_particles/update.glsl");
const VORTEX_RASTER: &str = include_str!("../assets/maker/runtime/vortex_particles/raster.glsl");

const COMPETITIVE_CA_ID: &str = "screenshaver.fields.competitive_cellular_automaton_field_2d";
const PHASE_SEPARATION_ID: &str = "screenshaver.fields.phase_separation_coarsening_field_2d";
const COMPETITIVE_CA_UPDATE: &str = include_str!("../assets/maker/runtime/competitive_automaton/update.glsl");
const PHASE_SEPARATION_UPDATE: &str = include_str!("../assets/maker/runtime/phase_separation/update.glsl");

fn is_batch1_simulation(id: &str) -> bool {
    matches!(id, COMPETITIVE_CA_ID | PHASE_SEPARATION_ID)
}

fn batch1_grid(node: &Node) -> u32 {
    number(node, "grid", 128.0, 32.0, 256.0).round() as u32
}

fn batch1_source(node: &Node) -> String {
    let p = |key, default, min, max| number(node, key, default, min, max);
    let int = |key, default, min, max| p(key, default, min, max).round() as u32;
    let grid = batch1_grid(node);
    let seed = int("seed", if node.module_id == COMPETITIVE_CA_ID {71.0} else {108.0}, 0.0, 65535.0);
    if node.module_id == COMPETITIVE_CA_ID {
        let species = int("species", 3.0, 2.0, 4.0);
        let birth = int("birth", 3.0, 1.0, 8.0);
        let lo = int("survive_min", 2.0, 0.0, 8.0);
        let hi = int("survive_max", 3.0, 0.0, 8.0);
        let boundary = int("boundary", 0.0, 0.0, 2.0);
        let initial = int("initial", 1.0, 0.0, 3.0);
        let density = p("density", 0.34, 0.0, 1.0);
        let competition = p("competition", 0.65, 0.0, 1.0);
        let mutation = p("mutation", 0.002, 0.0, 0.08);
        let immigration = p("immigration", 0.00035, 0.0, 0.01);
        let speed = p("speed", 0.5, 0.0, 1.0);
        format!("const int CA_GRID={grid}, CA_SPECIES={species}, CA_BIRTH={birth}, CA_SURVIVE_MIN={lo}, CA_SURVIVE_MAX={hi}, CA_BOUNDARY={boundary}, CA_INIT={initial};\nconst uint CA_SEED={seed}u;\nconst float CA_DENSITY={density:e}, CA_COMPETITION={competition:e}, CA_MUTATION={mutation:e}, CA_IMMIGRATION={immigration:e}, CA_SPEED={speed:e};\n{COMPETITIVE_CA_UPDATE}")
    } else {
        let bias = p("bias", 0.0, -0.6, 0.6);
        let noise = p("noise", 0.65, 0.0, 1.0);
        let mobility = p("mobility", 1.0, 0.0, 1.0);
        let separation = p("separation", 1.15, 0.1, 1.2);
        let interface = p("kappa", 0.34, 0.25, 1.0);
        let speed = p("speed", 1.0, 0.0, 1.0);
        let boundary = int("boundary", 0.0, 0.0, 1.0);
        format!("const int PS_GRID={grid}, PS_BOUNDARY={boundary};\nconst uint PS_SEED={seed}u;\nconst float PS_BIAS={bias:e}, PS_NOISE={noise:e}, PS_MOBILITY={mobility:e}, PS_SEPARATION={separation:e}, PS_INTERFACE={interface:e}, PS_SPEED={speed:e};\n{PHASE_SEPARATION_UPDATE}")
    }
}

const DG_2D_ID: &str = "screenshaver.geometry.differential_growth_curve_field_2d";
const DG_3D_ID: &str = "screenshaver.geometry.differential_growth_curve_field_3d";
const DG_UPDATE: &str = include_str!("../assets/maker/runtime/differential_growth/update.glsl");

fn is_differential_growth(id: &str) -> bool {
    matches!(id, DG_2D_ID | DG_3D_ID)
}

fn differential_growth_source(node: &Node) -> String {
    let p = |name, default, min, max| number(node, name, default, min, max);
    let spatial = node.module_id == DG_3D_ID;
    let shape = p("shape", 0.0, 0.0, 2.0).round() as u32;
    let seed = p("seed", 7.0, 0.0, 65535.0).round() as u32;
    let seed_radius = p("seed_radius", 0.155, 0.06, 0.28);
    let rate = p("rate", 0.47, 0.0, 1.0);
    let spacing = p("spacing", 0.052, 0.025, 0.10);
    let repel = p("repel", 0.85, 0.0, 2.0);
    let reach = p("reach", 0.066, 0.028, 0.14);
    let smooth = p("smooth", 0.10, 0.0, 0.6);
    let irregularity = p("irregularity", 0.60, 0.0, 1.0);
    let confinement = p("confinement", 0.36, 0.22, 0.42);
    let limit = p("limit", 160.0, 24.0, 192.0).round() as u32;
    let hold = p("hold", 180.0, 0.0, 900.0);
    format!("const bool DG_SPATIAL={spatial};\nconst int DG_SHAPE={shape}, DG_LIMIT={limit};\nconst uint DG_SEED={seed}u;\nconst float DG_SEED_RADIUS={seed_radius:e}, DG_RATE={rate:e}, DG_SPACING={spacing:e}, DG_REPEL={repel:e}, DG_REACH={reach:e}, DG_SMOOTH={smooth:e}, DG_IRREGULARITY={irregularity:e}, DG_CONFINEMENT={confinement:e}, DG_HOLD={hold:e};\n{DG_UPDATE}")
}

fn vortex_constants(node: &Node) -> String {
    let count = number(node, "count", 256.0, 32.0, 600.0).round() as u32;
    let preset = number(node, "preset", 0.0, 0.0, 2.0).round() as u32;
    let seed = number(node, "seed", 0.0, 0.0, 65535.0).round();
    let speed = number(node, "speed", 1.0, 0.0, 2.0);
    let attraction = number(node, "attraction", 1.0, 0.0, 3.0);
    let repulsion = number(node, "repulsion", 0.085, 0.0, 0.4);
    let spin = number(node, "spin", 0.85, -3.0, 3.0);
    let damping = number(node, "damping", 0.20, 0.0, 1.0);
    let size = number(node, "size", 0.022, 0.018, 0.06);
    format!("const int VORTEX_COUNT={count}, VORTEX_PRESET={preset};\nconst float VORTEX_SEED={seed:e}, VORTEX_SPEED={speed:e}, VORTEX_ATTRACTION={attraction:e}, VORTEX_REPULSION={repulsion:e}, VORTEX_SPIN={spin:e}, VORTEX_DAMPING={damping:e}, VORTEX_SIZE={size:e};\n")
}

fn vortex_sources(node: &Node, shape: bool) -> (String, String) {
    let constants = vortex_constants(node);
    let reader = "vec4 vortexRead(vec2 cell) { return texelFetch(iChannel0, ivec2(cell), 0); }";
    let stamp = if shape {
        "#define MAKER_VORTEX_STAMP\nvec3 vortexStamp(vec2 uv) { return texture(iChannel1, uv * 128.0 / vec2(textureSize(iChannel1, 0))).rgb; }"
    } else { "" };

    (
        format!("{constants}{reader}\n{VORTEX_UPDATE}\nvoid mainImage(out vec4 color, in vec2 pixel) {{ color = vortexUpdate(pixel, float(iFrame), 0.025 * VORTEX_SPEED * makerFeedbackStep()); }}"),
        format!("{constants}{reader}\n{stamp}\n{VORTEX_RASTER}\nvoid mainImage(out vec4 color, in vec2 pixel) {{ color = vortexRaster(pixel); }}"),
    )
}

pub(super) fn vortex_isf_header(shape: bool) -> String {
    let mut passes = vec![serde_json::json!({"TARGET": "makerVortexState", "WIDTH": "32", "HEIGHT": "32", "PERSISTENT": true, "FLOAT": true})];
    if shape {
        passes.push(serde_json::json!({"TARGET": "makerVortexStamp", "WIDTH": "128", "HEIGHT": "128"}));
    }
    passes.extend([
        serde_json::json!({"TARGET": "makerVortexRaster", "WIDTH": "128", "HEIGHT": "128"}),
        serde_json::json!({}),
    ]);
    let metadata = serde_json::json!({
        "ISFVSN": "2.0",
        "DESCRIPTION": "Created using Screenshaver Maker",
        "CATEGORIES": ["Generator"],
        "INPUTS": [],
        "PASSES": passes
    });
    format!("/*{metadata}*/\n")
}

pub(super) fn vortex_isf_helpers(node: &Node, shape: bool) -> String {
    let constants = vortex_constants(node);
    let stamp = if shape {
        "#define MAKER_VORTEX_STAMP\nvec3 vortexStamp(vec2 uv) { return IMG_NORM_PIXEL(makerVortexStamp, uv).rgb; }"
    } else { "" };
    format!(r#"
#define MAKER_ISF_VORTEX
#ifdef GL_ES
precision highp float;
precision highp int;
#endif
{constants}
vec4 vortexRead(vec2 cell) {{ return IMG_NORM_PIXEL(makerVortexState, (cell + 0.5) / 32.0); }}
{VORTEX_UPDATE}
{stamp}
{VORTEX_RASTER}
"#)
}


pub(super) fn is_feedback_module(id: &str) -> bool {
    matches!(id, MODULE_ID | INK_ID | RIPPLE_ID | SLIME_ID | TRAIL_ID
        | EROSION_ID | FROST_ID | MAGNETIC_ID | CHAMBER_ID | CAPILLARY_ID | VORTEX_ID | DG_2D_ID | DG_3D_ID | COMPETITIVE_CA_ID | PHASE_SEPARATION_ID | RADV_ID | VSF_ID)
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

fn radv_parameters(node:&Node)->String {
    let p=|key,default,min,max|number(node,key,default,min,max);
    let flow=p("flow",1.0,0.0,5.0).round() as u32;
    let speed=p("flow_speed",0.7,-2.0,2.0);
    let rotation=p("rotation_speed",0.9,-2.0,2.0);
    let radial=p("radial",0.6,0.0,2.0);
    let diffusion=p("diffusion",0.20,0.0,0.24);
    let reaction=p("reaction",1.15,0.15,1.8);
    let recovery=p("recovery",0.052,0.015,0.12);
    let threshold=p("threshold",0.045,0.015,0.16);
    let perturbation=p("perturbation",0.36,0.0,1.0);
    let boundary=p("boundary",0.18,0.0,1.0);
    let seed=p("seed",27.0,0.0,65535.0).round();
    format!("const int RADV_FLOW={flow};\nconst float RADV_SPEED={speed:e}, RADV_ROTATION={rotation:e}, RADV_RADIAL={radial:e}, RADV_DIFFUSION={diffusion:e}, RADV_REACTION={reaction:e}, RADV_RECOVERY={recovery:e}, RADV_THRESHOLD={threshold:e}, RADV_PERTURBATION={perturbation:e}, RADV_BOUNDARY={boundary:e}, RADV_SEED={seed:e};\n")
}

fn trail_color(node:&Node,key:&str,fallback:[f32;3])->String {
    let values=node.parameters.get(key).and_then(|x|x.as_array());
    let channel=|i:usize|values.and_then(|a|a.get(i)).and_then(|x|x.as_f64())
      .map(|v|v as f32).filter(|v|v.is_finite()).unwrap_or(fallback[i]).clamp(0.0,1.0);
    format!("vec3({:e},{:e},{:e})",channel(0),channel(1),channel(2))
}

fn source(node: &Node) -> String {
    if node.module_id==RADV_ID {return format!("{}{RADV_KERNEL}\n{RADV_UPDATE}",radv_parameters(node));}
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
        return state_parameters(node) + CAPILLARY_UPDATE;
    }
    if node.module_id == MAGNETIC_ID {
        let reach = parameter("reach", 7.0, 3.0, 14.0).round() as u32;
        let bias = parameter("bias", 0.0, -1.0, 1.0);
        let sweep = parameter("sweep", 0.65, 0.0, 1.0);
        return format!("const int MAGNETIC_REACH={reach};\nconst float MAGNETIC_BIAS={bias:e}, MAGNETIC_SWEEP={sweep:e};\n{MAGNETIC_UPDATE}");
    }
    if node.module_id == FROST_ID {
        return state_parameters(node) + FROST_UPDATE;
    }
    if node.module_id == EROSION_ID {
        return state_parameters(node) + EROSION_UPDATE;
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

fn emitter_parameters(node: &Node) -> String {
    if node.module_id == CHAMBER_ID {
        let mirrors = number(node, "mirrors", 7.0, 1.0, 16.0).round();
        let twist = number(node, "twist", 1.15, -5.0, 5.0);
        let zoom = number(node, "zoom", 1.026, 0.94, 1.08);
        let retention = number(node, "retention", 0.962, 0.75, 0.995);
        let hue = number(node, "hue", 2.4, -12.0, 12.0);
        let gain = number(node, "gain", 0.38, 0.0, 1.0);
        return format!("const float CHAMBER_MIRRORS={mirrors:e}, CHAMBER_TWIST={twist:e}, CHAMBER_ZOOM={zoom:e};\nconst float CHAMBER_RETENTION={retention:e}, CHAMBER_HUE={hue:e}, CHAMBER_GAIN={gain:e};\n");
    }
    let retention = number(node, "retention", 0.965, 0.7, 0.995);
    let black = number(node, "black_level", 0.02, 0.0, 0.8);
    let mode=number(node,"mode",0.0,0.0,3.0).round() as u32;
    let mask=number(node,"mask_mode",0.0,0.0,1.0).round() as u32;
    let pigment_source=number(node,"pigment_mode",0.0,0.0,1.0).round() as u32;
    let strength=number(node,"strength",0.42,0.0,1.0);
    let fade=number(node,"fade_speed",1.0,0.0,4.0);
    let substrate=trail_color(node,"substrate",[0.92,0.89,0.82]);
    let pigment=trail_color(node,"pigment",[0.12,0.045,0.07]);
    format!("const float TRAIL_RETENTION={retention:e}, TRAIL_BLACK={black:e}, TRAIL_STRENGTH={strength:e}, TRAIL_FADE={fade:e};\nconst int TRAIL_MODE={mode}, TRAIL_MASK={mask}, TRAIL_PIGMENT_SOURCE={pigment_source};\nconst vec3 TRAIL_SUBSTRATE={substrate}, TRAIL_PIGMENT={pigment};\n{TRAIL_DEPOSITION}\n")
}

fn emitter_feedback(node: &Node) -> String {
    let source = if node.module_id == CHAMBER_ID { CHAMBER_UPDATE } else { TRAIL_UPDATE };
    format!("{}{source}", emitter_parameters(node))
}

pub(super) fn isf_color_header() -> String {
    let metadata = serde_json::json!({
        "ISFVSN": "2.0", "DESCRIPTION": "Created using Screenshaver Maker",
        "CATEGORIES": ["Generator"], "INPUTS": [],
        "PASSES": [
            {"TARGET": "makerIsfEmitter"},
            {"TARGET": "makerIsfHistory", "PERSISTENT": true},
            {}
        ]
    });
    format!("/*{metadata}*/\n")
}

pub(super) fn isf_color_helpers(node: &Node, connected: bool) -> String {
    let shared = include_str!("../assets/maker/runtime/isf/color_history.glsl");
    let effect = if node.module_id == CHAMBER_ID {
        include_str!("../assets/maker/runtime/isf/optical_feedback.glsl")
    } else {
        include_str!("../assets/maker/runtime/isf/persistent_trail.glsl")
    };
    let parameters = emitter_parameters(node);
    let mut source = format!("\n#define MAKER_ISF_COLOR_HISTORY\n{parameters}{shared}\n{effect}\n");
    if !connected {
        source.push_str(&emitter_demo(node).replace("mainImage", "maker_isf_emitter_demo")
            .replace("iResolution.xy", "RENDERSIZE").replace("iResolution.y", "RENDERSIZE.y")
            .replace("iTime", "TIME"));
    }
    source
}

pub(super) fn supports_isf_pair(id: &str) -> bool {
    matches!(id, MODULE_ID | INK_ID | RIPPLE_ID | MAGNETIC_ID | RADV_ID)
}

fn isf_pair_size(node: &Node) -> u32 {
    if node.module_id == MAGNETIC_ID { 192 } else { 256 }
}

pub(super) fn isf_pair_header(node: &Node) -> String {
    let size = isf_pair_size(node).to_string();
    let metadata = serde_json::json!({
        "ISFVSN": "2.0", "DESCRIPTION": "Created using Screenshaver Maker",
        "CATEGORIES": ["Generator"], "INPUTS": [],
        "PASSES": [
            {"TARGET": "makerIsfFeedback", "WIDTH": size, "HEIGHT": size, "PERSISTENT": true},
            {}
        ]
    });
    format!("/*{metadata}*/\n")
}

pub(super) fn isf_pair_helpers(node: &Node) -> String {
    let parameter = |key, default, min, max| number(node, key, default, min, max);
    let (min, span) = if node.module_id == RIPPLE_ID {
        (-2.0, 65535.0 / 16384.0)
    } else {
        (0.0, 1.0)
    };
    let (constants, simulation) = match node.module_id.as_str() {
        RADV_ID => (radv_parameters(node), concat!(include_str!("../assets/maker/runtime/reaction_advection/kernel.glsl"), "\n",include_str!("../assets/maker/runtime/isf/reaction_advection.glsl"))),
        INK_ID => {
            let speed = parameter("speed", 1.0, 0.0, 2.0);
            let swirl = parameter("swirl", 0.8, 0.0, 2.0);
            let retention = parameter("retention", 0.985, 0.9, 0.999);
            let width = parameter("width", 0.024, 0.012, 0.09);
            let phase = parameter("phase", 0.0, 0.0, 6.283185);
            (format!("const float INK_SPEED={speed:e}, INK_SWIRL={swirl:e}, INK_RETENTION={retention:e}, INK_WIDTH={width:e}, INK_PHASE={phase:e};"),
             include_str!("../assets/maker/runtime/isf/flow_advected_ink.glsl"))
        }
        RIPPLE_ID => {
            let speed = parameter("speed", 0.58, 0.12, 0.69);
            let damping = parameter("damping", 0.986, 0.9, 0.999);
            let interval = parameter("interval", 54.0, 12.0, 240.0);
            let width = parameter("width", 0.024, 0.008, 0.12);
            let strength = parameter("strength", 0.9, 0.1, 1.4);
            (format!("const float RIPPLE_SPEED={speed:e}, RIPPLE_DAMPING={damping:e}, RIPPLE_INTERVAL={interval:e}, RIPPLE_WIDTH={width:e}, RIPPLE_STRENGTH={strength:e};"),
             include_str!("../assets/maker/runtime/isf/damped_ripple.glsl"))
        }
        MAGNETIC_ID => {
            let reach = parameter("reach", 7.0, 3.0, 14.0).round();
            let bias = parameter("bias", 0.0, -1.0, 1.0);
            let sweep = parameter("sweep", 0.65, 0.0, 1.0);
            (format!("const float MAGNETIC_REACH={reach:e}, MAGNETIC_BIAS={bias:e}, MAGNETIC_SWEEP={sweep:e};"),
             include_str!("../assets/maker/runtime/isf/magnetic_domain.glsl"))
        }
        _ => {
            let feed = parameter("feed", 0.0367, 0.01, 0.08);
            let kill = parameter("kill", 0.0649, 0.03, 0.075);
            let step = parameter("step", 1.0, 0.1, 1.0);
            let seed = parameter("seed", 0.0, 0.0, 65535.0).round() as u32;
            let hi = (seed / 256) as f32;
            let lo = (seed % 256) as f32;
            (format!("const float RD_FEED={feed:e}, RD_KILL={kill:e}, RD_STEP={step:e}, RD_SEED_HI={hi:e}, RD_SEED_LO={lo:e};"),
             include_str!("../assets/maker/runtime/isf/reaction_diffusion.glsl"))
        }
    };
    let size = isf_pair_size(node);
    let pair = include_str!("../assets/maker/runtime/isf/feedback_pair.glsl");
    format!(r#"
#ifdef GL_ES
precision highp float;
precision highp int;
#endif
#define MAKER_ISF_FEEDBACK_PAIR
#define iChannel0 makerIsfFeedback
const float maker_isf_feedback_size = {size}.0;
const float maker_isf_feedback_min = {min:e};
const float maker_isf_feedback_span = {span:e};
{constants}
{pair}
{simulation}
"#)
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

// Native-only conservative raster culling. The feedback force law, state
// source and clock are unchanged; Shadertoy and ISF use the original raster.
const VORTEX_TILES: &str = include_str!("../assets/maker/runtime/vortex_particles/batch4/tiles.glsl");
fn vortex_indexed_raster(raster: &str) -> Option<String> {
    let anchor = "    for (int member = 0; member < VORTEX_COUNT; ++member) {";
    if raster.matches(anchor).count() != 1 { return None; }
    let start = raster.find(anchor)?;
    let end = start + raster[start..].find("\n#ifdef MAKER_VORTEX_STAMP\n    return")?;
    let original = &raster[start..end];
    let body = original.strip_prefix(anchor)?.strip_suffix("\n    }")?;
    // Ascending bank, lane and bit order preserves all nonzero contributions,
    // including ties, and the original accumulation order.
    let indexed = format!(r#"
    int groups = (VORTEX_COUNT + 63) / 64;
    if (all(equal(textureSize(iChannel2,0),ivec2(16*groups,16)))) {{
        ivec2 tile = ivec2(pixel) / 8;
        for (int bank=0; bank<groups; ++bank) {{
            uvec4 flags = uvec4(texelFetch(iChannel2,ivec2(tile.x*groups+bank,tile.y),0));
            for (int lane=0; lane<4; ++lane) {{
                uint bits=flags[lane];
                for (int advance=0; advance<16 && bits!=0u; ++advance) {{
                    int bit=0;
                    uint low=bits & (0u-bits);
                    if(low>=256u){{bit+=8;low>>=8u;}}
                    if(low>=16u){{bit+=4;low>>=4u;}}
                    if(low>=4u){{bit+=2;low>>=2u;}}
                    if(low>=2u)bit+=1;
                    bits &= bits-1u;
                    int member=bank*64+lane*16+bit;
                    if(member>=VORTEX_COUNT)continue;
                    {body}
                }}
            }}
        }}
    }} else {{
        {original}
    }}
"#);
    Some(format!("uniform sampler2D iChannel2;\n{}{}{}", &raster[..start],indexed,&raster[end..]))
}
fn vortex_native_manifest(node: &Node, emitter: Option<&str>, index: bool) -> serde_json::Value {
    let (update, mut raster) = vortex_sources(node, emitter.is_some());
    let mut buffers = vec![serde_json::json!({
        "source": native_feedback_pass(&update), "size": [32, 32],
        "channels": [{"buffer": 0, "previous": true}, null, null, null]
    })];
    if let Some(stamp) = emitter {
        buffers.push(serde_json::json!({"source": stamp, "size": [128, 128]}));
    }
    let stamp_channel = emitter.map(|_| serde_json::json!({"buffer": 1}));
    let count = number(node,"count",256.0,32.0,600.0).round() as u32;
    let index_channel = if index && count >= 128 {
        vortex_indexed_raster(&raster).map(|optimized| {
            let slot = buffers.len();
            let groups = count.div_ceil(64);
            buffers.push(serde_json::json!({
                "source": super::multipass_export::native_pass(&format!("{}\n{VORTEX_TILES}",vortex_constants(node))),
                "size": [16*groups,16],
                "channels": [{"buffer":0},null,null,null]
            }));
            raster = optimized;
            serde_json::json!({"buffer":slot})
        })
    } else {None};
    let raster_index = buffers.len();
    buffers.push(serde_json::json!({
        "source": super::multipass_export::native_pass(&raster), "size": [128, 128],
        "channels": [{"buffer": 0}, stamp_channel, index_channel, null]
    }));
    serde_json::json!({"buffers": buffers, "image": [{"buffer": raster_index}, null, null, null]})
}

pub(super) fn native_manifest(node: &Node, emitter: Option<&str>) -> serde_json::Value {
    if node.module_id == VSF_ID {
        let grid = vsf_grid(node);
        let (transport, relax) = vsf_sources(node);
        return serde_json::json!({
            "buffers": [
                {"source": native_feedback_pass(&transport), "size": [grid, grid],
                 "channels": [{"buffer": 1, "previous": true}, null, null, null]},
                {"source": native_feedback_pass(&relax), "size": [grid, grid],
                 "channels": [{"buffer": 0, "previous": false}, null, null, null]}
            ],
            "image": [{"buffer": 1}, null, null, null]
        });
    }
    if node.module_id==RADV_ID {
        return serde_json::json!({"buffers":[{"source":native_feedback_pass(&source(node)),"size":[256,256],
            "channels":[{"buffer":0,"previous":true},null,null,null]}],"image":[{"buffer":0},null,null,null]});
    }
    if is_batch1_simulation(&node.module_id) {
        let grid = batch1_grid(node);
        return serde_json::json!({
            "buffers": [{"source": native_feedback_pass(&batch1_source(node)),
                         "size": [grid, grid],
                         "channels": [{"buffer": 0, "previous": true}, null, null, null]}],
            "image": [{"buffer": 0}, null, null, null]
        });
    }

    if is_differential_growth(&node.module_id) {
        return serde_json::json!({
            "buffers": [{"source": native_feedback_pass(&differential_growth_source(node)),
                         "size": [16, 13],
                         "channels": [{"buffer": 0, "previous": true}, null, null, null]}],
            "image": [{"buffer": 0}, null, null, null]
        });
    }
    if node.module_id == VORTEX_ID {
        return vortex_native_manifest(node, emitter, true);
    }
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
    if node.module_id == VSF_ID {
        let grid = vsf_grid(node);
        let (transport, relax) = vsf_sources(node);
        return super::multipass_export::archive(vec![
            ("Buffer_A.glsl", format!("{precision}{FEEDBACK_CLOCK}\n{transport}")),
            ("Buffer_B.glsl", format!("{precision}{FEEDBACK_CLOCK}\n{relax}")),
            ("Image.glsl", format!("{precision}{image}")),
            ("README.txt", format!("Paste the corresponding files in Buffer A, Buffer B and Image. Leave Common empty.\nBuffer A: iChannel0 = Buffer B (previous frame).\nBuffer B: iChannel0 = Buffer A (current frame).\nImage: iChannel0 = Buffer B.\nUse nearest filtering, clamp wrapping and full-precision floating-point buffers. The lower-left {grid} by {grid} region stores the state. Render at least {grid} by {grid} pixels for the selected grid. Restart playback to reseed.\n")),
        ]);
    }
    if node.module_id==RADV_ID {
        return super::multipass_export::archive(vec![
            ("Buffer_A.glsl",format!("{precision}{FEEDBACK_CLOCK}\n{}",source(node))),
            ("Image.glsl",format!("{precision}{image}")),
            ("README.txt","Paste Buffer_A.glsl into Buffer A and Image.glsl into Image. Set iChannel0 in both tabs to Buffer A. Use nearest filtering and clamp wrapping, and floating-point state. Render at 256 by 256 pixels or larger; the lower-left region stores the state. Restart playback to reset the seed.\n".into()),
        ]);
    }
    if is_batch1_simulation(&node.module_id) {
        let grid = batch1_grid(node);
        return super::multipass_export::archive(vec![
            ("Buffer_A.glsl", format!("{precision}{FEEDBACK_CLOCK}\n{}", batch1_source(node))),
            ("Image.glsl", format!("{precision}{image}")),
            ("README.txt", format!("Paste Buffer_A.glsl into Buffer A and Image.glsl into Image. Set iChannel0 of both tabs to Buffer A. Leave Common empty. Use full-precision floating-point feedback and nearest filtering. Render at least {grid} by {grid} pixels for the selected simulation grid; the lower-left grid-sized rectangle of Buffer A stores the state. Restart playback to reseed. The simulation advances one bounded step per frame, with a fractional generation clock for the cellular automaton.\n")),
        ]);
    }

    if is_differential_growth(&node.module_id) {
        return super::multipass_export::archive(vec![
            ("Buffer_A.glsl", format!("{precision}{FEEDBACK_CLOCK}\n{}", differential_growth_source(node))),
            ("Image.glsl", format!("{precision}{image}")),
            ("README.txt", "Paste Buffer_A.glsl into Buffer A and Image.glsl into Image. Set iChannel0 of both tabs to Buffer A. Leave Common empty. Use full-precision floating-point state, nearest filtering and clamp wrapping. Render at 16 by 13 pixels or larger. Restart playback to reseed. The curve grows one vertex at a time; the frame rate determines real-time growth speed.\n".into()),
        ]);
    }
    if node.module_id == VORTEX_ID {
        let (update, raster) = vortex_sources(node, emitter.is_some());
        let mut files = vec![("Buffer_A.glsl", format!("{precision}{FEEDBACK_CLOCK}\n{update}"))];
        let wiring = if let Some(stamp) = emitter {
            files.push(("Buffer_B.glsl", format!("{precision}{stamp}")));
            files.push(("Buffer_C.glsl", format!("{precision}{raster}")));
            "Buffer B: leave channels empty.\nBuffer C: iChannel0 = Buffer A; iChannel1 = Buffer B (linear filtering).\nImage: iChannel0 = Buffer C."
        } else {
            files.push(("Buffer_B.glsl", format!("{precision}{raster}")));
            "Buffer B: iChannel0 = Buffer A.\nImage: iChannel0 = Buffer B."
        };
        files.push(("Image.glsl", format!("{precision}{image}")));
        files.push(("README.txt", format!("Paste each GLSL file into its corresponding tab. Leave Common empty.\nBuffer A: iChannel0 = Buffer A (feedback).\n{wiring}\nUse nearest filtering unless specified and clamp wrapping. Leave other channels empty. Render at 128 by 128 pixels or larger. Restart playback to reseed.\n")));
        return super::multipass_export::archive(files);
    }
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

fn state_parameters(node: &Node) -> String {
    let parameter = |key, default, min, max| number(node, key, default, min, max);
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
        return format!("const float PAPER_WICK={wick:e}, PAPER_DRY={dry:e}, PAPER_GRAIN={grain:e};\nconst float PAPER_ANGLE={angle:e}, PAPER_RING={ring:e};\nconst float PAPER_DROPS={drops:e}, PAPER_HALF_LIFE={half_life:e}, PAPER_CAPILLARY={capillary:e};\nconst int PAPER_VANISH={vanish};\n");
    }
    if node.module_id == FROST_ID {
        let speed = parameter("speed", 0.8, 0.0, 1.6);
        let spacing = parameter("spacing", 0.048, 0.025, 0.11);
        let seeds = parameter("seeds", 3.0, 1.0, 6.0).round() as u32;
        return format!("const float FROST_SPEED={speed:e}, FROST_SPACING={spacing:e};\nconst int FROST_SEEDS={seeds};\n");
    }
    if node.module_id == EROSION_ID {
        let rain = parameter("rain", 0.008, 0.0, 0.024);
        let evaporation = parameter("evaporation", 0.047, 0.01, 0.18);
        let erosion = parameter("erosion", 0.55, 0.0, 1.0);
        let deposition = parameter("deposition", 0.30, 0.03, 0.9);
        let seed = parameter("seed", 0.0, 0.0, 6.283185);
        return format!("const float EROSION_RAIN={rain:e}, EROSION_EVAPORATION={evaporation:e}, EROSION_STRENGTH={erosion:e}, EROSION_DEPOSITION={deposition:e}, EROSION_SEED={seed:e};\n");
    }
    unreachable!("parameters requested for an unrelated feedback module")
}

pub(super) fn supports_isf_state(id: &str) -> bool {
    matches!(id, FROST_ID | EROSION_ID | CAPILLARY_ID)
}

pub(super) fn isf_state_header() -> String {
    let metadata = serde_json::json!({
        "ISFVSN": "2.0", "DESCRIPTION": "Created using Screenshaver Maker",
        "CATEGORIES": ["Generator"], "INPUTS": [],
        "PASSES": [
            {"TARGET": "makerIsfState", "WIDTH": "384", "HEIGHT": "192", "PERSISTENT": true},
            {}
        ]
    });
    format!("/*{metadata}*/\n")
}

pub(super) fn isf_state_helpers(node: &Node) -> String {
    let (range, update) = match node.module_id.as_str() {
        FROST_ID => ("vec4(1.0)", include_str!("../assets/maker/runtime/isf/crystal_frost.glsl")),
        EROSION_ID => ("vec4(1.0, 0.25, 1.0, 1.0)", include_str!("../assets/maker/runtime/isf/erosion_sediment.glsl")),
        CAPILLARY_ID => ("vec4(1.0, 4.0, 8.0, 1023.0)", include_str!("../assets/maker/runtime/isf/capillary_ink.glsl")),
        _ => unreachable!("ISF state requested for an unrelated feedback module"),
    };
    let state = include_str!("../assets/maker/runtime/isf/feedback_state.glsl");
    let step = include_str!("../assets/maker/runtime/isf/feedback_state_update.glsl");
    let parameters = state_parameters(node);
    format!("const vec4 maker_isf_state_range = {range};\n{parameters}{state}{update}{step}")
}

#[cfg(test)]
mod particle_batch4_tests {
    use super::*;
    use serde_json::json;
    use crate::compile_shader::multipass as mp;
    fn node(count:u32,size:f32,preset:u32,speed:f32)->Node {
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();let id=graph.add(VORTEX_ID,[0.0,0.0]).unwrap();let mut node=graph.node(id).unwrap().clone();
        for (k,v) in [("count",json!(count)),("size",json!(size)),("preset",json!(preset)),("speed",json!(speed))] {
            node.parameters.insert(k.into(),v);
        }
        node
    }
    const STAMP:&str="#version 330 core\nout vec4 color; uniform float iTime; void main(){vec2 p=gl_FragCoord.xy/128.; color=vec4(p,0.5+0.5*sin(iTime),1.);}";
    const IMAGE:&str="#version 330 core\nuniform sampler2D iChannel0; uniform vec3 iResolution; out vec4 color; void main(){color=texture(iChannel0,gl_FragCoord.xy/iResolution.xy);}";
    fn source(m:&serde_json::Value)->String{format!("{}{}\n{}",mp::MARKER,m,IMAGE)}
    #[test]
    fn particle_batch4_vortex_native_layout_preserves_feedback_and_portable_sources() {
        let small=node(32,0.022,0,1.0);
        assert_eq!(vortex_native_manifest(&small,None,false),native_manifest(&small,None));
        for stamp in [None,Some(STAMP)]{
            let n=node(600,0.06,2,2.0);
            let old=vortex_native_manifest(&n,stamp,false);
            let new=native_manifest(&n,stamp);
            let count=old["buffers"].as_array().unwrap().len();
            assert_eq!(new["buffers"].as_array().unwrap().len(),count+1);
            assert_eq!(old["buffers"][0],new["buffers"][0]);
            assert_eq!(new["buffers"][count-1]["size"],json!([160,16]));
            assert_eq!(new["buffers"][count]["channels"][2],json!({"buffer":count-1}));
            assert_eq!(new["image"][0],json!({"buffer":count}));
            mp::validate_manifest_header(&source(&new)).unwrap();
            for pass in new["buffers"].as_array().unwrap(){
                let (_,errors)=crate::preprocess_shader::analyze_native_shader(pass["source"].as_str().unwrap());
                assert!(errors.is_empty(),"{errors:?}");
            }
            let(_,raster)=vortex_sources(&n,stamp.is_some());
            assert!(!raster.contains("iChannel2"));
            assert!(!vortex_isf_helpers(&n,stamp.is_some()).contains("iChannel2"));
        }
        let mut graph=Graph::blank();
        let id=graph.add(VORTEX_ID,[0.0,0.0]).unwrap();
        graph.node_mut(id).unwrap().parameters.insert("count".into(),json!(600));
        graph.connect(id,0,graph.nodes[0].id,0).unwrap();
        use super::super::{ExportFormat,fragment_source_for_file_export,export_file};
        let native=fragment_source_for_file_export(&graph,"",ExportFormat::Native).unwrap();
        mp::validate_manifest_header(&native).unwrap();
        let (_,errors)=crate::preprocess_shader::analyze_native_shader(&native);
        assert!(errors.is_empty(),"{errors:?}");
        assert!(native.contains("VORTEX_COUNT + 63"));
        assert!(export_file(&graph,"",ExportFormat::Shadertoy).is_ok());
        let isf=fragment_source_for_file_export(&graph,"",ExportFormat::Isf).unwrap();
        assert!(!isf.contains("VORTEX_COUNT + 63"));
        assert!(fragment_source_for_file_export(&graph,"",ExportFormat::Sandbox).is_err());
    }
    #[test]
    #[ignore="requires offscreen or desktop OpenGL 3.3"]
    fn particle_batch4_vortex_raster_pixels_and_timing() {
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let window=video.window("Maker vortex raster test",128,128).hidden().opengl().build().unwrap();
        let _ctx=window.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let vertex="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
        unsafe{
            let(mut vao,mut fbo,mut tex)=(0,0,0);
            gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);
            gl::Disable(gl::BLEND);gl::Disable(gl::SCISSOR_TEST);gl::Disable(gl::DEPTH_TEST);gl::Disable(gl::DITHER);
            gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,tex);
            gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA32F as i32,128,128,0,gl::RGBA,gl::FLOAT,std::ptr::null());
            gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
            assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
            gl::Viewport(0,0,128,128);gl::BindTexture(gl::TEXTURE_2D,0);
            let frame=|program:u32,rt:&mut mp::Runtime,t:f32|{
                gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);gl::Viewport(0,0,128,128);
                gl::Finish();let start=std::time::Instant::now();
                rt.draw(program,(128,128),t).unwrap();gl::Finish();
                let ms=start.elapsed().as_secs_f64()*1000.;
                let mut pixels=vec![0f32;128*128*4];
                gl::ReadPixels(0,0,128,128,gl::RGBA,gl::FLOAT,pixels.as_mut_ptr().cast());
                assert_eq!(gl::GetError(),gl::NO_ERROR);
                (ms,pixels)
            };
            for (count,size,preset,speed,stamp) in [(128,0.022,0,1.0,None),(256,0.022,1,1.0,None),(600,0.06,2,2.0,None),(128,0.06,1,0.0,Some(STAMP)),(600,0.018,0,0.25,Some(STAMP))]{
                let n=node(count,size,preset,speed);
                let(a,mut ra)=mp::build(vertex,&source(&vortex_native_manifest(&n,stamp,false))).unwrap();
                let(b,mut rb)=mp::build(vertex,&source(&vortex_native_manifest(&n,stamp,true))).unwrap();
                let (mut ma,mut mb)=(Vec::new(),Vec::new());let(mut drift,mut diff)=(0.0f32,0usize);
                for i in 0..30{
                    let t=if i<26{i as f32/60.0}else{[1.0,2.0,0.0,0.015][i-26]};
                    let(ta,pa)=frame(a,ra.as_mut().unwrap(),t);let(tb,pb)=frame(b,rb.as_mut().unwrap(),t);
                    let d=pa.iter().zip(&pb).map(|(x,y)|(x-y).abs()).fold(0.0,f32::max);
                    let n=pa.iter().zip(&pb).filter(|(x,y)|x.to_bits()!=y.to_bits()).count();
                    assert!(pa.iter().chain(pb.iter()).all(|v|v.is_finite()));
                    assert!(d<=0.00001,"vortex {count} {size} stamp={} time {t}: {n} {d}",stamp.is_some());
                    drift=drift.max(d);diff=diff.max(n);
                    if i>=3&&i<26{ma.push(ta);mb.push(tb);}
                }
                ma.sort_by(f64::total_cmp);mb.sort_by(f64::total_cmp);
                eprintln!("BATCH4 vortex count={count} size={size} preset={preset} speed={speed} stamp={}: old={:.3}ms new={:.3}ms max_diff={diff} max_drift={drift}",stamp.is_some(),ma[ma.len()/2],mb[mb.len()/2]);
                gl::DeleteProgram(a);gl::DeleteProgram(b);
            }
            gl::DeleteTextures(1,&tex);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
        }
    }
}
