//! Data-only Maker module definitions. Trust is assigned by the loader, never JSON.
use crate::manage_localization::{format_named_parameters, runtime_text_or_factory_english};
use serde_json::Value;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Trust { Official, Community }
#[derive(Clone,Debug)]
pub struct Port { pub id:String, pub name:String, pub ty:String, pub default:String, pub semantic_role:String }
#[derive(Clone,Debug)]
pub struct Parameter { pub id:String, pub name:String, pub ty:String, pub default:Value, pub min:f32, pub max:f32, pub options:Vec<String> }
#[derive(Clone,Debug)]
pub struct Module {
    pub id:String, pub name:String, pub category:String, pub created_by:String, pub creator_email:Option<String>, pub attributed_to:Vec<String>,
    pub description:String, pub uses:String, pub notes:String, pub header_color:[u8;3],
    pub inputs:Vec<Port>, pub outputs:Vec<Port>, pub parameters:Vec<Parameter>,
    pub glsl:String, pub glsl_outputs:Vec<String>, pub helpers:String, pub terminal:bool, pub trust:Trust,
}
fn required<'a>(v:&'a Value,key:&str)->Result<&'a str,String>{v.get(key).and_then(Value::as_str).filter(|s|!s.trim().is_empty()).ok_or_else(||format_named_parameters(&runtime_text_or_factory_english("maker.module.validation.field_missing"), &[("field", key)]))}
/// Fixed resource slots preserved when old official mappings gain value outputs.
/// No community modules or other ports can use this reservation mechanism.
pub(crate) fn reserved_resource_slot(id:&str,port:&str,ty:&str)->Option<usize>{
 match (id,port,ty){
  ("screenshaver.geometry.enneper_surface_mapping_3d"|"screenshaver.geometry.generalized_petal_surface_mapping_3d"|"screenshaver.fields.generalized_mobius_strip_surface_mapping_3d"|"screenshaver.fields.generalized_ruled_surface_mapping_3d","indexed_mesh3d","mesh3d")=>Some(5),
  ("screenshaver.fields.gerstner_wave_surface_mapping_3d","indexed_mesh3d","mesh3d")=>Some(6),
  ("screenshaver.fields.gerstner_wave_surface_mapping_3d","height_buffer","render_buffer_2d")=>Some(5),
  ("screenshaver.geometry.parametric_bridge_tube_field_3d","curve_stream3d","curve_stream3d")=>Some(3),
  ("screenshaver.fields.viviani_curve_field_3d","curve_stream3d","curve_stream3d")=>Some(5),
  _=>None,
 }
}
fn ports(v:&Value,key:&str,trust:Trust,id:&str)->Result<Vec<Port>,String>{
    let list=v.get(key).and_then(Value::as_array).ok_or_else(||format_named_parameters(&runtime_text_or_factory_english("maker.module.validation.array_missing"), &[("field", key)]))?;
    list.iter().enumerate().map(|(slot,p)|{
        let ty=required(p,"type")?.to_string();
        if !matches!(ty.as_str(),"float"|"vec2"|"vec3"|"field2d"|"field3d") && !(trust==Trust::Official && key=="outputs" && reserved_resource_slot(id,required(p,"id")?,&ty)==Some(slot)){return Err(format_named_parameters(&runtime_text_or_factory_english("maker.module.validation.port_type"), &[("type", &ty)]))}
        let semantic_role=p.get("semantic_role").and_then(Value::as_str).unwrap_or("");
        if !matches!(semantic_role,""|"uv"|"position2d"|"offset2d"|"direction2d"|"position3d"|"direction3d"|"normal3d"|"color"|"distance"|"time"|"angle"|"mask"|"intensity"|"curvature"|"occlusion") {return Err(format_named_parameters(&runtime_text_or_factory_english("maker.module.validation.semantic_role"), &[("role", semantic_role)]))}
        Ok(Port{id:required(p,"id")?.into(),name:required(p,"name")?.into(),ty,default:p.get("default").and_then(Value::as_str).unwrap_or("").into(),semantic_role:semantic_role.into()})
    }).collect()
}
impl Module {
 pub fn parse(src:&str,trust:Trust)->Result<Self,String>{
    let v:Value=serde_json::from_str(src).map_err(|e|e.to_string())?;
    if v.get("schema_version").and_then(Value::as_u64)!=Some(1){return Err(runtime_text_or_factory_english("maker.module.validation.schema"))}
    let id=required(&v,"id")?.to_string();
    if !id.chars().all(|c|c.is_ascii_lowercase()||c.is_ascii_digit()||c=='.'||c=='_'||c=='-') || !id.contains('.') {return Err(crate::manage_localization::runtime_text_or_factory_english("maker.graph.module_id_invalid"))}
    if trust==Trust::Community && (id=="screenshaver"||id.starts_with("screenshaver.")){return Err(runtime_text_or_factory_english("maker.module.validation.reserved_id"))}
    let color=required(&v,"header_color")?;
    if color.len()!=7||!color.starts_with('#'){return Err(runtime_text_or_factory_english("maker.module.validation.header_format"))}
    let rgb=|i|u8::from_str_radix(&color[i..i+2],16).map_err(|_|runtime_text_or_factory_english("maker.module.validation.header_value"));
    let inputs=ports(&v,"inputs",trust,&id)?;let outputs=ports(&v,"outputs",trust,&id)?;
     // Audited retrofits retain their original synthesized callable
     // slot while appending real value outputs. Other definitions retain the
     // ordinary implicit-callable rule; community permissions are unchanged.
     let reserved_slot=match (trust,&*id){
        (Trust::Official,"screenshaver.geometry.dupin_cyclide_field_3d")=>Some((4,"field3d")),
        (Trust::Official,"screenshaver.geometry.dini_surface_mapping_3d"|"screenshaver.geometry.projective_surface_mapping_3d"|"screenshaver.geometry.enneper_surface_mapping_3d"|"screenshaver.geometry.generalized_petal_surface_mapping_3d"|"screenshaver.fields.generalized_mobius_strip_surface_mapping_3d"|"screenshaver.fields.generalized_ruled_surface_mapping_3d"|"screenshaver.fields.gerstner_wave_surface_mapping_3d")=>Some((4,"field2d")),
        (Trust::Official,"screenshaver.geometry.torus_knot_link_field_3d")=>Some((7,"field3d")),
        (Trust::Official,"screenshaver.fields.chaotic_trajectory_proximity_field_3d")=>Some((5,"field3d")),
        (Trust::Official,"screenshaver.geometry.curve_stitching_field_3d")=>Some((4,"field3d")),
        (Trust::Official,"screenshaver.geometry.deforming_hilbert_curve_3d")=>Some((4,"field2d")),
        (Trust::Official,"screenshaver.geometry.differential_growth_curve_field_3d")=>Some((6,"field3d")),
        (Trust::Official,"screenshaver.geometry.fullerene_cage_field_3d")=>Some((8,"field3d")),
        (Trust::Official,"screenshaver.fields.generalized_spatial_braid_field_3d")=>Some((4,"field3d")),
        (Trust::Official,"screenshaver.geometry.parametric_bridge_tube_field_3d")=>Some((2,"field3d")),
        (Trust::Official,"screenshaver.geometry.polyhedral_edge_network_field_3d")=>Some((5,"field3d")),
        (Trust::Official,"screenshaver.geometry.projected_curve_stitching_field_4d")=>Some((4,"field3d")),
        (Trust::Official,"screenshaver.geometry.recursive_botanical_branch_field_3d")=>Some((5,"field3d")),
        (Trust::Official,"screenshaver.geometry.regular_polytope_spatial_projection_field_3d")=>Some((5,"field3d")),
        (Trust::Official,"screenshaver.geometry.spherical_geodesic_web_accumulation_3d")=>Some((8,"field3d")),
        (Trust::Official,"screenshaver.geometry.spherical_loxodrome_field_3d")=>Some((5,"field3d")),
        (Trust::Official,"screenshaver.fields.villarceau_circle_field_3d")=>Some((5,"field3d")),
        (Trust::Official,"screenshaver.fields.viviani_curve_field_3d")=>Some((4,"field3d")),
        (Trust::Official,"screenshaver.geometry.animated_pleat_field_3d")=>Some((3,"field3d")),
        (Trust::Official,"screenshaver.geometry.axial_harmonic_tube_field_3d")=>Some((5,"field3d")),
        (Trust::Official,"screenshaver.geometry.capped_lobed_extrusion_sdf_3d")=>Some((1,"field3d")),
        (Trust::Official,"screenshaver.geometry.generalized_annular_cross_section_field_3d")=>Some((5,"field3d")),
        (Trust::Official,"screenshaver.geometry.superquadric_surface_field_3d")=>Some((4,"field3d")),
        (Trust::Official,"screenshaver.geometry.implicit_pleat_surface_3d")=>Some((1,"field3d")),
        (Trust::Official,"screenshaver.geometry.depth_coupled_harmonic_surface_field_3d")=>Some((6,"field3d")),
        (Trust::Official,"screenshaver.geometry.gyroid_surface_field_3d")=>Some((2,"field3d")),
        (Trust::Official,"screenshaver.geometry.triply_periodic_surface_field_3d")=>Some((3,"field3d")),
        (Trust::Official,"screenshaver.geometry.algebraic_implicit_surface_field_3d")=>Some((7,"field3d")),
        (Trust::Official,"screenshaver.geometry.radiolarian_shell_3d")=>Some((1,"field3d")),
        (Trust::Official,"screenshaver.geometry.soap_bubble_cluster_field_3d")=>Some((3,"field3d")),
        (Trust::Official,"screenshaver.geometry.superformula_surface_field_3d")=>Some((6,"field3d")),
        (Trust::Official,"screenshaver.geometry.finite_cube_cluster_field")=>Some((1,"field3d")),
        (Trust::Official,"screenshaver.geometry.beveled_polygon_stack_field_3d")=>Some((6,"field3d")),
        (Trust::Official,"screenshaver.geometry.faceted_crystal_cluster_field_3d")=>Some((5,"field3d")),
        (Trust::Official,"screenshaver.geometry.radial_tapered_primitive_array_field_3d")=>Some((4,"field3d")),
        (Trust::Official,"screenshaver.geometry.dislocated_polygon_stack_field_3d"|"screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d"|"screenshaver.geometry.dislocated_nested_shell_field_3d")=>Some((8,"field3d")),
        (Trust::Official,"screenshaver.geometry.pursuit_polygon_stack_3d")=>Some((4,"field3d")),
        (Trust::Official,"screenshaver.geometry.hierarchical_voxel_subdivision_field_3d"|"screenshaver.geometry.adaptive_sdf_voxelization_field_3d"|"screenshaver.geometry.indexed_spatial_ring_field_3d")=>Some((7,"field3d")),
        _=>None,
     };
     let reserved_callable=reserved_slot.is_some_and(|(i,ty)|outputs.get(i).is_some_and(|p|p.id=="callable_field" && p.ty==ty))
        && outputs.iter().filter(|p|p.ty.starts_with("field")).count()==1;
     if outputs.iter().any(|p|p.ty.starts_with("field")) && id!="screenshaver.test.universal_test" && !reserved_callable {return Err(runtime_text_or_factory_english("maker.module.validation.callable_outputs"))}
     if id=="screenshaver.test.universal_test" && outputs.iter().filter(|p|p.ty.starts_with("field")).any(|p|!matches!((p.id.as_str(),p.ty.as_str()),("producer2d","field2d")|("producer3d","field3d"))){return Err(runtime_text_or_factory_english("maker.module.validation.universal_producer"))}
    let valid_ident=|s:&str|{let mut chars=s.chars();chars.next().is_some_and(|c|c.is_ascii_alphabetic()||c=='_')&&chars.all(|c|c.is_ascii_alphanumeric()||c=='_')};
    if inputs.iter().chain(outputs.iter()).any(|p|!valid_ident(&p.id)){return Err(runtime_text_or_factory_english("maker.module.validation.port_identifier"))}
    let mut parameters=Vec::new();
    for p in v.get("parameters").and_then(Value::as_array).ok_or_else(|| runtime_text_or_factory_english("maker.module.validation.parameters_missing"))?{
        let ty=required(p,"type")?.to_string();
        if !matches!(ty.as_str(),"float"|"color3"|"choice") && !(ty=="text" && matches!(id.as_str(),"screenshaver.geometry.bouncing_text_block_3d"|"screenshaver.patterns.perspective_text_crawl_2d") && p.get("default").is_some_and(Value::is_string)){return Err(format_named_parameters(&runtime_text_or_factory_english("maker.module.validation.parameter_type"), &[("type", &ty)]))}
        let default=p.get("default").ok_or_else(|| runtime_text_or_factory_english("maker.module.validation.default_missing"))?.clone();
        if (ty=="float"||ty=="choice") && default.as_f64().is_none(){return Err(runtime_text_or_factory_english("maker.module.validation.numeric_default"))}
        if ty=="color3" && !default.as_array().is_some_and(|a|a.len()==3&&a.iter().all(|x|x.as_f64().is_some())){return Err(runtime_text_or_factory_english("maker.module.validation.rgb_default"))}
        let min=p.get("min").and_then(Value::as_f64).unwrap_or(0.0) as f32;
        let max=p.get("max").and_then(Value::as_f64).unwrap_or(1.0) as f32;
        if min>max{return Err(runtime_text_or_factory_english("maker.module.validation.bounds"))}
        let options=if ty=="choice" {
            let a=p.get("options").and_then(Value::as_array).ok_or_else(|| runtime_text_or_factory_english("maker.module.validation.options_missing"))?;
            // Batch 1 appends two operators to the existing sixteen choices.
            // Admit the audited eighteen-entry menus only for these two
            // official parameters; keep the general and community cap at 16.
            let extended_operator_menu=trust==Trust::Official
                && id=="screenshaver.coordinates.component_wise_coordinate_transformation_2d"
                && matches!(p.get("id").and_then(Value::as_str),Some("x_operator"|"y_operator"))
                && a.len()==18;
            if a.len()<2 || (a.len()>16 && !extended_operator_menu) || a.iter().any(|v|v.as_str().is_none_or(|s|s.trim().is_empty())) {return Err(runtime_text_or_factory_english("maker.module.validation.options_count"))}
            let index=default.as_f64().unwrap_or(-1.0);
            if index.fract()!=0.0 || index<0.0 || index>=a.len() as f64 {return Err(runtime_text_or_factory_english("maker.module.validation.choice_index"))}
            a.iter().map(|v|v.as_str().unwrap().to_owned()).collect()
        } else {Vec::new()};
        let param_id=required(p,"id")?;
        if !valid_ident(param_id){return Err(runtime_text_or_factory_english("maker.module.validation.parameter_identifier"))}
        parameters.push(Parameter{id:param_id.into(),name:required(p,"name")?.into(),ty,default,min,max,options});
    }
    let unique=|items:Vec<&str>|{let mut s=std::collections::HashSet::new();items.into_iter().all(|x|s.insert(x.to_owned()))};
    if !unique(inputs.iter().map(|p|p.id.as_str()).collect())||!unique(outputs.iter().map(|p|p.id.as_str()).collect())||!unique(parameters.iter().map(|p|p.id.as_str()).collect()){return Err(runtime_text_or_factory_english("maker.module.validation.duplicate_identifier"))}
    let terminal=v.get("terminal").and_then(Value::as_bool).unwrap_or(false);
    if terminal && (!outputs.is_empty()||inputs.len()!=1||inputs[0].ty!="vec3"){return Err(runtime_text_or_factory_english("maker.module.validation.terminal_ports"))}
    // Audited official exceptions retain the general eight-output limit.
    let output_limit=if trust==Trust::Official && matches!(id.as_str(),"screenshaver.geometry.fullerene_cage_field_3d"|"screenshaver.geometry.spherical_geodesic_web_accumulation_3d"|"screenshaver.geometry.dislocated_polygon_stack_field_3d"|"screenshaver.geometry.dislocated_nested_polyhedral_cage_field_3d"|"screenshaver.geometry.dislocated_nested_shell_field_3d") {12}
        else if trust==Trust::Official && matches!(id.as_str(),"screenshaver.fields.chaotic_trajectory_proximity_field_3d"|"screenshaver.geometry.differential_growth_curve_field_3d"|"screenshaver.geometry.polyhedral_edge_network_field_3d"|"screenshaver.geometry.recursive_botanical_branch_field_3d"|"screenshaver.geometry.regular_polytope_spatial_projection_field_3d"|"screenshaver.geometry.spherical_loxodrome_field_3d"|"screenshaver.fields.villarceau_circle_field_3d"|"screenshaver.geometry.axial_harmonic_tube_field_3d"|"screenshaver.geometry.generalized_annular_cross_section_field_3d"|"screenshaver.geometry.faceted_crystal_cluster_field_3d") {9}
        else if trust==Trust::Official && matches!(id.as_str(),"screenshaver.fields.truchet_tile_distance_field_2d"|"screenshaver.geometry.torus_knot_link_field_3d"|"screenshaver.geometry.algebraic_implicit_surface_field_3d"|"screenshaver.geometry.indexed_spatial_ring_field_3d") {11}
        else if trust==Trust::Official && matches!(id.as_str(),"screenshaver.geometry.hopf_fibration_fiber_field_3d"|"screenshaver.geometry.depth_coupled_harmonic_surface_field_3d"|"screenshaver.geometry.superformula_surface_field_3d"|"screenshaver.geometry.beveled_polygon_stack_field_3d"|"screenshaver.geometry.hierarchical_voxel_subdivision_field_3d"|"screenshaver.geometry.adaptive_sdf_voxelization_field_3d") {10}
        else if id=="screenshaver.test.universal_test" {10}else{8};
    let value_slots=outputs.iter().enumerate().filter(|(slot,p)| !(trust==Trust::Official && reserved_resource_slot(&id,&p.id,&p.ty)==Some(*slot))).count();
    if !terminal && (outputs.is_empty() || value_slots>output_limit){return Err(runtime_text_or_factory_english("maker.module.validation.output_count"))}
     if inputs.len()>8{return Err(runtime_text_or_factory_english("maker.module.validation.input_count"))}
     let glsl_outputs=if terminal {Vec::new()} else if outputs.len()==1 {vec![required(&v,"glsl")?.to_string()]} else {
         let expressions=v.get("glsl_outputs").and_then(Value::as_object).ok_or_else(|| runtime_text_or_factory_english("maker.module.validation.output_object"))?;
         outputs.iter().map(|port|expressions.get(&port.id).and_then(Value::as_str).filter(|s|!s.trim().is_empty()).map(str::to_owned).ok_or_else(||format_named_parameters(&runtime_text_or_factory_english("maker.module.validation.output_glsl"), &[("port", &port.id)]))).collect::<Result<Vec<_>,_>>()?
     };
    let glsl=if terminal {required(&v,"glsl")?.to_string()} else {glsl_outputs[0].clone()};
    if src.len()>131072{return Err(runtime_text_or_factory_english("maker.module.validation.definition_size"))}
    if glsl_outputs.iter().chain(std::iter::once(&glsl)).any(|s|s.contains("#version")||s.contains("#include")||s.contains("void main")) {return Err(runtime_text_or_factory_english("maker.module.validation.shader_entry"))}
    Ok(Self{id,name:required(&v,"name")?.into(),category:required(&v,"category")?.into(),created_by:required(&v,"created_by")?.into(),
        creator_email:match v.get("creator_email") {
            None | Some(Value::Null) => None,
            Some(Value::String(email)) if email.trim().is_empty() => None,
            Some(Value::String(email)) => {
                let email=email.trim();
                if email.len()>254 || email.chars().any(|c|c.is_control()||c.is_whitespace()) || email.contains("*/") {
                    return Err(runtime_text_or_factory_english("maker.module.validation.creator_single_email"));
                }
                let (local,domain)=email.split_once('@').ok_or_else(|| runtime_text_or_factory_english("maker.module.validation.creator_email_at"))?;
                if local.is_empty() || domain.is_empty() || domain.contains('@') {
                    return Err(runtime_text_or_factory_english("maker.module.validation.creator_single_email"));
                }
                Some(email.to_owned())
            },
            Some(_) => return Err(runtime_text_or_factory_english("maker.module.validation.creator_email_string")),
        },
        attributed_to:match v.get("attributed_to") {
            None | Some(Value::Null) => Vec::new(),
            // Accept earlier multiline definitions for backward compatibility.
            Some(Value::String(text)) => text.lines().map(str::trim).filter(|s|!s.is_empty()).map(str::to_owned).collect(),
            Some(Value::Array(entries)) => entries.iter().map(|entry| {
                let name=entry.as_str().ok_or_else(|| runtime_text_or_factory_english("maker.module.validation.attribution_item"))?;
                if name.trim().is_empty() || name.contains('\n') || name.contains('\r') {
                    return Err(runtime_text_or_factory_english("maker.module.validation.attribution_line"));
                }
                Ok(name.to_owned())
            }).collect::<Result<Vec<_>,String>>()?,
            Some(_) => return Err(runtime_text_or_factory_english("maker.module.validation.attribution_array")),
        },
        description:required(&v,"description")?.into(),uses:required(&v,"uses")?.into(),notes:match v.get("notes") {
            None | Some(Value::Null) => String::new(),
            Some(Value::String(text)) => text.clone(),
            Some(_) => return Err(runtime_text_or_factory_english("maker.module.validation.notes_string")),
        },
        header_color:[rgb(1)?,rgb(3)?,rgb(5)?],inputs,outputs,parameters,glsl,glsl_outputs,
        helpers:v.get("helpers").and_then(Value::as_str).unwrap_or("").into(),terminal,trust})
 }
}

/// A non-executable display definition for a module unavailable at load time.
/// Definitions are cached by identity and saved port layout; they never enter GLSL.
pub fn unresolved_definition(id:&str,name:&str,inputs:&[Port],outputs:&[Port])->&'static Module{
    use std::sync::{Mutex,OnceLock};
    static CACHE:OnceLock<Mutex<std::collections::HashMap<String,&'static Module>>>=OnceLock::new();
    let cache=CACHE.get_or_init(||Mutex::new(std::collections::HashMap::new()));
    let key=format!("{}\0{}\0{:?}\0{:?}",id,name,inputs,outputs);
    let mut guard=cache.lock().unwrap_or_else(|e|e.into_inner());
    if let Some(&module)=guard.get(&key){return module}
    let module=Box::leak(Box::new(Module{
        id:id.into(),name:name.into(),category:"Unresolved".into(),created_by:"Unavailable".into(),creator_email:None,
        attributed_to:Vec::new(),description:crate::manage_localization::runtime_text_or_factory_english("maker.module.unresolved_description"),
        uses:String::new(),notes:String::new(),header_color:[90,90,90],inputs:inputs.to_vec(),outputs:outputs.to_vec(),
        parameters:Vec::new(),glsl:String::new(),glsl_outputs:Vec::new(),helpers:String::new(),terminal:false,trust:Trust::Community,
    }));
    guard.insert(key,module);
    module
}

#[cfg(test)]
mod choice_limit_regression {
    use super::*;

    const TRANSFORM:&str=include_str!("../assets/maker/modules/coordinates/component_wise_coordinate_transformation_2d.smmod");

    #[test]
    fn coordinate_transform_accepts_extended_official_operators_only() {
        let module=Module::parse(TRANSFORM,Trust::Official).expect("official coordinate transform must load");
        for parameter_id in ["x_operator","y_operator"] {
            let parameter=module.parameters.iter().find(|p|p.id==parameter_id).unwrap();
            assert_eq!(parameter.options.len(),18);
            assert_eq!(parameter.options[0],"Identity");
            assert_eq!(parameter.options[15],"Base-2 Exponential");
            assert_eq!(parameter.options[16],"Hyperbolic Tangent");
            assert_eq!(parameter.options[17],"Inverse Hyperbolic Tangent");
            assert_eq!(parameter.default.as_u64(),Some(0));
        }

        let definition:Value=serde_json::from_str(TRANSFORM).unwrap();

        let mut too_many=definition.clone();
        too_many["parameters"][0]["options"].as_array_mut().unwrap().push(serde_json::json!("Extra"));
        assert!(Module::parse(&too_many.to_string(),Trust::Official).is_err());

        let mut wrong_parameter=definition.clone();
        wrong_parameter["parameters"][0]["id"]=serde_json::json!("other_operator");
        assert!(Module::parse(&wrong_parameter.to_string(),Trust::Official).is_err());

        let mut other_module=definition.clone();
        other_module["id"]=serde_json::json!("example.coordinates.other_transform");
        assert!(Module::parse(&other_module.to_string(),Trust::Official).is_err());
        assert!(Module::parse(&other_module.to_string(),Trust::Community).is_err());

        // The expanded whitelist must not relax the existing label or index validation.
        let mut empty_label=definition.clone();
        empty_label["parameters"][0]["options"][17]=serde_json::json!("");
        assert!(Module::parse(&empty_label.to_string(),Trust::Official).is_err());
        let mut bad_index=definition;
        bad_index["parameters"][0]["default"]=serde_json::json!(18);
        assert!(Module::parse(&bad_index.to_string(),Trust::Official).is_err());
    }
}
