//! Density-only current-frame spatial volume. A tiled FP32 atlas is a
//! storage implementation, not a convertible planar image.
use super::resources::{self,Binding,BufferContract,BufferDomain,BufferPayload,BufferSize,Direction,PortDeclaration,ResourceContract};
use crate::maker_graph::{Graph,Connection,NodeId};
use crate::maker_module::{Module,Trust};
pub(crate) const PORT_TYPE:&str="volume3d";
pub(crate) const PORT_ID:&str="density_volume3d";
pub(crate) const SIMPLE:&str="screenshaver.fields.volume_density_ray_integrator";
pub(crate) const CLOUD:&str="screenshaver.volumetrics.procedural_cloud_bank_density_field_3d";
pub(crate) const NEBULA:&str="screenshaver.volumetrics.filamentary_nebula_density_field_3d";
pub(crate) const FLAME:&str="screenshaver.volumetrics.volumetric_flame_temperature_field_3d";
pub(crate) const SMOKE:&str="screenshaver.volumetrics.buoyant_smoke_plume_density_field_3d";
pub(super) const MODULES:[&str;5]=[CLOUD,NEBULA,FLAME,SMOKE,SIMPLE];
pub(super) const PHYSICAL:BufferContract=BufferContract{payload:BufferPayload::VolumeDensity,domain:BufferDomain::VolumeAtlas,size:BufferSize::Fixed{width:384,height:288}};
pub(super) const OUTPUT:PortDeclaration=PortDeclaration{id:PORT_ID,contract:ResourceContract::Volume3D,binding:Binding::VolumeCapture{value_output:"density"}};
pub(super) const INPUT:PortDeclaration=PortDeclaration{id:PORT_ID,contract:ResourceContract::Volume3D,binding:Binding::VolumeSample{legacy_input:"density"}};
pub(super) fn declarations(m:&Module)->&'static [PortDeclaration]{
    if m.trust!=Trust::Official{return &[]}
    match m.id.as_str(){CLOUD|NEBULA|FLAME|SMOKE=>&[OUTPUT],SIMPLE=>&[INPUT],_=>&[]}
}
pub(crate) fn input_slot(m:&Module)->Option<usize>{
    if !matches!(m.id.as_str(),SIMPLE|super::CHROMATIC_VOLUME_ID|super::LOCAL_VOLUME_ID){return None}
    resources::port_id(m,Direction::Input,PORT_ID).filter(|p|p.declaration==INPUT).map(|p|p.slot)
}
pub(crate) fn input_wire(graph:&Graph,id:NodeId)->Option<Connection>{
    input_slot(graph.node(id)?.resolved_definition()?).and_then(|p|graph.input_connection(id,p))
}
pub(super) fn alternative_inputs(m:&Module,slot:usize)->Option<[Option<usize>;6]>{
    let volume=input_slot(m)?;
    let legacy=m.inputs.iter().position(|p|p.id=="density")?;
    let other=if slot==volume{legacy}else if slot==legacy{volume}else{return None};
    Some([Some(other),None,None,None,None,None])
}
pub(crate) fn replaces(graph:&Graph,id:NodeId,legacy:usize)->bool{
    legacy==0&&input_wire(graph,id).is_some()
}
pub(crate) fn active(graph:&Graph)->bool{
    if !graph.connections.iter().any(|c|graph.node(c.to).and_then(|n|input_slot(n.definition()))==Some(c.to_port)){return false}
    let reachable=graph.output_reachable_ids();
    graph.connections.iter().any(|c|reachable.contains(&c.to)&&graph.node(c.to).and_then(|n|input_slot(n.definition()))==Some(c.to_port))
}
// Sampling explicit texel centers makes interpolation across tile boundaries
// impossible. Each slice is interpolated in XY by the native linear sampler.
pub(crate) const SAMPLE_GLSL:&str=r#"
float maker_volume3_sample(sampler2D atlas,vec3 p){
 if(any(isnan(p))||any(isinf(p))||any(lessThan(p,vec3(-2.0)))||any(greaterThan(p,vec3(2.0))))return 0.0;
 vec3 g=clamp((p+2.0)*(47.0/4.0),vec3(0.0),vec3(47.0));
 int a=int(floor(g.z)),b=min(a+1,47);
 vec2 uvA=(vec2(float(a%8),float(a/8))*48.0+g.xy+0.5)/vec2(384.0,288.0);
 vec2 uvB=(vec2(float(b%8),float(b/8))*48.0+g.xy+0.5)/vec2(384.0,288.0);
 return mix(textureLod(atlas,uvA,0.0).r,textureLod(atlas,uvB,0.0).r,fract(g.z));
}
"#;
pub(crate) const CAPTURE_GLSL:&str=r#"
vec3 maker_volume3_world(vec2 pixel){
 ivec2 q=ivec2(pixel);
 ivec2 tile=q/48;
 return -2.0+vec3(vec2(q%48),float(tile.y*8+tile.x))*(4.0/47.0);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maker_compiler::{fragment_source,fragment_source_for_file_export,ExportFormat,CHROMATIC_VOLUME_ID,LOCAL_VOLUME_ID};
    use serde_json::json;
    fn slot(g:&Graph,n:NodeId,id:&str,input:bool)->usize{
        let n=g.node(n).unwrap();
        (0..if input{n.input_count()}else{n.output_count()}).find(|&i|
            (if input{n.input_port(i)}else{n.output_port(i)}).is_some_and(|p|p.id==id)).unwrap()
    }
    fn wire(g:&mut Graph,a:NodeId,op:&str,b:NodeId,ip:&str){
        let o=slot(g,a,op,false);let i=slot(g,b,ip,true);g.connect(a,o,b,i).unwrap();
    }
    fn demo(source:&str,integrator:&str)->(Graph,NodeId,NodeId){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let a=g.add(source,[0.,0.]).unwrap();let b=g.add(integrator,[350.,0.]).unwrap();
        wire(&mut g,a,PORT_ID,b,PORT_ID);wire(&mut g,b,"color",out,"color");g.node_mut(out).unwrap().pos=[700.,0.];(g,a,b)
    }
    fn shared()->Graph{
        let (mut g,a,b)=demo(NEBULA,CHROMATIC_VOLUME_ID);
        let out=g.nodes[0].id;let c=g.add(LOCAL_VOLUME_ID,[350.,300.]).unwrap();
        let mix=g.add("screenshaver.compositing.masked_color_blend",[700.,100.]).unwrap();
        wire(&mut g,a,PORT_ID,c,PORT_ID);
        // Keep the original independent chromatic fields available.
        wire(&mut g,a,"emission",b,"emission");wire(&mut g,a,"absorption",b,"absorption");
        g.disconnect_input(out,0);
        wire(&mut g,b,"color",mix,"color_a");wire(&mut g,c,"color",mix,"color_b");wire(&mut g,mix,"color",out,"color");
        g.node_mut(out).unwrap().pos=[1030.,100.];g
    }
    fn check(g:&Graph)->String{
        g.validate_renderable().unwrap();
        let s=fragment_source_for_file_export(g,"",ExportFormat::Native).unwrap();
        assert!(s.contains("maker_volume3_sample")&&s.contains("Screenshaver-Multipass-v1:"));
        assert_eq!(resources::discovery_plan_info(g,96,72).unwrap(),(1,384*288*32));
        assert_eq!(resources::discovery_plan_info(g,1920,1080).unwrap(),(1,384*288*32));
        let (_,r)=crate::preprocess_shader::analyze_native_shader(&s);assert!(r.is_empty(),"{r:?}");
        let saved=crate::maker::project_graph_to_wire(g);
        let restored=crate::maker::project_graph_from_wire(&saved).unwrap();assert_eq!(restored.connections,g.connections);
        assert_eq!(fragment_source(g).unwrap(),fragment_source(&restored).unwrap());
        crate::maker_ui::rendering_admission_with_limit(g,96,72,u64::MAX).unwrap();s
    }
    #[test]
    fn batch17_registry_and_legacy(){
        for source in [CLOUD,NEBULA,FLAME,SMOKE]{
            for consumer in [SIMPLE,CHROMATIC_VOLUME_ID,LOCAL_VOLUME_ID]{
                let (mut g,a,b)=demo(source,consumer);check(&g);
                let op=slot(&g,a,PORT_ID,false);let ip=slot(&g,b,PORT_ID,true);
                assert_eq!(op,g.node(a).unwrap().legacy_output_count());
                let old=g.node(b).unwrap().legacy_input_count();
                assert_eq!(ip,old+match consumer{CHROMATIC_VOLUME_ID=>2,LOCAL_VOLUME_ID=>1,_=>0});
                assert!(g.check_connection(a,0,b,ip).is_err());
                assert!(g.check_connection(a,0,b,0).is_err());
                let old_wire=g.input_connection(b,ip).unwrap();
                g.disconnect_input(b,ip);g.connect(a,0,b,0).unwrap();
                assert!(g.check_connection(a,op,b,ip).is_err());
                let old_src=fragment_source(&g).unwrap();assert!(!old_src.contains("maker_volume3_")&&!resources::active(&g));
                g.connections.push(old_wire);assert!(g.validate().is_err());
            }
        }
        let (g,_,_)=demo(CLOUD,SIMPLE);
        for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{assert!(fragment_source_for_file_export(&g,"",format).is_err());}
        for k in ["from_resource_type","to_resource_type"]{
            let mut saved=crate::maker::project_graph_to_wire(&g);
            saved["connections"].as_array_mut().unwrap().iter_mut().find(|w|w[k]==PORT_TYPE).unwrap()[k]=json!("render_buffer_2d");
            assert_eq!(crate::maker::project_graph_from_wire(&saved).unwrap().unresolved_connections.len(),1);
        }
        assert!(crate::maker_ui::rendering_admission_with_limit(&g,1,1,100_000_000).is_err());
        assert!(crate::maker_ui::candidate_admission(&g).is_err());
        let g=shared();check(&g);
        // Four costly independent fixed captures may fit texture memory but
        // still exceed the fixed generation budget, even at 1x1 output.
        let (mut g,_,mut previous)=demo(NEBULA,SIMPLE);
        let out=g.nodes[0].id;g.disconnect_input(out,0);
        for _ in 0..3{
            let a=g.add(NEBULA,[0.,0.]).unwrap();
            let b=g.add(SIMPLE,[0.,0.]).unwrap();
            let mix=g.add("screenshaver.compositing.masked_color_blend",[0.,0.]).unwrap();
            wire(&mut g,a,PORT_ID,b,PORT_ID);
            wire(&mut g,previous,"color",mix,"color_a");
            wire(&mut g,b,"color",mix,"color_b");previous=mix;
        }
        wire(&mut g,previous,"color",out,"color");
        assert_eq!(resources::discovery_plan_info(&g,1,1).unwrap().0,4);
        assert_eq!(crate::maker_ui::validate_volume_capture_budget(&g).unwrap_err(),crate::manage_localization::runtime_text_or_factory_english("maker.volume.fixed_work"));
        assert!(fragment_source(&g).is_err());
        assert!(crate::maker_ui::rendering_admission_with_limit(&g,1,1,u64::MAX).is_err());
    }
    #[test]
    fn batch17_examples(){
        let mut examples=vec![("31_Sampled_Cloud_Volume",demo(CLOUD,SIMPLE).0),("32_Sampled_Lit_Smoke",demo(SMOKE,LOCAL_VOLUME_ID).0),("33_Shared_Nebula_Volume",shared())];
        for (name,g) in &mut examples{
            let s=check(g);
            if let Some(path)=std::env::var_os("MAKER_RESOURCE_TEST_DIR"){
                let dir=std::path::Path::new(&path);
                std::fs::write(dir.join(format!("{name}.glsl")),s).unwrap();
                std::fs::write(dir.join(format!("{name}.smprj")),serde_json::to_string_pretty(&json!({"format":"screenshaver-maker-project","version":1,"graph":crate::maker::project_graph_to_wire(g)})).unwrap()).unwrap();
            }
        }
    }
    #[test]
    #[ignore="requires offscreen OpenGL 3.3 context"]
    fn batch17_native_gl_density_atlas(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker volume atlas",96,72).hidden().opengl().build().unwrap();
        let _ctx=win.gl_create_context().unwrap();gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        // Exercise the actual capture coordinates and tile sampling against
        // a known linear field, including Z tile seams, endpoints and HDR.
        let vertex="#version 330 core\nvoid main(){vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));gl_Position=vec4(p*2.0-1.0,0.0,1.0);}";
        let capture=format!("#version 330 core\n{CAPTURE_GLSL}\nout vec4 fragColor;void main(){{vec3 p=maker_volume3_world(gl_FragCoord.xy);fragColor=vec4(3.0+dot(p,vec3(.3,.5,.7)),0,0,1);}}");
        let sample=format!("#version 330 core\n{SAMPLE_GLSL}\nuniform sampler2D atlas;out vec4 fragColor;\n{}",r#"
void main(){
 vec3 points[8]=vec3[8](vec3(-2),vec3(2),vec3(1.13,-.81,.29),vec3(2,-2,-2.+4.*7.5/47.),vec3(-2,2,-2.+4.*15.5/47.),vec3(0),vec3(1.3,1.7,-1.8),vec3(2,2,-2));
 bool ok=true;
 for(int k=0;k<8;k++)ok=ok&&abs(maker_volume3_sample(atlas,points[k])-(3.+dot(points[k],vec3(.3,.5,.7))))<.0005;
 ok=ok&&maker_volume3_sample(atlas,vec3(2.01,0,0))==0.0;
 fragColor=ok?vec4(1):vec4(0,0,0,1);
}"#);
        let a=crate::compile_shader::build_program(vertex,&capture).unwrap();
        let b=crate::compile_shader::build_program(vertex,&sample).unwrap();
        unsafe{
            let(mut vao,mut tex,mut fbo)=(0,0,0);
            gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenTextures(1,&mut tex);gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,tex);
            gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA32F as i32,384,288,0,gl::RGBA,gl::FLOAT,std::ptr::null());
            for p in [gl::TEXTURE_MIN_FILTER,gl::TEXTURE_MAG_FILTER]{gl::TexParameteri(gl::TEXTURE_2D,p,gl::LINEAR as i32);}
            for p in [gl::TEXTURE_WRAP_S,gl::TEXTURE_WRAP_T]{gl::TexParameteri(gl::TEXTURE_2D,p,gl::CLAMP_TO_EDGE as i32);}
            gl::GenFramebuffers(1,&mut fbo);gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);
            gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
            assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
            gl::Viewport(0,0,384,288);gl::UseProgram(a);gl::DrawArrays(gl::TRIANGLES,0,3);
            gl::BindFramebuffer(gl::FRAMEBUFFER,0);gl::Viewport(0,0,96,72);gl::UseProgram(b);gl::Uniform1i(gl::GetUniformLocation(b,c"atlas".as_ptr()),0);gl::DrawArrays(gl::TRIANGLES,0,3);
            let mut pixel=[0u8;4];gl::ReadPixels(48,36,1,1,gl::RGBA,gl::UNSIGNED_BYTE,pixel.as_mut_ptr().cast());assert_eq!(pixel,[255;4]);
            assert_eq!(gl::GetError(),gl::NO_ERROR);
            gl::DeleteFramebuffers(1,&fbo);gl::DeleteTextures(1,&tex);gl::DeleteVertexArrays(1,&vao);gl::DeleteProgram(a);gl::DeleteProgram(b);
        }
        for (source,consumer) in [(CLOUD,SIMPLE),(SMOKE,LOCAL_VOLUME_ID),(FLAME,CHROMATIC_VOLUME_ID),(NEBULA,CHROMATIC_VOLUME_ID)]{
            let (g,_,_)=demo(source,consumer);let mut frames=Vec::new();
            crate::maker_preview::render_mp4_frames(&g,96,72,3,2,|_,p|{frames.push(p.to_vec());Ok(())}).unwrap_or_else(|e|panic!("{source}: {e}"));
            assert!(frames[0].chunks_exact(4).all(|p|p[3]==255));
            assert!(frames[0].chunks_exact(4).any(|p|p[0]>8||p[1]>8||p[2]>8),"{source}: black");
            assert!(frames[0].iter().zip(&frames[2]).any(|(a,b)|a.abs_diff(*b)>2),"{source}: static");
            eprintln!("BATCH17_NATIVE_GL {source}: nonblack animated output");
        }
        let g=shared();crate::maker_preview::render_mp4_frames(&g,96,72,1,30,|_,p|{assert!(p.chunks_exact(4).any(|p|p[0]>8||p[1]>8||p[2]>8));Ok(())}).unwrap();
    }
}
