//! Inline opaque Material 3D records. No textures, frame delay, or new
//! runtime format: the GLSL struct lives in the producer's evaluation context.
use super::resources::{self, Binding, Direction, PortDeclaration, ResourceContract};
use crate::maker_graph::{Connection, Graph, Node, NodeId};
use crate::maker_module::{Module, Trust};
use crate::manage_localization::runtime_text_or_factory_english as tr;
use std::collections::{HashMap, HashSet};

pub(crate) const PORT_TYPE:&str="material3d";
pub(super) const PATINA_ID:&str="screenshaver.materials.surface_weathering_patina_field_3d";
pub(crate) const GGX_ID:&str="screenshaver.lighting.ggx_microfacet_lighting";
pub(super) const SELECT_ID:&str="screenshaver.compositing.material_aware_field_selector";
pub(super) const BLEND_ID:&str="screenshaver.compositing.energy_conserving_material_blend";
pub(super) const MODULES:[&str;4]=[PATINA_ID,GGX_ID,SELECT_ID,BLEND_ID];
const fn decl(id:&'static str,binding:Binding)->PortDeclaration{
    PortDeclaration{id,contract:ResourceContract::Material3D,binding}
}
const OUT:PortDeclaration=decl("material3d",Binding::MaterialOutput);
const INPUT:PortDeclaration=decl("material3d",Binding::MaterialInput);
const PAIR:[PortDeclaration;3]=[
    decl("material_a3d",Binding::MaterialInput),decl("material_b3d",Binding::MaterialInput),OUT,
];
pub(super) fn declarations(m:&Module)->&'static [PortDeclaration] {
    if m.trust!=Trust::Official{return &[]}
    match m.id.as_str(){
        PATINA_ID=>&[OUT], GGX_ID=>&[INPUT,OUT], SELECT_ID|BLEND_ID=>&PAIR,_=>&[],
    }
}
fn slot(m:&Module,d:Direction,name:&str)->Option<usize>{
    resources::port_id(m,d,name).filter(|p|p.declaration.contract==ResourceContract::Material3D).map(|p|p.slot)
}
pub(super) fn output_slot(m:&Module)->Option<usize>{
    if declarations(m).is_empty(){return None}
    slot(m,Direction::Output,"material3d")
}
pub(super) fn input_wire(graph:&Graph,id:NodeId,name:&str)->Option<Connection>{
    let m=graph.node(id)?.resolved_definition()?;
    if declarations(m).is_empty(){return None}
    slot(m,Direction::Input,name).and_then(|p|graph.input_connection(id,p))
}
pub(super) fn output_used(graph:&Graph,id:NodeId,reachable:&HashSet<NodeId>)->bool{
    graph.node(id).and_then(Node::resolved_definition).and_then(output_slot)
        .is_some_and(|p|graph.connections.iter().any(|c|c.from==id&&c.from_port==p&&reachable.contains(&c.to)))
}
pub(super) fn active_in(graph:&Graph,reachable:&HashSet<NodeId>)->bool{
    graph.connections.iter().any(|c|reachable.contains(&c.to)&&reachable.contains(&c.from)
        && graph.node(c.to).and_then(Node::resolved_definition)
        .filter(|m|c.to_port>=m.inputs.len()&&!declarations(m).is_empty())
        .and_then(|m|resources::port_at(m,Direction::Input,c.to_port))
        .is_some_and(|p|p.declaration.contract==ResourceContract::Material3D))
}
// Same logical color input cannot have both an ordinary RGB and an opaque
// record. Roughness/metallic *multipliers* deliberately remain independent.
pub(super) fn alternative_input(m:&Module,input:usize)->Option<usize>{
    if m.id!=GGX_ID{return None}
    let material=slot(m,Direction::Input,"material3d")?;
    let color=m.inputs.iter().position(|p|p.id=="base_color")?;
    if input==material{Some(color)}else if input==color{Some(material)}else{None}
}
pub(crate) fn validate_connection(graph:&Graph,c:Connection)->Result<(),String>{
    if let Some(target)=graph.node(c.to).and_then(Node::resolved_definition){
        if alternative_input(target,c.to_port).is_some_and(|other|graph.input_connection(c.to,other).is_some()){
            return Err(tr("maker.material.conflict"))
        }
    }
    // Check the actual registered contracts, not only the displayed type.
    let target=graph.node(c.to).and_then(Node::resolved_definition).and_then(|m|resources::port_at(m,Direction::Input,c.to_port));
    let source=graph.node(c.from).and_then(Node::resolved_definition).and_then(|m|resources::port_at(m,Direction::Output,c.from_port));
    let material=|p:Option<resources::RegisteredPort>|p.is_some_and(|p|p.declaration.contract==ResourceContract::Material3D);
    if material(source)||material(target){
        if !source.is_some_and(|p|p.declaration.binding==Binding::MaterialOutput&&material(Some(p)))
            || !target.is_some_and(|p|p.declaration.binding==Binding::MaterialInput&&material(Some(p))){
            return Err(tr("maker.material.invalid"))
        }
    }
    Ok(())
}
pub(crate) fn validate_use(graph:&Graph,reachable:&HashSet<NodeId>)->Result<(),String>{
    for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)&&matches!(n.module_id.as_str(),SELECT_ID|BLEND_ID)){
        let a=input_wire(graph,n.id,"material_a3d").is_some();
        let b=input_wire(graph,n.id,"material_b3d").is_some();
        let used=output_used(graph,n.id,reachable);
        if (a||b||used)&&!(a&&b&&used){return Err(tr("maker.material.pair_required"))}
    }
    Ok(())
}

pub(super) const GLSL:&str=r#"
struct MakerMaterial3D { vec3 base_color; float roughness; float metallic; };
float maker_material_finite(float v,float fallback){
    return (isnan(v)||isinf(v))?fallback:v;
}
MakerMaterial3D maker_material_make(vec3 c,float r,float m){
    c=vec3(maker_material_finite(c.r,0.0),maker_material_finite(c.g,0.0),maker_material_finite(c.b,0.0));
    return MakerMaterial3D(clamp(c,0.0,1.0),clamp(maker_material_finite(r,0.4),0.04,1.0),clamp(maker_material_finite(m,0.0),0.0,1.0));
}
MakerMaterial3D maker_material_mix(MakerMaterial3D a,MakerMaterial3D b,float weight){
    float w=clamp(maker_material_finite(weight,0.5),0.0,1.0);
    return maker_material_make(mix(a.base_color,b.base_color,w),mix(a.roughness,b.roughness,w),mix(a.metallic,b.metallic,w));
}
MakerMaterial3D maker_material_select(MakerMaterial3D a,MakerMaterial3D b,float mask){
    if(mask>=0.5){return a;}
    return b;
}
"#;
type Vars=HashMap<String,String>;
// Main and callable paths deliberately share these GLSL expressions. The
// caller provides the current evaluation context for each record source.
pub(super) fn bind_inputs(
    graph:&Graph,id:NodeId,vars:&mut Vars,setup:&mut String,want_material:bool,
    mut resolve:impl FnMut(Connection)->Result<String,String>,
)->Result<(),String>{
    let node=graph.node(id).ok_or_else(||tr("maker.material.invalid"))?;
    if node.module_id==GGX_ID{
        if let Some(c)=input_wire(graph,id,"material3d"){
            let value=resolve(c)?;
            let v=format!("maker_material_input_{id}");
            setup.push_str(&format!("  MakerMaterial3D {v}={value};\n"));
            vars.insert("base_color".into(),format!("{v}.base_color"));
            vars.insert("roughness".into(),format!("{v}.roughness"));
            vars.insert("metallic".into(),format!("{v}.metallic"));
        }
    }else if want_material&&matches!(node.module_id.as_str(),SELECT_ID|BLEND_ID){
        for name in ["material_a3d","material_b3d"]{
            let c=input_wire(graph,id,name).ok_or_else(||tr("maker.material.pair_required"))?;
            let value=resolve(c)?;
            let v=format!("maker_{name}_{id}");
            setup.push_str(&format!("  MakerMaterial3D {v}={value};\n"));
            vars.insert(name.into(),v);
        }
    }
    Ok(())
}
pub(super) fn output_expression(m:&Module,id:NodeId,vars:&Vars,setup:&mut String)->Result<String,String>{
    let value=match m.id.as_str(){
        PATINA_ID=>{
            // One evaluation of the correlated surface properties. The
            // authored coverage is oxidation/grime; clean metal fraction is
            // approximated by its complement for this optional new output.
            let call=super::substitute(&m.glsl_outputs[0],vars)?;
            let call=call.strip_suffix(".color").ok_or_else(||tr("maker.material.invalid"))?;
            let p=format!("maker_material_patina_{id}");
            setup.push_str(&format!("  MakerPatina {p}={call};\n"));
            format!("maker_material_make({p}.color,{p}.roughness,1.0-{p}.coverage)")
        },
        GGX_ID=>super::substitute("maker_material_make({base_color},{roughness}*{roughness_multiplier},{metallic}*{metallic_multiplier})",vars)?,
        SELECT_ID=>{
            let mask=super::substitute(&m.glsl_outputs[3],vars)?;
            format!("maker_material_select({},{},{mask})",vars["material_a3d"],vars["material_b3d"])
        },
        BLEND_ID=>super::substitute("maker_material_mix({material_a3d},{material_b3d},{blend})",vars)?,
        _=>return Err(tr("maker.material.invalid")),
    };
    Ok(value)
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::maker_compiler::{fragment_source,fragment_source_for_file_export,ExportFormat};
    use serde_json::json;
    fn add(g:&mut Graph,m:&str,x:f32,y:f32)->NodeId{g.add(m,[x,y]).unwrap()}
    fn set(g:&mut Graph,n:NodeId,p:&str,v:serde_json::Value){g.node_mut(n).unwrap().parameters.insert(p.into(),v);}
    fn wire(g:&mut Graph,a:NodeId,o:&str,b:NodeId,i:&str){
        let n=g.node(a).unwrap();let from=(0..n.output_count()).find(|&p|n.output_port(p).unwrap().id==o).unwrap();
        let n=g.node(b).unwrap();let to=(0..n.input_count()).find(|&p|n.input_port(p).unwrap().id==i).unwrap();
        g.connect(a,from,b,to).unwrap();
    }
    fn material(g:&mut Graph,a:NodeId,b:NodeId,input:&str){wire(g,a,"material3d",b,input)}
    fn init()->Graph{let _=crate::maker_library::initialize();Graph::blank()}
    fn direct()->(Graph,NodeId,NodeId){
        let mut g=init();let out=g.nodes[0].id;
        let a=add(&mut g,GGX_ID,0.,0.);let b=add(&mut g,GGX_ID,320.,0.);
        set(&mut g,a,"roughness",json!(0.26));set(&mut g,a,"metallic",json!(0.7));
        set(&mut g,b,"light_intensity",json!(1.5));
        material(&mut g,a,b,"material3d");g.connect(b,0,out,0).unwrap();
        g.node_mut(out).unwrap().pos=[620.,0.];(g,a,b)
    }
    // Use an explicit front-facing orthographic camera and mask its misses.
    // All material field positions, normals and curvature are evaluated at
    // the actual SDF hit and not at an unrelated frame-space coordinate.
    fn sphere()->(Graph,NodeId,NodeId){
        let mut g=init();let out=g.nodes[0].id;
        let sphere=add(&mut g,"screenshaver.geometry.sdf_sphere",0.,40.);
        let cam=add(&mut g,"screenshaver.camera.orthographic_camera_ray_generator",0.,-270.);
        let ray=add(&mut g,"screenshaver.fields.sdf_raymarch",290.,0.);
        set(&mut g,cam,"vertical_size",json!(2.7));set(&mut g,cam,"aspect",json!(1.333333));
        set(&mut g,ray,"camera_source",json!(1));
        g.connect(sphere,0,ray,0).unwrap();
        g.connect(cam,0,ray,2).unwrap();g.connect(cam,1,ray,3).unwrap();
        let shade=add(&mut g,GGX_ID,1250.,40.);set(&mut g,shade,"light_intensity",json!(3.0));
        g.connect(ray,1,shade,0).unwrap();
        let mask=add(&mut g,"screenshaver.compositing.masked_color_blend",1510.,40.);
        g.connect(ray,0,mask,0).unwrap();g.connect(shade,0,mask,1).unwrap();g.connect(ray,7,mask,2).unwrap();
        g.connect(mask,0,out,0).unwrap();g.node_mut(out).unwrap().pos=[1800.,40.];
        (g,ray,shade)
    }
    fn patina(g:&mut Graph,ray:NodeId,y:f32)->NodeId{
        let p=add(g,PATINA_ID,620.,y);
        for (o,i) in [(5,0),(1,1),(3,2),(2,3)]{g.connect(ray,o,p,i).unwrap();}
        p
    }
    fn weathered()->Graph{
        let (mut g,ray,shade)=sphere();let p=patina(&mut g,ray,40.);
        set(&mut g,p,"progress",json!(0.82));set(&mut g,p,"speed",json!(0.04));set(&mut g,p,"scale",json!(8.0));
        material(&mut g,p,shade,"material3d");g
    }
    fn paired(blend:bool,weight:f32)->Graph{
        let (mut g,ray,shade)=sphere();
        let a=patina(&mut g,ray,-160.);let b=patina(&mut g,ray,300.);
        set(&mut g,a,"progress",json!(0.8));set(&mut g,a,"patina",json!([0.03,0.5,0.25]));
        set(&mut g,b,"progress",json!(0.85));set(&mut g,b,"patina",json!([0.56,0.08,0.12]));
        set(&mut g,b,"aged_rough",json!(0.28));set(&mut g,b,"seed",json!(234));
        let mixer=add(&mut g,if blend{BLEND_ID}else{SELECT_ID},940.,40.);
        material(&mut g,a,mixer,"material_a3d");material(&mut g,b,mixer,"material_b3d");
        material(&mut g,mixer,shade,"material3d");
        if blend{set(&mut g,mixer,"blend",json!(weight));}
        else {
            // Compare the plane distance at the actual surface hit with
            // B's constant default, shifted by the existing bias slider.
            let plane=add(&mut g,"screenshaver.geometry.three_point_oriented_plane_field_3d",620.,700.);
            g.connect(ray,5,plane,0).unwrap();g.connect(plane,0,mixer,0).unwrap();
            // B retains its ordinary default of 1; the bias shifts the
            // selection threshold to the plane origin.
            set(&mut g,mixer,"comparison_bias",json!(1.0+weight));
        }
        g
    }
    fn check(g:&Graph)->String{
        g.validate_renderable().unwrap();
        assert!(!resources::active(g));
        let src=fragment_source_for_file_export(g,"",ExportFormat::Native).unwrap();
        assert!(src.contains("struct MakerMaterial3D"));
        assert!(!src.contains("Screenshaver-Multipass-v1:"));
        let (_,rejections)=crate::preprocess_shader::analyze_native_shader(&src);
        assert!(rejections.is_empty(),"{rejections:?}");
        let saved=crate::maker::project_graph_to_wire(g);
        let r=crate::maker::project_graph_from_wire(&saved).unwrap();
        assert_eq!(r.connections,g.connections);
        assert_eq!(fragment_source(g).unwrap(),fragment_source(&r).unwrap());
        crate::maker_ui::safety_work(g).unwrap();
        src
    }
    fn example(g:&Graph,name:&str){
        let s=check(g);
        if let Some(path)=std::env::var_os("MAKER_RESOURCE_TEST_DIR"){
            let dir=std::path::Path::new(&path);
            std::fs::write(dir.join(format!("{name}.glsl")),s).unwrap();
            std::fs::write(dir.join(format!("{name}.smprj")),serde_json::to_string_pretty(&json!({
                "format":"screenshaver-maker-project","version":1,"graph":crate::maker::project_graph_to_wire(g)})).unwrap()).unwrap();
        }
    }
    #[test]
    fn batch12_typed_material_ports_and_serialization(){
        let (g,a,b)=direct();let src=check(&g);
        assert!(src.contains("maker_material_input_"));
        let n=g.node(a).unwrap();let output=output_slot(n.definition()).unwrap();
        assert_eq!(output,n.legacy_output_count());
        let input=slot(g.node(b).unwrap().definition(),Direction::Input,"material3d").unwrap();
        assert_eq!(input,g.node(b).unwrap().legacy_input_count());
        assert_eq!(g.node(a).unwrap().output_port(output).unwrap().ty,PORT_TYPE);
        assert!(g.check_connection(a,output,g.nodes[0].id,0).is_err());
        assert!(g.check_connection(a,0,b,input).is_err());
        // Test in both connection orders and with saved conflicting wiring.
        let mut reverse=g.clone();reverse.disconnect_input(b,input);
        reverse.connect(a,0,b,3).unwrap();
        assert!(reverse.connect(a,output,b,input).is_err());
        let mut forward=g.clone();assert!(forward.connect(a,0,b,3).is_err());
        forward.connections.push(Connection{from:a,from_port:0,to:b,to_port:3});
        assert!(forward.validate().is_err());
        let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&forward)).unwrap();
        assert_eq!(restored.connections,g.connections);
        assert_eq!(restored.unresolved_connections.len(),1);
        for key in ["from_resource_type","to_resource_type"]{
            let mut saved=crate::maker::project_graph_to_wire(&g);
            let record=saved["connections"].as_array_mut().unwrap().iter_mut().find(|r|r[key]==PORT_TYPE).unwrap();
            record[key]=json!("render_buffer_2d");
            let r=crate::maker::project_graph_from_wire(&saved).unwrap();
            assert_eq!(r.unresolved_connections.len(),1);
        }
        // The same source can be used for ordinary lighting without
        // activating any structured GLSL when the material wire is absent.
        let mut old=g.clone();old.disconnect_input(b,input);
        assert!(!fragment_source(&old).unwrap().contains("MakerMaterial3D"));
        assert!(g.check_connection(b,output,a,input).is_err());
    }
    #[test]
    fn batch12_paired_material_requirements_and_examples(){
        let g=weathered();example(&g,"18_Weathered_Metal_Material");
        let mix=paired(true,0.42);example(&mix,"19_Blended_Patina_Materials");
        let select=paired(false,0.0);example(&select,"20_Selected_Patina_Materials");
        for (mut g,id) in [(mix,BLEND_ID),(select,SELECT_ID)]{
            let n=g.nodes.iter().find(|n|n.module_id==id).unwrap();
            let b=slot(n.definition(),Direction::Input,"material_b3d").unwrap();
            let node=n.id;g.disconnect_input(node,b);
            assert!(g.validate_renderable().is_err());
        }
        // Material records remain independent of the native buffer planner.
        let (mut g,_,b)=direct();
        let root=g.nodes[0].id;let mask=add(&mut g,"screenshaver.compositing.masked_color_blend",0.,0.);
        g.connect(b,0,mask,0).unwrap();
        g.disconnect_input(root,0);wire(&mut g,mask,"rgb_buffer",root,"rgb_buffer");
        assert!(resources::active(&g));
        let src=fragment_source_for_file_export(&g,"",ExportFormat::Native).unwrap();
        assert!(src.contains("MakerMaterial3D")&&src.contains("Screenshaver-Multipass-v1:"));
    }
    fn callable_case()->Graph{
        let mut g=init();let out=g.nodes[0].id;
        let a=add(&mut g,PATINA_ID,0.,0.);let b=add(&mut g,GGX_ID,300.,0.);
        material(&mut g,a,b,"material3d");
        let sphere=add(&mut g,"screenshaver.geometry.sdf_sphere",0.,300.);
        let integrator=add(&mut g,super::super::MULTI_SURFACE_ID,620.,0.);
        g.connect(sphere,0,integrator,0).unwrap();g.connect(b,0,integrator,1).unwrap();
        g.connect(integrator,0,out,0).unwrap();g
    }
    #[test]
    fn batch12_material_callable_rebinds_at_requested_position(){
        let g=callable_case();let src=check(&g);
        let p=g.nodes.iter().find(|n|n.module_id==PATINA_ID).unwrap();
        let slot=output_slot(p.definition()).unwrap();
        assert!(src.contains(&format!("MakerMaterial3D maker_callable_{}_{slot}(vec3 maker_position)",p.id)));
        assert!(src.contains("maker_patina_eval(maker_position,"));
        assert!(src.contains(&format!("maker_callable_{}_{slot}(maker_position)",p.id)));
    }
    #[test]
    #[ignore="requires offscreen OpenGL 3.3 context"]
    fn batch12_native_gl_materials(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker material test",96,72).hidden().opengl().build().unwrap();
        let _ctx=win.gl_create_context().unwrap();gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let render=|g:&Graph|{
            let mut pixels=Vec::new();
            crate::maker_preview::render_mp4_frames(g,96,72,1,30,|_,p|{pixels=p.to_vec();Ok(())}).unwrap();
            assert_eq!(pixels.len(),96*72*4);assert!(pixels.chunks_exact(4).all(|p|p[3]==255));pixels
        };
        let render_native=|g:&Graph|{
            let frag=check(g);
            let vertex="#version 330 core\nvoid main(){vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));gl_Position=vec4(p*2.0-1.0,0.0,1.0);}";
            let program=crate::compile_shader::build_program(vertex,&frag).unwrap();
            let mut pixels=vec![0u8;96*72*4];
            unsafe{
                let mut vao=0;gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
                gl::BindFramebuffer(gl::FRAMEBUFFER,0);gl::Viewport(0,0,96,72);
                gl::Disable(gl::SCISSOR_TEST);gl::Disable(gl::DEPTH_TEST);gl::Disable(gl::BLEND);
                gl::UseProgram(program);
                gl::Uniform3f(gl::GetUniformLocation(program,c"iResolution".as_ptr()),96.0,72.0,1.0);
                gl::Uniform1f(gl::GetUniformLocation(program,c"iTime".as_ptr()),0.0);
                gl::DrawArrays(gl::TRIANGLES,0,3);gl::Finish();
                gl::ReadPixels(0,0,96,72,gl::RGBA,gl::UNSIGNED_BYTE,pixels.as_mut_ptr().cast());
                assert_eq!(gl::GetError(),gl::NO_ERROR);
                gl::DeleteVertexArrays(1,&vao);gl::DeleteProgram(program);
            }
            assert!(pixels.chunks_exact(4).any(|p|p[..3].iter().any(|&v|v>24)));
            pixels
        };
        let (g,_,b)=direct();let a=render(&g);
        let mut legacy=g.clone();let input=slot(legacy.node(b).unwrap().definition(),Direction::Input,"material3d").unwrap();
        legacy.disconnect_input(b,input);set(&mut legacy,b,"roughness",json!(0.26));set(&mut legacy,b,"metallic",json!(0.7));
        assert_eq!(a,render(&legacy));
        eprintln!("BATCH12_GL material/direct GGX pixel-identical");
        let mut frames=Vec::new();
        for (label,g) in [("weathered surface",weathered()),("two-material blend",paired(true,0.42)),("half-space material selection",paired(false,0.0)),("callable at ray hit",callable_case())]{
            let p=render(&g);let native=render_native(&g);assert!(native.chunks_exact(4).any(|x|x[..3]!=native[..3]));assert!(p.chunks_exact(4).any(|x|x[..3]!=p[..3]));
            assert!(p.chunks_exact(4).any(|x|x[..3].iter().any(|&c|c>24)));
            eprintln!("BATCH12_GL {label}: nonuniform preview and native export frames");
            frames.push(p);
        }
        assert_ne!(frames[1],frames[2]);
        assert_ne!(render(&paired(true,0.0)),render(&paired(true,1.0)));
        assert_ne!(render(&paired(false,-0.8)),render(&paired(false,0.8)));
        eprintln!("BATCH12_GL blend and selector controls produce distinct frames");
    }
}
