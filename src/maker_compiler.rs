//! Graph-to-GLSL compiler. Module code comes from validated JSON definitions.
use crate::manage_localization::{format_named_parameters, runtime_text_or_factory_english};
use crate::maker_graph::{Graph,NodeId};

// Typed resource contracts and CPU planning; no ports or passes are activated
// by this module until a native producer/consumer implementation is installed.
#[path = "maker_resources.rs"]
pub(crate) mod resources;
#[path = "maker_materials.rs"]
pub(crate) mod materials;
#[path = "maker_curves.rs"]
pub(crate) mod curves;
#[path="maker_curves3d.rs"]
pub(crate) mod curves3d;
#[path="maker_particles2d.rs"]
pub(crate) mod particles2d;
#[path="maker_geometry_cache.rs"]
pub(crate) mod geometry_cache;
#[path="maker_spatial_acceleration.rs"]
pub(crate) mod spatial_acceleration;
#[path="maker_preview_hotspots.rs"]
mod preview_hotspots;
#[path="maker_particle_bins.rs"]
mod particle_bins;
#[path="maker_particles3d.rs"]
pub(crate) mod particles3d;
#[path="maker_volumes.rs"]
pub(crate) mod volumes;
#[path="maker_meshes.rs"]
pub(crate) mod meshes;
#[path="maker_delaunay.rs"]
pub(crate) mod delaunay;

#[path = "maker_multipass_export.rs"]
mod multipass_export;
#[path = "maker_feedback_export.rs"]
mod feedback_export;
#[path = "maker_caustic_export.rs"]
mod caustic_export;
#[path = "maker_text_block.rs"]
pub(crate) mod text_block;

pub(crate) const LIVE_MURMURATION_ID: &str = "screenshaver.particles.live_murmuration_field_2d";
pub(crate) const LIVE_FISH_SCHOOL_ID: &str = "screenshaver.particles.live_fish_school_field_2d";

pub(crate) const LIVE_GRAVITY_ID: &str = "screenshaver.particles.live_gravitational_attraction_field_2d";

pub(crate) struct GravitySettings {
    pub(crate) center: [f32; 3],
    pub(crate) strength: f32,
    pub(crate) softening: f32,
    pub(crate) loop_seconds: f32,
}

impl GravitySettings {
    pub(crate) fn from_node(node: &crate::maker_graph::Node) -> Self {
        let number = |key, default: f32, minimum: f32, maximum: f32| {
            node.parameters.get(key).and_then(|value| value.as_f64())
                .map(|value| value as f32).filter(|value| value.is_finite())
                .unwrap_or(default).clamp(minimum, maximum)
        };
        Self {
            center: ["attractor_x", "attractor_y", "attractor_z"]
                .map(|axis| number(axis, 0.0, -0.8, 0.8)),
            strength: number("gravity", 1.0, 0.0, 2.0) * number("mass", 1.0, 0.0, 4.0),
            softening: number("softening", 0.16, 0.12, 0.6),
            loop_seconds: number("loop_seconds", 18.0, 4.0, 240.0),
        }
    }
}

pub(crate) fn is_feedback_module(id: &str) -> bool {
 feedback_export::is_feedback_module(id) || is_live_flock(id)
}

pub(crate) const CAUSTIC_ID: &str = "screenshaver.optics.refractive_ray_bundle_caustic_projector_3d";
pub(crate) const EDGE_FILTER_ID: &str = "screenshaver.compositing.anisotropic_edge_preserving_filter_2d";
pub(crate) const INSTANCE_LATTICE_ID: &str = "screenshaver.coordinates.neighbor_aware_animated_instance_lattice_field_3d";
pub(crate) const DEFOCUS_ID: &str = "screenshaver.optics.depth_aware_aperture_defocus";
pub(crate) const MULTI_SURFACE_ID: &str = "screenshaver.optics.multi_surface_material_integrator_3d";
// Audited dependency contract for the official multi-surface integrator.
// A first hit is determined before any shading/material or background work.
// Stay conservative for feedback and other multi-pass stages. An entirely
// unobserved spatial buffer chain may be removed, but only if no live resource
// remains after projection (stored captures still need their full output).
fn output_aware_base_scope(graph:&Graph, reachable:&HashSet<NodeId>)->bool {
 !resources::temporal_active(graph)
  && !volumes::active(graph) && !meshes::active(graph)
  && !graph.nodes.iter().any(|n|reachable.contains(&n.id) &&
      (n.unresolved() || is_multipass_module(&n.module_id)))
  && !graph.unresolved_connections.iter().any(|w|w["to"].as_u64().is_some_and(|id|reachable.contains(&id)))
}

fn output_aware_scope(graph:&Graph, reachable:&HashSet<NodeId>)->bool {
 output_aware_base_scope(graph,reachable) && !resources::active(graph)
}

fn first_hit_outputs(graph:&Graph,id:NodeId,reachable:&HashSet<NodeId>)->bool {
 let Some(node)=graph.node(id) else{return false};
 if node.module_id!=MULTI_SURFACE_ID || node.unresolved(){return false}
 let mut used=false;
 for c in graph.connections.iter().filter(|c|c.from==id && reachable.contains(&c.to)){
  if !node.definition().outputs.get(c.from_port).is_some_and(|p|
      matches!(p.id.as_str(),"first_distance"|"first_position"|"first_normal"|"hit")){return false}
  used=true;
 }
 used
}

pub(crate) fn multi_surface_first_hit(graph:&Graph,id:NodeId)->bool {
 let reachable=graph.output_reachable_ids();
 first_hit_outputs(graph,id,&reachable) && output_aware_scope(graph,&reachable)
}

pub(crate) fn multi_surface_dead_input(graph:&Graph,c:&crate::maker_graph::Connection)->bool {
 matches!(c.to_port,1..=4|7) && graph.node(c.to).is_some_and(|n|n.module_id==MULTI_SURFACE_ID)
}

pub(crate) fn local_light_extinction_only(graph:&Graph,id:NodeId)->bool{
 let reachable=graph.output_reachable_ids();
 spatial_acceleration::extinction_only(graph,id,&reachable)&&output_aware_scope(graph,&reachable)
}
fn output_dead_input(graph:&Graph,c:&crate::maker_graph::Connection)->bool{
 multi_surface_dead_input(graph,c)||spatial_acceleration::light_dead_input(graph,c)
}

/// Rendering-only projection. Leave the authored graph, revision, port layout
/// and serialized wires untouched. Shared ancestors remain output-reachable.
pub(crate) fn output_aware_graph(graph:&Graph)->std::borrow::Cow<'_,Graph>{
 use std::borrow::Cow;
 if !graph.connections.iter().any(|c|output_dead_input(graph,c)){return Cow::Borrowed(graph)}
 let mut projected=Cow::Borrowed(graph);
 loop {
  let reachable=projected.output_reachable_ids();
  let dead:HashSet<NodeId>=projected.connections.iter()
   .filter(|c|output_dead_input(&projected,c) && reachable.contains(&c.to))
   .map(|c|c.to).filter(|id|first_hit_outputs(&projected,*id,&reachable)||spatial_acceleration::extinction_only(&projected,*id,&reachable)).collect();
  if dead.is_empty() || !output_aware_base_scope(&projected,&reachable){break}
  let removed:HashSet<(NodeId,usize)>=projected.connections.iter()
    .filter(|c|dead.contains(&c.to)&&output_dead_input(&projected,c)).map(|c|(c.to,c.to_port)).collect();
  projected.to_mut().connections.retain(|c|!removed.contains(&(c.to,c.to_port)));
 }
 // Do not specialize any surviving stored capture or project away stateful
 // resources. In particular a shared buffer that is still used is retained.
 if matches!(projected,Cow::Owned(_)) && !output_aware_scope(&projected,&projected.output_reachable_ids()){
  return Cow::Borrowed(graph)
 }
 projected
}

// Keep the result/signature and the first-intersection math identical to the
// catalog helper. No later surfaces, material evaluations or background blend.
pub(crate) const MSI_FIRST_HIT_HELPER:&str=r#"
// Maker output-aware first-hit-only
struct maker_msi_Result {
    vec3 color;float first_distance;vec3 first_position;vec3 first_normal;
    float hit_count;vec3 transmittance;float hit;
};
float maker_msi_sdf(vec3 p){return MAKER_MSI_FIELD;}
vec3 maker_msi_normal(vec3 p,float e,vec3 fallback){
    vec3 x=vec3(e,0,0),y=vec3(0,e,0),z=vec3(0,0,e);
    vec3 g=vec3(maker_msi_sdf(p+x)-maker_msi_sdf(p-x),
                maker_msi_sdf(p+y)-maker_msi_sdf(p-y),
                maker_msi_sdf(p+z)-maker_msi_sdf(p-z));
    float len=length(g);return len>1e-8&&len<1e15?g/len:fallback;
}
maker_msi_Result maker_msi_eval(vec3 origin,vec3 ray,vec3 background,vec3 base,vec3 tint,
    float opacity,float transmission,float fresnel,float specular,float maxDistance,float epsilon,
    float stepScale,float maxSteps,float maxSurfaces,float exposure) {
    float len=length(ray);vec3 d=len>1e-8&&len<1e16?ray/len:vec3(0,0,1);
    float eps=clamp(epsilon,0.0001,0.025),extent=clamp(maxDistance,0.1,60.0);
    int steps=int(clamp(floor(maxSteps+0.5),16.0,160.0));
    float t=0.0,prevT=0.0,prevD=0.0;bool previous=false;
    for(int i=0;i<160;++i){
        if(i>=steps||t>extent)break;
        vec3 p=origin+d*t;float value=maker_msi_sdf(p);
        if(!(abs(value)<1e18))break;
        bool crossed=previous&&((value<0.0)!=(prevD<0.0));
        if(abs(value)<=eps||crossed){
            if(crossed){
                float lo=prevT,hi=t,signLo=prevD;
                for(int j=0;j<6;++j){
                    float mid=0.5*(lo+hi),v=maker_msi_sdf(origin+d*mid);
                    if(!(abs(v)<1e18))break;
                    if((v<0.0)==(signLo<0.0))lo=mid;else hi=mid;
                }
                t=0.5*(lo+hi);p=origin+d*t;
            }
            vec3 rawN=maker_msi_normal(p,eps,-d);
            return maker_msi_Result(vec3(0.0),t,p,rawN,1.0,vec3(1.0),1.0);
        }else{
            prevT=t;prevD=value;previous=true;
            t+=max(abs(value)*clamp(stepScale,0.15,0.95),0.5*eps);
        }
    }
    return maker_msi_Result(vec3(0.0),extent,origin+d*extent,vec3(0.0),0.0,vec3(1.0),0.0);
}
"#;

pub(crate) fn is_multipass_module(id: &str) -> bool {
    id == DEFOCUS_ID || id == CAUSTIC_ID || is_feedback_module(id)
}

pub(crate) fn is_live_flock(id: &str) -> bool {
    matches!(id, LIVE_MURMURATION_ID | LIVE_FISH_SCHOOL_ID | LIVE_GRAVITY_ID)
}

pub(crate) fn murmuration_sampler(id: NodeId) -> String {
    format!("maker_murmuration_mask_{id}")
}

use std::collections::{HashMap,HashSet};
/// Restrict untrusted module metadata to a single safe GLSL comment line.
fn attribution_text(value:&str)->String{
 let normalized=value.replace("*/", "* /");
 normalized.chars().map(|ch|if ch.is_control(){' '}else{ch}).collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat { Native, Shadertoy, Sandbox, Isf }
impl ExportFormat {
 pub const ALL: [Self;4] = [Self::Native, Self::Shadertoy, Self::Sandbox, Self::Isf];
 pub fn identifier(self)-> &'static str { match self { Self::Native=>"Native", Self::Shadertoy=>"Shadertoy", Self::Sandbox=>"GLSL Sandbox", Self::Isf=>"ISF" } }
 pub fn label(self) -> String {
 match self {
  Self::Native => runtime_text_or_factory_english("maker.compiler.export.native"),
  Self::Sandbox => runtime_text_or_factory_english("maker.compiler.export.sandbox"),
  Self::Isf => runtime_text_or_factory_english("maker.compiler.export.isf"),
  Self::Shadertoy => "Shadertoy".to_owned(),
 }
 }
 pub fn extension(self)-> &'static str { if self==Self::Isf {"fs"} else {"glsl"} }
}
pub(crate) const INTERNAL_REFLECTION: &str = "screenshaver.optics.internal_reflection_tracer_3d";

pub(crate) const GRAVITATIONAL_BENDING: &str = "screenshaver.optics.gravitational_ray_bending_3d";

pub(crate) const FRACTURED_DIELECTRIC: &str = "screenshaver.optics.fractured_dielectric_tracer_3d";

pub(crate) const LIT_VOLUMETRIC_FOG: &str = "screenshaver.volumetrics.lit_volumetric_fog_3d";

const DEFORMED_GRID: &str = "screenshaver.geometry.deformed_grid_surface_3d";
const HEIGHT_FIELD_INTERSECTION: &str = "screenshaver.geometry.height_field_ray_intersection_3d";

pub fn fragment_source(graph:&Graph)->Result<String,String>{
 let format = feedback_export::nodes(graph).next().map(|_| ExportFormat::Native);
 fragment_source_impl(graph, "", format, false, false)
}

/// Standalone native GLSL for Effects Manager, with the current project values.
pub fn fragment_source_with_curator(graph:&Graph, curator:&str)->Result<String,String>{
 fragment_source_for_export(graph, curator, ExportFormat::Native)
}

pub fn fragment_source_for_export(graph:&Graph, curator:&str, format:ExportFormat)->Result<String,String>{
 if is_shadertoy_bundle(graph, format) {
  return Err(runtime_text_or_factory_english("maker.feedback.export_zip"));
 }
 fragment_source_with_accepted_plan(graph, curator, format, false)
}

/// File exports alone include the self-contained Maker watermark.
pub fn fragment_source_for_file_export(graph:&Graph, curator:&str, format:ExportFormat)->Result<String,String>{
 if is_shadertoy_bundle(graph, format) {
  return Err(runtime_text_or_factory_english("maker.feedback.export_zip"));
 }
 fragment_source_with_accepted_plan(graph, curator, format, true)
}

// Production exports retain their existing format checks and metadata. Only
// the reviewed execution-plan strategies need a changed native source;
// production already snapshots numeric parameters in all dialects.
fn fragment_source_with_accepted_plan(graph:&Graph,curator:&str,format:ExportFormat,watermark:bool)->Result<String,String>{
 if format==ExportFormat::Native {
  if let Some(variant)=crate::maker::optimizer::export_plan(graph){
   let result=(||->Result<Option<String>,String>{
    let (mut source,record)=match variant.plan.strategy.as_str(){
     "equivalent_capture_sharing_v1"|"pointwise_capture_fusion_v1"=>{
      let source=fragment_source_impl(&variant.graph,curator,Some(format),watermark,false)?;
      (source,crate::deconstruct_shader::export_comment(&variant.graph)?)
     },
     "procedural_curve_cache_v1"|"curve_sampling_v1"=>{
      let projected=output_aware_graph(graph);
      let g=projected.as_ref();
      let ordinary=fragment_source_stage(g,curator,Some(format),watermark,false,None,None)?;
      let node=geometry_cache::spiro_producer(g).ok_or("Optimized curve no longer eligible")?;
      let source=if variant.plan.strategy=="procedural_curve_cache_v1"{
       geometry_cache::spiro_cache_source(node,&ordinary)
      }else{geometry_cache::spiro_sampling_source(node,&ordinary)}
       .ok_or("Optimized curve export could not be reproduced")?;
      (source,crate::deconstruct_shader::export_comment(g)?)
     },
     "optional_cache_analytic_v1"=>{
      let projected=output_aware_graph(graph);
      let source=fragment_source_stage(projected.as_ref(),curator,Some(format),watermark,false,None,None)?;
      (source,crate::deconstruct_shader::export_comment(projected.as_ref())?)
     },
     _=>return Ok(None),
    };
    let authored=crate::deconstruct_shader::export_comment(graph)?;
    if !source.contains(&record){return Err("Optimized export omitted its graph record".into())}
    source=source.replacen(&record,&authored,1);
    if crate::compile_shader::multipass::has_marker(&source){
     crate::compile_shader::multipass::validate_manifest_header(&source)?;
    }
    crate::maker::candidate_complexity_gate(&source)?;
    Ok(Some(source))
   })();
   match result{
    Ok(Some(source))=>return Ok(source),
    Ok(None)=>{},
    Err(reason)=>crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] Native export uses original: {reason}")),
   }
  }
 }
 fragment_source_impl(graph,curator,Some(format),watermark,false)
}

fn is_shadertoy_bundle(graph: &Graph, format: ExportFormat) -> bool {
 !resources::active(graph) && format == ExportFormat::Shadertoy && (multipass_export::flocks(graph).next().is_some()
  || feedback_export::nodes(graph).next().is_some() || defocus_nodes(graph).next().is_some()
  || caustic_export::nodes(graph).next().is_some())
}

pub(crate) fn export_extension(graph: &Graph, format: ExportFormat) -> &'static str {
 if is_shadertoy_bundle(graph, format) { "zip" } else { format.extension() }
}

pub(crate) fn export_file(graph: &Graph, curator: &str, format: ExportFormat) -> Result<Vec<u8>, String> {
 if resources::active(graph){return fragment_source_for_file_export(graph,curator,format).map(String::into_bytes);}
 if format == ExportFormat::Shadertoy && caustic_export::nodes(graph).next().is_some() {
  return caustic_export::shadertoy(graph,curator);
 }
 if format == ExportFormat::Shadertoy && defocus_nodes(graph).next().is_some() {
  let (scene,image)=defocus_sources(graph,curator,format,true)?;
  return multipass_export::archive(vec![
   ("Buffer_A.glsl",format!("precision highp float;\nprecision highp int;\nprecision highp sampler2D;\n{scene}")),
   ("Image.glsl",format!("precision highp float;\nprecision highp int;\nprecision highp sampler2D;\n{image}")),
   ("README.txt","Paste Buffer_A.glsl into Buffer A and Image.glsl into Image. Buffer A needs no channels and must match Image resolution. Set Image iChannel0 to Buffer A, full floating-point RGBA. Use nearest sampling; alpha stores positive ray distance, not opacity. Leave Common empty.\n".to_owned()),
  ]);
 }
 if is_shadertoy_bundle(graph, format) {
  let image = fragment_source_impl(graph, curator, Some(format), true, false)?;
  if let Some(node) = feedback_export::nodes(graph).next() {
   let emitter = feedback_emitter_source(graph, node, ExportFormat::Shadertoy)?;
   return feedback_export::shadertoy_archive(node, &image, emitter.as_deref());
  }
  let node = multipass_export::flocks(graph).next().expect("checked live flock");
  multipass_export::shadertoy_archive(node, &image, flock_stamp_source(graph, node.id, Some(ExportFormat::Shadertoy))?.as_deref())
 } else {
  fragment_source_for_file_export(graph, curator, format).map(String::into_bytes)
 }
}

// Match the preview's f32 uniform upload, including its zero fallback for
// parameters absent from older projects. Reject non-finite export literals.
// The stamp subgraph is rendered once and reused by every flock member.
pub(crate) fn flock_stamp_source(graph: &Graph, flock: NodeId, format: Option<ExportFormat>) -> Result<Option<String>, String> {
 let Some(connection) = graph.input_connection(flock, 1) else { return Ok(None) };
 let mut stamp = graph.clone();
 let output = stamp.nodes.iter().find(|node| node.definition().terminal).ok_or_else(||
    runtime_text_or_factory_english("maker.graph.missing_output"))?.id;
 stamp.connect(connection.from, connection.from_port, output, 0)?;
 if multipass_export::flocks(&stamp).next().is_some() || feedback_export::nodes(&stamp).next().is_some() {
  return Err(runtime_text_or_factory_english("maker.murmuration.shape_feedback"));
 }
 fragment_source_impl(&stamp, "", format, false, true).map(Some)
}

fn feedback_emitter_source(graph: &Graph, node: &crate::maker_graph::Node, format: ExportFormat) -> Result<Option<String>, String> {
 if node.module_id == feedback_export::VORTEX_ID {
  let source = flock_stamp_source(graph, node.id, Some(format))?;
  return Ok(if format == ExportFormat::Shadertoy {
   source.map(|source| source
    .replace("#define u_resolution (iResolution.xy)", "#define u_resolution (vec2(128.0))")
    .replace("in vec2 fragCoord){\n", "in vec2 fragCoord){\n  if (any(greaterThanEqual(fragCoord, vec2(128.0)))) { fragColor = vec4(0.0); return; }\n"))
  } else { source });
 }
 if !feedback_export::uses_emitter(&node.module_id) { return Ok(None); }
 let Some(connection) = graph.input_connection(node.id, 0) else { return Ok(None) };
 let mut emitter = graph.clone();
 let output = emitter.nodes.iter().find(|node| node.definition().terminal).ok_or_else(||
    runtime_text_or_factory_english("maker.graph.missing_output"))?.id;
 emitter.connect(connection.from, connection.from_port, output, 0)?;
 // The outer compilation already rejects multiple reachable stateful nodes.
 fragment_source_impl(&emitter, "", Some(format), false, false).map(Some)
}

const FIELD_SECTION_ID: &str = "screenshaver.fields.animated_spatial_field_section_contour_sampler_2d";
const AESTHETIC_SHADOW: &str = "screenshaver.lighting.generalized_sdf_soft_shadow_integrator_3d";
const AESTHETIC_RELIEF: &str = "screenshaver.materials.procedural_surface_relief_normal_3d";
pub(crate) const ENCAPSULATION_ID: &str = "screenshaver.optics.dielectric_encapsulation_tracer_3d";
const AESTHETIC_SPECTRAL: &str = "screenshaver.optics.spectral_dispersion_dielectric_tracer_3d";
const AESTHETIC_THICKNESS: &str = "screenshaver.optics.sdf_optical_thickness_sampler_3d";
fn aesthetic_callable_spec(module:&str)->Option<(&'static str,&'static str)> {
 match module {
  EDGE_FILTER_ID=>Some(("maker_aef_","MAKER_AEF_SOURCE")),
  INSTANCE_LATTICE_ID=>Some(("maker_ail_","MAKER_AIL_SOURCE")),
  FIELD_SECTION_ID=>Some(("maker_section_","MAKER_SECTION_FIELD")),
  AESTHETIC_SHADOW=>Some(("maker_ash_","MAKER_ASH_FIELD")),
  AESTHETIC_RELIEF=>Some(("maker_arel_","MAKER_AREL_FIELD")),
  ENCAPSULATION_ID=>Some(("maker_dec_","MAKER_DEC_FIELD")),
  AESTHETIC_SPECTRAL=>Some(("maker_asp_","MAKER_ASP_FIELD")),
  AESTHETIC_THICKNESS=>Some(("maker_ath_","MAKER_ATH_FIELD")),
  MULTI_SURFACE_ID=>Some(("maker_msi_","MAKER_MSI_FIELD")),
  _=>None,
 }
}
const LOCAL_VOLUME_ID: &str = "screenshaver.volumetrics.volumetric_local_light_integrator_3d";
const ADAPTIVE_CHROMATIC_ID: &str = "screenshaver.volumetrics.adaptive_chromatic_proximity_ray_integrator_3d";
const CHROMATIC_VOLUME_ID: &str = "screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d";
const ADAPTIVE_VOXEL_ID: &str = "screenshaver.geometry.adaptive_sdf_voxelization_field_3d";
const FIBER_OPTIC_ID: &str = "screenshaver.fields.fiber_optic_splay_2d";
const FIBER_TIP_PORT: usize = 3;

fn deferred_input(module: &str, port: usize) -> bool {
 (is_live_flock(module) && port == 1)
  || (module == feedback_export::VORTEX_ID && port == 1)
  || (module == FIBER_OPTIC_ID && port == FIBER_TIP_PORT)
  || (module == ADAPTIVE_VOXEL_ID && port == 0)
  || (module == ADAPTIVE_CHROMATIC_ID && port < 2)
  || (module == CHROMATIC_VOLUME_ID && port < 3)
  || (module == LOCAL_VOLUME_ID && port < 2)
  || (aesthetic_callable_spec(module).is_some() && (port==0 || (module==AESTHETIC_SPECTRAL && port==1)))
  || (module==ENCAPSULATION_ID && port<4)
  || (module==EDGE_FILTER_ID && port==1)
  || (module==CAUSTIC_ID && port==0)
  || (module==MULTI_SURFACE_ID && port<5)
  || (feedback_export::uses_emitter(module) && port == 0)
  || (module == DEFORMED_GRID && port == 0)
  || (module == text_block::ID && port > 0)
}

fn export_float(value:Option<&serde_json::Value>)->Result<String,String>{
 let number=value.and_then(|v|v.as_f64()).unwrap_or(0.0) as f32;
 if !number.is_finite(){return Err(runtime_text_or_factory_english("maker.compiler.validation.non_finite_maker_parameter_cannot_be_exported"))}
 Ok(format!("{:e}",number))
}

const POLYTOPE_120_CELL_ID: &str = "screenshaver.geometry.polytope_120_cell_3d";

pub(crate) fn sandbox_export_notice(graph: &Graph) -> Option<String> {
 let reachable = graph.output_reachable_ids();
 let names: std::collections::BTreeSet<_> = graph.nodes.iter()
  .filter(|node| reachable.contains(&node.id))
  .filter(|node| {
   let id = node.module_id.as_str();
   id == POLYTOPE_120_CELL_ID || feedback_export::is_feedback_module(id) || is_live_flock(id) || id == DEFOCUS_ID || id == CAUSTIC_ID
  })
  .map(|node| node.definition().name.as_str())
  .collect();
 if names.is_empty() { return None; }
 let modules = names.into_iter().collect::<Vec<_>>().join(", ");
 Some(format_named_parameters(
  &runtime_text_or_factory_english("maker.compiler.export.sandbox_unsupported_modules"),
  &[("modules", &modules)],
 ))
}

fn defocus_nodes(graph:&Graph)->impl Iterator<Item=&crate::maker_graph::Node> {
 let reachable=graph.nodes.iter().any(|n|n.module_id==DEFOCUS_ID).then(||graph.output_reachable_ids());
 graph.nodes.iter().filter(move |n|n.module_id==DEFOCUS_ID && reachable.as_ref().is_some_and(|ids|ids.contains(&n.id)))
}

/// The color/depth stage is intentionally limited to one terminal-adjacent
/// post-process. Never silently mix its private texture with a feedback graph.
pub(crate) fn validate_defocus_graph(graph:&Graph)->Result<(),String>{
 let mut nodes=defocus_nodes(graph);
 let Some(node)=nodes.next() else{return Ok(())};
 let direct=graph.nodes.iter().find(|n|n.definition().terminal)
  .and_then(|out|graph.input_connection(out.id,0))
  .is_some_and(|c|c.from==node.id && c.from_port==0);
 if !direct || nodes.next().is_some() {
  return Err(runtime_text_or_factory_english("maker.optics.depth_aware_aperture_defocus.layout"));
 }
 if feedback_export::nodes(graph).next().is_some() || multipass_export::flocks(graph).next().is_some(){
  return Err(runtime_text_or_factory_english("maker.optics.depth_aware_aperture_defocus.feedback_conflict"));
 }
 Ok(())
}

fn defocus_sources(graph:&Graph,curator:&str,format:ExportFormat,watermark:bool)->Result<(String,String),String>{
 graph.validate_renderable()?;
 validate_defocus_graph(graph)?;
 if !matches!(format,ExportFormat::Native|ExportFormat::Shadertoy){
  return Err(runtime_text_or_factory_english("maker.optics.depth_aware_aperture_defocus.export_format"));
 }
 let node=defocus_nodes(graph).next().ok_or_else(||runtime_text_or_factory_english("maker.optics.depth_aware_aperture_defocus.layout"))?;
 let scene=fragment_source_stage(graph,curator,Some(format),false,false,Some(node.id),None)?;
 // Use the original attribution and project reconstruction header on Image.
 // Do not carry the scene compiler's helpers or parameter uniforms into Image.
 let delimiter=if format==ExportFormat::Native{"\nout vec4 fragColor;\n"}else{"\n#define u_resolution (iResolution.xy)\n"};
 let header=scene.split_once(delimiter).ok_or_else(||runtime_text_or_factory_english("maker.optics.depth_aware_aperture_defocus.header"))?.0;
 let mut image=format!("{header}\n");
 if format==ExportFormat::Native{
  image.push_str("out vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime;\nuniform sampler2D iChannel0;\n");
 }
 image.push_str("#define u_resolution (iResolution.xy)\n#define u_time (iTime)\nconst vec2 u_viewport_origin=vec2(0.0);\n");
 for p in &node.definition().parameters{
  let literal=export_float(node.parameters.get(&p.id))?;
  image.push_str(&format!("const float u_n{}_{} = {literal};\n",node.id,p.id));
 }
 image.push_str(include_str!("../assets/maker/runtime/depth_aware_defocus/resolve.glsl"));
 let coord=if format==ExportFormat::Shadertoy{
  image.push_str("\nvoid mainImage(out vec4 fragColor, in vec2 fragCoord){\n");
  "fragCoord"
 }else{
  image.push_str("\nvoid main(){\n");"gl_FragCoord.xy"
 };
 image.push_str(&format!("  vec2 maker_uv=({coord}-u_viewport_origin-0.5*u_resolution)/max(u_resolution.y,1.0);\n"));
 let id=node.id;
 image.push_str(&format!("  fragColor=vec4(clamp(maker_dof_resolve(iChannel0,{coord}/max(u_resolution,vec2(1.0)),u_n{id}_focus,u_n{id}_aperture,u_n{id}_radius,u_n{id}_blades,u_n{id}_rotation,u_n{id}_aspect,u_n{id}_samples,u_n{id}_chromatic,u_n{id}_tolerance),0.0,1.0),1.0);\n"));
 if watermark {image.push_str(crate::maker_watermark::composite(format));}
 image.push_str("}\n");
 Ok((scene,image))
}

pub(crate) fn validate_caustic_graph(graph:&Graph)->Result<(),String>{caustic_export::validate(graph)}
pub(crate) fn caustic_grid_and_bands(node:&crate::maker_graph::Node)->(u64,u64){caustic_export::grid_and_bands(node)}
fn fragment_source_impl(graph:&Graph, curator:&str, format:Option<ExportFormat>, watermark:bool, stamp:bool)->Result<String,String>{
 let projected=output_aware_graph(graph);
 if let std::borrow::Cow::Owned(ref render_graph)=projected {
  // Validate every authored dependency before dropping any unused work.
  graph.validate_renderable()?;
  if resources::active(graph){
   // Retain the authored graph's export contract and validate its topology,
   // even when its render projection no longer requires a native buffer.
   if stamp||!matches!(format,None|Some(ExportFormat::Native)){return Err(runtime_text_or_factory_english("maker.resource.native_only"))}
   resources::validate_size(graph,1,1)?;
  }
  let mut source=fragment_source_render_impl(render_graph,curator,format,watermark,stamp)?;
  if format.is_some(){
   // Preserve the original graph reconstruction record, not the render projection.
   let render_record=crate::deconstruct_shader::export_comment(render_graph)?;
   let authored_record=crate::deconstruct_shader::export_comment(graph)?;
   source=source.replacen(&render_record,&authored_record,1);
  }
  return Ok(source)
 }
 fragment_source_render_impl(graph,curator,format,watermark,stamp)
}

fn fragment_source_render_impl(graph:&Graph, curator:&str, format:Option<ExportFormat>, watermark:bool, stamp:bool)->Result<String,String>{
 if resources::active(graph){
  if stamp||!matches!(format,None|Some(ExportFormat::Native)){return Err(runtime_text_or_factory_english("maker.resource.native_only"))}
  return resources::native_source(graph,curator,watermark);
 }
 if caustic_export::nodes(graph).next().is_some(){
  if stamp || !matches!(format,None|Some(ExportFormat::Native)){
   return Err(runtime_text_or_factory_english("maker.optics.refractive_caustics.export_format"));
  }
  return caustic_export::native(graph,curator,watermark);
 }
 if defocus_nodes(graph).next().is_some(){
  if stamp {return Err(runtime_text_or_factory_english("maker.optics.depth_aware_aperture_defocus.layout"));}
  let target=format.unwrap_or(ExportFormat::Native);
  let (scene,mut image)=defocus_sources(graph,curator,target,watermark)?;
  if target==ExportFormat::Native{
   let manifest=serde_json::json!({"buffers":[{"source":scene,"channels":[null,null,null,null]}],
     "image":[{"buffer":0,"previous":false},null,null,null]}).to_string();
   if manifest.len()>512*1024{return Err(runtime_text_or_factory_english("maker.optics.depth_aware_aperture_defocus.header"));}
   image.push_str("// Screenshaver-Multipass-v1: ");image.push_str(&manifest);image.push('\n');
  }
  return Ok(image);
 }
 // This opt-in execution optimization never changes authored graph eligibility.
 if !stamp && matches!(format,None|Some(ExportFormat::Native)){
  if let Some(node)=particles2d::cache_producer(graph){
   // Like existing spatial manifests, snapshot parameters in the native
   // image and its pass; Maker recompiles on a changed render identity.
   if let Ok(ordinary)=fragment_source_stage(graph,curator,Some(ExportFormat::Native),watermark,false,None,None){
    if let Some(source)=particles2d::cache_source(graph,node,&ordinary){return Ok(source)}
    if format==Some(ExportFormat::Native){return Ok(ordinary)}
   }
  }else if let Some(node)=particles3d::cache_producer(graph){
   if let Ok(ordinary)=fragment_source_stage(graph,curator,Some(ExportFormat::Native),watermark,false,None,None){
    if let Some(source)=particles3d::cache_source(graph,node,&ordinary){return Ok(source)}
    if format==Some(ExportFormat::Native){return Ok(ordinary)}
   }
  }else if let Some(node)=geometry_cache::cache_producer(graph){
   if let Ok(ordinary)=fragment_source_stage(graph,curator,Some(ExportFormat::Native),watermark,false,None,None){
    if let Some(source)=geometry_cache::cache_source(graph,node,&ordinary){return Ok(source)}
    if format==Some(ExportFormat::Native){return Ok(ordinary)}
   }
  }
 }
 fragment_source_stage(graph,curator,format,watermark,stamp,None,None)
}

fn fragment_source_stage(graph:&Graph, curator:&str, format:Option<ExportFormat>, watermark:bool, stamp:bool,capture_depth:Option<NodeId>,capture_caustic:Option<NodeId>)->Result<String,String>{
 fragment_source_stage_impl(graph,curator,format,watermark,stamp,capture_depth,capture_caustic,None,false)
}
/// Explicit snapshot-only alternative for the on-demand optimizer. Keep the
/// ordinary preview shader dialect and the same output-aware projection.
/// The coordinator verifies applicability and that ONLY the generated numeric
/// parameter declarations differ from the ordinary source before any GL work.
pub(crate) fn fragment_source_parameter_snapshot(graph:&Graph)->Result<String,String>{
 graph.validate_renderable()?;
 let projected=output_aware_graph(graph);
 fragment_source_stage_impl(&projected,"",None,false,false,None,None,None,true)
}

/// On-demand conventional curve variants. Never called by discovery or
/// ordinary preview compilation. The cache uses the existing native format;
/// the sampling alternative keeps the ordinary preview's uniform dialect.
pub(crate) fn explicit_curve_alternative(graph:&Graph,source_a:&str,cache:bool)->Result<Option<String>,String>{
 if source_a.contains("maker_callable_")||source_a.contains("maker_field2d_")
  ||crate::compile_shader::multipass::has_marker(source_a){return Ok(None)}
 let projected=output_aware_graph(graph);
 let g=projected.as_ref();
 let Some(node)=geometry_cache::spiro_producer(g)else{return Ok(None)};
 if cache{
  let ordinary=fragment_source_stage(g,"",Some(ExportFormat::Native),false,false,None,None)?;
  Ok(geometry_cache::spiro_cache_source(node,&ordinary))
 }else{Ok(geometry_cache::spiro_sampling_source(node,source_a))}
}

/// The ordinary analytic implementation used to construct an existing optional
/// particle/geometry cache. Available ONLY if the regular dispatch reproduces
/// exactly the cached source A. This never changes live/normal compilation.
pub(crate) fn optional_cache_analytic_alternative(graph:&Graph,source_a:&str)->Result<Option<String>,String>{
 use crate::compile_shader::multipass as mp;
 if resources::active(graph)||resources::temporal_active(graph){return Ok(None)}
 if !source_a.lines().any(|l|matches!(l.trim(),mp::PARTICLE_CACHE_MARKER|mp::GEOMETRY_CACHE_MARKER)){return Ok(None)}
 graph.validate_renderable()?;
 mp::validate_manifest_header(source_a)?;
 let projected=output_aware_graph(graph);
 let g=projected.as_ref();
 let ordinary=fragment_source_stage(g,"",Some(ExportFormat::Native),false,false,None,None)?;
 if mp::has_marker(&ordinary){return Ok(None)}
 // Same priority and same audited source builders as the production path.
 let rebuilt=if let Some(node)=particles2d::cache_producer(g){
  particles2d::cache_source(g,node,&ordinary)
 }else if let Some(node)=particles3d::cache_producer(g){
  particles3d::cache_source(g,node,&ordinary)
 }else if let Some(node)=geometry_cache::cache_producer(g){
  geometry_cache::cache_source(g,node,&ordinary)
 }else{None};
 if rebuilt.as_deref()!=Some(source_a){return Ok(None)}
 Ok(Some(ordinary))
}

/// Specialize branch selectors and a small audited set of integer loop
/// counts, not continuous geometry, color, scaling or animation parameters.
/// Other floats remain uniforms: constant folding of continuous calculations
/// can introduce driver-dependent rounding differences. Never infer loop
/// semantics from an arbitrary parameter name.
pub(crate) fn snapshot_parameter_eligible(n:&crate::maker_graph::Node,p:&crate::maker_module::Parameter)->bool{
 if p.ty=="choice"{return true}
 if p.ty!="float"{return false}
 let audited=matches!((n.module_id.as_str(),p.id.as_str()),
  ("screenshaver.noise.fbm_2d"|"screenshaver.noise.fbm_3d"|
   "screenshaver.noise.fractal_simplex_noise_3d"|
   "screenshaver.noise.gradient_attenuated_fractal_noise_2d"|
   "screenshaver.noise.turbulent_ridged_fractal_noise_2d"|
   "screenshaver.noise.flow_modulated_fractal_noise_2d","octaves")|
  ("screenshaver.noise.layered_temporal_noise","layers"));
 // A fractional, out-of-bounds or invalid count is left as a live uniform.
 audited && n.parameters.get(&p.id).and_then(|v|v.as_f64()).is_some_and(|v|
  v.is_finite() && v.fract()==0.0 && v>=p.min as f64 && v<=p.max as f64)
}

/// Declaration uses exactly the f32 value uploaded by ordinary offscreen
/// rendering. Only finite integral values in the respective control range
/// are eligible; invalid choice selections cannot generate an alternative.
pub(crate) fn snapshot_parameter_declaration(n:&crate::maker_graph::Node,p:&crate::maker_module::Parameter)->Result<String,String>{
 if !snapshot_parameter_eligible(n,p){return Err("Unsupported snapshot parameter".into())}
 let value=n.parameters.get(&p.id).and_then(|v|v.as_f64()).ok_or("Missing or invalid snapshot parameter")?;
 let number=value as f32;
 if !number.is_finite() || value.fract()!=0.0 || number as f64!=value
     || (p.ty=="choice" && (value<0.0 || value>=p.options.len() as f64)){
  return Err("Snapshot requires a valid integral control value".into())
 }
 // Use scientific notation: unambiguously a GLSL float, not an int. Keep
 // the same declared type as the old uniform and preserve signed zero.
 let literal=format!("{:.9e}",number);
 if literal.parse::<f32>().map_err(|e|e.to_string())?.to_bits()!=number.to_bits(){
  return Err("Snapshot parameter did not round-trip as f32".into())
 }
 Ok(format!("const float u_n{}_{} = {literal};\n",n.id,p.id))
}

fn fragment_source_resource_stage(graph:&Graph,curator:&str,watermark:bool,stage:&resources::ResourceStage)->Result<String,String>{
 fragment_source_stage_impl(graph,curator,Some(ExportFormat::Native),watermark,false,None,None,Some(stage),false)
}
fn fragment_source_stage_impl(graph:&Graph, curator:&str, format:Option<ExportFormat>, watermark:bool, stamp:bool,capture_depth:Option<NodeId>,capture_caustic:Option<NodeId>,resource_stage:Option<&resources::ResourceStage>,snapshot_parameters:bool)->Result<String,String>{
 let production=format.is_some();
 graph.validate_renderable()?;
 let reachable=resource_stage.map_or_else(||graph.output_reachable_ids(),|stage|stage.reachable.clone());
 let legacy_web_export = matches!(format, Some(ExportFormat::Sandbox | ExportFormat::Isf));
 if !matches!(format,None|Some(ExportFormat::Native))&&particles3d::active_in(graph,&reachable){return Err(runtime_text_or_factory_english("maker.particle3.native_only"))}
 if !matches!(format,None|Some(ExportFormat::Native))&&particles2d::active_in(graph,&reachable){return Err(runtime_text_or_factory_english("maker.particle2.native_only"))}
 if !matches!(format,None|Some(ExportFormat::Native))&&curves3d::active_in(graph,&reachable){return Err(runtime_text_or_factory_english("maker.curve3d.native_only"))}
 if !matches!(format,None|Some(ExportFormat::Native))&&curves::active_in(graph,&reachable){return Err(runtime_text_or_factory_english("maker.curve.native_only"))}
 if format == Some(ExportFormat::Sandbox) {
  if let Some(notice) = sandbox_export_notice(graph) { return Err(notice); }
 }
 let isf_cell_atlas = format == Some(ExportFormat::Isf)
  && graph.nodes.iter().any(|node| reachable.contains(&node.id)
     && node.module_id == POLYTOPE_120_CELL_ID);
 let mut feedback = feedback_export::nodes(graph);
 let exported_feedback = feedback.next();
 let isf_slime = format == Some(ExportFormat::Isf)
  && exported_feedback.is_some_and(|node| node.module_id == feedback_export::SLIME_ID);
 let vortex_shape = exported_feedback.filter(|node| node.module_id == feedback_export::VORTEX_ID)
  .and_then(|node| graph.input_connection(node.id, 1));
 let isf_vortex = format == Some(ExportFormat::Isf)
  && exported_feedback.is_some_and(|node| node.module_id == feedback_export::VORTEX_ID);
 let isf_color = format == Some(ExportFormat::Isf)
  && exported_feedback.is_some_and(|node| feedback_export::uses_emitter(&node.module_id));
 let isf_color_emitter = exported_feedback.filter(|_| isf_color)
  .and_then(|node| graph.input_connection(node.id, 0));
 let isf_feedback_pair = format == Some(ExportFormat::Isf)
  && exported_feedback.is_some_and(|node| feedback_export::supports_isf_pair(&node.module_id));
 let isf_feedback_state = format == Some(ExportFormat::Isf)
  && exported_feedback.is_some_and(|node| feedback_export::supports_isf_state(&node.module_id));
 if exported_feedback.is_some() {
  if stamp || (!isf_slime && !isf_vortex && !isf_feedback_pair && !isf_feedback_state && !isf_color && !matches!(format, Some(ExportFormat::Native | ExportFormat::Shadertoy))) {
   return Err(runtime_text_or_factory_english("maker.feedback.export_format"));
  }
  if feedback.next().is_some() || multipass_export::flocks(graph).next().is_some() {
   return Err(runtime_text_or_factory_english("maker.feedback.limit"));
  }
 }
 let mut flocks = multipass_export::flocks(graph);
 let exported_flock = if production { flocks.next() } else { None };
 let isf_flock = exported_flock.filter(|node| {
  format == Some(ExportFormat::Isf) && !stamp && is_live_flock(&node.module_id)
 });
 let isf_flock_shape = isf_flock.and_then(|node| graph.input_connection(node.id, 1));
 if exported_flock.is_some() {
  if isf_flock.is_none() && !matches!(format, Some(ExportFormat::Native | ExportFormat::Shadertoy)) {
   return Err(runtime_text_or_factory_english("maker.murmuration.export"));
  }
  if flocks.next().is_some() {
   return Err(runtime_text_or_factory_english("maker.murmuration.export_limit"));
  }
 }

 let out=graph.nodes.iter().find(|n|n.definition().terminal).ok_or_else(|| runtime_text_or_factory_english("maker.graph.missing_output"))?;
 // Keep #version first; include each contributing module instance and the terminal.
 let mut src=String::new();
 if let Some(node) = isf_flock {
  src.push_str(&multipass_export::isf_header(node, isf_flock_shape.is_some()));
 }
 match format {
  None | Some(ExportFormat::Native)=>src.push_str("#version 330 core\n"),
  Some(ExportFormat::Isf) if isf_flock.is_some()=>{},
  Some(ExportFormat::Isf) if isf_feedback_state=>src.push_str(&feedback_export::isf_state_header()),
  Some(ExportFormat::Isf) if isf_feedback_pair=>src.push_str(&feedback_export::isf_pair_header(exported_feedback.expect("feedback pair node"))),
  Some(ExportFormat::Isf) if isf_color=>src.push_str(&feedback_export::isf_color_header()),
  Some(ExportFormat::Isf) if isf_slime=>src.push_str(&feedback_export::slime_isf_header()),
  Some(ExportFormat::Isf) if isf_vortex=>src.push_str(&feedback_export::vortex_isf_header(vortex_shape.is_some())),
  Some(ExportFormat::Isf)=>src.push_str("/*{\n  \"ISFVSN\": \"2.0\",\n  \"DESCRIPTION\": \"Created using Screenshaver Maker\",\n  \"CATEGORIES\": [\"Generator\"],\n  \"INPUTS\": []\n}*/\n"),
  _=>{}
 }
 if isf_cell_atlas {
  let end = src.find("*/").expect("ISF header");
  let mut metadata: serde_json::Value = serde_json::from_str(&src[2..end]).expect("ISF metadata");
  if metadata.get("PASSES").is_none() { metadata["PASSES"] = serde_json::json!([{}]); }
  metadata["PASSES"].as_array_mut().expect("ISF passes").insert(0, serde_json::json!({
   "TARGET": "makerCellAtlas", "WIDTH": "128", "HEIGHT": "38"
  }));
  src = format!("/*{metadata}*/\n");
 }
 src.push_str("/*\n * Created using Screenshaver Maker\n");
 if production {src.push_str(" * Download Screenshaver at https://github.com/bauclair/screenshaver\n");}
 if let Some(target)=format {src.push_str(&format!(" * GLSL_format: {}\n",target.identifier()));}
 let curator=attribution_text(curator).replace(['\u{2028}','\u{2029}'], " ");
 if !curator.trim().is_empty(){
  src.push_str(&format!(" * Curated by: {}\n",curator.trim()));
 }
 src.push_str(" * Maker modules used to create this shader:\n");
 let full_attribution=resource_stage.is_some_and(|stage|stage.capture.is_none()).then(||graph.output_reachable_ids());
 let attribution_reachable=full_attribution.as_ref().unwrap_or(&reachable);
 for node in graph.nodes.iter().filter(|node|attribution_reachable.contains(&node.id)) {
  let module=node.definition();
  let name=attribution_text(&module.name);
  let creator=attribution_text(&module.created_by);
  src.push_str(&format!(" * {name} — Created by: {creator}"));
  if let Some(email)=&module.creator_email {
   src.push_str(&format!(" — Creator Email: {}",attribution_text(email)));
  }
  src.push('\n');
 }
 src.push_str(" */\n");
 if production && resource_stage.is_none_or(|stage|stage.capture.is_none()) { src.push_str(&crate::deconstruct_shader::export_comment(graph)?); }
 match format {
  None=>src.push_str("out vec4 fragColor;\nuniform vec2 u_resolution;\nuniform vec2 u_viewport_origin;\nuniform float u_time;\n"),
  Some(ExportFormat::Native)=>src.push_str("out vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime;\n#define u_resolution (iResolution.xy)\n#define u_time (iTime)\n"),
  Some(ExportFormat::Shadertoy)=>src.push_str("#define u_resolution (iResolution.xy)\n#define u_time (iTime)\n"),
  Some(ExportFormat::Sandbox)=>src.push_str("#ifdef GL_ES\nprecision highp float;\nprecision highp int;\n#endif\nuniform vec2 resolution;\nuniform float time;\n#define u_resolution (resolution)\n#define u_time (time)\n#define fragColor gl_FragColor\n"),
  Some(ExportFormat::Isf)=>{
   src.push_str("#define u_resolution (RENDERSIZE)\n#define u_time (TIME)\n#define fragColor gl_FragColor\n");
  }
 }
 if legacy_web_export {
   src.push_str(r#"// GLSL ES 1.00 (WebGL 1) and older desktop profiles lack these built-ins.
#if __VERSION__ < 130
#ifdef GL_ES
#ifdef GL_FRAGMENT_PRECISION_HIGH
#define MAKER_ISF_CHECK_PRECISION highp
#else
#define MAKER_ISF_CHECK_PRECISION mediump
#endif
#else
#define MAKER_ISF_CHECK_PRECISION
#endif

bool maker_isf_isnan(MAKER_ISF_CHECK_PRECISION float x) { return x != x; }
bool maker_isf_isinf(MAKER_ISF_CHECK_PRECISION float x) {
    return abs(x) > 0.0 && x == x * 0.5;
}
bvec2 maker_isf_isnan(MAKER_ISF_CHECK_PRECISION vec2 x) {
    return bvec2(maker_isf_isnan(x.x), maker_isf_isnan(x.y));
}
bvec3 maker_isf_isnan(MAKER_ISF_CHECK_PRECISION vec3 x) {
    return bvec3(maker_isf_isnan(x.xy), maker_isf_isnan(x.z));
}
bvec4 maker_isf_isnan(MAKER_ISF_CHECK_PRECISION vec4 x) {
    return bvec4(maker_isf_isnan(x.xy), maker_isf_isnan(x.zw));
}
bvec2 maker_isf_isinf(MAKER_ISF_CHECK_PRECISION vec2 x) {
    return bvec2(maker_isf_isinf(x.x), maker_isf_isinf(x.y));
}
bvec3 maker_isf_isinf(MAKER_ISF_CHECK_PRECISION vec3 x) {
    return bvec3(maker_isf_isinf(x.xy), maker_isf_isinf(x.z));
}
bvec4 maker_isf_isinf(MAKER_ISF_CHECK_PRECISION vec4 x) {
    return bvec4(maker_isf_isinf(x.xy), maker_isf_isinf(x.zw));
}
#undef MAKER_ISF_CHECK_PRECISION
#define isnan(x) maker_isf_isnan(x)
#define isinf(x) maker_isf_isinf(x)
#endif
"#);
   if graph.nodes.iter().any(|node| reachable.contains(&node.id)
      && matches!(node.module_id.as_str(), text_block::ID | text_block::CRAWL_ID)) {
    src.push_str("#ifdef GL_ES\nprecision highp float;\nprecision highp int;\n#endif\n");
   }
   src.push_str(include_str!("../assets/maker/runtime/isf/es100_builtins.glsl"));
 }
 if materials::active_in(graph,&reachable){src.push_str(materials::GLSL);}
 if curves::active_in(graph,&reachable){src.push_str(curves::GLSL);}
 if curves3d::active_in(graph,&reachable){src.push_str(curves3d::GLSL);}
 if particles2d::active_in(graph,&reachable){src.push_str(particles2d::GLSL);}
 if particles3d::active_in(graph,&reachable){src.push_str(particles3d::GLSL);}
 if production {src.push_str("const vec2 u_viewport_origin=vec2(0.0);\n");}
 if let Some(stage)=resource_stage{
  for (channel,binding) in stage.channels.iter().enumerate(){
   if binding.is_some(){src.push_str(&format!("uniform sampler2D iChannel{channel};\n"));}
  }
  if matches!(stage.capture,Some(resources::CaptureOutput::IndexedMesh{..})){src.push_str(meshes::CAPTURE_GLSL);}
  let mut mesh_helpers=false;
  for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)&&n.module_id==meshes::RASTER){
   let channel=stage.mesh_channel(graph,n.id)?.ok_or_else(||runtime_text_or_factory_english("maker.mesh.required"))?;
   if !mesh_helpers{src.push_str(meshes::RASTER_GLSL);mesh_helpers=true;}
   src.push_str(&format!("#define maker_mesh_sampler_{} iChannel{channel}\n",n.id));
  }
  let mut volume_helpers=false;
  for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)){
   if let Some(channel)=stage.volume_channel(graph,n.id)?{
    if !volume_helpers{src.push_str(volumes::SAMPLE_GLSL);volume_helpers=true;}
    src.push_str(&format!("float maker_volume3_density_{}(vec3 p){{return maker_volume3_sample(iChannel{channel},p);}}\n",n.id));
   }
  }
  if matches!(stage.capture,Some(resources::CaptureOutput::VolumeDensity{..})){src.push_str(volumes::CAPTURE_GLSL);}
  if graph.nodes.iter().any(|n|reachable.contains(&n.id)&&n.module_id==DEFOCUS_ID){
   src.push_str(include_str!("../assets/maker/runtime/depth_aware_defocus/resolve.glsl"));
  }
  for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)&&resources::value_buffer_consumer(&n.module_id)){
   for (port,input) in n.definition().inputs.iter().enumerate(){
    if let Some(sample)=stage.sample(graph,n.id,port)?{
     let name=resources::value_sampler_name(n.id,port);
     if resources::ResourceStage::normal_input(graph,n.id,port){
      // Filtering signed normal components need not preserve unit length.
      // Normalize after interpolation and use a stable +Z fallback.
      src.push_str(&format!("vec3 {name}(vec2 p){{vec3 n={sample};float q=dot(n,n);return (q>1e-12&&!isnan(q)&&!isinf(q))?n*inversesqrt(q):vec3(0.0,0.0,1.0);}}\n"));
     }else{
      src.push_str(&format!("{} {name}(vec2 p){{return {sample};}}\n",input.ty));
     }
    }
   }
  }
  // Node-specific scalar texture functions have the same signature as the
  // field2d callback. They are emitted only for audited buffered inputs.
  for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)&&matches!(n.module_id.as_str(),resources::HEIGHT_NORMAL_ID|DEFORMED_GRID)){
   if let Some(sample)=stage.sample(graph,n.id,0)?{
    let name=resources::field_sampler_name(n.id,0);
    src.push_str(&format!("float {name}(vec2 p){{return {sample};}}\n"));
   }
  }
 }
 if let Some(node) = exported_feedback.filter(|_| isf_slime) {
  src.push_str(&feedback_export::slime_isf_helpers(node));
 } else if let Some(node) = exported_feedback.filter(|_| isf_feedback_state) {
  src.push_str(&feedback_export::isf_state_helpers(node));
 } else if let Some(node) = exported_feedback.filter(|_| isf_feedback_pair) {
  src.push_str(&feedback_export::isf_pair_helpers(node));
 } else if let Some(node) = exported_feedback.filter(|_| isf_color) {
  src.push_str(&feedback_export::isf_color_helpers(node, isf_color_emitter.is_some()));
 }
 if let Some(node) = exported_feedback.filter(|_| isf_vortex) {
  src.push_str(&feedback_export::vortex_isf_helpers(node, vortex_shape.is_some()));
 } else if vortex_shape.is_some() {
  src.push_str("#define MAKER_VORTEX_STAMP\n");
 }
 if caustic_export::nodes(graph).next().is_some() && format==Some(ExportFormat::Native) {
  src.push_str("uniform sampler2D iChannel0;\n");
 }
 if (exported_flock.is_some() || exported_feedback.is_some()) && format == Some(ExportFormat::Native) {
  src.push_str("uniform sampler2D iChannel0, iChannel1, iChannel2;\n");
 } else if !production {
  for node in graph.nodes.iter().filter(|node| reachable.contains(&node.id) && is_live_flock(&node.module_id)) {
   src.push_str(&format!("uniform sampler2D {};\n", murmuration_sampler(node.id)));
  }
 }
 let mut emitted=HashSet::new();let mut helpers=HashSet::new();
  // Uniforms precede helpers because callable traversal functions read node parameters.
  for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)){for p in &n.definition().parameters{
   if p.ty=="text" { continue; }
   let ty=if p.ty=="color3"{"vec3"}else{"float"};
   if production {
    let value=n.parameters.get(&p.id);
    let literal=if p.ty=="color3" {
     let components=value.and_then(|v|v.as_array()).filter(|a|a.len()==3);
     let component=|i:usize|export_float(components.and_then(|a|a.get(i)));
     format!("vec3({},{},{})",component(0)?,component(1)?,component(2)?)
    }else{export_float(value)?};
    src.push_str(&format!("const {ty} u_n{}_{} = {literal};\n",n.id,p.id));
   }else if snapshot_parameters && snapshot_parameter_eligible(n,p) {
    src.push_str(&snapshot_parameter_declaration(n,p)?);
   }else{
    src.push_str(&format!("uniform {ty} u_n{}_{};\n",n.id,p.id));
   }
  }}
  src.push_str(r#"
float maker_twisted_ring(vec3 p,float radius,float w,float h,float twists,float fold){
 vec2 q=vec2(length(p.xz)-radius,p.y);float a=atan(p.x,p.z)*twists;
 mat2 r=mat2(cos(a),sin(a),-sin(a),cos(a));q=r*q;q.y=abs(q.y)-fold;
 vec2 d=abs(q)-vec2(w,h);return length(max(d,0.0))+min(max(d.x,d.y),0.0);
}
float maker_sequential_morph(float a,float b,float c,float d,float time,float hold){
 float t=mod(time,4.0);float f=clamp((fract(t)-hold)/max(1.0-hold,0.001),0.0,1.0);f=f*f*(3.0-2.0*f);
 return t<1.0?mix(a,b,f):t<2.0?mix(b,c,f):t<3.0?mix(c,d,f):mix(d,a,f);
}
vec3 maker_rotate_3d(vec3 p,float xy,float yz,float xz){
 mat2 a=mat2(cos(xy),sin(xy),-sin(xy),cos(xy));
 mat2 b=mat2(cos(yz),sin(yz),-sin(yz),cos(yz));
 mat2 c=mat2(cos(xz),sin(xz),-sin(xz),cos(xz));
 p.xy=a*p.xy;p.yz=b*p.yz;p.xz=c*p.xz;return p;
}
"#);
  if isf_cell_atlas {
   src.push_str("#define MAKER_ISF_120_CELL 1\n#ifdef GL_ES\nprecision highp float;\nprecision highp int;\n#endif\n");
   src.push_str(include_str!("../assets/maker/runtime/isf/polytope_120_atlas.glsl"));
  }
  // Helper functions are emitted once per distinct source.
  if let Some(node) = isf_flock {
   src.push_str(&multipass_export::isf_helpers(node, isf_flock_shape.is_some()));
  }
  for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)) {
   let m=n.definition();
   if isf_flock.is_some_and(|node| node.id == n.id) { continue; }
   if m.id == FIBER_OPTIC_ID {
    let id = n.id;
    let custom = graph.input_connection(id, FIBER_TIP_PORT).is_some() || (resource_stage.is_some() && resources::buffered_input(graph,id,FIBER_TIP_PORT).is_some());
    src.push_str(&format!("vec3 maker_fiber_{id}_tip_sample(vec2 p);\n"));
    src.push_str(&preview_hotspots::portable_helper(m).unwrap_or(std::borrow::Cow::Borrowed(&m.helpers))
     .replace("MAKER_FIBER_CUSTOM_TIP", if custom { "true" } else { "false" })
     .replace("maker_fiber_", &format!("maker_fiber_{id}_")));
    src.push('\n');
    continue;
   }
   if m.id == ADAPTIVE_VOXEL_ID { continue; } // emitted per node after source prototypes
   if m.id == CHROMATIC_VOLUME_ID || m.id == ADAPTIVE_CHROMATIC_ID { continue; } // emitted per node after source prototypes
   if m.id == LOCAL_VOLUME_ID { continue; } // emitted per node after source prototypes
   if aesthetic_callable_spec(&m.id).is_some() { continue; } // emitted per node after source prototypes
   if !m.helpers.is_empty() && helpers.insert(m.helpers.as_str()) {
    let mesh_capture=matches!(resource_stage.and_then(|stage|stage.capture),Some(resources::CaptureOutput::IndexedMesh{node:id}) if id==n.id);
    if mesh_capture && reachable.len()==1 && matches!(m.id.as_str(),meshes::ROLLER|meshes::ARCHIM|meshes::COSTA|meshes::DUPIN|meshes::TORUS_KNOT|meshes::DINI|meshes::PROJECTIVE|meshes::ENNEPER|meshes::PETAL|meshes::MOBIUS|meshes::RULED|meshes::WAVE){
     // Capture needs only the shape setup and rotation, not the direct renderer.
     let marker=if m.id==meshes::ROLLER{"vec3 maker_or_inverse"}else if m.id==meshes::COSTA{"#if __VERSION__ >= 130"}else if m.id==meshes::DUPIN{"// Direct analytic renderer."}else if m.id==meshes::TORUS_KNOT{"// Legacy field evaluation."}else if matches!(m.id.as_str(),meshes::DINI|meshes::PROJECTIVE|meshes::ENNEPER|meshes::PETAL|meshes::MOBIUS|meshes::RULED|meshes::WAVE){"// Direct parametric renderer."}else{"vec3 maker_ac_inverse"};
     src.push_str(m.helpers.split_once(marker).map_or(m.helpers.as_str(),|(prefix,_)|prefix));
    }else if m.trust==crate::maker_module::Trust::Official && geometry_retrofit4b_legacy_slot(&m.id).is_some()
        && (resource_stage.is_none() || (matches!(m.id.as_str(),"screenshaver.geometry.dislocated_polygon_stack_field_3d"|"screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d"|"screenshaver.geometry.dislocated_nested_shell_field_3d"|"screenshaver.geometry.pursuit_polygon_stack_3d"|"screenshaver.geometry.indexed_spatial_ring_field_3d")
            && !matches!(resource_stage.and_then(|stage|stage.capture),Some(resources::CaptureOutput::Value{node:id,port,..}) if graph.node(id).is_some_and(|other|other.module_id==m.id) && port>geometry_retrofit4b_legacy_slot(&m.id).unwrap_or(usize::MAX))))
        && !graph.nodes.iter().filter(|other|other.module_id==m.id&&reachable.contains(&other.id))
            .any(|other|geometry_retrofit4b_direct_requested(graph,other.id,&reachable)){
     src.push_str(m.helpers.split_once(GEOMETRY_RETROFIT4B_DIRECT_MARKER).map_or(m.helpers.as_str(),|(prefix,_)|prefix));
    }else{src.push_str(&particle_module_helpers(m));}
    src.push('\n');
   }
   if m.id==delaunay::ID {src.push_str(&delaunay::source(n));}
  }
  // Mesh-only atlas tables stay out of conventional and portable GLSL.
  if let Some(resources::CaptureOutput::IndexedMesh{node:id})=resource_stage.and_then(|stage|stage.capture){
   if let Some(n)=graph.node(id){src.push_str(meshes::extra_capture_helpers(&n.module_id));}
  }
  if let Some(node) = exported_flock.filter(|_| isf_flock.is_none()) {
   src.push_str(&multipass_export::mask(node, graph.input_connection(node.id, 1).is_some()));
  } else if !production {
   for node in graph.nodes.iter().filter(|node| reachable.contains(&node.id) && is_live_flock(&node.module_id)) {
    src.push_str(&format!("vec4 {}(vec2 p) {{ return maker_sample_live_flock({}, p); }}\n",
        multipass_export::sampler_function(node.id), murmuration_sampler(node.id)));
   }
  }
  for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)){
   if let Some(helper)=curves::helper(graph,n.id,n.definition())?{src.push_str(&helper);}
   if let Some(helper)=curves3d::helper(graph,n.id,n.definition())?{src.push_str(&helper);}
  }
  if particles2d::active_in(graph,&reachable){src.push_str(&particles2d::helpers(graph,&reachable));}
  if particles3d::active_in(graph,&reachable){src.push_str(&particles3d::helpers(graph,&reachable));}
  // Node-specific domain-fold functions: GLSL requires a compile-time bounded loop.
  for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)) {
   if n.module_id=="screenshaver.geometry.domain_fold_3d" {
    let id=n.id;
    src.push_str(&format!(r#"vec3 maker_blue_fold_{id}(vec3 p){{
     float ax=u_n{id}_angle_xz;float ay=u_n{id}_angle_yz;
     mat2 rx=mat2(cos(ax),sin(ax),-sin(ax),cos(ax));
     mat2 ry=mat2(cos(ay),sin(ay),-sin(ay),cos(ay));
     for(int i=0;i<8;i++){{if(float(i)>=u_n{id}_iterations)break;
      p=abs(p)-vec3(u_n{id}_offset);p.xz=rx*p.xz;p.yz=ry*p.yz;
     }}return p;
    }}
"#));
   }
  }
  // Generate each callable node/port once, using a vec3 sampling position.
  // Function calls preserve distinct sample positions without recursive source duplication.
  let mut callable=CallableGenerator::new(graph);
  if let Some(resources::CaptureOutput::VolumeDensity{node,port})=resource_stage.and_then(|stage|stage.capture){callable.require(node,port,"float")?;}
  for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)) {
   match n.module_id.as_str() {
    FIBER_OPTIC_ID => {
     if let Some(connection) = graph.input_connection(n.id, FIBER_TIP_PORT) {
      callable.require(connection.from, connection.from_port, "vec3")?;
     }
    }
    text_block::ID => {
     for (port, ty) in [(1, "vec3"), (2, "float"), (3, "float")] {
      if let Some(connection) = graph.input_connection(n.id, port) {
       callable.require(connection.from, connection.from_port, ty)?;
      }
     }
    }
    CAUSTIC_ID => {
     if let Some(c)=graph.input_connection(n.id,0){callable.require(c.from,c.from_port,"float")?;}
    }
    EDGE_FILTER_ID => {
     for port in 0..2 {
      if resource_stage.map(|stage|stage.sample(graph,n.id,port)).transpose()?.flatten().is_some(){continue}
      if let Some(c)=graph.input_connection(n.id,port){callable.require(c.from,c.from_port,"float")?;}
      else if port==0{return Err(format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_field"),&[("module",&n.definition().name)]));}
     }
    }
    ENCAPSULATION_ID => {
     // The typed field input is validated by the ordinary field pass below.
     // Material and emission are sampled at the inclusion position, background at a direction.
     for port in 1..4 {
      if let Some(c)=graph.input_connection(n.id,port){callable.require(c.from,c.from_port,"vec3")?;}
     }
    }
    INSTANCE_LATTICE_ID | AESTHETIC_SHADOW | AESTHETIC_RELIEF | AESTHETIC_SPECTRAL | AESTHETIC_THICKNESS | MULTI_SURFACE_ID | FIELD_SECTION_ID => {
     let c=graph.input_connection(n.id,0).ok_or_else(||format_named_parameters(
       &runtime_text_or_factory_english("maker.compiler.validation.connected_field"),
       &[("module",&n.definition().name)]))?;
     callable.require(c.from,c.from_port,"float")?;
     if n.module_id==AESTHETIC_SPECTRAL {
      if let Some(c)=graph.input_connection(n.id,1){callable.require(c.from,c.from_port,"vec3")?;}
     }
     if n.module_id==MULTI_SURFACE_ID {
      for (port,ty) in [(1,"vec3"),(2,"float"),(3,"float"),(4,"vec3")] {
       if let Some(c)=graph.input_connection(n.id,port){callable.require(c.from,c.from_port,ty)?;}
      }
     }
    }
    LOCAL_VOLUME_ID => {
     if volumes::input_wire(graph,n.id).is_none(){
     let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(
        &runtime_text_or_factory_english("maker.compiler.validation.connected_density_field"),
        &[("module", &n.definition().name)]))?;
     callable.require(c.from,c.from_port,"float")?;
     }
     if let Some(c)=graph.input_connection(n.id,1) { callable.require(c.from,c.from_port,"float")?; }
    }
    ADAPTIVE_CHROMATIC_ID => {
     let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(
       &runtime_text_or_factory_english("maker.compiler.validation.connected_distance_field"),
       &[("module", &n.definition().name)]))?;
     callable.require(c.from,c.from_port,"float")?;
     if let Some(c)=graph.input_connection(n.id,1) { callable.require(c.from,c.from_port,"vec3")?; }
    }
    CHROMATIC_VOLUME_ID => {
     if volumes::input_wire(graph,n.id).is_none(){
     let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(
        &runtime_text_or_factory_english("maker.compiler.validation.connected_density_field"),
        &[("module", &n.definition().name)]))?;
     callable.require(c.from,c.from_port,"float")?;
     }
     for port in 1..=2 {
      if let Some(c)=graph.input_connection(n.id,port) { callable.require(c.from,c.from_port,"vec3")?; }
     }
    }
    ADAPTIVE_VOXEL_ID => {
     let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(
        &runtime_text_or_factory_english("maker.compiler.validation.connected_distance_field"),
        &[("module", &n.definition().name)]))?;
     callable.require(c.from,c.from_port,"float")?;
    }
    "screenshaver.fields.traversal" => {
     if let Some(c)=graph.input_connection(n.id,0){callable.require(c.from,c.from_port,"float")?;}
    }
    "screenshaver.fields.temporal_frequency_layering_3d" => {
     let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_scalar_field"), &[("module", &n.definition().name)]))?;
     callable.require(c.from,c.from_port,"float")?;
    }
     "screenshaver.fields.repeated_ring_accumulation" => {
      for index in 0..2 {
       let c=graph.input_connection(n.id,index).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.ring_paths"))?;
       let source=graph.node(c.from).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.repeated_ring_path_source_missing"))?;
       let (scalar,dimension)=source.callable_spec().ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.repeated_ring_path_must_be_a_position_dependent_scalar_field"))?;
       if dimension!="field3d" || source.callable_output_index()!=Some(c.from_port){return Err(runtime_text_or_factory_english("maker.compiler.validation.ring_fields"))}
       callable.require(c.from,scalar,"float")?;
      }
     }
    "screenshaver.fields.volume_density_ray_integrator" => {
     if volumes::input_wire(graph,n.id).is_none(){
     let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_density_field"), &[("module", &n.definition().name)]))?;
     callable.require(c.from,c.from_port,"float")?;
     }
    }
    "screenshaver.fields.sdf_raymarch" => {
     let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_distance_field"), &[("module", &n.definition().name)]))?;
     callable.require(c.from,c.from_port,"float")?;
     if let Some(c)=graph.input_connection(n.id,1){callable.require(c.from,c.from_port,"vec2")?;}
    }
     "screenshaver.lighting.secondary_sdf_reflection_trace" => {
      let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_3d_distance_field"), &[("module", &n.definition().name)]))?;
      let source=graph.node(c.from).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.secondary_reflection_field_source_missing"))?;
      let (scalar,dimension)=source.callable_spec().ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.secondary_reflection_requires_a_position_dependent_scalar_sdf"))?;
      if dimension!="field3d" || source.callable_output_index()!=Some(c.from_port){return Err(runtime_text_or_factory_english("maker.compiler.validation.secondary_reflection_requires_a_field3d_callable_output"))}
      callable.require(c.from,scalar,"float")?;
     }
    "screenshaver.lighting.layered_refractive_boundary_traversal" => {
     let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_input"), &[("module", &n.definition().name), ("input", "Distance Field")]))?;
     // The field3d disc is synthesized after the declared scalar outputs.
     let source=graph.node(c.from).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.layered_source"))?;
     let (scalar,dimension)=source.callable_spec().ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.layered_scalar"))?;
     if dimension!="field3d" || source.callable_output_index()!=Some(c.from_port){
      return Err(runtime_text_or_factory_english("maker.compiler.validation.layered_field"));
     }
     callable.require(c.from,scalar,"float")?;
     let c=graph.input_connection(n.id,1).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_input"), &[("module", &n.definition().name), ("input", "Background")]))?;
     callable.require(c.from,c.from_port,"vec3")?;
    }
    INTERNAL_REFLECTION | FRACTURED_DIELECTRIC | GRAVITATIONAL_BENDING => {
     let port = usize::from(n.module_id != GRAVITATIONAL_BENDING);
     let background = graph.input_connection(n.id, port).ok_or_else(|| {
      format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_input"),
       &[("module", &n.definition().name), ("input", &n.definition().inputs[port].name)])
     })?;
     callable.require(background.from, background.from_port, "vec3")?;
    }
    "screenshaver.lighting.refractive_surface" => {
     let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_input"), &[("module", &n.definition().name), ("input", "Distance Field")]))?;
     callable.require(c.from,c.from_port,"float")?;
     let c=graph.input_connection(n.id,1).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_input"), &[("module", &n.definition().name), ("input", "Background")]))?;
     callable.require(c.from,c.from_port,"vec3")?;
    }
    _=>{}
   }
  }
   // Ordinary field inputs carry function references, never sampled scalar values.
   for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)) {
    for (port,input) in n.definition().inputs.iter().enumerate() {
     if input.ty=="field2d"||input.ty=="field3d" {
      if resource_stage.is_some() && resources::buffered_input(graph,n.id,port).is_some(){continue}
      let Some(c)=graph.input_connection(n.id,port) else {
       if n.module_id=="screenshaver.test.universal_test" || (n.module_id == DEFORMED_GRID && port == 0) || (n.module_id == INTERNAL_REFLECTION && port == 2) || (n.module_id == LIT_VOLUMETRIC_FOG && port == 1) || (n.module_id == ENCAPSULATION_ID && port == 0) {continue}
       return Err(format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.required_input"), &[("module", &n.definition().name), ("input", &input.name)]));
      };
      let source=graph.node(c.from).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.missing_callable_source"))?;
      let port=source.output_port(c.from_port).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.callable_source_port_missing"))?;
      if port.ty!=input.ty{return Err(runtime_text_or_factory_english("maker.compiler.validation.callable_field_dimension_or_output_mismatch"))}
      if source.module_id=="screenshaver.test.universal_test" && (port.id=="producer2d" || port.id=="producer3d") {
       callable.require(c.from,c.from_port,&port.ty)?;
      }else{
       let (scalar,dimension)=source.callable_spec().ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.callable_source_is_not_position_dependent"))?;
       if dimension!=input.ty || source.callable_output_index()!=Some(c.from_port){return Err(runtime_text_or_factory_english("maker.compiler.validation.callable_field_dimension_or_output_mismatch"))}
       callable.require(c.from,scalar,"float")?;
      }
     }
    }
   }
   for signature in &callable.signatures { src.push_str(signature); }
   text_block::emit_helpers(&mut src, graph, legacy_web_export, graph.nodes.iter().filter(|node|
    node.module_id == text_block::ID && reachable.contains(&node.id)));
   text_block::emit_crawl_helpers(&mut src, legacy_web_export, graph.nodes.iter().filter(|node|
    node.module_id == text_block::CRAWL_ID && reachable.contains(&node.id)));
   // Adaptive voxelization evaluates the upstream distance at each cell
   // center, not at the caller's position. Move its node-specific helper
   // after all callable prototypes and before callable definitions.
   for n in graph.nodes.iter().filter(|n| reachable.contains(&n.id) && n.module_id == ADAPTIVE_VOXEL_ID) {
    let connection=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(
      &runtime_text_or_factory_english("maker.compiler.validation.connected_distance_field"),
      &[("module", &n.definition().name)]))?;
    let sample=format!("maker_callable_{}_{}",connection.from,connection.from_port);
    let optimized=spatial_acceleration::voxel_helper(n.definition());
    let template=optimized.as_deref().unwrap_or(&n.definition().helpers);
    src.push_str(&template
      .replace("MAKER_VOXEL_SOURCE", &sample)
      .replace("maker_avox_", &format!("maker_avox_{}_",n.id)));
    src.push('\n');
   }
   // Adaptive proximity integration evaluates both distance and color in ray space.
   for n in graph.nodes.iter().filter(|n| reachable.contains(&n.id) && n.module_id == ADAPTIVE_CHROMATIC_ID) {
    let c=graph.input_connection(n.id,0).ok_or_else(||format_named_parameters(
      &runtime_text_or_factory_english("maker.compiler.validation.connected_distance_field"),
      &[("module", &n.definition().name)]))?;
    let distance=callable.reference(c.from,c.from_port,"p","float")?;
    let emission=if let Some(c)=graph.input_connection(n.id,1) {
      callable.reference(c.from,c.from_port,"p","vec3")?
    }else{"vec3(1.0)".to_owned()};
    src.push_str(&n.definition().helpers
      .replace("MAKER_ACP_DISTANCE",&distance)
      .replace("MAKER_ACP_EMISSION",&emission)
      .replace("maker_acp_",&format!("maker_acp_{}_",n.id)));
    src.push('\n');
   }
   // Each chromatic integrator has independent callable fields. The helpers
   // follow all prototypes, so a density adapter can itself sample an SDF.
   for n in graph.nodes.iter().filter(|n| reachable.contains(&n.id) && n.module_id == CHROMATIC_VOLUME_ID) {
    let density=if volumes::input_wire(graph,n.id).is_some(){format!("maker_volume3_density_{}(p)",n.id)}else{
    let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(
      &runtime_text_or_factory_english("maker.compiler.validation.connected_density_field"),
      &[("module", &n.definition().name)]))?;
    callable.reference(c.from,c.from_port,"p","float")? };
    let emission=if let Some(c)=graph.input_connection(n.id,1) {
      callable.reference(c.from,c.from_port,"p","vec3")?
    }else{"vec3(1.0)".to_owned()};
    let absorption=if let Some(c)=graph.input_connection(n.id,2) {
      callable.reference(c.from,c.from_port,"p","vec3")?
    }else{"vec3(1.0)".to_owned()};
    let bundled=if volumes::input_wire(graph,n.id).is_none(){
      (if format==Some(ExportFormat::Native){spatial_acceleration::polygon_ray(graph,n,&callable.definitions,&n.definition().helpers)}else{None})
        .or_else(||spatial_acceleration::bundle(graph,n,&callable.definitions,&n.definition().helpers))
    }else{None};
    let template=bundled.as_deref().unwrap_or(&n.definition().helpers);
    src.push_str(&template
      .replace("MAKER_CVI_DENSITY",&density)
      .replace("MAKER_CVI_EMISSION",&emission)
      .replace("MAKER_CVI_ABSORPTION",&absorption)
      .replace("maker_cvi_",&format!("maker_cvi_{}_",n.id)));
    src.push('\n');
   }
   // Local lights re-evaluate both density and optional occluder at shadow positions.
   for n in graph.nodes.iter().filter(|n| reachable.contains(&n.id) && n.module_id == LOCAL_VOLUME_ID) {
    let density=if volumes::input_wire(graph,n.id).is_some(){format!("maker_volume3_density_{}(p)",n.id)}else{
    let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(
      &runtime_text_or_factory_english("maker.compiler.validation.connected_density_field"),
      &[("module", &n.definition().name)]))?;
    callable.reference(c.from,c.from_port,"p","float")? };
    let occluder=if let Some(c)=graph.input_connection(n.id,1) {
      callable.reference(c.from,c.from_port,"p","float")?
    }else{"1e6".to_owned()};
    let has_occluder=if graph.input_connection(n.id,1).is_some(){"true"}else{"false"};
    let extinction=if local_light_extinction_only(graph,n.id){
      spatial_acceleration::extinction_helper(n.definition())
    }else{None};
    let template=extinction.as_deref().unwrap_or(&n.definition().helpers);
    src.push_str(&template
      .replace("MAKER_LVI_DENSITY",&density)
      .replace("MAKER_LVI_OCCLUDER",&occluder)
      .replace("MAKER_LVI_HAS_OCCLUDER",has_occluder)
      .replace("maker_lvi_",&format!("maker_lvi_{}_",n.id)));
    src.push('\n');
   }
   // Sample true connected fields at each independent spatial query.
   // Prototypes precede all specialized helpers; definitions follow them.
   for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)) {
    let Some((prefix,token))=aesthetic_callable_spec(&n.module_id) else {continue};
    let position=if n.module_id==EDGE_FILTER_ID {"vec3(p,0.0)"}else{"p"};
    let buffered=if n.module_id==EDGE_FILTER_ID{resource_stage.map(|stage|stage.sample(graph,n.id,0)).transpose()?.flatten()}else{None};
    let field=if n.module_id==ENCAPSULATION_ID {
     graph.input_connection(n.id,0).map(|c|field3d_reference(graph,&callable,c)).transpose()?
      .unwrap_or_else(||"length(position)-0.65".to_owned())
    }else if let Some(sample)=buffered{sample}else{
     let c=graph.input_connection(n.id,0).ok_or_else(||format_named_parameters(
      &runtime_text_or_factory_english("maker.compiler.validation.connected_field"),
      &[("module",&n.definition().name)]))?;
     callable.reference(c.from,c.from_port,position,"float")?
    };
    let first_hit=n.module_id==MULTI_SURFACE_ID && multi_surface_first_hit(graph,n.id);
    let template=if first_hit{MSI_FIRST_HIT_HELPER}else{n.definition().helpers.as_str()};
    let mut helper=template.replace(token,&field);
    if n.module_id==EDGE_FILTER_ID {
     let buffered=resource_stage.map(|stage|stage.sample(graph,n.id,1)).transpose()?.flatten();
     let guide=if let Some(sample)=buffered{sample}else if let Some(c)=graph.input_connection(n.id,1){
      callable.reference(c.from,c.from_port,"vec3(p,0.0)","float")?
     }else{"maker_aef_source(p)".to_owned()};
     helper=helper.replace("MAKER_AEF_GUIDE",&guide);
    }
    if n.module_id==ENCAPSULATION_ID {
     for (port,token,position,fallback) in [
      (1,"MAKER_DEC_MATERIAL","position","base"),
      (2,"MAKER_DEC_EMISSION","position","base"),
      (3,"MAKER_DEC_BACKGROUND","p","maker_dec_default_env(p)")
     ] {
      let value=if let Some(c)=graph.input_connection(n.id,port) {
       callable.reference(c.from,c.from_port,position,"vec3")?
      } else {fallback.to_owned()};
      helper=helper.replace(token,&value);
     }
    }
    if n.module_id==AESTHETIC_SPECTRAL {
     let background=if let Some(c)=graph.input_connection(n.id,1) {
      callable.reference(c.from,c.from_port,"p","vec3")?
     }else{"maker_asp_default_env(p)".to_owned()};
     helper=helper.replace("MAKER_ASP_BACKGROUND",&background);
    }
    if n.module_id==MULTI_SURFACE_ID && !first_hit{
     for (port,ty,token,fallback) in [
      (1,"vec3","MAKER_MSI_COLOR","base"),(2,"float","MAKER_MSI_OPACITY","1.0"),
      (3,"float","MAKER_MSI_TRANSMISSION","1.0"),(4,"vec3","MAKER_MSI_TINT","vec3(1.0)")
     ]{
      let sample=if let Some(c)=graph.input_connection(n.id,port){callable.reference(c.from,c.from_port,"p",ty)?}else{fallback.to_owned()};
      helper=helper.replace(token,&sample);
     }
    }
    src.push_str(&helper.replace(prefix,&format!("{prefix}{}_",n.id)));
    src.push('\n');
   }
   for definition in &callable.definitions { src.push_str(definition); }
   for node in graph.nodes.iter().filter(|n| reachable.contains(&n.id) && n.module_id == FIBER_OPTIC_ID) {
    let buffered=resource_stage.map(|stage|stage.sample(graph,node.id,FIBER_TIP_PORT)).transpose()?.flatten();
    let sample = if let Some(sample)=buffered{sample}else{match graph.input_connection(node.id, FIBER_TIP_PORT) {
     Some(c) => callable.reference(c.from, c.from_port, "vec3(p, 0.0)", "vec3")?,
     None => "vec3(0.0)".into(),
    }};
    src.push_str(&format!("vec3 maker_fiber_{}_tip_sample(vec2 p){{return {sample};}}\n", node.id));
   }
  for n in graph.nodes.iter().filter(|n| reachable.contains(&n.id) && n.module_id == DEFORMED_GRID) {
   let field = graph.input_connection(n.id, 0);
   let buffered = resource_stage.is_some() && resources::buffered_input(graph,n.id,0).is_some();
   let sample = if buffered {
    format!("{}(uv)",resources::field_sampler_name(n.id,0))
   } else {
    field.map(|c| format!("maker_field2d_{}_{}(uv)", c.from, c.from_port))
     .unwrap_or_else(|| format!("maker_grid_preset_{}(uv)", n.id))
   };
   let intersection=include_str!("../assets/maker/modules/geometry/height_field_ray_intersection_3d.glsl")
    .replace("MakerHeightHit", "MakerGridHit")
    .replace("maker_height_", "maker_grid_height_")
    .replace("HEIGHT_SAMPLE", "maker_grid_sample_ID");
   src.push_str(&include_str!("../assets/maker/modules/geometry/deformed_grid_surface_3d.glsl")
    .replace("GRID_INTERSECTION", &intersection)
    .replace("GRID_SOURCE", &sample)
    .replace("GRID_HAS_FIELD", if buffered || field.is_some() { "true" } else { "false" })
    .replace("_ID", &format!("_{}", n.id))
    .replace("nID_", &format!("n{}_", n.id)));
  }
  for n in graph.nodes.iter().filter(|n| reachable.contains(&n.id) && n.module_id == HEIGHT_FIELD_INTERSECTION) {
   let connection = graph.input_connection(n.id, 0).ok_or_else(||
    format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.requires_callable"),
     &[("module", &n.definition().name), ("input", &n.definition().inputs[0].name)])
   )?;
   let sample = format!("maker_field2d_{}_{}", connection.from, connection.from_port);
   src.push_str(&include_str!("../assets/maker/modules/geometry/height_field_ray_intersection_3d.glsl")
    .replace("_ID", &format!("_{}", n.id))
    .replace("HEIGHT_SAMPLE", &sample));
  }
  for n in graph.nodes.iter().filter(|n| reachable.contains(&n.id) && matches!(n.module_id.as_str(), INTERNAL_REFLECTION | FRACTURED_DIELECTRIC)) {
   let required = |port: usize| graph.input_connection(n.id, port).ok_or_else(|| {
    format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_input"),
     &[("module", &n.definition().name), ("input", &n.definition().inputs[port].name)])
   });
   let field = required(0)?;
   let background = required(1)?;
   let field = field3d_reference(graph, &callable, field)?;
   let background = callable.reference(background.from, background.from_port, "direction", "vec3")?;
   if n.module_id == FRACTURED_DIELECTRIC {
    src.push_str(&include_str!("../assets/maker/modules/optics/fractured_dielectric_tracer_3d.glsl")
     .replace("_ID", &format!("_{}", n.id))
     .replace("nID_", &format!("n{}_", n.id))
     .replace("FIELD_EXPRESSION", &field)
     .replace("ENVIRONMENT_EXPRESSION", &background));
    continue;
   }
   let edge = graph.input_connection(n.id, 2)
    .map(|connection| field3d_reference(graph, &callable, connection)).transpose()?;
   let shader = include_str!("../assets/maker/modules/optics/internal_reflection_tracer_3d.glsl")
    .replace("_ID", &format!("_{}", n.id))
    .replace("nID_", &format!("n{}_", n.id))
    .replace("HAS_EDGE", if edge.is_some() { "true" } else { "false" })
    .replace("FIELD_EXPRESSION", &field)
    .replace("ENVIRONMENT_EXPRESSION", &background)
    .replace("EDGE_EXPRESSION", edge.as_deref().unwrap_or("0.0"));
   src.push_str(&shader);
  }
  for n in graph.nodes.iter().filter(|n| reachable.contains(&n.id) && n.module_id == GRAVITATIONAL_BENDING) {
   let background = graph.input_connection(n.id, 0).ok_or_else(|| {
    format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_input"),
     &[("module", &n.definition().name), ("input", &n.definition().inputs[0].name)])
   })?;
   let environment = callable.reference(background.from, background.from_port, "sample_direction", "vec3")?;
   src.push_str(&include_str!("../assets/maker/modules/optics/gravitational_ray_bending_3d.glsl")
    .replace("_ID", &format!("_{}", n.id))
    .replace("nID_", &format!("n{}_", n.id))
    .replace("ENVIRONMENT_EXPRESSION", &environment));
  }
  for n in graph.nodes.iter().filter(|n| reachable.contains(&n.id) && n.module_id == LIT_VOLUMETRIC_FOG) {
   let connection = graph.input_connection(n.id, 0).ok_or_else(|| {
    format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_density_field"),
     &[("module", &n.definition().name)])
   })?;
   let density = field3d_reference(graph, &callable, connection)?;
   let occluder = graph.input_connection(n.id, 1)
    .map(|connection| field3d_reference(graph, &callable, connection)).transpose()?;
   src.push_str(&include_str!("../assets/maker/modules/volumetrics/lit_volumetric_fog_3d.glsl")
    .replace("_ID", &format!("_{}", n.id))
    .replace("nID_", &format!("n{}_", n.id))
    .replace("HAS_OCCLUDER", if occluder.is_some() { "true" } else { "false" })
    .replace("DENSITY_EXPRESSION", &density)
    .replace("OCCLUDER_EXPRESSION", occluder.as_deref().unwrap_or("1.0")));
  }
  // A connected scalar field becomes a position-dependent callable evaluation.
  // Unlike a precomputed scalar seed, this expression is evaluated inside each ray step.
  for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)){
   if n.module_id=="screenshaver.fields.traversal" {
    if let Some(c)=graph.input_connection(n.id,0){
     let field=callable.reference(c.from,c.from_port,"sample_position","float")?;
     // Both modes integrate bounded color/opacity along the connected field.
     // Density controls optical depth rather than unbounded additive brightness.
     // No reciprocal-distance amplification: a near-zero field must not white out.
     src.push_str(&format!(r#"vec3 maker_traverse_connected_{id}(vec3 origin,float depth,float density,float speed,float mode){{
      vec3 ray=normalize(vec3(origin.xy,1.25));
      float extent=max(depth,0.001);
      float step_size=extent/16.0;
      float optical_density=max(density,0.0);
      float t=u_time*speed;
      vec3 accumulated=vec3(0.0);
      float transmittance=1.0;
      for(int k=0;k<16;k++){{
       float z=(float(k)+0.5)*step_size;
       vec3 sample_position=vec3(origin.xy,-1.0)+ray*z;
       float field=({field});
       // Mode 0 emphasizes the field's zero crossing; mode 1 gives a
       // broader response to the same connected field, without singularities.
       float narrow=exp(-min(abs(field)*4.0,80.0));
       float broad=exp(-min(abs(field)*1.5,80.0));
       float occupancy=mix(narrow,broad,step(0.5,mode));
       float attenuation=1.0/(1.0+0.25*z*z);
       float opacity=1.0-exp(-min(optical_density*occupancy*attenuation*step_size,80.0));
       vec3 phase=vec3(0.0,2.1,4.2);
       vec3 tint=0.5+0.5*cos(phase+t*0.4+z*2.0+field*0.5);
       accumulated+=transmittance*opacity*tint;
       transmittance*=1.0-opacity;
      }}
      return accumulated;
     }}
"#,id=n.id));
    }
   }
  }
 // Generate per-node field resampling for temporal frequency layering.
 for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)) {
  if n.module_id=="screenshaver.fields.temporal_frequency_layering_3d" {
   let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_scalar_field"), &[("module", &n.definition().name)]))?;
   let field=callable.reference(c.from,c.from_port,"sample_position","float")?;
   let id=n.id;
   src.push_str(&format!(r#"
float maker_temporal_layers_{id}(vec3 position,float layers,float spatialScale,float temporalScale,float decay,float speed){{
 vec3 spatial=position;
 float phase=u_time*speed;
 float amplitude=1.0;
 float total=0.0;
 float weight=0.0;
 int count=int(clamp(floor(layers+0.5),1.0,8.0));
 for(int k=0;k<8;k++){{
  if(k>=count)break;
  vec3 sample_position=spatial+vec3(0.0,0.0,phase);
  total+=({field})*amplitude;
  weight+=amplitude;
  spatial*=spatialScale;
  phase*=temporalScale;
  amplitude*=clamp(decay,0.0,1.0);
 }}
 return total/max(weight,1e-8);
}}
"#));
  }
 }
  // Independent bounded traversal of a connected, position-dependent scalar field.
  for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)) {
   if n.module_id=="screenshaver.fields.adaptive_procedural_ray_traversal" {
    let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_input"), &[("module", &n.definition().name), ("input", "Field 3D")]))?;
    let source=graph.node(c.from).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.adaptive_traversal_field_source_missing"))?;
    let (scalar,dimension)=source.callable_spec().ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.adaptive_traversal_requires_a_position_dependent_scalar_field_3d"))?;
    if dimension!="field3d" || source.callable_output_index()!=Some(c.from_port) {
     return Err(runtime_text_or_factory_english("maker.compiler.validation.adaptive_traversal_requires_a_field_3d_callable_output"));
    }
    let field=callable.reference(c.from,scalar,"sample_position","float")?;
    let id=n.id;
    src.push_str(&format!(r#"
void maker_adaptive_traverse_{id}(vec3 origin,vec3 direction,out float intensity,out float travelled,out vec3 endPosition,out float transmission,out float minimumSample,out vec3 closestPosition){{
 intensity=0.0;travelled=0.0;endPosition=origin;transmission=1.0;
 minimumSample=-1.0;closestPosition=origin;
 float dirLen=length(direction);
 if(dirLen<1e-8)return;
 vec3 ray=direction/dirLen;
 float extent=max(u_n{id}_max_distance,0.0);
 float low=max(u_n{id}_min_step,0.0001);
 float high=max(u_n{id}_max_step,low);
 float adapt=clamp(u_n{id}_adaptivity,0.0,1.0);
 int limit=int(clamp(floor(u_n{id}_max_steps+0.5),1.0,96.0));
 for(int k=0;k<96;k++){{
  if(k>=limit || travelled>=extent || transmission<0.001)break;
  vec3 sample_position=origin+ray*travelled;
  float sampleValue={field};
  if(isnan(sampleValue)||isinf(sampleValue))break;
  float sampleDistance=abs(sampleValue);
  if(minimumSample<0.0 || sampleDistance<minimumSample){{
   minimumSample=sampleDistance;
   closestPosition=sample_position;
  }}
  float response=exp(-min(sampleDistance*max(u_n{id}_response_sharpness,0.0001),80.0));
  float desired=mix(high,mix(high,low,response),adapt);
  float stride=min(clamp(desired,low,high),extent-travelled);
  if(stride<=0.0)break;
  float alpha=1.0-exp(-min(max(u_n{id}_opacity_gain,0.0)*response*stride,80.0));
  intensity+=transmission*alpha;
  transmission*=1.0-alpha;
  travelled+=stride;
 }}
 endPosition=origin+ray*travelled;
}}
"#));
   }
  }
 // Project repeated ring outlines along a connected pair of callable scalar paths.
 for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)) {
  if n.module_id=="screenshaver.fields.repeated_ring_accumulation" {
   let mut fields=Vec::new();
   for index in 0..2 {
    let c=graph.input_connection(n.id,index).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.ring_paths_required"))?;
    let source=graph.node(c.from).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.repeated_ring_path_source_missing"))?;
    let (scalar,dimension)=source.callable_spec().ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.repeated_ring_path_must_be_a_callable_scalar_field"))?;
    if dimension!="field3d" || source.callable_output_index()!=Some(c.from_port){return Err(runtime_text_or_factory_english("maker.compiler.validation.repeated_ring_path_must_be_field_3d"))}
    fields.push(callable.reference(c.from,scalar,"sample_position","float")?);
   }
   let id=n.id;
   src.push_str(&format!(r#"
void maker_repeated_rings_{id}(vec2 uv,vec3 camera,out vec3 color,out float intensity,out vec2 lastCenter){{
 color=vec3(0.0);intensity=0.0;lastCenter=vec2(0.0);
 int count=int(clamp(floor(u_n{id}_ring_count+0.5),1.0,128.0));
 float spacing=max(u_n{id}_depth_spacing,0.0001);
 float focal=max(u_n{id}_focal_length,0.0001);
 float lineWidth=max(u_n{id}_line_width,0.00001);
 for(int k=0;k<128;k++){{
  if(k>=count)break;
  float depth=max(u_n{id}_start_depth,0.0001)+float(k)*spacing;
  float worldDepth=camera.z+depth;
  vec3 sample_position=vec3(0.0,0.0,worldDepth);
  float px={xfield};float py={yfield};
  if(isnan(px)||isinf(px)||isnan(py)||isinf(py))continue;
  vec2 projected=(vec2(px,py)-camera.xy)*focal/depth;
  float projectedRadius=max(u_n{id}_ring_radius,0.0001)*focal/depth;
  float edge=abs(length(uv-projected)-projectedRadius);
  float weight=exp(-min(edge/lineWidth,80.0))/(1.0+depth*depth);
  float phase=worldDepth*0.15;
  vec3 tint=0.5+0.5*cos(vec3(0.0,2.0943951,4.1887902)+phase);
  color+=tint*weight*max(u_n{id}_brightness,0.0);
  intensity+=weight*max(u_n{id}_brightness,0.0);
  lastCenter=projected;
 }}
 color=vec3(1.0)-exp(-max(color,vec3(0.0))*max(u_n{id}_exposure,0.0));
 intensity=1.0-exp(-max(intensity,0.0)*max(u_n{id}_exposure,0.0));
}}
"#,xfield=fields[0],yfield=fields[1]));
  }
 }
 // Generate a bounded Beer-Lambert volume integrator for each connected density field.
 for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)) {
  if n.module_id=="screenshaver.fields.volume_density_ray_integrator" {
   let field=if volumes::input_wire(graph,n.id).is_some(){format!("maker_volume3_density_{}(sample_position)",n.id)}else{
   let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_density_field"), &[("module", &n.definition().name)]))?;
   callable.reference(c.from,c.from_port,"sample_position","float")? };
   let id=n.id;
   src.push_str(&format!(r#"
vec4 maker_volume_integrate_{id}(vec3 origin,vec3 direction,vec3 emission,float distance,float extinction,float gain,float samples,float altitudeBlend,float altitudeBase,float altitudeSpan,vec3 upperColor){{
 float directionLength=length(direction);
 if(directionLength<1e-8)return vec4(0.0,0.0,0.0,1.0);
 vec3 ray=direction/directionLength;
 float extent=max(distance,0.0);
 int count=int(clamp(floor(samples+0.5),1.0,64.0));
 float stepSize=extent/float(count);
 float transmission=1.0;
 vec3 accumulated=vec3(0.0);
 for(int k=0;k<64;k++){{
  if(k>=count || transmission<0.001)break;
  vec3 sample_position=origin+ray*((float(k)+0.5)*stepSize);
  float rho=max({field},0.0);
  float alpha=1.0-exp(-min(rho*max(extinction,0.0)*stepSize,80.0));
  vec3 sample_color=emission;
  if(altitudeBlend>0.0){{
   float altitude=clamp((sample_position.y-altitudeBase)/max(altitudeSpan,0.01),0.0,1.0);
   sample_color=mix(emission,upperColor,altitude*clamp(altitudeBlend,0.0,1.0));
  }}
  accumulated+=transmission*alpha*max(sample_color,vec3(0.0))*max(gain,0.0);
  transmission*=1.0-alpha;
 }}
 return vec4(accumulated,transmission);
}}
"#));
  }
 }
 // Generate an independent signed-distance ray marcher for each SDF node.
 for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)) {
  if n.module_id=="screenshaver.fields.sdf_raymarch" {
   let c=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_distance_field"), &[("module", &n.definition().name)]))?;
   let field=callable.reference(c.from,c.from_port,"sample_position","float")?;
   let camera=if let Some(c)=graph.input_connection(n.id,1){callable.reference(c.from,c.from_port,"vec3(0.0,0.0,camera_z)","vec2")?}else{"vec2(0.0)".into()};
   let id=n.id;
   src.push_str(&format!(r#"
float maker_sdf_{id}(vec3 sample_position){{return {field};}}
vec3 maker_sdf_normal_{id}(vec3 p,float e){{
 vec2 h=vec2(e,0.0);
 return normalize(vec3(maker_sdf_{id}(p+h.xyy)-maker_sdf_{id}(p-h.xyy),maker_sdf_{id}(p+h.yxy)-maker_sdf_{id}(p-h.yxy),maker_sdf_{id}(p+h.yyx)-maker_sdf_{id}(p-h.yyx)));
}}
vec3 maker_sdf_render_{id}(vec2 uv,float speed,float maxDistance,float epsilon,float stepScale,float fov,float glowFalloff,float glowGain,vec3 externalOrigin,vec3 externalDirection,float cameraSource,out vec3 surfaceNormal,out float surfaceAO,out float surfaceCurvature,out float rayGlow,out vec3 hitPosition,out vec3 incomingDirection,out float hitMask){{
 surfaceNormal=vec3(0.0,0.0,1.0); surfaceAO=1.0; surfaceCurvature=0.0; rayGlow=0.0; hitPosition=vec3(0.0); incomingDirection=vec3(0.0); hitMask=0.0;
 // Bounded, periodic camera travel: preserve the original view at t=0,
 // but never advance beyond origin-centered SDF geometry while looking +Z.
 // Negative Z keeps the camera on the approach side of the scene.
 float camera_z=-1.5*abs(sin(u_time*speed));
 vec2 camera_xy={camera};
 vec3 ro=vec3(camera_xy,camera_z);
 vec3 rd=normalize(vec3(uv*fov,1.0));
 // Preserve legacy behavior unless the user explicitly selects External Camera.
 // Guard invalid directions deterministically without producing NaNs.
 if(cameraSource>=0.5 && dot(externalDirection,externalDirection)>1e-12){{
  ro=externalOrigin;
  rd=normalize(externalDirection);
 }}
 incomingDirection=rd;
 float t=0.03;
 for(int i=0;i<128;i++){{
  vec3 p=ro+rd*t;
  float d=maker_sdf_{id}(p);
  rayGlow+=exp(-abs(d)*max(glowFalloff,0.001))*glowGain;
  if(abs(d)<epsilon){{
   float e=max(epsilon*3.0,0.003);
   vec3 nor=maker_sdf_normal_{id}(p,e);
   surfaceNormal=nor;
   hitPosition=p; hitMask=1.0;
   float occ=0.0;
   for(int j=1;j<=5;j++){{
    float h=0.045*float(j);
    occ+=max(h-maker_sdf_{id}(p+nor*h),0.0)/(h*float(j));
   }}
   surfaceAO=clamp(1.0-occ*0.55,0.0,1.0);
   float curvatureStep=max(e*3.0,0.02);
   vec3 dx=vec3(curvatureStep,0.0,0.0);
   vec3 dy=vec3(0.0,curvatureStep,0.0);
   vec3 dz=vec3(0.0,0.0,curvatureStep);
   float laplace=(maker_sdf_{id}(p+dx)+maker_sdf_{id}(p-dx)+maker_sdf_{id}(p+dy)+maker_sdf_{id}(p-dy)+maker_sdf_{id}(p+dz)+maker_sdf_{id}(p-dz)-6.0*maker_sdf_{id}(p))/(curvatureStep*curvatureStep);
   surfaceCurvature=clamp(laplace*0.025,-1.0,1.0);
   vec3 lightDir=normalize(vec3(0.55,0.85,-0.65));
   float diffuse=max(dot(nor,lightDir),0.0);
   float ambient=0.18+0.20*max(nor.y,0.0);
   float fog=exp(-t*0.024);
   return mix(vec3(0.012,0.018,0.035),vec3(0.48,0.65,0.88)*(ambient+0.85*diffuse),fog);
  }}
  if(t>maxDistance)break;
  t+=max(abs(d)*stepScale,epsilon*0.7);
 }}
 return vec3(0.012,0.018,0.035);
}}
"#));
  }
 }
 // Bounded single-path optical traversal: only emitted for an active optical node.
 for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)) {
  if n.module_id=="screenshaver.lighting.layered_refractive_boundary_traversal" {
   let field_conn=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_input"), &[("module", &n.definition().name), ("input", "Distance Field")]))?;
   let bg_conn=graph.input_connection(n.id,1).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_input"), &[("module", &n.definition().name), ("input", "Background")]))?;
   let source=graph.node(field_conn.from).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.layered_source"))?;
   let (scalar,dimension)=source.callable_spec().ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.layered_scalar"))?;
   if dimension!="field3d" || source.callable_output_index()!=Some(field_conn.from_port){
    return Err(runtime_text_or_factory_english("maker.compiler.validation.layered_field"));
   }
   let field=callable.reference(field_conn.from,scalar,"sample_position","float")?;
   let background=callable.reference(bg_conn.from,bg_conn.from_port,"sample_direction","vec3")?;
   let id=n.id;
   src.push_str(&format!(r#"
float maker_layer_sdf_{id}(vec3 sample_position){{return {field};}}
vec3 maker_layer_background_{id}(vec3 sample_direction){{return {background};}}
vec3 maker_layer_normal_{id}(vec3 p,float e){{
 vec3 dx=vec3(e,0.0,0.0),dy=vec3(0.0,e,0.0),dz=vec3(0.0,0.0,e);
 vec3 g=vec3(maker_layer_sdf_{id}(p+dx)-maker_layer_sdf_{id}(p-dx),
             maker_layer_sdf_{id}(p+dy)-maker_layer_sdf_{id}(p-dy),
             maker_layer_sdf_{id}(p+dz)-maker_layer_sdf_{id}(p-dz));
 return length(g)>1e-7?normalize(g):vec3(0.0,0.0,-1.0);
}}
vec3 maker_layer_render_{id}(vec2 uv){{
 vec3 ro=vec3(0.0,0.0,u_n{id}_camera_z);
 vec3 rd=normalize(vec3(uv,1.0));
 float eps=max(u_n{id}_epsilon,0.001);
 float maxDistance=max(u_n{id}_max_distance,2.0);
 float ior=max(u_n{id}_ior,1.0);
 int limit=int(clamp(floor(u_n{id}_max_boundaries+0.5),1.0,4.0));
 float travelled=0.0;
 float throughput=1.0;
 vec3 attenuation=vec3(1.0);
 // A single path, with a finite total SDF evaluation budget (4*48 march steps).
 for(int boundary=0;boundary<4;boundary++){{
  if(boundary>=limit || throughput<0.002 || travelled>=maxDistance)break;
  float t=0.0;
  bool hit=false;
  vec3 p=ro;
  for(int stepIndex=0;stepIndex<48;stepIndex++){{
   p=ro+rd*t;
   float d=maker_layer_sdf_{id}(p);
   if(abs(d)<=eps){{hit=true;break;}}
   // Safe signed-distance step, including travel inside the object.
   float stepLength=max(abs(d)*0.75,eps*0.75);
   if(travelled+t+stepLength>maxDistance)break;
   t+=stepLength;
  }}
  if(!hit){{
   float remaining=max(maxDistance-travelled,0.0);
   if(maker_layer_sdf_{id}(ro)<-eps)
    attenuation*=exp(-max(u_n{id}_absorption,0.0)*remaining*(vec3(1.0)-clamp(u_n{id}_tint,0.0,1.0)+vec3(0.05)));
   return clamp(maker_layer_background_{id}(rd)*attenuation*throughput,0.0,1.0);
  }}
  float startInside=maker_layer_sdf_{id}(ro);
  if(startInside<-eps)
   attenuation*=exp(-max(u_n{id}_absorption,0.0)*t*(vec3(1.0)-clamp(u_n{id}_tint,0.0,1.0)+vec3(0.05)));
  travelled+=t;
  vec3 outward=maker_layer_normal_{id}(p,max(eps*2.0,0.002));
  bool entering=dot(rd,outward)<0.0;
  vec3 normal=entering?outward:-outward;
  float eta=entering?1.0/ior:ior;
  float cosine=clamp(-dot(rd,normal),0.0,1.0);
  float f0=pow((ior-1.0)/(ior+1.0),2.0);
  float fresnel=f0+(1.0-f0)*pow(1.0-cosine,5.0);
  vec3 transmitted=refract(rd,normal,eta);
  bool totalInternal=dot(transmitted,transmitted)<1e-8;
  if(totalInternal){{rd=normalize(reflect(rd,normal));}}
  else{{rd=normalize(transmitted);throughput*=1.0-fresnel;}}
  // Offset beyond the interface to avoid self-intersections; keep this distance bounded.
  float offset=eps*3.0;
  ro=p+rd*offset;
  travelled+=offset;
 }}
 return clamp(maker_layer_background_{id}(rd)*attenuation*throughput,0.0,1.0);
}}
"#));
  }
 }
 // Optical sampling: evaluate the connected background at the actual ray direction.
 for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)) {
  if n.module_id=="screenshaver.lighting.refractive_surface" {
   let field_conn=graph.input_connection(n.id,0).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_input"), &[("module", &n.definition().name), ("input", "Distance Field")]))?;
   let bg_conn=graph.input_connection(n.id,1).ok_or_else(|| format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_input"), &[("module", &n.definition().name), ("input", "Background")]))?;
   let field=callable.reference(field_conn.from,field_conn.from_port,"sample_position","float")?;
   let background=callable.reference(bg_conn.from,bg_conn.from_port,"sample_direction","vec3")?;
   let id=n.id;
   src.push_str(&format!(r#"
float maker_optical_sdf_{id}(vec3 sample_position){{return {field};}}
vec3 maker_optical_background_{id}(vec3 sample_direction){{return {background};}}
vec3 maker_optical_render_{id}(vec2 uv){{
 vec3 ro=vec3(0.0,0.0,u_n{id}_camera_z);
 vec3 rd=normalize(vec3(uv,1.0));
 float t=0.0;
 for(int k=0;k<96;k++){{
  if(t>u_n{id}_max_distance)break;
  vec3 p=ro+rd*t;
  float d=maker_optical_sdf_{id}(p);
  if(abs(d)<u_n{id}_epsilon){{
   float e=max(u_n{id}_epsilon*2.0,0.002);
   vec3 dx=vec3(e,0.0,0.0),dy=vec3(0.0,e,0.0),dz=vec3(0.0,0.0,e);
   vec3 nor=normalize(vec3(
    maker_optical_sdf_{id}(p+dx)-maker_optical_sdf_{id}(p-dx),
    maker_optical_sdf_{id}(p+dy)-maker_optical_sdf_{id}(p-dy),
    maker_optical_sdf_{id}(p+dz)-maker_optical_sdf_{id}(p-dz)));
   vec3 refracted=refract(rd,nor,u_n{id}_refraction_ratio);
   if(dot(refracted,refracted)<0.00001)refracted=reflect(rd,nor);
   float fade=smoothstep(0.0,max(u_n{id}_fade_distance,0.001),t);
   return maker_optical_background_{id}(normalize(refracted))*fade;
  }}
  t+=max(abs(d)*u_n{id}_step_scale,u_n{id}_epsilon*0.7);
 }}
 return maker_optical_background_{id}(rd);
}}
"#));
  }
 }
 // One bounded, nonrecursive reflected SDF traversal per reachable reflection node.
 for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)) {
  if n.module_id=="screenshaver.lighting.secondary_sdf_reflection_trace" {
   let c=graph.input_connection(n.id,0).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.secondary_reflection_requires_connected_distance_field"))?;
   let source=graph.node(c.from).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.secondary_reflection_source_missing"))?;
   let (scalar,dimension)=source.callable_spec().ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.secondary_reflection_requires_callable_sdf"))?;
   if dimension!="field3d" || source.callable_output_index()!=Some(c.from_port){return Err(runtime_text_or_factory_english("maker.compiler.validation.secondary_reflection_requires_a_field3d_callable_output"))}
   let field=callable.reference(c.from,scalar,"sample_position","float")?;
   let id=n.id;
   src.push_str(&format!(r#"
float maker_reflection_sdf_{id}(vec3 sample_position){{return {field};}}
vec3 maker_reflection_trace_{id}(vec3 hitPosition,vec3 surfaceNormal,vec3 incomingDirection,float primaryHit,out float secondaryHit,out float secondaryDistance){{
 secondaryHit=0.0; secondaryDistance=-1.0;
 if(primaryHit<0.5 || dot(surfaceNormal,surfaceNormal)<1e-10 || dot(incomingDirection,incomingDirection)<1e-10)return u_n{id}_miss_color;
 vec3 n=normalize(surfaceNormal);
 vec3 incoming=normalize(incomingDirection);
 vec3 ray=normalize(reflect(incoming,n));
 float eps=max(u_n{id}_epsilon,0.0005);
 float bias=max(u_n{id}_surface_bias,eps*2.0);
 vec3 origin=hitPosition+ray*bias;
 float travelled=0.0;
 float extent=max(u_n{id}_max_distance,eps);
 int limit=int(clamp(floor(u_n{id}_max_steps+0.5),1.0,48.0));
 for(int i=0;i<48;i++){{
  if(i>=limit || travelled>extent)break;
  vec3 sample_position=origin+ray*travelled;
  float d=maker_reflection_sdf_{id}(sample_position);
  if(isnan(d)||isinf(d))break;
  if(abs(d)<=eps){{
   secondaryHit=1.0; secondaryDistance=travelled+bias;
   float shade=0.35+0.65*max(dot(normalize(vec3(0.45,0.8,-0.35)),n),0.0);
   float fade=exp(-max(u_n{id}_attenuation,0.0)*secondaryDistance);
   return mix(u_n{id}_miss_color,u_n{id}_hit_color*shade,fade)*clamp(u_n{id}_strength,0.0,1.0);
  }}
  travelled+=max(abs(d)*0.75,eps*0.75);
 }}
 return u_n{id}_miss_color;
}}
"#));
  }
 }
 if let Some(id)=capture_caustic{
  let node=graph.node(id).ok_or_else(||runtime_text_or_factory_english("maker.optics.refractive_caustics.limit"))?;
  let field=graph.input_connection(id,0).map(|c|callable.reference(c.from,c.from_port,"q","float")).transpose()?;
  src.push_str(&caustic_export::trace_tail(node,field,format));
  return Ok(src);
 }
 if watermark {src.push_str(&crate::maker_watermark::helpers());}
 if format==Some(ExportFormat::Shadertoy){
  src.push_str("void mainImage(out vec4 fragColor, in vec2 fragCoord){\n  vec2 maker_uv=(fragCoord-u_viewport_origin-0.5*u_resolution)/max(u_resolution.y,1.0);\n");
 }else{
  src.push_str("void main(){\n  vec2 maker_uv=(gl_FragCoord.xy-u_viewport_origin-0.5*u_resolution)/max(u_resolution.y,1.0);\n");
 }
 if isf_cell_atlas {
  src.push_str("  if (PASSINDEX == 0) { fragColor = maker_cell_atlas_value(gl_FragCoord.xy); return; }\n");
  src.push_str("  int maker_pass_index = PASSINDEX - 1;\n");
 } else if isf_flock.is_some() || isf_color || isf_vortex || isf_slime || isf_feedback_state || isf_feedback_pair {
  src.push_str("  int maker_pass_index = PASSINDEX;\n");
 }
 if isf_flock.is_some() {
  src.push_str("  if (maker_pass_index == 0) { fragColor = maker_isf_flock_state(gl_FragCoord.xy); return; }\n");
  src.push_str("  if (maker_pass_index == 1) { fragColor = maker_isf_flock_tiles(gl_FragCoord.xy); return; }\n");
  if let Some(connection) = isf_flock_shape {
   src.push_str("  if (maker_pass_index == 2) {\n    maker_uv *= 1.5;\n");
   emit(graph, connection.from, &reachable, &mut HashSet::new(), &mut src)?;
   src.push_str(&format!("    fragColor = vec4(clamp(v{}_p{}, 0.0, 1.0), 1.0);\n    return;\n  }}\n",
    connection.from, connection.from_port));
  }
 }
 if isf_color {
  src.push_str("  if (maker_pass_index == 0) {\n");
  if let Some(connection) = isf_color_emitter {
   emit(graph, connection.from, &reachable, &mut HashSet::new(), &mut src)?;
   src.push_str(&format!("    fragColor = vec4(clamp(v{}_p{}, 0.0, 1.0), 1.0);\n",
    connection.from, connection.from_port));
  } else {
   src.push_str("    maker_isf_emitter_demo(fragColor, gl_FragCoord.xy);\n");
  }
  src.push_str("    return;\n  }\n");
  src.push_str("  if (maker_pass_index == 1) { fragColor = maker_isf_history_update(gl_FragCoord.xy); return; }\n");
 }
 if isf_vortex {
  src.push_str("  if (maker_pass_index == 0) { fragColor = vortexUpdate(gl_FragCoord.xy, float(FRAMEINDEX), 0.025 * VORTEX_SPEED * clamp(TIMEDELTA * 30.0, 0.0, 2.0)); return; }\n");
  let raster_pass = if let Some(connection) = vortex_shape {
   src.push_str("  if (maker_pass_index == 1) {\n    maker_uv *= 1.5;\n");
   emit(graph, connection.from, &reachable, &mut HashSet::new(), &mut src)?;
   src.push_str(&format!("    fragColor = vec4(clamp(v{}_p{}, 0.0, 1.0), 1.0);\n    return;\n  }}\n",
    connection.from, connection.from_port));
   2
  } else { 1 };
  src.push_str(&format!("  if (maker_pass_index == {raster_pass}) {{ fragColor = vortexRaster(gl_FragCoord.xy); return; }}\n"));
 }
 if isf_slime {
  src.push_str("  if (maker_pass_index == 0) { fragColor = maker_isf_slime_agents(gl_FragCoord.xy); return; }\n");
  src.push_str("  if (maker_pass_index == 1) { fragColor = maker_isf_slime_trails(gl_FragCoord.xy); return; }\n");
 }
 if isf_feedback_state {
  src.push_str("  if (maker_pass_index == 0) { fragColor = maker_isf_state_update(gl_FragCoord.xy); return; }\n");
 }
 if isf_feedback_pair {
  src.push_str("  if (maker_pass_index == 0) { fragColor = maker_isf_feedback_update(gl_FragCoord.xy); return; }\n");
 }
 if stamp { src.push_str("  maker_uv *= 1.5 * u_resolution.y / max(min(u_resolution.x, u_resolution.y), 1.0);\n"); }
 if let Some(capture)=resource_stage.and_then(|stage|stage.capture){
  match capture {
   resources::CaptureOutput::Value{node:id,port,payload}=>{
    emit_requested(graph,id,&reachable,&mut emitted,&mut src,&[port])?;
    match payload {
     resources::BufferPayload::LinearRgb|resources::BufferPayload::SignedNormal3D=>src.push_str(&format!("  fragColor=vec4(v{id}_p{port},1.0);\n")),
     resources::BufferPayload::Offset2D|resources::BufferPayload::SurfaceGradient2D=>src.push_str(&format!("  fragColor=vec4(v{id}_p{port},0.0,1.0);\n")),
     resources::BufferPayload::Scalar if graph.node(id).is_some_and(|n|n.module_id==resources::SCALAR_COMP_ID)
          && resources::temporal_active(graph) =>src.push_str(&format!("  float maker_scalar_state=v{id}_p{port};\n  fragColor=vec4((isnan(maker_scalar_state)||isinf(maker_scalar_state))?0.0:maker_scalar_state,0.0,0.0,1.0);\n")),
     resources::BufferPayload::Scalar|resources::BufferPayload::Height|resources::BufferPayload::Mask=>src.push_str(&format!("  fragColor=vec4(v{id}_p{port},0.0,0.0,1.0);\n")),
     _=>return Err(runtime_text_or_factory_english("maker.resource.plan")),
    }
   }
   resources::CaptureOutput::IndexedMesh{node:id}=>{
    let stage=resource_stage.ok_or_else(||runtime_text_or_factory_english("maker.resource.plan"))?;
    src.push_str(&meshes::capture_source(graph,id,stage)?);
   }
   resources::CaptureOutput::VolumeDensity{node:id,port}=>{
    let density=callable.reference(id,port,"maker_volume3_world(gl_FragCoord.xy)","float")?;
    src.push_str(&format!("  float rho={density};\n  fragColor=vec4((isnan(rho)||isinf(rho))?0.0:max(rho,0.0),0.0,0.0,1.0);\n"));
   }
   resources::CaptureOutput::WarpedRgb{node:id,coordinate}=>{
    emit_requested(graph,id,&reachable,&mut emitted,&mut src,&[coordinate])?;
    let stage=resource_stage.ok_or_else(||runtime_text_or_factory_english("maker.resource.plan"))?;
    let sample=stage.warped_rgb_sample(graph,id)?;
    src.push_str(&format!("  vec2 p=v{id}_p{coordinate};\n  fragColor=vec4((any(isnan(p))||any(isinf(p)))?vec3(0.0):{sample},1.0);\n"));
   }
   resources::CaptureOutput::ScenePair{node:id,color,depth,hit}=>{
    emit_requested(graph,id,&reachable,&mut emitted,&mut src,&[color,depth,hit])?;
    src.push_str(&format!("  float maker_scene_depth=v{id}_p{depth};\n  if(v{id}_p{hit}<0.5||isnan(maker_scene_depth)||isinf(maker_scene_depth)||maker_scene_depth<=0.0) maker_scene_depth=1e6;\n  fragColor=vec4(v{id}_p{color},clamp(maker_scene_depth,0.0001,1e6));\n"));
   }
  }
 }else if let Some((stage,node))=resource_stage.and_then(|stage|defocus_nodes(graph).next().map(|node|(stage,node))){
  let id=node.id;
  let channel=stage.channel(graph,id,0)?.ok_or_else(||runtime_text_or_factory_english("maker.resource.scene_pair_required"))?;
  src.push_str(&format!("  fragColor=vec4(clamp(maker_dof_resolve(iChannel{channel},gl_FragCoord.xy/max(u_resolution,vec2(1.0)),u_n{id}_focus,u_n{id}_aperture,u_n{id}_radius,u_n{id}_blades,u_n{id}_rotation,u_n{id}_aspect,u_n{id}_samples,u_n{id}_chromatic,u_n{id}_tolerance),0.0,1.0),1.0);\n"));
 }else if let Some(id)=capture_depth{
  let color=graph.input_connection(id,0).ok_or_else(||runtime_text_or_factory_english("maker.compiler.validation.missing_default"))?;
  let depth=graph.input_connection(id,1).ok_or_else(||runtime_text_or_factory_english("maker.compiler.validation.missing_default"))?;
  emit(graph,color.from,&reachable,&mut emitted,&mut src)?;
  emit(graph,depth.from,&reachable,&mut emitted,&mut src)?;
  src.push_str(&format!("  float maker_scene_depth=v{}_p{};\n  if(isnan(maker_scene_depth)||isinf(maker_scene_depth)) maker_scene_depth=1e6;\n  fragColor=vec4(clamp(v{}_p{},0.0,1.0),clamp(maker_scene_depth,0.0001,1e6));\n",depth.from,depth.from_port,color.from,color.from_port));
 }else if resource_stage.is_some() && resources::buffered_input(graph,out.id,0).is_some(){
  let name=resources::value_sampler_name(out.id,0);
  src.push_str(&format!("  fragColor=vec4(clamp({name}(maker_uv),0.0,1.0),1.0);\n"));
 }else if graph.input_connection(out.id,0).is_some(){
  let c=graph.input_connection(out.id,0).unwrap();emit(graph,c.from,&reachable,&mut emitted,&mut src)?;
  src.push_str(&format!("  fragColor=vec4(clamp(v{}_p{},0.0,1.0),1.0);\n",c.from,c.from_port));
 }else{src.push_str("  fragColor=vec4(0.015,0.02,0.04,1.0);\n")}
 if watermark {src.push_str(crate::maker_watermark::composite(format.expect("file export format")));}
 src.push_str("}\n");
 if let Some(node) = exported_flock.filter(|_| format == Some(ExportFormat::Native)) {
  src.push_str("// Screenshaver-Multipass-v1: ");
  src.push_str(&multipass_export::native_manifest(node, flock_stamp_source(graph, node.id, Some(ExportFormat::Native))?.as_deref()).to_string());
  src.push('\n');
 }
 if let Some(node) = exported_feedback.filter(|_| format == Some(ExportFormat::Native)) {
  src.push_str("// Screenshaver-Multipass-v1: ");
  let emitter = feedback_emitter_source(graph, node, ExportFormat::Native)?;
  src.push_str(&feedback_export::native_manifest(node, emitter.as_deref()).to_string());
  src.push('\n');
 }
 Ok(src)
}
fn substitute(template:&str,bindings:&std::collections::HashMap<String,String>)->Result<String,String>{
 let mut result=String::new();let mut chars=template.chars().peekable();
 while let Some(ch)=chars.next(){
  if ch=='{'{
   let mut key=String::new();let mut closed=false;
   for c in chars.by_ref(){if c=='}'{closed=true;break}key.push(c)}
   if !closed{return Err(runtime_text_or_factory_english("maker.compiler.validation.unclosed_glsl_placeholder"))}
   result.push_str(bindings.get(&key).ok_or_else(||format!("Unknown GLSL placeholder: {key}"))?);
  }else if ch=='}'{return Err(runtime_text_or_factory_english("maker.compiler.validation.unexpected_glsl_closing_brace"))}
  else{result.push(ch)}
 }
 Ok(result)
}
// Select the first connected diagnostic input in a fixed priority order.
// No calibration parameters or runtime switching are required.
fn universal_preview_expression(graph:&Graph,id:NodeId)->String {
 for port in [6usize,5,3,2,1,0,4] {
  if graph.input_connection(id,port).is_some() {
   let c=graph.input_connection(id,port).expect("connected diagnostic input");
   let value=if port==5 || port==6 {
    let function=if port==5 {format!("maker_field2d_{}_{}",c.from,c.from_port)}
     else {format!("maker_callable_{}_{}",c.from,graph.node(c.from).and_then(|n|n.callable_spec()).map(|x|x.0).unwrap_or(c.from_port))};
    let position=if port==5 {format!("vec2(u_n{id}_uv_x,u_n{id}_uv_y)")}
     else {format!("vec3(u_n{id}_sample_x,u_n{id}_sample_y,u_n{id}_sample_z)")};
    format!("{function}({position})")
   } else {format!("v{}_p{}",c.from,c.from_port)};
   return match port {
    5 | 6 => format!("maker_universal_signed({value})"),
    3 => value,
    2 => format!("clamp(0.5+0.5*({value}),0.0,1.0)"),
    1 => format!("clamp(vec3(0.5+0.5*({value}),0.5),0.0,1.0)"),
    0 => format!("vec3(clamp({value},0.0,1.0))"),
    _ => format!("maker_universal_signed({value})"),
   };
  }
 }
 "maker_universal_color(maker_uv)".into()
}
fn field3d_reference(
 graph: &Graph, callable: &CallableGenerator<'_>, connection: crate::maker_graph::Connection,
) -> Result<String, String> {
 let source = graph.node(connection.from)
  .ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.missing_callable_source"))?;
 if source.module_id == "screenshaver.test.universal_test" {
  return callable.reference(connection.from, connection.from_port, "position", "field3d");
 }
 let (scalar, _) = source.callable_spec()
  .ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.callable_source_is_not_position_dependent"))?;
 callable.reference(connection.from, scalar, "position", "float")
}

// Resolve official optional-input sentinels directly from node parameters.
fn disconnected_input(module: &str, port: &crate::maker_module::Port, id: NodeId) -> String {
 let key = port.id.as_str();
 match (module, key, port.default.as_str()) {
  // Disabled motion is independent of the host clock. Keep explicit Time
  // connections intact and check controls in GLSL (live preview parameters
  // can be uniforms; native capture constants fold the unused clock away).
  ("screenshaver.geometry.modular_cardioid_web_2d","time","u_time") =>
    format!("((u_n{id}_sweep==0.0 && u_n{id}_offset_speed==0.0 && u_n{id}_spin==0.0)?0.0:u_time)"),
  ("screenshaver.coordinates.marbling_tine_and_comb_warp_2d","time","u_time") =>
    format!("(u_n{id}_speed==0.0?0.0:u_time)"),
  ("screenshaver.compositing.normalized_weighted_rgb_blend" |
   "screenshaver.compositing.dominant_weighted_color_selector",
   "color_a" | "color_b" | "color_c", "vec3(uintBitsToFloat(0x7fc00000u))") |
  ("screenshaver.compositing.normalized_weighted_rgb_blend" |
   "screenshaver.compositing.dominant_weighted_color_selector",
   "weight_a" | "weight_b" | "weight_c", "uintBitsToFloat(0x7fc00000u)") =>
    format!("u_n{id}_default_{key}"),
  ("screenshaver.coordinates.mobius_coordinate_transformation_2d" |
   "screenshaver.coordinates.hyperbolic_mobius_coordinate_transformation_3d",
   "a" | "b" | "c" | "d", "vec2(uintBitsToFloat(0x7fc00000u))") =>
    format!("vec2(u_n{id}_{key}_real, u_n{id}_{key}_imaginary)"),
  _ => port.default.clone(),
 }
}

fn emit(graph:&Graph,id:NodeId,reachable:&HashSet<NodeId>,emitted:&mut HashSet<NodeId>,src:&mut String)->Result<(),String>{
 emit_requested(graph,id,reachable,emitted,src,&[])
}
fn emit_requested(graph:&Graph,id:NodeId,reachable:&HashSet<NodeId>,emitted:&mut HashSet<NodeId>,src:&mut String,forced:&[usize])->Result<(),String>{
 if emitted.contains(&id){return Ok(())}
 let node=graph.node(id).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.missing_upstream_node"))?;let m=node.definition();
 if m.terminal{return Err(runtime_text_or_factory_english("maker.compiler.validation.output_cannot_be_an_upstream_source"))}
 if m.id==meshes::RASTER{meshes::emit_raster(graph,id,src)?;emitted.insert(id);return Ok(())}
 for port in 0..m.inputs.len(){if deferred_input(&m.id, port) || m.inputs[port].ty.starts_with("field") || (m.id=="screenshaver.fields.traversal" && port==0){continue}if let Some(c)=graph.input_connection(id,port){emit(graph,c.from,reachable,emitted,src)?}}
 let particle3_output=particles3d::output_slot(m).filter(|&p|forced.contains(&p)||particles3d::output_used(graph,id,reachable));
 if let Some(c)=particles3d::input_wire(graph,id){emit(graph,c.from,reachable,emitted,src)?;}
 let particle_output=particles2d::output_slot(m).filter(|&p|forced.contains(&p)||particles2d::output_used(graph,id,reachable));
 if let Some(c)=particles2d::input_wire(graph,id){emit(graph,c.from,reachable,emitted,src)?;}
 let curve3_output=curves3d::output_slot(m).filter(|&p|forced.contains(&p)||curves3d::output_used(graph,id,reachable));
 for c in curves3d::input_wires(graph,id).into_iter().flatten(){emit(graph,c.from,reachable,emitted,src)?;}
 let curve_output=curves::output_slot(m).filter(|&p|forced.contains(&p)||curves::output_used(graph,id,reachable));
 for c in curves::input_wires(graph,id).into_iter().flatten(){emit(graph,c.from,reachable,emitted,src)?;}
 let material_output=materials::output_slot(m).filter(|&p|forced.contains(&p)||materials::output_used(graph,id,reachable));
 // Traverse inline material dependencies in the same stage, never as buffer reads.
 if m.id==materials::GGX_ID||material_output.is_some(){
  for name in ["material3d","material_a3d","material_b3d"]{
   if let Some(c)=materials::input_wire(graph,id,name){emit(graph,c.from,reachable,emitted,src)?;}
  }
 }
 if m.id == FRACTURED_DIELECTRIC {
  src.push_str(&format!("  vec3 v{id}_p0=maker_fracture_{id}_render(maker_uv);\n"));
  emitted.insert(id);
  return Ok(());
 }
 if m.id == INTERNAL_REFLECTION {
  src.push_str(&format!("  vec3 v{id}_p0=maker_glass_{id}_render(maker_uv);\n"));
  emitted.insert(id);
  return Ok(());
 }
 let mut vars=std::collections::HashMap::<String,String>::new();
 for (port,p) in m.inputs.iter().enumerate(){
  if deferred_input(&m.id, port) { continue; }
  let expression=if p.ty=="field2d" && resources::buffered_input(graph,id,port).is_some(){
    resources::field_sampler_name(id,port)
   }else if resources::value_buffer_consumer(&m.id) && resources::buffered_input(graph,id,port).is_some(){
    let sample_position=if resources::planar_position_sampler(&m.id) {
     // Displacement is sampled at the module's own explicitly wired
     // planar Position, not always at the original fragment.
     vars.get("position").ok_or_else(||runtime_text_or_factory_english("maker.resource.plan"))?.as_str()
    }else{"maker_uv"};
    format!("{}({sample_position})",resources::value_sampler_name(id,port))
   }else if p.ty.starts_with("field") {
    let Some(c)=graph.input_connection(id,port) else {
     if m.id=="screenshaver.test.universal_test" || (m.id == LIT_VOLUMETRIC_FOG && port == 1) {
      vars.insert(p.id.clone(),p.default.clone());
      continue;
     }
     return Err(format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.requires_callable"), &[("module", &m.name), ("input", &p.name)]));
    };
    if p.ty=="field2d" {format!("maker_field2d_{}_{}",c.from,c.from_port)}
    else {format!("maker_callable_{}_{}",c.from,if graph.node(c.from).is_some_and(|n|n.module_id=="screenshaver.test.universal_test") {c.from_port} else {graph.node(c.from).and_then(|n|n.callable_spec()).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.invalid_callable_source"))?.0})}
   } else {graph.input_connection(id,port).map(|c|format!("v{}_p{}",c.from,c.from_port)).unwrap_or_else(||disconnected_input(&m.id,p,id))};
  if expression.is_empty(){return Err(format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.missing_default"), &[("module", &m.id), ("input", &p.id)]))}
  vars.insert(p.id.clone(),expression);
 }
 for p in &m.parameters{vars.insert(p.id.clone(),format!("u_n{}_{}",id,p.id));}
 if let Some(port)=curve_output{
  let expression=curves::output_expression(m,&vars)?;
  src.push_str(&format!("  MakerCurveStream2D v{id}_p{port}={expression};\n"));
 }
 let curve_result=curves::bind_consumer(graph,id,m,&vars,src,|c|Ok(format!("v{}_p{}",c.from,c.from_port)))?;
 let paths3=curves3d::bind_inputs(graph,id,src,|c|Ok(format!("v{}_p{}",c.from,c.from_port)))?;
 if let Some(port)=curve3_output{
  let expression=curves3d::output_expression(m,&vars,paths3[0].as_deref())?;
  src.push_str(&format!("  MakerCurveStream3D v{id}_p{port}={expression};\n"));
 }
 let ordinary3=forced.iter().any(|&p|p<m.outputs.len()&&Some(p)!=curve3_output&&!curves3d::direct_curve_output(m,p))||graph.connections.iter().any(|c|c.from==id&&c.from_port<m.outputs.len()&&Some(c.from_port)!=curve3_output&&!curves3d::direct_curve_output(m,c.from_port)&&reachable.contains(&c.to));
 let curve3_result=if ordinary3{curves3d::bind_consumer(id,m,&vars,src,&paths3)?}else{None};
 let particle_path=particles2d::bind_input(graph,id,src,|c|Ok(format!("v{}_p{}",c.from,c.from_port)))?;
 if let Some(port)=particle_output{
  let expression=particles2d::output_expression(m,&vars,particle_path.as_deref())?;
  src.push_str(&format!("  MakerParticleStream2D v{id}_p{port}={expression};\n"));
 }
 let particle_result=if ordinary3{particles2d::bind_consumer(id,m,&vars,src,particle_path.as_deref())?}else{None};
 let particle3_path=particles3d::bind_input(graph,id,src,|c|Ok(format!("v{}_p{}",c.from,c.from_port)))?;
 if let Some(port)=particle3_output{
  let expression=particles3d::output_expression(m,&vars,particle3_path.as_deref(),paths3[0].as_deref())?;
  src.push_str(&format!("  MakerParticleStream3D v{id}_p{port}={expression};\n"));
 }
 let particle3_result=if ordinary3{particles3d::bind_consumer(id,m,&vars,src,particle3_path.as_deref())?}else{None};
 if m.id==materials::GGX_ID||material_output.is_some(){
  materials::bind_inputs(graph,id,&mut vars,src,material_output.is_some(),|c|Ok(format!("v{}_p{}",c.from,c.from_port)))?;
 }
 if let Some(port)=material_output{
  let expression=materials::output_expression(m,id,&vars,src)?;
  src.push_str(&format!("  MakerMaterial3D v{id}_p{port}={expression};\n"));
 }
 if m.id == DEFORMED_GRID {
  let temporary = format!("maker_grid_result_{id}");
  src.push_str(&format!("  MakerGridResult {temporary}=maker_grid_render_{id}({},{});\n",vars["origin"],vars["direction"]));
  for (index, port) in m.outputs.iter().enumerate() {
   src.push_str(&format!("  {} v{id}_p{index}={temporary}.{};\n",port.ty,port.id));
  }
  emitted.insert(id);
  return Ok(());
 }
 if m.id == HEIGHT_FIELD_INTERSECTION {
  let temporary = format!("maker_height_hit_{id}");
  src.push_str(&format!(
   "  MakerHeightHit {temporary}=maker_height_intersection_{id}({},{},{},{},{},{});\n",
   vars["origin"], vars["direction"], vars["height_bound"], vars["max_distance"],
   vars["samples"], vars["normal_step"],
  ));
  for (index, port) in m.outputs.iter().enumerate() {
   src.push_str(&format!("  {} v{id}_p{index}={temporary}.{};\n", port.ty, port.id));
  }
  emitted.insert(id);
  return Ok(());
 }
 if m.id == LIT_VOLUMETRIC_FOG {
  src.push_str(&format!("  vec3 v{id}_p0; float v{id}_p1;\n"));
  src.push_str(&format!("  maker_lit_fog_{id}_integrate({},{},{},{},{},v{id}_p0,v{id}_p1);\n",
   vars["origin"], vars["direction"], vars["light_direction"], vars["light_color"], vars["stop_distance"]));
  emitted.insert(id);
  return Ok(());
 }
 if m.id == GRAVITATIONAL_BENDING {
  let origin = if graph.input_connection(id, 1).is_some() {
   vars["ray_origin"].clone()
  } else {
   format!("vec3(0.0,0.0,u_n{id}_camera_z)")
  };
  let direction = &vars["ray_direction"];
  let center = &vars["center"];
  src.push_str(&format!("  vec3 v{id}_p0; vec3 v{id}_p1; float v{id}_p2;\n"));
  src.push_str(&format!("  maker_gravity_{id}_trace({origin},{direction},{center},maker_uv,v{id}_p0,v{id}_p1,v{id}_p2);\n"));
  emitted.insert(id);
  return Ok(());
 }

 if is_live_flock(&m.id) { vars.insert("flock_mask".into(), multipass_export::sampler_function(id)); }
 if m.id == text_block::ID { vars.insert("text_block".into(), format!("maker_text_block_{id}")); }
 if m.id == text_block::CRAWL_ID { vars.insert("crawl_ink".into(), format!("maker_crawl_ink_{id}")); }
 if m.id == FIBER_OPTIC_ID { vars.insert("fiber_art".into(), format!("maker_fiber_{id}_art")); }
 if m.id == ADAPTIVE_VOXEL_ID { vars.insert("voxel_prefix".into(), format!("maker_avox_{id}_")); }
 if m.id == ADAPTIVE_CHROMATIC_ID { vars.insert("acp_prefix".into(), format!("maker_acp_{id}_")); }
 if m.id == CHROMATIC_VOLUME_ID { vars.insert("volume_prefix".into(), format!("maker_cvi_{id}_")); }
 if m.id == LOCAL_VOLUME_ID { vars.insert("local_volume_prefix".into(), format!("maker_lvi_{id}_")); }
 if let Some((prefix,_))=aesthetic_callable_spec(&m.id) {vars.insert("aesthetic_prefix".into(),format!("{prefix}{id}_"));}
 if m.id==delaunay::ID {vars.insert("del_prefix".into(),format!("maker_del_{id}_"));}
 if m.id=="screenshaver.color.angular_wave_background" && graph.input_connection(id,0).is_none(){vars.insert("direction".into(),"normalize(vec3(maker_uv,1.0))".into());}
 if m.id=="screenshaver.lighting.layered_refractive_boundary_traversal" {
  src.push_str(&format!("  vec3 v{}_p0=maker_layer_render_{}(maker_uv);\n",id,id));
  emitted.insert(id);return Ok(());
 }
 if m.id=="screenshaver.lighting.refractive_surface" {
  src.push_str(&format!("  vec3 v{}_p0=maker_optical_render_{}(maker_uv);\n",id,id));
  emitted.insert(id);return Ok(());
 }
 if m.id=="screenshaver.fields.temporal_frequency_layering_3d" {
  src.push_str(&format!("  float v{}_p0=maker_temporal_layers_{}({},u_n{}_layers,u_n{}_spatial_scale,u_n{}_temporal_scale,u_n{}_amplitude_decay,u_n{}_speed);\n",id,id,vars["position"],id,id,id,id,id));
  emitted.insert(id);return Ok(());
 }
  if m.id=="screenshaver.fields.adaptive_procedural_ray_traversal" {
   src.push_str(&format!("  float v{id}_p0; float v{id}_p1; vec3 v{id}_p2; float v{id}_p3; float v{id}_p4; vec3 v{id}_p5;\n"));
   src.push_str(&format!("  maker_adaptive_traverse_{id}({},{},v{id}_p0,v{id}_p1,v{id}_p2,v{id}_p3,v{id}_p4,v{id}_p5);\n",vars["origin"],vars["direction"]));
   emitted.insert(id);return Ok(());
  }
  if m.id=="screenshaver.fields.repeated_ring_accumulation" {
   src.push_str(&format!("  vec3 v{}_p0; float v{}_p1; vec2 v{}_p2; maker_repeated_rings_{}({},{},v{}_p0,v{}_p1,v{}_p2);\n",id,id,id,id,vars["uv"],vars["camera"],id,id,id));
   emitted.insert(id);return Ok(());
  }
 if m.id=="screenshaver.fields.volume_density_ray_integrator" {
  src.push_str(&format!("  vec4 v{}_volume=maker_volume_integrate_{}({},{},{},u_n{}_distance,u_n{}_extinction,u_n{}_emission_gain,u_n{}_samples,u_n{}_altitude_blend,u_n{}_altitude_base,u_n{}_altitude_span,u_n{}_upper_color);\n",id,id,vars["origin"],vars["direction"],vars["emission"],id,id,id,id,id,id,id,id));
  src.push_str(&format!("  vec3 v{}_p0=v{}_volume.rgb; float v{}_p1=1.0-v{}_volume.a; float v{}_p2=v{}_volume.a;\n",id,id,id,id,id,id));
  emitted.insert(id);return Ok(());
 }
 if m.id=="screenshaver.lighting.secondary_sdf_reflection_trace" {
  src.push_str(&format!("  float v{}_p1; float v{}_p2; vec3 v{}_p0=maker_reflection_trace_{}({},{},{},{},v{}_p1,v{}_p2);\n",id,id,id,id,vars["hit_position"],vars["surface_normal"],vars["incoming_direction"],vars["hit_mask"],id,id));
  emitted.insert(id);return Ok(());
 }
 if m.id=="screenshaver.fields.sdf_raymarch" {
  src.push_str(&format!("  vec3 v{}_p0; vec3 v{}_p1; float v{}_p2; float v{}_p3; float v{}_p4; vec3 v{}_p5; vec3 v{}_p6; float v{}_p7;\n",id,id,id,id,id,id,id,id));
  src.push_str(&format!("  v{}_p0=maker_sdf_render_{}(maker_uv,u_n{}_speed,u_n{}_max_distance,u_n{}_epsilon,u_n{}_step_scale,u_n{}_fov,u_n{}_glow_falloff,u_n{}_glow_gain,{},{},u_n{}_camera_source,v{}_p1,v{}_p2,v{}_p3,v{}_p4,v{}_p5,v{}_p6,v{}_p7);\n",id,id,id,id,id,id,id,id,id,vars["ray_origin"],vars["ray_direction"],id,id,id,id,id,id,id,id));
  emitted.insert(id);return Ok(());
 }
 let mut expressions=Vec::new();
 for (port,output) in m.outputs.iter().enumerate(){
  if output.ty.starts_with("field") || (m.trust==crate::maker_module::Trust::Official && crate::maker_module::reserved_resource_slot(&m.id,&output.id,&output.ty)==Some(port)){continue}
  // Keep every output consumed by a reachable node. This intentionally retains
  // conservative dependencies for specialized consumers and callable contexts.
  if !forced.contains(&port) && !graph.connections.iter().any(|c|c.from==id && c.from_port==port && reachable.contains(&c.to)){continue}
  let expression=if curves3d::direct_curve_output(m,port){curves3d::direct_curve_expression(id,m,port,&vars,&paths3)?}else if let Some(ref result)=curve_result.as_ref().or(curve3_result.as_ref()).or(particle_result.as_ref()).or(particle3_result.as_ref()){format!("{result}.{}",output.id)}else if m.id==materials::PATINA_ID && material_output.is_some(){format!("maker_material_patina_{id}.{}",output.id)}else if m.id=="screenshaver.test.universal_test" && output.id=="preview_color" { universal_preview_expression(graph,id) } else if m.id=="screenshaver.fields.traversal" && graph.input_connection(id,0).is_some(){format!("maker_traverse_connected_{}({},{},{},{},{})",id,vars["position"],vars["depth"],vars["density"],vars["speed"],vars["mode"])}else{substitute(&m.glsl_outputs[port],&vars)?};
  expressions.push((port,output.ty.as_str(),expression));
 }
 // A mask-only evaluation can reject noncontributing segments without
 // computing unused nearest-point statistics. Multi-output contexts retain
 // the original expressions (including any shared-result optimization).
 if expressions.len()==1 {
  if let Some(mask)=preview_hotspots::mask_expression(m,&expressions[0].2){
   expressions[0].2=mask;
  }
 }
 // Particle output reuse is local to this evaluation and spatial capture.
 // In particular do not share results across callable sampling positions.
 reuse_particle_outputs(m,id,&mut expressions,src);
 // Only explicitly audited pure helpers are eligible for common-result reuse.
 // Never hoist arbitrary community expressions or cross sampling contexts.
 let helper=match m.id.as_str(){
  "screenshaver.geometry.spirographic_gear_curve_field_3d" if m.glsl_outputs.len()==8 && m.glsl_outputs.iter().all(|e| matches!(e.as_str(), "maker_sg3_field({position},{center},maker_sg3_config({time},{family},{fixed_teeth},{rolling_teeth},{radius},{pen_count},{offset},{offset_step},{pen_step},{pen_rpm},{offset_mod},{tilt},{tilt_mod},{tilt_lobes},{lift},{lift_lobes},{shape_speed},{pulse},{pulse_rate},{trace_mode},{trace_speed},{trail_length},{segments},{tube},{tube_scale},{tube_pulse},{angle_x},{angle_y},{angle_z},{rpm_x},{rpm_y},{rpm_z},{palette_cycles},{palette_speed},{c0},{c1},{c2},{c3})).distance" | "maker_sg3_render({view_position},{center},maker_sg3_config({time},{family},{fixed_teeth},{rolling_teeth},{radius},{pen_count},{offset},{offset_step},{pen_step},{pen_rpm},{offset_mod},{tilt},{tilt_mod},{tilt_lobes},{lift},{lift_lobes},{shape_speed},{pulse},{pulse_rate},{trace_mode},{trace_speed},{trail_length},{segments},{tube},{tube_scale},{tube_pulse},{angle_x},{angle_y},{angle_z},{rpm_x},{rpm_y},{rpm_z},{palette_cycles},{palette_speed},{c0},{c1},{c2},{c3}),{radius},{pulse},{glow},{glow_width},1.0/max(u_resolution.y,1.0))" | "maker_sg3_field({position},{center},maker_sg3_config({time},{family},{fixed_teeth},{rolling_teeth},{radius},{pen_count},{offset},{offset_step},{pen_step},{pen_rpm},{offset_mod},{tilt},{tilt_mod},{tilt_lobes},{lift},{lift_lobes},{shape_speed},{pulse},{pulse_rate},{trace_mode},{trace_speed},{trail_length},{segments},{tube},{tube_scale},{tube_pulse},{angle_x},{angle_y},{angle_z},{rpm_x},{rpm_y},{rpm_z},{palette_cycles},{palette_speed},{c0},{c1},{c2},{c3})).surface_color" | "maker_sg3_field({position},{center},maker_sg3_config({time},{family},{fixed_teeth},{rolling_teeth},{radius},{pen_count},{offset},{offset_step},{pen_step},{pen_rpm},{offset_mod},{tilt},{tilt_mod},{tilt_lobes},{lift},{lift_lobes},{shape_speed},{pulse},{pulse_rate},{trace_mode},{trace_speed},{trail_length},{segments},{tube},{tube_scale},{tube_pulse},{angle_x},{angle_y},{angle_z},{rpm_x},{rpm_y},{rpm_z},{palette_cycles},{palette_speed},{c0},{c1},{c2},{c3})).centerline" | "maker_sg3_field({position},{center},maker_sg3_config({time},{family},{fixed_teeth},{rolling_teeth},{radius},{pen_count},{offset},{offset_step},{pen_step},{pen_rpm},{offset_mod},{tilt},{tilt_mod},{tilt_lobes},{lift},{lift_lobes},{shape_speed},{pulse},{pulse_rate},{trace_mode},{trace_speed},{trail_length},{segments},{tube},{tube_scale},{tube_pulse},{angle_x},{angle_y},{angle_z},{rpm_x},{rpm_y},{rpm_z},{palette_cycles},{palette_speed},{c0},{c1},{c2},{c3})).progress" | "maker_sg3_field({position},{center},maker_sg3_config({time},{family},{fixed_teeth},{rolling_teeth},{radius},{pen_count},{offset},{offset_step},{pen_step},{pen_rpm},{offset_mod},{tilt},{tilt_mod},{tilt_lobes},{lift},{lift_lobes},{shape_speed},{pulse},{pulse_rate},{trace_mode},{trace_speed},{trail_length},{segments},{tube},{tube_scale},{tube_pulse},{angle_x},{angle_y},{angle_z},{rpm_x},{rpm_y},{rpm_z},{palette_cycles},{palette_speed},{c0},{c1},{c2},{c3})).pen_index" | "maker_sg3_field({position},{center},maker_sg3_config({time},{family},{fixed_teeth},{rolling_teeth},{radius},{pen_count},{offset},{offset_step},{pen_step},{pen_rpm},{offset_mod},{tilt},{tilt_mod},{tilt_lobes},{lift},{lift_lobes},{shape_speed},{pulse},{pulse_rate},{trace_mode},{trace_speed},{trail_length},{segments},{tube},{tube_scale},{tube_pulse},{angle_x},{angle_y},{angle_z},{rpm_x},{rpm_y},{rpm_z},{palette_cycles},{palette_speed},{c0},{c1},{c2},{c3})).closest" | "maker_sg3_field({position},{center},maker_sg3_config({time},{family},{fixed_teeth},{rolling_teeth},{radius},{pen_count},{offset},{offset_step},{pen_step},{pen_rpm},{offset_mod},{tilt},{tilt_mod},{tilt_lobes},{lift},{lift_lobes},{shape_speed},{pulse},{pulse_rate},{trace_mode},{trace_speed},{trail_length},{segments},{tube},{tube_scale},{tube_pulse},{angle_x},{angle_y},{angle_z},{rpm_x},{rpm_y},{rpm_z},{palette_cycles},{palette_speed},{c0},{c1},{c2},{c3})).tangent"))=>Some(("maker_sg3_field","MakerSG3Field")),
  "screenshaver.geometry.spirographic_gear_curve_field_2d" if m.glsl_outputs.len()==4 && m.glsl_outputs.iter().all(|e| matches!(e.as_str(), "maker_spiro_eval({position},{center},{time},{family},{fixed_teeth},{rolling_teeth},{radius},{pen_count},{offset},{offset_step},{orientation},{phase_step},{speed},{counter_rotate},{offset_mod},{pulse},{pulse_rate},{trace_mode},{trace_speed},{trail_length},{samples},{width},{softness},{glow},{glow_width},{intensity},{opacity},{palette_cycles},{palette_speed},{c0},{c1},{c2},{c3}).color" | "maker_spiro_eval({position},{center},{time},{family},{fixed_teeth},{rolling_teeth},{radius},{pen_count},{offset},{offset_step},{orientation},{phase_step},{speed},{counter_rotate},{offset_mod},{pulse},{pulse_rate},{trace_mode},{trace_speed},{trail_length},{samples},{width},{softness},{glow},{glow_width},{intensity},{opacity},{palette_cycles},{palette_speed},{c0},{c1},{c2},{c3}).mask" | "maker_spiro_eval({position},{center},{time},{family},{fixed_teeth},{rolling_teeth},{radius},{pen_count},{offset},{offset_step},{orientation},{phase_step},{speed},{counter_rotate},{offset_mod},{pulse},{pulse_rate},{trace_mode},{trace_speed},{trail_length},{samples},{width},{softness},{glow},{glow_width},{intensity},{opacity},{palette_cycles},{palette_speed},{c0},{c1},{c2},{c3}).distance" | "maker_spiro_eval({position},{center},{time},{family},{fixed_teeth},{rolling_teeth},{radius},{pen_count},{offset},{offset_step},{orientation},{phase_step},{speed},{counter_rotate},{offset_mod},{pulse},{pulse_rate},{trace_mode},{trace_speed},{trail_length},{samples},{width},{softness},{glow},{glow_width},{intensity},{opacity},{palette_cycles},{palette_speed},{c0},{c1},{c2},{c3}).progress"))=>Some(("maker_spiro_eval","MakerSpiroResult")),
  "screenshaver.coordinates.iterative_coordinate_fold_2d" if m.glsl_outputs.len()==5 && m.glsl_outputs.iter().all(|e| matches!(e.as_str(), "maker_iterative_coordinate_fold_2d({position},{time},{center},{iterations},{iteration_scale},{rotation},{speed},{fold_mode},{period},{symmetry},{sectors},{twist},{frequency},{response},{width},{exponent},{gain}).folded" | "maker_iterative_coordinate_fold_2d({position},{time},{center},{iterations},{iteration_scale},{rotation},{speed},{fold_mode},{period},{symmetry},{sectors},{twist},{frequency},{response},{width},{exponent},{gain}).final_radius" | "maker_iterative_coordinate_fold_2d({position},{time},{center},{iterations},{iteration_scale},{rotation},{speed},{fold_mode},{period},{symmetry},{sectors},{twist},{frequency},{response},{width},{exponent},{gain}).minimum_radius" | "maker_iterative_coordinate_fold_2d({position},{time},{center},{iterations},{iteration_scale},{rotation},{speed},{fold_mode},{period},{symmetry},{sectors},{twist},{frequency},{response},{width},{exponent},{gain}).mean_radius" | "maker_iterative_coordinate_fold_2d({position},{time},{center},{iterations},{iteration_scale},{rotation},{speed},{fold_mode},{period},{symmetry},{sectors},{twist},{frequency},{response},{width},{exponent},{gain}).accumulated_response"))=>Some(("maker_iterative_coordinate_fold_2d","MakerFold2DResult")),
  "screenshaver.fields.euclidean_voronoi_boundary_field_2d" if m.glsl_outputs.len()==3 && m.glsl_outputs.iter().all(|e| matches!(e.as_str(), "maker_evb_sample({position},{density},{jitter}).x" | "maker_evb_sample({position},{density},{jitter}).y" | "(1.0-smoothstep(max({width},0.0001),max({width},0.0001)+max({softness},0.0001),maker_evb_sample({position},{density},{jitter}).y))"))=>Some(("maker_evb_sample","vec2")),
  "screenshaver.geometry.spherical_orbital_path_3d" if m.glsl_outputs.len()==6 && m.glsl_outputs.iter().all(|e| matches!(e.as_str(), "maker_orbit({time}+{time_offset},{center},{radius}+{radius_modulation},{inclination},{orbital_speed},{precession_speed},{wobble_amplitude},{wobble_frequency},{initial_phase}).p" | "maker_orbit({time}+{time_offset},{center},{radius}+{radius_modulation},{inclination},{orbital_speed},{precession_speed},{wobble_amplitude},{wobble_frequency},{initial_phase}).radial" | "maker_orbit({time}+{time_offset},{center},{radius}+{radius_modulation},{inclination},{orbital_speed},{precession_speed},{wobble_amplitude},{wobble_frequency},{initial_phase}).tangent" | "maker_orbit({time}+{time_offset},{center},{radius}+{radius_modulation},{inclination},{orbital_speed},{precession_speed},{wobble_amplitude},{wobble_frequency},{initial_phase}).velocity" | "maker_orbit({time}+{time_offset},{center},{radius}+{radius_modulation},{inclination},{orbital_speed},{precession_speed},{wobble_amplitude},{wobble_frequency},{initial_phase}).lateral" | "maker_orbit({time}+{time_offset},{center},{radius}+{radius_modulation},{inclination},{orbital_speed},{precession_speed},{wobble_amplitude},{wobble_frequency},{initial_phase}).speed"))=>Some(("maker_orbit","MakerOrbit")),
  _=>None,
 };
 if let Some((function,ty))=helper {
  let temporary=format!("maker_shared_{id}");
  if let Some(call)=reuse_audited_call(&mut expressions,function,&temporary){
   src.push_str(&format!("  {ty} {temporary}={call};\n"));
  }
 }
 if m.id == ADAPTIVE_CHROMATIC_ID {
  let function=format!("maker_acp_{id}_integrate");
  let temporary=format!("maker_proximity_shared_{id}");
  if let Some(call)=reuse_audited_call(&mut expressions,&function,&temporary) {
   src.push_str(&format!("  maker_acp_{id}_Result {temporary}={call};\n"));
  }
 }
 if m.id == CHROMATIC_VOLUME_ID {
  let function=format!("maker_cvi_{id}_integrate");
  let temporary=format!("maker_volume_shared_{id}");
  if let Some(call)=reuse_audited_call(&mut expressions,&function,&temporary) {
   src.push_str(&format!("  maker_cvi_{id}_Result {temporary}={call};\n"));
  }
 }
 if m.id == LOCAL_VOLUME_ID {
  let function=format!("maker_lvi_{id}_integrate");
  let temporary=format!("maker_local_volume_shared_{id}");
  if let Some(call)=reuse_audited_call(&mut expressions,&function,&temporary) {
   src.push_str(&format!("  maker_lvi_{id}_Result {temporary}={call};\n"));
  }
 }
 if m.id == "screenshaver.volumetrics.spherical_planetary_atmosphere_renderer_3d" {
  let temporary=format!("maker_atmosphere_shared_{id}");
  if let Some(call)=reuse_audited_call(&mut expressions,"maker_atmos_eval",&temporary) {
   src.push_str(&format!("  MakerAtmosphere {temporary}={call};\n"));
  }
 }
 if let Some((prefix,_))=aesthetic_callable_spec(&m.id) {
  let function=format!("{prefix}{id}_eval");
  let temporary=format!("maker_aesthetic_shared_{id}");
  if let Some(call)=reuse_audited_call(&mut expressions,&function,&temporary){
   let ty=format!("{prefix}{id}_Result");
   src.push_str(&format!("  {ty} {temporary}={call};\n"));
  }
 }
 if forced.len()>1 {
  let pair_helper=match m.id.as_str(){
   "screenshaver.lighting.directional_environment_plane_response_3d"=>Some(("maker_env_plane","MakerEnvPlane")),
   "screenshaver.lighting.procedural_enclosure_environment_3d"=>Some(("maker_pec_eval","maker_pec_Result")),
   _=>None,
  };
  if let Some((function,ty))=pair_helper{
   let temporary=format!("maker_scene_shared_{id}");
   if let Some(call)=reuse_audited_call(&mut expressions,function,&temporary){
    src.push_str(&format!("  {ty} {temporary}={call};\n"));
   }
  }
 }
 if m.id==delaunay::ID {
  let function=format!("maker_del_{id}_field");
  let temporary=format!("maker_del_shared_{id}");
  if let Some(call)=reuse_audited_call(&mut expressions,&function,&temporary){
   src.push_str(&format!("  MakerDelDistances {temporary}={call};\n"));
  }
 }
 if m.trust==crate::maker_module::Trust::Official && matches!(m.id.as_str(),meshes::DINI|meshes::PROJECTIVE|meshes::ENNEPER|meshes::PETAL|meshes::MOBIUS|meshes::RULED|meshes::WAVE){
  let prefix=match m.id.as_str(){meshes::DINI=>"maker_ds",meshes::PROJECTIVE=>"maker_ps",meshes::ENNEPER=>"maker_en",meshes::PETAL=>"maker_pt",meshes::MOBIUS=>"maker_mb",meshes::RULED=>"maker_rl",_=>"maker_gw"};
  let temporary=format!("maker_retrofit_surface_{id}");
  if let Some(call)=reuse_audited_call(&mut expressions,&format!("{prefix}_render"),&temporary){
   src.push_str(&format!("  {prefix}Render {temporary}={call};\n"));
  }
 }
 if m.trust==crate::maker_module::Trust::Official{
  let shared=match m.id.as_str(){
   "screenshaver.fields.chaotic_trajectory_proximity_field_3d"=>Some(("maker_chaotic_view","MakerCVResult")),
   "screenshaver.geometry.curve_stitching_field_3d"=>Some((if paths3.iter().any(Option::is_some){""}else{"maker_stitch_view"},"MakerCVResult")),
   "screenshaver.geometry.fullerene_cage_field_3d"=>Some(("maker_full_view","MakerCVResult")),
   "screenshaver.geometry.deforming_hilbert_curve_3d"=>Some(("maker_hilbert_curve","MakerHilbertResult")),
   "screenshaver.geometry.differential_growth_curve_field_3d"=>Some(("maker_dgc3_render","MakerDGCView")),
   "screenshaver.fields.generalized_spatial_braid_field_3d"=>Some(("maker_braid_view","MakerCVResult")),
   "screenshaver.geometry.parametric_bridge_tube_field_3d"=>Some((if paths3[0].is_some(){""}else{"maker_bridge_view"},"MakerCVResult")),
   "screenshaver.geometry.polyhedral_edge_network_field_3d"=>Some(("maker_poly_edge_view","MakerCVResult")),
   "screenshaver.geometry.projected_curve_stitching_field_4d"=>Some(("maker_projected_stitch_view","MakerCVResult")),
   "screenshaver.geometry.recursive_botanical_branch_field_3d"=>Some(("maker_botanical_view","MakerCVResult")),
   "screenshaver.geometry.regular_polytope_spatial_projection_field_3d"=>Some(("maker_polytope_view","MakerCVResult")),
   "screenshaver.geometry.spherical_geodesic_web_accumulation_3d"=>Some(("maker_geodesic_web_view","MakerCVResult")),
   "screenshaver.geometry.spherical_loxodrome_field_3d"=>Some(("maker_loxodrome_view","MakerCVResult")),
   "screenshaver.fields.villarceau_circle_field_3d"=>Some(("maker_villarceau_view","MakerCVResult")),
   "screenshaver.fields.viviani_curve_field_3d"=>Some(("maker_viviani_view","MakerCVResult")),
   "screenshaver.geometry.animated_pleat_field_3d"=>Some(("maker_b4_pleat_render","MakerB4View")),
   "screenshaver.geometry.axial_harmonic_tube_field_3d"=>Some(("maker_b4_axial_render","MakerB4View")),
   "screenshaver.geometry.capped_lobed_extrusion_sdf_3d"=>Some(("maker_b4_lobed_render","MakerB4View")),
   "screenshaver.geometry.generalized_annular_cross_section_field_3d"=>Some(("maker_b4_annular_render","MakerB4View")),
   "screenshaver.geometry.superquadric_surface_field_3d"=>Some(("maker_b4_superquad_render","MakerB4View")),
   "screenshaver.geometry.implicit_pleat_surface_3d"=>Some(("maker_b4b_curlpleat_render","MakerB4View")),
   "screenshaver.geometry.depth_coupled_harmonic_surface_field_3d"=>Some(("maker_b4b_depth_render","MakerB4View")),
   "screenshaver.geometry.gyroid_surface_field_3d"=>Some(("maker_b4b_gyroid_render","MakerB4View")),
   "screenshaver.geometry.triply_periodic_surface_field_3d"=>Some(("maker_b4b_tpms_render","MakerB4View")),
   "screenshaver.geometry.algebraic_implicit_surface_field_3d"=>Some(("maker_b4c_algebraic_render","MakerB4View")),
   "screenshaver.geometry.radiolarian_shell_3d"=>Some(("maker_b4c_radiolarian_render","MakerB4View")),
   "screenshaver.geometry.soap_bubble_cluster_field_3d"=>Some(("maker_b4c_bubbles_render","MakerB4View")),
   "screenshaver.geometry.superformula_surface_field_3d"=>Some(("maker_b4c_supershape_render","MakerB4View")),
   "screenshaver.geometry.finite_cube_cluster_field"=>Some(("maker_b5a_cubes_render","MakerB4View")),
   "screenshaver.geometry.beveled_polygon_stack_field_3d"=>Some(("maker_b5a_bevel_render","MakerB4View")),
   "screenshaver.geometry.faceted_crystal_cluster_field_3d"=>Some(("maker_b5a_crystal_render","MakerB4View")),
   "screenshaver.geometry.radial_tapered_primitive_array_field_3d"=>Some(("maker_b5a_taper_render","MakerB4View")),
   "screenshaver.geometry.dislocated_polygon_stack_field_3d"=>Some(("maker_b5b_polygon_render","MakerCVResult")),
   "screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d"=>Some(("maker_b5b_cage_render","MakerCVResult")),
   "screenshaver.geometry.dislocated_nested_shell_field_3d"=>Some(("maker_b5b_shell_render","MakerB4View")),
   "screenshaver.geometry.pursuit_polygon_stack_3d"=>Some(("maker_b5b_pursuit_render","MakerCVResult")),
   "screenshaver.geometry.hierarchical_voxel_subdivision_field_3d"=>Some(("maker_hvox_render","maker_hvox_View")),
   "screenshaver.geometry.indexed_spatial_ring_field_3d"=>Some(("maker_b5c_ring_render","MakerB4View")),

   _=>None,
  };
  if let Some((function,ty))=shared{
   let function=if function.is_empty(){format!("maker_curve3_view_{id}")}else{function.to_owned()};
   let temporary=format!("maker_curve_view_shared_{id}");
   if let Some(call)=reuse_audited_call(&mut expressions,&function,&temporary){
    src.push_str(&format!("  {ty} {temporary}={call};\n"));
   }
  }
 }
 if m.id==ADAPTIVE_VOXEL_ID && m.trust==crate::maker_module::Trust::Official{
  let temporary=format!("maker_voxel_view_shared_{id}");
  if let Some(call)=reuse_audited_call(&mut expressions,&format!("maker_avox_{id}_render"),&temporary){
   src.push_str(&format!("  maker_avox_{id}_View {temporary}={call};\n"));
  }
 }
 if m.id==meshes::TORUS_KNOT && m.trust==crate::maker_module::Trust::Official{
  for (function,ty,suffix) in [("maker_tkl_render","MakerTKLRender","render"),("maker_torus_knot_link_field_3d","MakerTopology_torus_knot_link_field_3d","field")]{
   let temporary=format!("maker_tkl_{suffix}_{id}");
   if let Some(call)=reuse_audited_call(&mut expressions,function,&temporary){
    src.push_str(&format!("  {ty} {temporary}={call};\n"));
   }
  }
 }
 if m.id==meshes::DUPIN && m.trust==crate::maker_module::Trust::Official{
  for (function,ty,suffix) in [("maker_dc_render","MakerDCRender","render"),("maker_dupin_cyclide_field_3d","MakerDCField","field")]{
   let temporary=format!("maker_dc_{suffix}_{id}");
   if let Some(call)=reuse_audited_call(&mut expressions,function,&temporary){
    src.push_str(&format!("  {ty} {temporary}={call};\n"));
   }
  }
 }
 let aesthetic_pure=match m.id.as_str() {
  "screenshaver.geometry.seeded_curved_lattice_bond_field_3d"=>Some(("maker_scl_eval","MakerSclResult")),
  "screenshaver.coordinates.continuous_plane_to_sphere_projection_3d"=>Some(("maker_cps_eval","MakerCpsResult")),
  "screenshaver.fields.truchet_tile_distance_field_2d"=>Some(("maker_tbp_eval","MakerTbpResult")),
  "screenshaver.optics.spectrally_dispersed_ribbon_field_2d"=>Some(("maker_srf_eval","MakerSrfResult")),
  "screenshaver.dynamics.radial_surface_runoff_droplet_field_2d"=>Some(("maker_rsr_eval","MakerRsrResult")),
  "screenshaver.dynamics.advected_liquid_jet_field_3d"=>Some(("maker_alj_view","MakerAljView")),
  "screenshaver.optics.spherical_faceted_specular_reflector_3d"=>Some(("maker_sfsr_eval","MakerSfsrResult")),
  "screenshaver.volumetrics.analytical_volumetric_beam_array_3d"=>Some(("maker_avba_eval","MakerAvbaResult")),
  "screenshaver.lighting.orbiting_point_light_array_3d"=>Some(("maker_orbit_light_eval","MakerOrbitLightResult")),
  "screenshaver.fractals.affine_fold_carpet_accumulation_2d"=>Some(("maker_affine_carpet_eval","MakerAffineCarpetResult")),
  "screenshaver.fields.standing_wave_nodal_field_2d"=>Some(("maker_standing_wave_nodal_field_2d","MakerSpecial416_3")),
  CAUSTIC_ID=>Some(("maker_rc_sample","MakerCausticSample")),
  "screenshaver.fractals.generalized_koch_fractal_boundary_field_2d"=>Some(("maker_koch_eval","MakerKochBoundary")),
  "screenshaver.geometry.generalized_enneper_surface_field_3d"=>Some(("maker_genenn_field","MakerEnneperField")),
  "screenshaver.geometry.beveled_polygon_stack_field_3d"=>Some(("maker_bps_eval","MakerBpsResult")),
  "screenshaver.fractals.kaleidoscopic_ifs_transformation_3d"=>Some(("maker_kifs_eval","MakerKifsResult")),
  "screenshaver.volumetrics.vortex_smoke_ring_density_field_3d"=>Some(("maker_vsr_preview","MakerVsrPreview")),
  "screenshaver.volumetrics.supernova_remnant_pulsar_field_3d"=>Some(("maker_sn_preview","MakerSnView")),
  "screenshaver.fields.competitive_cellular_automaton_field_2d"=>Some(("maker_ca_view","MakerCompetitive")),
  "screenshaver.fields.phase_separation_coarsening_field_2d"=>Some(("maker_ps_view","MakerPhaseCoarsening")),
  "screenshaver.coordinates.iterative_inversion_orbit_statistics_3d"=>Some(("maker_invstats_eval","MakerInversionStatsResult")),
  "screenshaver.environment.lunar_impact_crater_field_3d"=>Some(("maker_lunar_eval","MakerLunarCrater")),
  "screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d"=>Some(("maker_yarn_eval","MakerYarn")),
  "screenshaver.materials.surface_weathering_patina_field_3d"=>Some(("maker_patina_eval","MakerPatina")),
  "screenshaver.optics.optical_lens_ghost_anamorphic_flare_2d"=>Some(("maker_lghost_eval","MakerLensGhost")),
  "screenshaver.optics.ice_crystal_halo_parhelia_field_3d"=>Some(("maker_ice_eval","MakerIceHalo")),
  "screenshaver.environment.shoreline_foam_wave_break_field_2d"=>Some(("maker_shore_eval","MakerShore")),
  "screenshaver.volumetrics.planetary_ring_system_density_field_3d"=>Some(("maker_pring_eval","MakerPlanetRings")),
  "screenshaver.environment.solar_photosphere_granulation_field_3d"=>Some(("maker_solar_eval","MakerSolar")),
  "screenshaver.materials.multilayer_interference_material_response"=>Some(("maker_mfilm_eval","MakerMultiFilm")),
  "screenshaver.procedural_textures.condensation_rivulet_lens_field_2d"=>Some(("maker_cond_eval","MakerCondensation")),
  "screenshaver.artistic_rendition.tonal_crosshatching_stippling_2d"=>Some(("maker_marks_eval","MakerToneMarks")),
  "screenshaver.artistic_rendition.watercolor_wash_pigment_granulation_2d"=>Some(("maker_wc_eval","MakerWatercolor")),
  "screenshaver.geometry.faceted_crystal_cluster_field_3d"=>Some(("maker_crystal_eval","MakerCrystal")),
  "screenshaver.environment.procedural_planetary_surface_biome_field_3d"=>Some(("maker_planet_eval","MakerPlanetBiome")),
  _=>None,
 };
 if let Some((function,ty))=aesthetic_pure {
  let temporary=format!("maker_aesthetic_shared_{id}");
  if let Some(call)=reuse_audited_call(&mut expressions,function,&temporary){
   src.push_str(&format!("  {ty} {temporary}={call};\n"));
  }
 }
 if m.id=="screenshaver.volumetrics.supernova_remnant_pulsar_field_3d" {
  let temporary=format!("maker_supernova_sample_{id}");
  if let Some(call)=reuse_audited_call(&mut expressions,"maker_sn_sample",&temporary) {
   src.push_str(&format!("  MakerSnSample {temporary}={call};\n"));
  }
 }
 for (port,ty,expression) in expressions{
  src.push_str(&format!("  {ty} v{id}_p{port}={expression};\n"));
 }
 emitted.insert(id);Ok(())
}

// Locate a complete balanced call, not merely a prefix ending at the first ')'.
fn audited_call(expression:&str,function:&str)->Option<String>{
 let prefix=format!("{function}(");
 let start=expression.find(&prefix)?;
 let mut depth=0usize;
 for (offset,ch) in expression[start+function.len()..].char_indices(){
  match ch {
   '('=>depth+=1,
   ')'=>{depth=depth.checked_sub(1)?;if depth==0{return Some(expression[start..start+function.len()+offset+1].to_owned())}},
   _=>{},
  }
 }
 None
}
fn reuse_audited_call(expressions:&mut [(usize,&str,String)],function:&str,temporary:&str)->Option<String>{
 let mut calls=Vec::new();
 for (_,_,expression) in expressions.iter(){
  if let Some(call)=audited_call(expression,function){calls.push(call)}
 }
 let first=calls.first()?.clone();
 if calls.len()<2 || calls.iter().any(|call|call!=&first){return None}
 for (_,_,expression) in expressions.iter_mut(){*expression=expression.replace(&first,temporary);}
 Some(first)
}
// Specialize an exact audited helper only in generated GLSL. The catalog
// stays byte-for-byte unchanged, including its discovery fingerprint.
const BEZIER_ARC_LEGACY:&str=r#"float maker_bezier_arc_entry(float arc[25], int index) {
    for(int i=0;i<25;++i){if(i==index)return arc[i];}
    return 0.0;
}"#;
const BEZIER_ARC_FAST:&str=r#"float maker_bezier_arc_entry(float arc[25], int index) {
#if __VERSION__ >= 130
    if(index<0 || index>=25) return 0.0;
    return arc[index];
#else
    // Preserve constant-loop-index access in legacy WebGL/GLSL.
    for(int i=0;i<25;++i){if(i==index)return arc[i];}
    return 0.0;
#endif
}"#;
const BEZIER_FRACTION_LEGACY:&str="float f=clamp((target-maker_bezier_arc_entry(arc,lo))/max(maker_bezier_arc_entry(arc,hi)-maker_bezier_arc_entry(arc,lo),1e-6),0.0,1.0);";
const BEZIER_FRACTION_FAST:&str="float arcLo=maker_bezier_arc_entry(arc,lo),arcHi=maker_bezier_arc_entry(arc,hi);\n        float f=clamp((target-arcLo)/max(arcHi-arcLo,1e-6),0.0,1.0);";

// Retrofits 4B and 4C: the original field is a separate, small shader library.
// Avoid adding dormant interval-view loops to old field-only graph exports.
pub(crate) fn geometry_retrofit4b_legacy_slot(id:&str)->Option<usize>{
 match id{
  "screenshaver.geometry.implicit_pleat_surface_3d"=>Some(1),
  "screenshaver.geometry.depth_coupled_harmonic_surface_field_3d"=>Some(6),
  "screenshaver.geometry.gyroid_surface_field_3d"=>Some(2),
  "screenshaver.geometry.triply_periodic_surface_field_3d"=>Some(3),
  "screenshaver.geometry.algebraic_implicit_surface_field_3d"=>Some(7),
  "screenshaver.geometry.radiolarian_shell_3d"=>Some(1),
  "screenshaver.geometry.soap_bubble_cluster_field_3d"=>Some(3),
  "screenshaver.geometry.superformula_surface_field_3d"=>Some(6),
  "screenshaver.geometry.finite_cube_cluster_field"=>Some(1),
  "screenshaver.geometry.beveled_polygon_stack_field_3d"=>Some(6),
  "screenshaver.geometry.faceted_crystal_cluster_field_3d"=>Some(5),
  "screenshaver.geometry.radial_tapered_primitive_array_field_3d"=>Some(4),
  "screenshaver.geometry.dislocated_polygon_stack_field_3d"|"screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d"|"screenshaver.geometry.dislocated_nested_shell_field_3d"=>Some(8),
  "screenshaver.geometry.pursuit_polygon_stack_3d"=>Some(4),
  "screenshaver.geometry.indexed_spatial_ring_field_3d"=>Some(7),
  _=>None,
 }
}
pub(crate) const GEOMETRY_RETROFIT4B_DIRECT_MARKER:&str="// MAKER_B4B_DIRECT_VIEW_START";
pub(crate) fn geometry_retrofit4b_direct_requested(graph:&Graph,id:NodeId,reachable:&HashSet<NodeId>)->bool{
 graph.node(id).and_then(|node|geometry_retrofit4b_legacy_slot(&node.module_id)).is_some_and(|slot|
  graph.connections.iter().any(|c|c.from==id&&c.from_port>slot&&reachable.contains(&c.to)))
}

fn particle_module_helpers(m:&crate::maker_module::Module)->std::borrow::Cow<'_,str>{
 use std::borrow::Cow;
 if m.trust==crate::maker_module::Trust::Official && m.id=="screenshaver.particles.bezier_curve_particle_system_3d"
  && m.helpers.matches(BEZIER_ARC_LEGACY).count()==1 && m.helpers.matches(BEZIER_FRACTION_LEGACY).count()==1{
  Cow::Owned(m.helpers.replacen(BEZIER_ARC_LEGACY,BEZIER_ARC_FAST,1).replacen(BEZIER_FRACTION_LEGACY,BEZIER_FRACTION_FAST,1))
 }else{preview_hotspots::portable_helper(m).or_else(||spatial_acceleration::portable_helper(m)).unwrap_or_else(||geometry_cache::portable_helper(m))}
}

// Several official particle fields expose components of one pure calculation.
// Share identical calls in a single emission context. Preserve mode-specific
// evaluation for an isolated Core or Glow output of the floating field.
fn reuse_particle_outputs(m:&crate::maker_module::Module,id:NodeId,expressions:&mut [(usize,&str,String)],src:&mut String){
 if m.trust!=crate::maker_module::Trust::Official{return}
 let temporary=format!("maker_particle_shared_{id}");
 if m.id=="screenshaver.fields.independent_floating_particle_field_2d" {
  if expressions.len()<2{return}
  let mut prefix:Option<String>=None;
  let mut calls=Vec::new();
  for (port,_,expression) in expressions.iter(){
   let suffix=match *port {0=>",0)",1=>",1)",2=>",2)",_=>return};
   let Some(call)=audited_call(expression,"maker_ifp_evaluate")else{return};
   let Some(base)=call.strip_suffix(suffix)else{return};
   // Check the entire surrounding expression as well: the three modes are
   // equivalent to the same two accumulators, only the selected outputs differ.
   let expected=match *port{0=>format!("{call}.x"),1=>format!("{call}.y"),2=>format!("dot({call},vec2(1.0))"),_=>return};
   if *expression!=expected || prefix.as_ref().is_some_and(|p|p!=base){return}
   if prefix.is_none(){prefix=Some(base.to_owned())}
   calls.push(call);
  }
  let Some(prefix)=prefix else{return};
  // With at least two distinct output slots, both core and halo are needed.
  // Mode 2 accumulates each in exactly the same particle order as modes 0/1.
  for ((_,_,expression),call) in expressions.iter_mut().zip(calls){
   *expression=expression.replace(&call,&temporary);
  }
  src.push_str(&format!("  vec2 {temporary}={prefix},2);\n"));
  return
 }
 let (function,ty)=match m.id.as_str(){
  "screenshaver.particles.bezier_curve_particle_system_3d"=>("maker_bezier_particles","MakerBezierParticles"),
  "screenshaver.patterns.perspective_streak_field_2d"=>("maker_perspective_streak_field","vec2"),
  "screenshaver.fields.randomized_bokeh_disc_field"=>("maker_bokeh_disc_data","vec2"),
  "screenshaver.geometry.animated_smooth_sphere_union_field_3d"=>("maker_b354_animated_smooth_sphere_union_field_3d","MakerB354AnimatedSmoothSphereUnionField3D"),
  "screenshaver.procedural_textures.sparse_cellular_particle_field_3d"=>("maker_scpf3_eval","MakerScpf3"),
  _=>match geometry_cache::shared_result(m).or_else(||spatial_acceleration::shared_result(m)){Some(spec)=>spec,None=>return},
 };
 if let Some(call)=reuse_audited_call(expressions,function,&temporary){
  src.push_str(&format!("  {ty} {temporary}={call};\n"));
 }
}

#[cfg(test)]
mod output_reuse_tests {
 use super::*;
 const PARTICLE_REUSE_CASES:&[(&str,&str,&[usize])]=&[
  ("screenshaver.fields.independent_floating_particle_field_2d","maker_ifp_evaluate",&[0,1,2]),
  ("screenshaver.patterns.perspective_streak_field_2d","maker_perspective_streak_field",&[0,1]),
  ("screenshaver.particles.bezier_curve_particle_system_3d","maker_bezier_particles",&[0,1]),
  ("screenshaver.fields.randomized_bokeh_disc_field","maker_bokeh_disc_data",&[0,1,2]),
  ("screenshaver.geometry.animated_smooth_sphere_union_field_3d","maker_b354_animated_smooth_sphere_union_field_3d",&[0,1,5]),
  ("screenshaver.procedural_textures.sparse_cellular_particle_field_3d","maker_scpf3_eval",&[0,1,2]),
 ];
 fn particle_reuse_graph(module:&str,ports:&[usize])->(Graph,NodeId){
  let _=crate::maker_library::initialize();
  let mut graph=Graph::blank();let out=graph.nodes[0].id;
  let node=graph.add(module,[0.0;2]).unwrap();
  let blend=graph.add("screenshaver.compositing.masked_color_blend",[0.0;2]).unwrap();
  for (slot,&port) in ports.iter().enumerate(){
   let ty=graph.node(node).unwrap().output_port(port).unwrap().ty;
   if slot==2||(ty=="float" && module=="screenshaver.particles.bezier_curve_particle_system_3d" && ports.len()>1){
    graph.connect(node,port,blend,2).unwrap();
   }else if ty=="float"{
    let palette=graph.add("screenshaver.color.cosine_palette",[0.0;2]).unwrap();
    graph.connect(node,port,palette,0).unwrap();graph.connect(palette,0,blend,slot).unwrap();
   }else{graph.connect(node,port,blend,slot).unwrap();}
  }
  graph.connect(blend,0,out,0).unwrap();
  (graph,node)
 }
 #[test]
 fn particle_batch1_multi_output_reuse_all_export_formats(){
  for &(module,helper,ports) in PARTICLE_REUSE_CASES {
   let (g,id)=particle_reuse_graph(module,ports);
   let graph_record=crate::deconstruct_shader::export_comment(&g).unwrap();
   let temporary=format!("maker_particle_shared_{id}");
   assert!(fragment_source(&g).unwrap().contains(&format!("{temporary}={helper}(")));
   for format in ExportFormat::ALL{
    let s=fragment_source_for_file_export(&g,"",format).unwrap();
    assert!(s.contains(&graph_record));
    assert_eq!(s.matches(&format!("{temporary}={helper}(")).count(),1,"{module} {format:?}");
    assert!(!s.contains("Screenshaver-Multipass-v1:"));
    if module=="screenshaver.particles.bezier_curve_particle_system_3d" {
     assert!(s.contains(BEZIER_ARC_FAST));
     assert!(s.contains(BEZIER_FRACTION_FAST));
    }
   }
   for &port in ports {
    let (single,single_id)=particle_reuse_graph(module,&[port]);
    let s=fragment_source(&single).unwrap();
    assert!(!s.contains(&format!("maker_particle_shared_{single_id}=")));
    if module=="screenshaver.fields.independent_floating_particle_field_2d" {
     let line=s.lines().find(|l|l.contains(&format!("v{single_id}_p{port}="))).unwrap();
     let ending=match port{0=>",0).x;",1=>",1).y;",_=>",2),vec2(1.0));"};
     assert!(line.ends_with(ending),"{line}");
    }
   }
  }
 }
 #[test]
 fn particle_batch1_floating_modes_share_only_identical_arguments(){
  let _=crate::maker_library::initialize();
  let official=crate::maker_library::get().modules.get("screenshaver.fields.independent_floating_particle_field_2d").unwrap();
  let make=|port|match port {
   0=>(0,"float","maker_ifp_evaluate(p,t,args,0).x".to_owned()),
   1=>(1,"float","maker_ifp_evaluate(p,t,args,1).y".to_owned()),
   2=>(2,"float","dot(maker_ifp_evaluate(p,t,args,2),vec2(1.0))".to_owned()),
   _=>panic!("unexpected mode"),
  };
  for ports in [&[0,1][..],&[0,2],&[1,2],&[0,1,2]]{
   let mut expressions=ports.iter().map(|&p|make(p)).collect::<Vec<_>>();
   let mut src=String::new();reuse_particle_outputs(official,7,&mut expressions,&mut src);
   assert_eq!(src,"  vec2 maker_particle_shared_7=maker_ifp_evaluate(p,t,args,2);\n");
   assert!(expressions.iter().all(|(_,_,e)|!e.contains("maker_ifp_evaluate")));
  }
  let mut different=vec![make(0),make(1)];
  different[1].2=different[1].2.replace("(p,","(q,");
  let old=different.clone();let mut src=String::new();reuse_particle_outputs(official,7,&mut different,&mut src);
  assert!(src.is_empty());assert_eq!(different,old);
  let mut untrusted=official.clone();untrusted.trust=crate::maker_module::Trust::Community;
  let mut expressions=vec![make(0),make(1)];let old=expressions.clone();
  reuse_particle_outputs(&untrusted,7,&mut expressions,&mut src);
  assert!(src.is_empty());assert_eq!(expressions,old);
 }
 // Reconstruct the exact old per-output expressions and legacy arc-table
 // implementation from the emitted audited common call, for independent
 // before/after GL evaluation of the relevant source transformation.
 fn particle_batch1_reference(source:&str,id:NodeId,module:&str)->String{
  let temporary=format!("maker_particle_shared_{id}");
  let line=source.lines().find(|l|l.contains(&format!("{temporary}="))).unwrap();
  let call=line.split_once('=').unwrap().1.trim_end_matches(';');
  let mut result=source.replacen(&format!("{line}\n"),"",1);
  if module=="screenshaver.fields.independent_floating_particle_field_2d"{
   let prefix=call.strip_suffix(",2)").unwrap();
   result=result.replace(&format!("{temporary}.x"),&format!("{prefix},0).x"))
       .replace(&format!("{temporary}.y"),&format!("{prefix},1).y"))
       .replace(&temporary,call);
  }else{result=result.replace(&temporary,call);}
  if module=="screenshaver.particles.bezier_curve_particle_system_3d"{
   result=result.replacen(BEZIER_ARC_FAST,BEZIER_ARC_LEGACY,1)
         .replacen(BEZIER_FRACTION_FAST,BEZIER_FRACTION_LEGACY,1);
  }
  result
 }
 #[test]
 #[ignore = "requires an offscreen or desktop OpenGL compatibility context"]
 fn particle_batch1_gl_export_pixels(){
  let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
  {let attr=video.gl_attr();attr.set_context_profile(sdl2::video::GLProfile::Compatibility);attr.set_context_version(3,3);}
  let window=video.window("Particle optimization regression",16,16).hidden().opengl().build().unwrap();
  let _context=window.gl_create_context().unwrap();gl::load_with(|s|video.gl_get_proc_address(s) as *const _);
  let modern_vert="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
  let legacy_vert="#version 120\nattribute vec2 pos;void main(){gl_Position=vec4(pos,0,1);}";
  let wrap=|src:&str,format:ExportFormat|match format{
   ExportFormat::Native=>src.to_owned(),
   ExportFormat::Shadertoy=>format!("#version 330 core\nuniform vec3 iResolution;uniform float iTime;out vec4 maker_test_frag;\n{src}\nvoid main(){{mainImage(maker_test_frag,gl_FragCoord.xy);}}"),
   ExportFormat::Sandbox=>format!("#version 120\n{src}"),
   ExportFormat::Isf=>format!("#version 120\nuniform vec2 RENDERSIZE;uniform float TIME;\n{src}"),
  };
  unsafe{
   let (mut vao,mut vbo,mut fbo,mut tex)=(0,0,0,0);
   gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
   gl::GenBuffers(1,&mut vbo);gl::BindBuffer(gl::ARRAY_BUFFER,vbo);
   let vertices:[f32;6]=[-1.,-1.,3.,-1.,-1.,3.];
   gl::BufferData(gl::ARRAY_BUFFER,std::mem::size_of_val(&vertices) as isize,vertices.as_ptr().cast(),gl::STATIC_DRAW);
   gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);
   gl::Disable(gl::BLEND);gl::Disable(gl::DEPTH_TEST);gl::Disable(gl::SCISSOR_TEST);
   for &(module,_,ports) in PARTICLE_REUSE_CASES {
    let (mut g,id)=particle_reuse_graph(module,ports);
    // Representative dense settings; retain ordinary/default Time inputs.
    for (key,value) in [("count",64.),("density",64.),("sphere_count",32.)]{
     if g.node(id).unwrap().parameters.contains_key(key){
      g.node_mut(id).unwrap().parameters.insert(key.into(),serde_json::json!(value));
     }
    }
    if module=="screenshaver.fields.independent_floating_particle_field_2d"{
     g.node_mut(id).unwrap().parameters.insert("count".into(),serde_json::json!(256));
    }
    for format in ExportFormat::ALL{
     // Batch 1 tests its portable transformation, independent of the
     // optional Batch 2A native resource. Batch 2A runs its own Image+pass
     // comparison through the multipass runtime.
     let s=if format==ExportFormat::Native{
      fragment_source_stage(&g,"",Some(format),false,false,None,None).unwrap()
     }else{fragment_source_for_export(&g,"",format).unwrap()};
     let reference=particle_batch1_reference(&s,id,module);
     let is_legacy=matches!(format,ExportFormat::Sandbox|ExportFormat::Isf);
     let vert=if is_legacy{legacy_vert}else{modern_vert};
     let a=crate::compile_shader::build_program(vert,&wrap(&reference,format)).unwrap_or_else(|e|panic!("{module} {format:?} reference: {e}"));
     let b=crate::compile_shader::build_program(vert,&wrap(&s,format)).unwrap_or_else(|e|panic!("{module} {format:?} optimized: {e}"));
     for (w,h) in if format==ExportFormat::Native{vec![(192,108),(640,360)]}else{vec![(192,108)]}{
      gl::BindTexture(gl::TEXTURE_2D,tex);
      gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA8 as i32,w,h,0,gl::RGBA,gl::UNSIGNED_BYTE,std::ptr::null());
      gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);
      gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
      assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
      gl::BindTexture(gl::TEXTURE_2D,0);gl::Viewport(0,0,w,h);
      let draw=|program:u32,t:f32|{
       gl::UseProgram(program);
       for key in [b"iResolution\0".as_slice()]{gl::Uniform3f(gl::GetUniformLocation(program,key.as_ptr().cast()),w as f32,h as f32,1.);}
       for key in [b"resolution\0".as_slice(),b"RENDERSIZE\0"]{gl::Uniform2f(gl::GetUniformLocation(program,key.as_ptr().cast()),w as f32,h as f32);}
       for key in [b"iTime\0".as_slice(),b"time\0",b"TIME\0"]{gl::Uniform1f(gl::GetUniformLocation(program,key.as_ptr().cast()),t);}
       let mut pos=-1;
       if is_legacy{pos=gl::GetAttribLocation(program,b"pos\0".as_ptr().cast());assert!(pos>=0);gl::EnableVertexAttribArray(pos as u32);gl::VertexAttribPointer(pos as u32,2,gl::FLOAT,gl::FALSE,0,std::ptr::null());}
       gl::Finish();let start=std::time::Instant::now();gl::DrawArrays(gl::TRIANGLES,0,3);gl::Finish();
       let ms=start.elapsed().as_secs_f64()*1000.0;
       if pos>=0{gl::DisableVertexAttribArray(pos as u32);}
       let mut pixels=vec![0u8;(w*h*4)as usize];gl::ReadPixels(0,0,w,h,gl::RGBA,gl::UNSIGNED_BYTE,pixels.as_mut_ptr().cast());
       (ms,pixels)
      };
      let mut before=Vec::new();let mut after=Vec::new();
      for (i,t) in [0.0,0.5,2.0,5.0].into_iter().enumerate(){
       let (ma,pa)=draw(a,t);let (mb,pb)=draw(b,t);
       assert!(pa==pb,"{module} {format:?} {w}x{h} time {t}: differing bytes {}",pa.iter().zip(&pb).filter(|(x,y)|x!=y).count());
       if i>0{before.push(ma);after.push(mb);}
      }
      before.sort_by(f64::total_cmp);after.sort_by(f64::total_cmp);
      eprintln!("[PARTICLE BATCH1] {module} {format:?} {w}x{h} before={:.3}ms after={:.3}ms exact_pixels=yes",before[1],after[1]);
     }
     gl::DeleteProgram(a);gl::DeleteProgram(b);
    }
   }
   gl::DeleteFramebuffers(1,&fbo);gl::DeleteTextures(1,&tex);gl::DeleteBuffers(1,&vbo);gl::DeleteVertexArrays(1,&vao);
  }
 }

 #[test] fn text_surface_resamples_connected_color_and_distance() {
  let _ = crate::maker_library::initialize();
  let mut graph = Graph::blank();
  let output = graph.nodes[0].id;
  let text = graph.add(text_block::ID, [0.0; 2]).unwrap();
  let color = graph.add("screenshaver.color.cosine_palette", [0.0; 2]).unwrap();
  let sphere = graph.add("screenshaver.geometry.sdf_sphere", [0.0; 2]).unwrap();
  graph.connect(color, 0, text, 1).unwrap();
  graph.connect(sphere, 0, text, 3).unwrap();
  graph.connect(text, 0, output, 0).unwrap();
  let shader = fragment_source(&graph).unwrap();
  let declaration = shader.find(&format!("vec3 maker_callable_{color}_0(vec3 maker_position);")).unwrap();
  let surface = shader.find(&format!("vec4 text_block_surface_{text}")).unwrap();
  let definition = shader.find(&format!("float maker_callable_{sphere}_0(vec3 maker_position){{")).unwrap();
  assert!(declaration < surface && surface < definition);
  assert!(shader.contains(&format!("maker_callable_{sphere}_0(p)")));
  assert!(!shader.contains(&format!("vec3 v{color}_p0")));
 }
 #[test] fn fullerene_callable_preserves_unconnected_center() {
  let _ = crate::maker_library::initialize();
  let mut graph = Graph::blank();
  let output=graph.nodes[0].id;
  let cage=graph.add("screenshaver.geometry.fullerene_cage_field_3d",[0.0;2]).unwrap();
  let camera=graph.add("screenshaver.camera.orthographic_camera_ray_generator",[0.0;2]).unwrap();
  let march=graph.add("screenshaver.fields.sdf_raymarch",[0.0;2]).unwrap();
  graph.connect(cage,0,march,0).unwrap();
  graph.connect(camera,0,march,2).unwrap();
  graph.connect(camera,1,march,3).unwrap();
  graph.connect(march,0,output,0).unwrap();
  let shader=fragment_source(&graph).unwrap();
  assert!(shader.contains("return maker_fullerene_eval(maker_position,vec3(0.0),u_time,"));
  assert!(!shader.contains("maker_fullerene_eval(maker_position,maker_position,"));
  assert!(shader.contains(&format!("maker_callable_{cage}_0(sample_position)")));
 }
 #[test] fn fullerene_callable_preserves_connected_center() {
  let _ = crate::maker_library::initialize();
  let mut graph=Graph::blank();
  let cage=graph.add("screenshaver.geometry.fullerene_cage_field_3d",[0.0;2]).unwrap();
  let camera=graph.add("screenshaver.camera.orthographic_camera_ray_generator",[0.0;2]).unwrap();
  graph.connect(camera,0,cage,1).unwrap();
  let mut callable=CallableGenerator::new(&graph);
  callable.require(cage,0,"float").unwrap();
  let expected=format!("return maker_fullerene_eval(maker_position,maker_callable_{camera}_0(maker_position),u_time,");
  assert!(callable.definitions.iter().any(|d|d.contains(&expected)));
 }
 #[test] fn spatial_spirographic_callable_preserves_fixed_and_connected_center() {
  let _ = crate::maker_library::initialize();
  let mut graph=Graph::blank();
  let spiro=graph.add("screenshaver.geometry.spirographic_gear_curve_field_3d",[0.0;2]).unwrap();
  // Official registration infers this role even when the authored role is
  // empty. The callable must not mistake the fixed anchor for the sample.
  assert_eq!(graph.node(spiro).unwrap().definition().inputs[1].semantic_role,"position3d");
  let mut callable=CallableGenerator::new(&graph);
  callable.require(spiro,0,"float").unwrap();
  callable.require(spiro,2,"vec3").unwrap();
  let fixed="return maker_sg3_field(maker_position,vec3(0.0),maker_sg3_config(u_time,";
  for (port,member) in [(0,"distance"),(2,"surface_color")] {
   let definition=callable.definitions.iter().find(|d|d.contains(&format!("maker_callable_{spiro}_{port}(vec3 maker_position){{"))).unwrap();
   assert!(definition.contains(fixed),"{definition}");
   assert!(definition.contains(&format!(").{member};")));
  }
  let camera=graph.add("screenshaver.camera.orthographic_camera_ray_generator",[0.0;2]).unwrap();
  graph.connect(camera,0,spiro,1).unwrap();
  let mut callable=CallableGenerator::new(&graph);
  callable.require(spiro,0,"float").unwrap();
  let wired=format!("return maker_sg3_field(maker_position,maker_callable_{camera}_0(maker_position),maker_sg3_config(u_time,");
  assert!(callable.definitions.iter().any(|d|d.contains(&wired)));
 }
 #[test] fn identical_calls_reused(){
  let mut e=vec![(0,"float","sample(vec2(0.0),x).x".to_owned()),(1,"float","1.0-sample(vec2(0.0),x).y".to_owned())];
  assert_eq!(reuse_audited_call(&mut e,"sample","shared").as_deref(),Some("sample(vec2(0.0),x)"));
  assert_eq!(e[0].2,"shared.x");assert_eq!(e[1].2,"1.0-shared.y");
 }
 #[test] fn distinct_calls_preserved(){
  let mut e=vec![(0,"float","sample(a).x".to_owned()),(1,"float","sample(b).y".to_owned())];
  let original=e.clone();assert!(reuse_audited_call(&mut e,"sample","shared").is_none());assert_eq!(e,original);
 }
 #[test] fn single_call_preserved(){
  let mut e=vec![(0,"float","sample(a).x".to_owned())];
  assert!(reuse_audited_call(&mut e,"sample","shared").is_none());assert_eq!(e[0].2,"sample(a).x");
 }
}

// A callable is one GLSL function per node output.  All functions take the sampling
// position explicitly, allowing domain transformations to evaluate at different
// coordinates without copying the entire upstream expression tree.
struct CallableGenerator<'a> {
 graph:&'a Graph,
 definitions:Vec<String>,
 signatures:Vec<String>,
 generated:HashSet<(NodeId,usize)>,
 active:HashSet<(NodeId,usize)>,
}
impl<'a> CallableGenerator<'a> {
 fn new(graph:&'a Graph)->Self { Self {graph,definitions:Vec::new(),signatures:Vec::new(),generated:HashSet::new(),active:HashSet::new()} }
 fn name(id:NodeId,port:usize)->String {format!("maker_callable_{id}_{port}")}
 fn reference(&self,id:NodeId,port:usize,position:&str,expected:&str)->Result<String,String>{
  let n=self.graph.node(id).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.callable_source_missing"))?;
  let ty=&n.definition().outputs.get(port).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.callable_output_missing"))?.ty;
  if ty!=expected{return Err(format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.expected_type"), &[("expected", expected), ("actual", &ty)]))}
  if !self.generated.contains(&(id,port)){return Err(format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.source_not_generated"), &[("id", &id.to_string()), ("port", &port.to_string())]))}
  Ok(format!("{}({position})",Self::name(id,port)))
 }
 fn require(&mut self,id:NodeId,port:usize,expected:&str)->Result<(),String>{
  let n=self.graph.node(id).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.callable_source_missing"))?;
  let m=n.definition();
  if resources::scene_sample_only(self.graph,id){
   return Err(runtime_text_or_factory_english("maker.resource.scene_sample_only"));
  }
  if matches!(m.id.as_str(),DEFOCUS_ID|MULTI_SURFACE_ID|ENCAPSULATION_ID){
   return Err(runtime_text_or_factory_english("maker.optics.simulation_batch2.not_callable"));
  }
  if m.id == DEFORMED_GRID {
   return Err(runtime_text_or_factory_english("maker.geometry.deformed_grid_surface_3d.not_callable"));
  }
  if m.id == LIT_VOLUMETRIC_FOG {
   return Err(runtime_text_or_factory_english("maker.volumetrics.lit_fog.not_callable"));
  }
  if m.id == FRACTURED_DIELECTRIC {
   return Err(runtime_text_or_factory_english("maker.optics.fractured_dielectric.not_callable"));
  }
  if m.id == GRAVITATIONAL_BENDING {
   return Err(runtime_text_or_factory_english("maker.optics.gravitational_bending.not_callable"));
  }
  if m.id == INTERNAL_REFLECTION {
   return Err(runtime_text_or_factory_english("maker.optics.internal_reflection.not_callable"));
  }
  let material=materials::output_slot(m)==Some(port);
  let curve=curves::output_slot(m)==Some(port);
  let curve3=curves3d::output_slot(m)==Some(port);
  let particle=particles2d::output_slot(m)==Some(port);
  let particle3=particles3d::output_slot(m)==Some(port);
  let ty=if particle3{particles3d::PORT_TYPE.to_owned()}else if particle{particles2d::PORT_TYPE.to_owned()}else if curve3{curves3d::PORT_TYPE.to_owned()}else if curve{curves::PORT_TYPE.to_owned()}else if material{materials::PORT_TYPE.to_owned()}else{m.outputs.get(port).ok_or_else(|| runtime_text_or_factory_english("maker.compiler.validation.callable_output_missing"))?.ty.clone()};
  if m.id=="screenshaver.test.universal_test" && (ty=="field2d" || ty=="field3d") {
   if ty!=expected{return Err(format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.expected_type"), &[("expected", expected), ("actual", &ty)]))}
   if self.generated.insert((id,port)) {
    let function=if ty=="field2d" {format!("maker_field2d_{id}_{port}")}else{Self::name(id,port)};
    let arg=if ty=="field2d" {"vec2"}else{"vec3"};
    let fallback=if ty=="field2d" {"maker_universal_field2d_fallback"}else{"maker_universal_field3d_fallback"};
    self.signatures.push(format!("float {function}({arg} maker_position);\n"));
    self.definitions.push(format!("float {function}({arg} maker_position){{return {fallback}(maker_position);}}\n"));
   }
   return Ok(())
  }
  if ty!=expected{return Err(format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.expected_type"), &[("expected", expected), ("actual", &ty)]))}
  if self.generated.contains(&(id,port)){return Ok(())}
  if !self.active.insert((id,port)){return Err(runtime_text_or_factory_english("maker.compiler.validation.callable_field_cycle"))}
  let result=(||->Result<(String,String),String>{
   if m.terminal{return Err(runtime_text_or_factory_english("maker.compiler.validation.output_terminal_cannot_be_sampled"))}
   let mut vars=HashMap::new();
   let position="maker_position";
   let domain_position=if m.id=="screenshaver.geometry.domain_repeat_3d" {
    format!("(mod(({position})+0.5*vec3(u_n{id}_span_x,u_n{id}_span_y,u_n{id}_span_z),vec3(u_n{id}_span_x,u_n{id}_span_y,u_n{id}_span_z))-0.5*vec3(u_n{id}_span_x,u_n{id}_span_y,u_n{id}_span_z))")
   }else if m.id=="screenshaver.geometry.domain_fold_3d"{
    format!("maker_blue_fold_{id}({position})")
   }else if m.id=="screenshaver.geometry.rotation_3d"{
    format!("maker_rotate_3d({position},u_n{id}_xy+u_time*u_n{id}_speed,u_n{id}_yz+u_time*u_n{id}_speed,u_n{id}_xz+u_time*u_n{id}_speed)")
   }else{position.to_owned()};
   for (index,input) in m.inputs.iter().enumerate(){
    if deferred_input(&m.id, index) { continue; }
    let is_domain=(m.id=="screenshaver.geometry.domain_repeat_3d" || m.id=="screenshaver.geometry.domain_fold_3d" || m.id=="screenshaver.geometry.rotation_3d") && input.id=="field";
    let value=if input.ty=="field2d" && resources::buffered_input(self.graph,id,index).is_some(){
     resources::field_sampler_name(id,index)
    }else if resources::planar_position_sampler(&m.id) && resources::buffered_input(self.graph,id,index).is_some(){
     // This is a genuinely planar offset sampler even when the outer
     // callable uses vec3; use the existing vec2 Position substitution.
     let sample_position=vars.get("position").ok_or_else(||runtime_text_or_factory_english("maker.resource.plan"))?;
     format!("{}({sample_position})",resources::value_sampler_name(id,index))
    }else if is_domain {
     let c=self.graph.input_connection(id,index).ok_or_else(||format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.connected_field"), &[("module", &m.name)]))?;
     self.require(c.from,c.from_port,&input.ty)?;
     format!("{}({domain_position})",Self::name(c.from,c.from_port))
    }else if matches!(m.id.as_str(), "screenshaver.geometry.fullerene_cage_field_3d" | "screenshaver.geometry.spirographic_gear_curve_field_3d" | meshes::TORUS_KNOT | "screenshaver.geometry.algebraic_implicit_surface_field_3d" | "screenshaver.geometry.superformula_surface_field_3d" | "screenshaver.geometry.radial_tapered_primitive_array_field_3d" | "screenshaver.geometry.pursuit_polygon_stack_3d" | "screenshaver.geometry.indexed_spatial_ring_field_3d") && input.id=="center" && self.graph.input_connection(id,index).is_none(){
     // The inferred position3d role describes the fixed object center, not a
     // second ray-march sample. Rebinding it to maker_position collapses the SDF.
     // Keep the authored default; wired centers still follow the normal callable path.
     disconnected_input(&m.id,input,id)
    }else if self.graph.input_connection(id,index).is_none() && matches!((m.id.as_str(),input.id.as_str()),
       ("screenshaver.volumetrics.volumetric_flame_temperature_field_3d" | "screenshaver.volumetrics.buoyant_smoke_plume_density_field_3d","origin") |
       ("screenshaver.fields.spherical_power_fractal_field_3d","center") |
       ("screenshaver.volumetrics.spiral_galaxy_gas_dust_field_3d" | "screenshaver.volumetrics.procedural_cloud_bank_density_field_3d" | "screenshaver.volumetrics.filamentary_nebula_density_field_3d" | "screenshaver.volumetrics.supernova_remnant_pulsar_field_3d","center") |
       (LOCAL_VOLUME_ID | AESTHETIC_SHADOW,"light_position")) {
     // Library inference marks origin/center as position3d, but these are fixed
     // world-space anchors, not another copy of the callable sampling position.
     disconnected_input(&m.id,input,id)
    }else if particle3&&particles3d::fixed_anchor(m,&input.id)&&self.graph.input_connection(id,index).is_none(){
     disconnected_input(&m.id,input,id)
    }else if particle&&particles2d::fixed_anchor(m,&input.id)&&self.graph.input_connection(id,index).is_none(){
     disconnected_input(&m.id,input,id)
    }else if (curve3||curves3d::input_wires(self.graph,id).iter().any(Option::is_some))&&curves3d::fixed_anchor(m,&input.id)&&self.graph.input_connection(id,index).is_none(){
     disconnected_input(&m.id,input,id)
    }else if input.semantic_role=="position3d" && input.ty=="vec3" && self.graph.input_connection(id,index).is_none(){position.to_owned()}
    else if (input.semantic_role=="position2d"||input.semantic_role=="uv") && input.ty=="vec2" && self.graph.input_connection(id,index).is_none(){format!("({position}).xy")}
    else if input.id=="position" && input.ty=="vec3" && self.graph.input_connection(id,index).is_none(){position.to_owned()}
    else if m.id=="screenshaver.color.angular_wave_background" && input.id=="direction" && self.graph.input_connection(id,index).is_none(){position.to_owned()}
    else if m.id=="screenshaver.camera.sinusoidal_path" && input.id=="z" && self.graph.input_connection(id,index).is_none(){format!("({position}).z")}
    else if let Some(c)=self.graph.input_connection(id,index){
     self.require(c.from,c.from_port,&input.ty)?;
     format!("{}({position})",Self::name(c.from,c.from_port))
    }else{disconnected_input(&m.id,input,id)};
    if value.is_empty(){return Err(format_named_parameters(&runtime_text_or_factory_english("maker.compiler.validation.missing_callable"), &[("module", &m.id), ("input", &input.id)]))}
    vars.insert(input.id.clone(),value);
   }
   for parameter in &m.parameters{vars.insert(parameter.id.clone(),format!("u_n{}_{}",id,parameter.id));}
   if is_live_flock(&m.id) { vars.insert("flock_mask".into(), multipass_export::sampler_function(id)); }
 if m.id == text_block::ID { vars.insert("text_block".into(), format!("maker_text_block_{id}")); }
 if m.id == text_block::CRAWL_ID { vars.insert("crawl_ink".into(), format!("maker_crawl_ink_{id}")); }
 if m.id == FIBER_OPTIC_ID { vars.insert("fiber_art".into(), format!("maker_fiber_{id}_art")); }
 if m.id == ADAPTIVE_VOXEL_ID { vars.insert("voxel_prefix".into(), format!("maker_avox_{id}_")); }
 if m.id == ADAPTIVE_CHROMATIC_ID { vars.insert("acp_prefix".into(), format!("maker_acp_{id}_")); }
 if m.id == CHROMATIC_VOLUME_ID { vars.insert("volume_prefix".into(), format!("maker_cvi_{id}_")); }
 if m.id == LOCAL_VOLUME_ID { vars.insert("local_volume_prefix".into(), format!("maker_lvi_{id}_")); }
 if let Some((prefix,_))=aesthetic_callable_spec(&m.id) {vars.insert("aesthetic_prefix".into(),format!("{prefix}{id}_"));}
 if m.id==delaunay::ID {vars.insert("del_prefix".into(),format!("maker_del_{id}_"));}
   let mut setup=String::new();
   if material||m.id==materials::GGX_ID{
    materials::bind_inputs(self.graph,id,&mut vars,&mut setup,material,|c|{
     self.require(c.from,c.from_port,materials::PORT_TYPE)?;
     Ok(format!("{}({position})",Self::name(c.from,c.from_port)))
    })?;
   }
   let curve_result=curves::bind_consumer(self.graph,id,m,&vars,&mut setup,|c|{
    self.require(c.from,c.from_port,curves::PORT_TYPE)?;
    Ok(format!("{}({position})",Self::name(c.from,c.from_port)))
   })?;
   let paths3=curves3d::bind_inputs(self.graph,id,&mut setup,|c|{
    self.require(c.from,c.from_port,curves3d::PORT_TYPE)?;
    Ok(format!("{}({position})",Self::name(c.from,c.from_port)))
   })?;
   let curve3_result=if curve3||particle3||curves3d::direct_curve_output(m,port){None}else{curves3d::bind_consumer(id,m,&vars,&mut setup,&paths3)?};
   let particle_path=particles2d::bind_input(self.graph,id,&mut setup,|c|{
    self.require(c.from,c.from_port,particles2d::PORT_TYPE)?;
    Ok(format!("{}({position})",Self::name(c.from,c.from_port)))
   })?;
   let particle_result=if particle||particle3{None}else{particles2d::bind_consumer(id,m,&vars,&mut setup,particle_path.as_deref())?};
   let particle3_path=particles3d::bind_input(self.graph,id,&mut setup,|c|{
    self.require(c.from,c.from_port,particles3d::PORT_TYPE)?;
    Ok(format!("{}({position})",Self::name(c.from,c.from_port)))
   })?;
   let particle3_result=if particle3||particle{None}else{particles3d::bind_consumer(id,m,&vars,&mut setup,particle3_path.as_deref())?};
   let expression=if curves3d::direct_curve_output(m,port){curves3d::direct_curve_expression(id,m,port,&vars,&paths3)?}else if particle3{particles3d::output_expression(m,&vars,particle3_path.as_deref(),paths3[0].as_deref())?}else if let Some(result)=particle3_result{format!("{result}.{}",m.outputs[port].id)}else if particle{particles2d::output_expression(m,&vars,particle_path.as_deref())?}else if let Some(result)=particle_result{format!("{result}.{}",m.outputs[port].id)}else if curve3{curves3d::output_expression(m,&vars,paths3[0].as_deref())?}else if let Some(result)=curve3_result{format!("{result}.{}",m.outputs[port].id)}else if curve{curves::output_expression(m,&vars)?}else if let Some(result)=curve_result{format!("{result}.{}",m.outputs[port].id)}else if material{materials::output_expression(m,id,&vars,&mut setup)?}else{substitute(&m.glsl_outputs[port],&vars)?};
   let expression=preview_hotspots::mask_expression(m,&expression).unwrap_or(expression);
   Ok((setup,expression))
  })();
  self.active.remove(&(id,port));
  let (setup,expression)=result?;
  let name=Self::name(id,port);
  let glsl_ty=if particle3{"MakerParticleStream3D"}else if particle{"MakerParticleStream2D"}else if curve3{"MakerCurveStream3D"}else if curve{"MakerCurveStream2D"}else if material{"MakerMaterial3D"}else{ty.as_str()};
  self.signatures.push(format!("{glsl_ty} {name}(vec3 maker_position);\n"));
  self.definitions.push(format!("{glsl_ty} {name}(vec3 maker_position){{vec2 maker_uv=maker_position.xy;{setup}return {expression};}}\n"));
  self.generated.insert((id,port));
  if let Some(slot)=self.graph.node(id).filter(|n|n.callable_spec()==Some((port,"field2d"))).and_then(|n|n.callable_output_index()) {
   let wrapper=format!("maker_field2d_{id}_{slot}");
   self.signatures.push(format!("float {wrapper}(vec2 p);\n"));
   self.definitions.push(format!("float {wrapper}(vec2 p){{return {name}(vec3(p,0.0));}}\n"));
  }
  Ok(())
 }
}
