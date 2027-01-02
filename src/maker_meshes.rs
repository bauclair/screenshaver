//! Bounded indexed parametric geometry. The native FP32 atlas stores
//! explicit positions, normals, triangle indices and conservative XY bounds.
//! No interpretation as a color/height image, and no persistent GPU state.
use super::resources::{self,Binding,BufferContract,BufferDomain,BufferPayload,BufferSize,Direction,PortDeclaration,ResourceContract};
use crate::maker_graph::{Connection,Graph,NodeId};
use crate::maker_module::{Module,Trust};
use crate::manage_localization::runtime_text_or_factory_english as tr;
use std::collections::{HashMap,HashSet};

pub(crate) const PORT_TYPE:&str="mesh3d";
pub(crate) const PORT_ID:&str="indexed_mesh3d";
pub(crate) const ROLLER:&str="screenshaver.geometry.oloid_sphericon_field_3d";
pub(crate) const ARCHIM:&str="screenshaver.geometry.archimedean_catalan_polyhedral_field_3d";
pub(crate) const KLEIN:&str="screenshaver.geometry.klein_bottle_surface_mapping_3d";
pub(crate) const DINI:&str="screenshaver.geometry.dini_surface_mapping_3d";
pub(crate) const PROJECTIVE:&str="screenshaver.geometry.projective_surface_mapping_3d";
pub(crate) const TORUS_KNOT:&str="screenshaver.geometry.torus_knot_link_field_3d";
pub(crate) const DUPIN:&str="screenshaver.geometry.dupin_cyclide_field_3d";
pub(crate) const COSTA:&str="screenshaver.geometry.costa_surface_mapping_3d";
pub(crate) const CATENOID:&str="screenshaver.geometry.catenoid_helicoid_transformation_surface_3d";
pub(crate) const JITTERBUG:&str="screenshaver.geometry.jitterbug_polyhedral_transformation_field_3d";
pub(crate) const PRISM:&str="screenshaver.geometry.generalized_prism_antiprism_retroprism_field_3d";
pub(crate) const MORIN:&str="screenshaver.geometry.morin_surface_mapping_3d";
pub(crate) const BOY:&str="screenshaver.geometry.boys_surface_mapping_3d";
pub(crate) const ENNEPER:&str="screenshaver.geometry.enneper_surface_mapping_3d";
pub(crate) const PETAL:&str="screenshaver.geometry.generalized_petal_surface_mapping_3d";
pub(crate) const RULED:&str="screenshaver.fields.generalized_ruled_surface_mapping_3d";
pub(crate) const MOBIUS:&str="screenshaver.fields.generalized_mobius_strip_surface_mapping_3d";
pub(crate) const WAVE:&str="screenshaver.fields.gerstner_wave_surface_mapping_3d";
pub(crate) const ROTATE:&str=super::particles3d::ROTATE;
pub(crate) const RASTER:&str="screenshaver.geometry.indexed_mesh_rasterizer_3d";
// WAVE and ROTATE already belong to the height and particle registries.
pub(super) const MODULES:[&str;18]=[DINI,PROJECTIVE,TORUS_KNOT,DUPIN,COSTA,ENNEPER,PETAL,RULED,MOBIUS,RASTER,BOY,MORIN,PRISM,JITTERBUG,KLEIN,CATENOID,ROLLER,ARCHIM];
pub(super) const WIDTH:u32=672;
pub(super) const PHYSICAL:BufferContract=BufferContract{payload:BufferPayload::IndexedMesh,domain:BufferDomain::MeshAtlas,size:BufferSize::Fixed{width:WIDTH,height:1}};
pub(super) const IN:PortDeclaration=PortDeclaration{id:PORT_ID,contract:ResourceContract::Mesh3D,binding:Binding::MeshSample};
pub(super) const OUT:PortDeclaration=PortDeclaration{id:PORT_ID,contract:ResourceContract::Mesh3D,binding:Binding::MeshCapture};
const WAVE_PORTS:[PortDeclaration;2]=[resources::HEIGHT_PORTS[0],OUT];
const ROTATE_PORTS:[PortDeclaration;4]=[super::particles3d::IN,super::particles3d::OUT,IN,OUT];
pub(super) fn declarations(m:&Module)->&'static [PortDeclaration]{
    if m.trust!=Trust::Official{return &[]}
    match m.id.as_str(){
        ENNEPER|PETAL|RULED|MOBIUS|BOY|MORIN|PRISM|JITTERBUG|KLEIN|CATENOID|ROLLER|ARCHIM|COSTA|DUPIN|TORUS_KNOT|DINI|PROJECTIVE=>&[OUT],
        WAVE=>&WAVE_PORTS,
        ROTATE=>&ROTATE_PORTS,
        RASTER=>&[IN],_=>&[]
    }
}
pub(crate) fn input_slot(m:&Module)->Option<usize>{
    if !matches!(m.id.as_str(),RASTER|ROTATE){return None}
    resources::port_id(m,Direction::Input,PORT_ID).filter(|p|p.declaration==IN).map(|p|p.slot)
}
fn output_slot(m:&Module)->Option<usize>{
    if !matches!(m.id.as_str(),ENNEPER|PETAL|RULED|MOBIUS|WAVE|ROTATE|BOY|MORIN|PRISM|JITTERBUG|KLEIN|CATENOID|ROLLER|ARCHIM|COSTA|DUPIN|TORUS_KNOT|DINI|PROJECTIVE){return None}
    resources::port_id(m,Direction::Output,PORT_ID).filter(|p|p.declaration==OUT).map(|p|p.slot)
}
pub(crate) fn input_wire(g:&Graph,id:NodeId)->Option<Connection>{input_slot(g.node(id)?.resolved_definition()?).and_then(|slot|g.input_connection(id,slot))}
pub(crate) fn active(g:&Graph)->bool{
    let mesh_edge=|c:&Connection|g.node(c.to).and_then(|n|input_slot(n.definition()))==Some(c.to_port);
    if !g.connections.iter().any(mesh_edge){return false}
    let reachable=g.output_reachable_ids();
    g.connections.iter().any(|c|reachable.contains(&c.to)&&mesh_edge(c))
}
pub(super) fn alternative_inputs(m:&Module,slot:usize)->Option<[Option<usize>;6]>{
    if m.id!=ROTATE{return None}
    let mesh=input_slot(m)?;
    let particle=resources::port_id(m,Direction::Input,"particles_in3d")?.slot;
    if slot==mesh{return Some([Some(0),Some(1),Some(2),Some(3),Some(4),Some(particle)])}
    if slot<m.inputs.len()||slot==particle{return Some([Some(mesh),None,None,None,None,None])}
    None
}
pub(crate) fn validate_use(g:&Graph,reachable:&HashSet<NodeId>)->Result<(),String>{
    for n in g.nodes.iter().filter(|n|reachable.contains(&n.id)){
        if n.module_id==RASTER && input_wire(g,n.id).is_none(){return Err(tr("maker.mesh.required"))}
        let used=output_slot(n.definition()).is_some_and(|slot|g.connections.iter().any(|c|c.from==n.id&&c.from_port==slot&&reachable.contains(&c.to)));
        if n.module_id==ROTATE{
            if used!=input_wire(g,n.id).is_some(){return Err(tr("maker.mesh.rotation_pair"))}
        }else if used && (g.input_connection(n.id,0).is_some() || (matches!(n.module_id.as_str(),ROLLER|ARCHIM)&&g.input_connection(n.id,2).is_some())){return Err(tr("maker.mesh.domain"))}
    }
    Ok(())
}
// Each group owns 3x3 quads (18 triangles) and 4x4 vertices.
pub(crate) const CAPTURE_GLSL:&str=r#"
ivec2 maker_mesh_group_start(int group){return ivec2(group%4,group/4)*3;}
int maker_mesh_vertex(ivec2 q){return q.y*13+q.x;}
vec2 maker_mesh_parameter(int index){return vec2(index%13,index/13)/12.0;}
vec4 maker_mesh_indices(int n){
 int group=n/18,local=n%18,cell=local/2;
 ivec2 q=maker_mesh_group_start(group)+ivec2(cell%3,cell/3);
 int a=maker_mesh_vertex(q),b=a+1,c=a+13,d=c+1;
 return (local%2==0)?vec4(a,b,d,1):vec4(a,d,c,1);
}
bool maker_mesh_finite(vec3 p){return !any(isnan(p))&&!any(isinf(p));}
vec4 maker_mesh_position_record(vec3 p){return maker_mesh_finite(p)?vec4(p,1):vec4(0);}
vec4 maker_mesh_normal_record(vec3 n){float q=dot(n,n);return maker_mesh_finite(n)&&q>1e-12?vec4(n*inversesqrt(q),1):vec4(0);}
"#;
// The capture runs once per record at the fixed atlas viewport. The
// producer's original Position port is intentionally not rebound by a wire.
pub(crate) fn extra_capture_helpers(id:&str)->&'static str{
    match id{
        TORUS_KNOT=>include_str!("../assets/maker/runtime/solid_mesh_atlases/torus_knot_mesh.glsl"),
        DUPIN=>include_str!("../assets/maker/runtime/solid_mesh_atlases/dupin_cyclide_mesh.glsl"),
        COSTA=>include_str!("../assets/maker/runtime/solid_mesh_atlases/costa_mesh_atlas.glsl"),
        ROLLER=>include_str!("../assets/maker/runtime/solid_mesh_atlases/oloid_sphericon_mesh.glsl"),
        ARCHIM=>include_str!("../assets/maker/runtime/solid_mesh_atlases/archimedean_mesh.glsl"),
        _=>""
    }
}
pub(super) fn capture_source(g:&Graph,id:NodeId,stage:&resources::ResourceStage)->Result<String,String>{
    let m=g.node(id).ok_or_else(||tr("maker.resource.plan"))?.definition();
    let mut vars=HashMap::new();
    for p in &m.parameters{vars.insert(p.id.clone(),format!("u_n{id}_{}",p.id));}
    let mut s=String::from("  int slot=int(gl_FragCoord.x);\n");
    if m.id==ROTATE{
        let channel=stage.mesh_channel(g,id)?.ok_or_else(||tr("maker.mesh.required"))?;
        for p in &m.inputs{vars.insert(p.id.clone(),p.default.clone());}
        vars.insert("position".into(),"record.xyz".into());
        let rotation=super::substitute(&m.glsl_outputs[0],&vars)?;
        s.push_str(&format!(r#"
  if(slot<338){{vec4 record=texelFetch(iChannel{channel},ivec2(slot,0),0);vec3 p={rotation};fragColor=record.w>0.5?(slot<169?maker_mesh_position_record(p):maker_mesh_normal_record(p)):vec4(0);}}
  else if(slot<626)fragColor=texelFetch(iChannel{channel},ivec2(slot,0),0);
  else if(slot<642){{
    vec2 lo=vec2(1e20),hi=vec2(-1e20);
    for(int j=0;j<18;j++){{
      vec4 indices=texelFetch(iChannel{channel},ivec2(338+(slot-626)*18+j,0),0);if(indices.w<0.5)continue;
      for(int k=0;k<3;k++){{
        int v=int(indices[k]+0.5);if(v<0||v>168)continue;
        vec4 record=texelFetch(iChannel{channel},ivec2(v,0),0);
        vec3 p={rotation};if(record.w>0.5&&maker_mesh_finite(p)){{lo=min(lo,p.xy);hi=max(hi,p.xy);}}
      }}
    }}fragColor=vec4(lo,hi);
  }}else fragColor=vec4(0);
"#));
    }else if m.id==TORUS_KNOT{
        let expr=super::substitute("maker_tkl_atlas(maker_tkl_config({winding_p},{winding_q},{major_radius},{minor_radius},{tube_radius},{segments},{phase}),maker_tkl_rotation(vec3({angle_x},{angle_y},{angle_z}),vec3({rpm_x},{rpm_y},{rpm_z}),u_time),{size},slot)",&vars)?;
        s.push_str(&format!("  fragColor={expr};\n"));
    }else if m.id==DUPIN{
        let expr=super::substitute("maker_dc_atlas(maker_dc_frame({major_radius},{minor_radius},{inversion_offset}),maker_dc_rotation(vec3({angle_x},{angle_y},{angle_z}),vec3({rpm_x},{rpm_y},{rpm_z}),u_time),{size},slot)",&vars)?;
        s.push_str(&format!("  fragColor={expr};\n"));
    }else if m.id==COSTA{
        let expr=super::substitute("maker_costa_atlas(maker_costa_setup({size},{extent}),maker_costa_rotation(vec3({angle_x},{angle_y},{angle_z}),vec3({rpm_x},{rpm_y},{rpm_z}),u_time),slot)",&vars)?;
        s.push_str(&format!("  fragColor={expr};\n"));
    }else if m.id==ROLLER{
        let expr=super::substitute("maker_or_atlas({shape},maker_or_rotation(vec3({angle_x},{angle_y},{angle_z}),vec3({rpm_x},{rpm_y},{rpm_z}),u_time),{radius},slot)",&vars)?;
        s.push_str(&format!("  fragColor={expr};\n"));
    }else if m.id==ARCHIM{
        let expr=super::substitute("maker_ac_atlas(maker_ac_setup({family},{dual}),maker_ac_rotation(vec3({angle_x},{angle_y},{angle_z}),vec3({rpm_x},{rpm_y},{rpm_z}),u_time),{radius},{hand},slot)",&vars)?;
        s.push_str(&format!("  fragColor={expr};\n"));
    }else if m.id==JITTERBUG{
        let expr=super::substitute("maker_jb_atlas(maker_jb_setup({motion},{fold},{phase},{speed},u_time,{size},{separation}),maker_jb_rotation(vec3({angle_x},{angle_y},{angle_z}),vec3({rpm_x},{rpm_y},{rpm_z}),u_time),vec3(0.0),slot)",&vars)?;
        s.push_str(&format!("  fragColor={expr};\n"));
    }else if m.id==PRISM{
        let expr=super::substitute("maker_prism_atlas(maker_prism_setup({family},{order},{density},{proportions},{height}),maker_prism_rotation(vec3({angle_x},{angle_y},{angle_z}),vec3({rpm_x},{rpm_y},{rpm_z}),u_time),{radius},slot)",&vars)?;
        s.push_str(&format!("  fragColor={expr};\n"));
    }else{
        vars.insert("position".into(),if m.id==RULED{"uv".into()}else{"(uv-vec2(0.5))".into()});
        let (point,normal)=if matches!(m.id.as_str(),DINI|PROJECTIVE){
            let (prefix,params)=if m.id==DINI{("maker_ds","{size},{turns},{pitch}")}else{("maker_ps","{size},{rotation}")};
            let state=format!("{prefix}_setup({params}),{prefix}_view_rotation(vec3({{angle_x}},{{angle_y}},{{angle_z}}),vec3({{rpm_x}},{{rpm_y}},{{rpm_z}}),u_time)");
            (super::substitute(&format!("{prefix}_view_point(uv,{state})"),&vars)?,
             super::substitute(&format!("{prefix}_view_normal(uv,{state})"),&vars)?)
        }else{
            (super::substitute(m.glsl_outputs.first().ok_or_else(||tr("maker.resource.plan"))?,&vars)?,
             super::substitute(m.glsl_outputs.get(1).ok_or_else(||tr("maker.resource.plan"))?,&vars)?)
        };
        s.push_str(&format!(r#"
  if(slot<169){{vec2 uv=maker_mesh_parameter(slot);fragColor=maker_mesh_position_record({point});}}
  else if(slot<338){{vec2 uv=maker_mesh_parameter(slot-169);fragColor=maker_mesh_normal_record({normal});}}
  else if(slot<626)fragColor=maker_mesh_indices(slot-338);
  else if(slot<642){{
    ivec2 start=maker_mesh_group_start(slot-626);vec2 lo=vec2(1e20),hi=vec2(-1e20);
    for(int j=0;j<16;j++){{vec2 uv=maker_mesh_parameter(maker_mesh_vertex(start+ivec2(j%4,j/4)));vec3 p={point};
      if(maker_mesh_finite(p)){{lo=min(lo,p.xy);hi=max(hi,p.xy);}}
    }}fragColor=vec4(lo,hi);
  }}else fragColor=vec4(0);
"#));
    }
    Ok(s)
}
// Orthographic view along -Z; larger world Z wins. Double-sided surface,
// barycentric normals, nearest triangle depth; not ray-depth semantics.
pub(crate) const RASTER_GLSL:&str=r#"
struct MakerMeshHit {vec3 color;float mask;vec3 normal;float surface_z;};
vec4 maker_mesh_record(sampler2D atlas,int i){return texelFetch(atlas,ivec2(i,0),0);}
float maker_mesh_cross(vec2 a,vec2 b){return a.x*b.y-a.y*b.x;}
float maker_mesh_segment(vec2 p,vec2 a,vec2 b){vec2 v=b-a;return length(p-a-v*clamp(dot(p-a,v)/max(dot(v,v),1e-12),0.0,1.0));}
MakerMeshHit maker_mesh_draw(sampler2D atlas,vec2 p,float span,vec3 surface,vec3 wire,vec3 background,float lineWidth,float wireMix,float ambient,float flatMix,float shininess){
 vec2 q=p*max(span,0.01);float best=-1e20;vec3 normal=vec3(0,0,1);float edge=1e20;bool hit=false;
 for(int group=0;group<16;group++){
  vec4 bound=maker_mesh_record(atlas,626+group);
  if(any(lessThan(q,bound.xy))||any(greaterThan(q,bound.zw)))continue;
  for(int k=0;k<18;k++){
   vec4 indices=maker_mesh_record(atlas,338+group*18+k);if(indices.w<0.5)continue;
   ivec3 ix=ivec3(indices.xyz+0.5);if(any(lessThan(ix,ivec3(0)))||any(greaterThan(ix,ivec3(168))))continue;
   vec4 a=maker_mesh_record(atlas,ix.x),b=maker_mesh_record(atlas,ix.y),c=maker_mesh_record(atlas,ix.z);
   if(min(min(a.w,b.w),c.w)<0.5)continue;
   vec2 ab=b.xy-a.xy,ac=c.xy-a.xy,ap=q-a.xy;
   float det=maker_mesh_cross(ab,ac);if(abs(det)<1e-10)continue;
   float v=maker_mesh_cross(ap,ac)/det,w=maker_mesh_cross(ab,ap)/det,u=1.0-v-w;
   if(min(min(u,v),w)<-0.000001)continue;
   float z=dot(vec3(u,v,w),vec3(a.z,b.z,c.z));if(z<=best)continue;
   vec3 face=normalize(cross(b.xyz-a.xyz,c.xyz-a.xyz));if(face.z<0.0)face=-face;
   vec3 n=u*maker_mesh_record(atlas,169+ix.x).xyz+v*maker_mesh_record(atlas,169+ix.y).xyz+w*maker_mesh_record(atlas,169+ix.z).xyz;
   n=dot(n,n)>1e-12?normalize(n):face;if(dot(n,face)<0.0)n=-n;
   normal=normalize(mix(n,face,clamp(flatMix,0.0,1.0)));if(normal.z<0.0)normal=-normal;
   best=z;hit=true;
   edge=min(maker_mesh_segment(q,a.xy,b.xy),min(maker_mesh_segment(q,b.xy,c.xy),maker_mesh_segment(q,c.xy,a.xy)));
  }
 }
 if(!hit)return MakerMeshHit(background,0.0,vec3(0),0.0);
 vec3 light=normalize(vec3(-0.45,0.75,1.0));float diff=max(dot(normal,light),0.0);
 float spec=pow(max(dot(normal,normalize(light+vec3(0,0,1))),0.0),max(shininess,1.0));
 vec3 col=surface*(clamp(ambient,0.0,1.0)+(1.0-clamp(ambient,0.0,1.0))*diff)+vec3(0.36*spec);
 float aa=max(span/max(u_resolution.y,1.0),1e-5);
 float line=(1.0-smoothstep(max(0.0,lineWidth-aa),lineWidth+aa,edge))*clamp(wireMix,0.0,1.0);
 return MakerMeshHit(mix(col,wire,line),1.0,normal,best);
}
"#;
pub(super) fn emit_raster(g:&Graph,id:NodeId,src:&mut String)->Result<(),String>{
    let m=g.node(id).ok_or_else(||tr("maker.resource.plan"))?.definition();
    let params=["span","surface","wire","background","line_width","wire_mix","ambient","flat_mix","shininess"].map(|p|format!("u_n{id}_{p}")).join(",");
    let result=format!("maker_mesh_hit_{id}");
    src.push_str(&format!("  MakerMeshHit {result}=maker_mesh_draw(maker_mesh_sampler_{id},maker_uv,{params});\n"));
    for (i,p) in m.outputs.iter().enumerate(){src.push_str(&format!("  {} v{id}_p{i}={result}.{};\n",p.ty,p.id));}
    Ok(())
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::maker_compiler::{fragment_source,fragment_source_for_file_export,ExportFormat};
    use serde_json::json;
    fn slot(g:&Graph,id:NodeId,p:&str,input:bool)->usize{
        let n=g.node(id).unwrap();
        (0..if input{n.input_count()}else{n.output_count()}).find(|&i|(if input{n.input_port(i)}else{n.output_port(i)}).is_some_and(|v|v.id==p)).unwrap()
    }
    fn wire(g:&mut Graph,a:NodeId,op:&str,b:NodeId,ip:&str){
        let o=slot(g,a,op,false);let i=slot(g,b,ip,true);g.connect(a,o,b,i).unwrap();
    }
    fn demo(source:&str,rotate:bool)->(Graph,NodeId,NodeId,Option<NodeId>){
        let _=crate::maker_library::initialize();let mut g=Graph::blank();let out=g.nodes[0].id;
        let a=g.add(source,[0.,0.]).unwrap();
        let b=g.add(RASTER,[600.,0.]).unwrap();
        let r=if rotate{let r=g.add(ROTATE,[300.,0.]).unwrap();
            let n=g.node_mut(r).unwrap();n.parameters.insert("angle_x".into(),json!(32.));n.parameters.insert("speed_y".into(),json!(24.));n.parameters.insert("speed_z".into(),json!(-12.));
            wire(&mut g,a,PORT_ID,r,PORT_ID);wire(&mut g,r,PORT_ID,b,PORT_ID);Some(r)
        }else{wire(&mut g,a,PORT_ID,b,PORT_ID);None};
        g.node_mut(out).unwrap().pos=[900.,0.];wire(&mut g,b,"color",out,"color");(g,a,b,r)
    }
    fn check(g:&Graph,passes:usize)->String{
        g.validate_renderable().unwrap();
        let s=fragment_source_for_file_export(g,"",ExportFormat::Native).unwrap();
        assert!(s.contains("maker_mesh_draw")&&s.contains("Screenshaver-Multipass-v1:"));
        assert_eq!(resources::discovery_plan_info(g,96,72).unwrap(),(passes,passes as u64*WIDTH as u64*32));
        assert_eq!(resources::discovery_plan_info(g,1920,1080).unwrap(),(passes,passes as u64*WIDTH as u64*32));
        let (_,r)=crate::preprocess_shader::analyze_native_shader(&s);assert!(r.is_empty(),"{r:?}");
        let saved=crate::maker::project_graph_to_wire(g);
        let restored=crate::maker::project_graph_from_wire(&saved).unwrap();assert_eq!(restored.connections,g.connections);
        assert_eq!(fragment_source(g).unwrap(),fragment_source(&restored).unwrap());
        crate::maker_ui::rendering_admission_with_limit(g,96,72,u64::MAX).unwrap();s
    }
    #[test]
    fn geometry_retrofit_batch1_append_buffers_to_existing_meshes(){
        let _=crate::maker_library::initialize();
        let dir=std::env::var("MAKER_GEOMETRY_RETROFIT_EXPORT_DIR").ok();
        for (source,tag,mesh_slot) in [(BOY,"boy",8),(MORIN,"morin",8),(PRISM,"prism",9)]{
            let (mesh,a,_,_)=demo(source,false);
            assert_eq!(output_slot(mesh.node(a).unwrap().definition()),Some(mesh_slot));
            assert_eq!(mesh.node(a).unwrap().output_port(mesh_slot+1).unwrap().id,"rgb_buffer");
            assert_eq!(mesh.node(a).unwrap().output_port(mesh_slot+2).unwrap().id,"mask_buffer");
            check(&mesh,1);
            let mut g=Graph::blank();let terminal=g.nodes[0].id;
            let n=g.add(source,[0.;2]).unwrap();
            wire(&mut g,n,"rgb_buffer",terminal,"rgb_buffer");
            let s=fragment_source_for_file_export(&g,"",ExportFormat::Native).unwrap();
            assert!(s.contains("Screenshaver-Multipass-v1:"));
            let (_,errors)=crate::preprocess_shader::analyze_native_shader(&s);assert!(errors.is_empty(),"{errors:?}");
            assert!(crate::maker_ui::safety_work(&g).unwrap().0>1000);
            for fmt in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{assert!(fragment_source_for_file_export(&g,"",fmt).is_err());}
            let saved=crate::maker::project_graph_to_wire(&g);
            assert_eq!(crate::maker::project_graph_from_wire(&saved).unwrap().connections,g.connections);
            if let Some(dir)=&dir{std::fs::write(std::path::Path::new(dir).join(format!("{tag}_resource_native.glsl")),s).unwrap();}
            let mut masked=Graph::blank();let terminal=masked.nodes[0].id;
            let n=masked.add(source,[0.;2]).unwrap();let blend=masked.add("screenshaver.compositing.masked_color_blend",[0.;2]).unwrap();
            wire(&mut masked,n,"mask_buffer",blend,"mask_buffer");wire(&mut masked,blend,"color",terminal,"color");
            let s=fragment_source_for_file_export(&masked,"",ExportFormat::Native).unwrap();
            assert!(s.contains("Screenshaver-Multipass-v1:"));
            let (_,errors)=crate::preprocess_shader::analyze_native_shader(&s);assert!(errors.is_empty(),"{errors:?}");
            if let Some(dir)=&dir{std::fs::write(std::path::Path::new(dir).join(format!("{tag}_mask_resource_native.glsl")),s).unwrap();}
        }
    }
    #[test]
    fn geometry_retrofit_batch1_surfaces_preserve_legacy_and_export(){
        let _=crate::maker_library::initialize();
        let dir=std::env::var("MAKER_GEOMETRY_RETROFIT_EXPORT_DIR").ok();
        for (source,tag,prefix) in [(DINI,"dini","maker_ds"),(PROJECTIVE,"projective","maker_ps")]{
            let mut g=Graph::blank();let terminal=g.nodes[0].id;
            let n=g.add(source,[0.,0.]).unwrap();let node=g.node(n).unwrap();
            assert_eq!(node.callable_spec(),Some((2,"field2d")));
            assert_eq!(node.callable_output_index(),Some(4));
            assert_eq!(node.input_count(),2);
            for (i,id) in ["point","normal","area_scale","validity","callable_field","color","surface_normal","mask",PORT_ID,"rgb_buffer","mask_buffer"].iter().enumerate(){
                assert_eq!(node.output_port(i).unwrap().id,*id);
            }
            for axis in ["x","y","z"]{
                let p=node.definition().parameters.iter().find(|p|p.id==format!("rpm_{axis}")).unwrap();
                assert_eq!((p.min,p.max),(-120.,120.));assert_eq!(p.default,json!(0));
            }
            let norm=g.add("screenshaver.geometry.height_field_normal_2d",[0.,0.]).unwrap();
            g.connect(n,4,norm,0).unwrap();g.connect(norm,0,terminal,0).unwrap();
            for named in [false,true]{
                let mut saved=crate::maker::project_graph_to_wire(&g);
                let node=saved["nodes"].as_array_mut().unwrap().iter_mut().find(|v|v["id"]==json!(n)).unwrap();
                node["saved_inputs"].as_array_mut().unwrap().truncate(1);
                node["saved_outputs"].as_array_mut().unwrap().truncate(4);
                node["parameters"].as_object_mut().unwrap().retain(|k,_|matches!(k.as_str(),"size"|"turns"|"pitch"|"rotation"));
                node["parameters"]["size"]=json!(0.37);
                if !named{for c in saved["connections"].as_array_mut().unwrap(){let c=c.as_object_mut().unwrap();for key in ["from_port_id","to_port_id","from_callable_output_id"]{c.remove(key);}}}
                let restored=crate::maker::project_graph_from_wire(&saved).unwrap();
                assert_eq!(g.connections,restored.connections);
                assert!(restored.unresolved_connections.is_empty());
                assert_eq!(restored.node(n).unwrap().parameters["size"],json!(0.37));
                assert_eq!(restored.node(n).unwrap().parameters["rpm_x"],json!(0));
                let text=fragment_source(&restored).unwrap();
                assert!(text.contains(&format!("maker_callable_{n}_2(")));
            }
            let mut direct=Graph::blank();let terminal=direct.nodes[0].id;
            let n=direct.add(source,[0.;2]).unwrap();wire(&mut direct,n,"color",terminal,"color");
            crate::maker_ui::candidate_admission(&direct).unwrap();
            for format in ExportFormat::ALL{
                let text=fragment_source_for_file_export(&direct,"",format).unwrap();
                assert!(text.contains(&format!("{prefix}_render(")));
                assert!(!text.contains("Screenshaver-Multipass-v1:"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);assert!(errors.is_empty(),"{errors:?}");
                    crate::maker::candidate_complexity_gate(&text).unwrap();
                }
                if let Some(dir)=&dir{
                    let ext=match format{ExportFormat::Native=>"native.glsl",ExportFormat::Shadertoy=>"shadertoy.glsl",ExportFormat::Sandbox=>"sandbox.glsl",ExportFormat::Isf=>"isf.fs"};
                    std::fs::write(std::path::Path::new(dir).join(format!("{tag}_direct_{ext}")),text).unwrap();
                }
            }
            if let Some(dir)=&dir{
                let node=direct.node_mut(n).unwrap();
                for (axis,rpm) in [("x",8),("y",-11),("z",3)]{node.parameters.insert(format!("rpm_{axis}"),json!(rpm));}
                let text=fragment_source_for_file_export(&direct,"",ExportFormat::Native).unwrap();
                std::fs::write(std::path::Path::new(dir).join(format!("{tag}_direct_animated_native.glsl")),text).unwrap();
            }
            let (mesh,p,_,_)=demo(source,false);
            let text=check(&mesh,1);
            assert!(text.contains(&format!("{prefix}_view_point(")));
            for fmt in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{assert!(fragment_source_for_file_export(&mesh,"",fmt).is_err());}
            let (rotated,_,_,_)=demo(source,true);check(&rotated,2);
            if let Some(dir)=&dir{
                std::fs::write(std::path::Path::new(dir).join(format!("{tag}_mesh_native.glsl")),text).unwrap();
                let mut animated=mesh.clone();animated.node_mut(p).unwrap().parameters.insert("rpm_y".into(),json!(-15));let text=check(&animated,1);
                std::fs::write(std::path::Path::new(dir).join(format!("{tag}_mesh_animated_native.glsl")),text).unwrap();
            }
            let mut buffer=Graph::blank();let terminal=buffer.nodes[0].id;
            let n=buffer.add(source,[0.;2]).unwrap();wire(&mut buffer,n,"rgb_buffer",terminal,"rgb_buffer");
            let s=fragment_source_for_file_export(&buffer,"",ExportFormat::Native).unwrap();
            assert!(s.contains("Screenshaver-Multipass-v1:"));
            let (_,errors)=crate::preprocess_shader::analyze_native_shader(&s);assert!(errors.is_empty(),"{errors:?}");
        }
    }
    #[test]
    fn geometry_retrofit_batch2_surfaces_ports_legacy_and_exports(){
        let _=crate::maker_library::initialize();
        let dir=std::env::var("MAKER_GEOMETRY_RETROFIT2_EXPORT_DIR").ok();
        for (source,tag,prefix,mesh_slot,callable) in [
            (ENNEPER,"enneper","maker_en",5,true),(PETAL,"petal","maker_pt",5,true),
            (MOBIUS,"mobius","maker_mb",5,true),(RULED,"ruled","maker_rl",5,true),
            (WAVE,"gerstner","maker_gw",6,true)]{
            assert!(crate::maker_library::get().module(source).is_some(),"missing {source}: {:?}",crate::maker_library::get().errors);
            let (mesh,n,_,_)=demo(source,false);
            let node=mesh.node(n).unwrap();
            assert_eq!(node.callable_output_index(),callable.then_some(4));
            assert_eq!(node.input_count(),2);
            assert_eq!(output_slot(node.definition()),Some(mesh_slot));
            for (offset,id) in [(0,PORT_ID),(1,"color"),(2,"surface_normal"),(3,"mask"),(4,"rgb_buffer"),(5,"mask_buffer")]{
                assert_eq!(node.output_port(mesh_slot+offset).unwrap().id,id);
            }
            assert_eq!(node.output_count(),mesh_slot+6);
            if source==WAVE {assert_eq!(node.output_port(5).unwrap().id,"height_buffer");}
            for axis in ["x","y","z"]{
                let p=node.definition().parameters.iter().find(|p|p.id==format!("rpm_{axis}")).unwrap();
                assert_eq!((p.min,p.max),(-120.,120.));assert_eq!(p.default,json!(0));
            }
            // Recreate old on-disk format: four raw descriptors, no new params.
            let old=|g:&Graph|{
                let mut saved=crate::maker::project_graph_to_wire(g);
                let node=saved["nodes"].as_array_mut().unwrap().iter_mut().find(|v|v["id"]==json!(n)).unwrap();
                node["saved_inputs"].as_array_mut().unwrap().truncate(1);
                node["saved_outputs"].as_array_mut().unwrap().truncate(4);
                node["parameters"].as_object_mut().unwrap().retain(|k,_|!matches!(k.as_str(),"view_size"|"detail"|"render_mode"|"grid_divisions"|"wire_width"|"front"|"back"|"wire"|"background"|"angle_x"|"angle_y"|"angle_z"|"rpm_x"|"rpm_y"|"rpm_z"));
                saved
            };
            let restored=crate::maker::project_graph_from_wire(&old(&mesh)).unwrap();
            assert_eq!(mesh.connections,restored.connections);assert!(restored.unresolved_connections.is_empty());
            assert_eq!(restored.node(n).unwrap().parameters["rpm_x"],json!(0));
            let text=check(&restored,1);
            assert!(text.contains(&format!("{prefix}_rotation(")));
            assert!(!text.contains("mesh3d v"),"resource emitted as GLSL value");
            let (rotated,_,_,_)=demo(source,true);check(&rotated,2);
            if let Some(dir)=&dir{
                std::fs::write(std::path::Path::new(dir).join(format!("{tag}_mesh_native.glsl")),text).unwrap();
                let mut animated=mesh.clone();animated.node_mut(n).unwrap().parameters.insert("rpm_y".into(),json!(-15));
                std::fs::write(std::path::Path::new(dir).join(format!("{tag}_mesh_animated_native.glsl")),check(&animated,1)).unwrap();
            }
            // Legacy callable output remains slot four. Resource connections
            // always required explicit typed IDs even before this retrofit.
            if callable{
                let mut typed=Graph::blank();let terminal=typed.nodes[0].id;let a=typed.add(source,[0.;2]).unwrap();assert_eq!(a,n);
                let norm=typed.add("screenshaver.geometry.height_field_normal_2d",[0.;2]).unwrap();
                typed.connect(a,4,norm,0).unwrap();typed.connect(norm,0,terminal,0).unwrap();
                for named in [true,false]{
                    let mut saved=old(&typed);
                    if !named{for c in saved["connections"].as_array_mut().unwrap(){let c=c.as_object_mut().unwrap();for key in ["from_port_id","to_port_id","from_callable_output_id"]{c.remove(key);}}}
                    let restored=crate::maker::project_graph_from_wire(&saved).unwrap();assert_eq!(typed.connections,restored.connections);
                    assert!(fragment_source(&restored).unwrap().contains(&format!("maker_callable_{a}_2(")));
                }
            }
            let mut direct=Graph::blank();let terminal=direct.nodes[0].id;let a=direct.add(source,[0.;2]).unwrap();
            wire(&mut direct,a,"color",terminal,"color");
            crate::maker_ui::candidate_admission(&direct).unwrap();
            for format in ExportFormat::ALL{
                let text=fragment_source_for_file_export(&direct,"",format).unwrap();
                assert!(text.contains(&format!("{prefix}_render(")));
                assert!(!text.contains("Screenshaver-Multipass-v1:"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                    assert!(errors.is_empty(),"{errors:?}");
                    crate::maker::candidate_complexity_gate(&text).unwrap();
                }
                if let Some(dir)=&dir{
                    let ext=match format{ExportFormat::Native=>"native.glsl",ExportFormat::Shadertoy=>"shadertoy.glsl",ExportFormat::Sandbox=>"sandbox.glsl",ExportFormat::Isf=>"isf.fs"};
                    std::fs::write(std::path::Path::new(dir).join(format!("{tag}_direct_{ext}")),text).unwrap();
                }
            }
            if let Some(dir)=&dir{
                for (axis,rpm) in [("x",8),("y",-11),("z",3)]{direct.node_mut(a).unwrap().parameters.insert(format!("rpm_{axis}"),json!(rpm));}
                std::fs::write(std::path::Path::new(dir).join(format!("{tag}_direct_animated_native.glsl")),fragment_source_for_file_export(&direct,"",ExportFormat::Native).unwrap()).unwrap();
            }
            let mut buffer=Graph::blank();let output=buffer.nodes[0].id;let a=buffer.add(source,[0.;2]).unwrap();
            wire(&mut buffer,a,"rgb_buffer",output,"rgb_buffer");
            let text=fragment_source_for_file_export(&buffer,"",ExportFormat::Native).unwrap();
            assert!(text.contains("Screenshaver-Multipass-v1:"));
            let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);assert!(errors.is_empty(),"{errors:?}");
            if let Some(dir)=&dir{std::fs::write(std::path::Path::new(dir).join(format!("{tag}_rgb_native.glsl")),text).unwrap();}
        }
    }
    #[test]
    fn torus_knot_upgrade_preserves_legacy_slots_and_exports(){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let n=g.add(TORUS_KNOT,[0.,0.]).unwrap();
        let node=g.node(n).unwrap();
        assert_eq!(node.callable_spec(),Some((0,"field3d")));
        assert_eq!(node.callable_output_index(),Some(7));
        assert_eq!(node.legacy_output_count(),11);
        assert_eq!(node.input_count(),3);
        for (i,id) in ["distance","centerline_distance","nearest_point","component_index","curve_parameter","component_count","interior_mask","callable_field","color","normal","mask",PORT_ID,"rgb_buffer","mask_buffer"].iter().enumerate(){
            assert_eq!(node.output_port(i).unwrap().id,*id);
        }
        for axis in ["x","y","z"]{
            let p=node.definition().parameters.iter().find(|p|p.id==format!("rpm_{axis}")).unwrap();
            assert_eq!((p.min,p.max),(-120.,120.));assert_eq!(p.default,json!(0));
        }
        let normal=g.add("screenshaver.geometry.sdf_normal_estimation",[0.,0.]).unwrap();
        g.connect(n,7,normal,0).unwrap();g.connect(normal,0,out,0).unwrap();
        for named in [true,false]{
            let mut saved=crate::maker::project_graph_to_wire(&g);
            let record=saved["nodes"].as_array_mut().unwrap().iter_mut().find(|v|v["id"]==json!(n)).unwrap();
            record["saved_inputs"].as_array_mut().unwrap().truncate(2);
            record["saved_outputs"].as_array_mut().unwrap().truncate(7);
            record["parameters"].as_object_mut().unwrap().retain(|k,_|matches!(k.as_str(),"winding_p"|"winding_q"|"major_radius"|"minor_radius"|"tube_radius"|"segments"|"phase"));
            record["parameters"]["phase"]=json!(1.23);
            if !named{
                for c in saved["connections"].as_array_mut().unwrap(){
                    let c=c.as_object_mut().unwrap();
                    for key in ["from_port_id","to_port_id","from_callable_output_id"]{c.remove(key);}
                }
            }
            let restored=crate::maker::project_graph_from_wire(&saved).unwrap();
            assert_eq!(restored.connections,g.connections);
            assert!(restored.unresolved_connections.is_empty());
            let src=fragment_source(&restored).unwrap();
            assert!(src.contains(&format!("maker_callable_{n}_0(")));
            assert!(src.contains("maker_torus_knot_link_field_3d(maker_position,vec3(0.0),"),"{src}");
            assert_eq!(restored.node(n).unwrap().parameters["rpm_z"],json!(0));
            assert_eq!(restored.node(n).unwrap().parameters["phase"],json!(1.23));
        }
        let mut direct=Graph::blank();let terminal=direct.nodes[0].id;
        let producer=direct.add(TORUS_KNOT,[0.,0.]).unwrap();
        wire(&mut direct,producer,"color",terminal,"color");
        crate::maker_ui::candidate_admission(&direct).unwrap();
        let work=crate::maker_ui::safety_work(&direct).unwrap().0;
        assert!(work>100 && work<12000,"{work}");
        let saved=crate::maker::project_graph_to_wire(&direct);
        let restored=crate::maker::project_graph_from_wire(&saved).unwrap();
        assert_eq!(restored.connections,direct.connections);
        assert_eq!(fragment_source(&restored).unwrap(),fragment_source(&direct).unwrap());
        let dir=std::env::var("MAKER_TKL_TEST_EXPORT_DIR").ok();
        for format in ExportFormat::ALL{
            let text=fragment_source_for_file_export(&direct,"",format).unwrap();
            assert!(text.contains("maker_tkl_render("));
            assert!(!text.contains("Screenshaver-Multipass-v1:"));
            if format==ExportFormat::Native{
                let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                assert!(errors.is_empty(),"{errors:?}");
                crate::maker::candidate_complexity_gate(&text).unwrap();
            }
            if let Some(dir)=&dir{
                let name=match format{ExportFormat::Native=>"knot_direct_native.glsl",ExportFormat::Shadertoy=>"knot_direct_shadertoy.glsl",ExportFormat::Sandbox=>"knot_direct_sandbox.glsl",ExportFormat::Isf=>"knot_direct_isf.fs"};
                std::fs::write(std::path::Path::new(dir).join(name),text).unwrap();
            }
        }
        for (p,q) in [(2,5),(2,2),(5,5),(7,8)]{
            let node=direct.node_mut(producer).unwrap();
            node.parameters.insert("winding_p".into(),json!(p));node.parameters.insert("winding_q".into(),json!(q));
            node.parameters.insert("rpm_x".into(),json!(7));node.parameters.insert("rpm_y".into(),json!(-11));node.parameters.insert("rpm_z".into(),json!(3));
            let text=fragment_source_for_file_export(&direct,"",ExportFormat::Native).unwrap();
            if let Some(dir)=&dir{std::fs::write(std::path::Path::new(dir).join(format!("knot_{p}_{q}_animated_native.glsl")),text).unwrap();}
        }
        let (mesh,producer,_,_)=demo(TORUS_KNOT,false);
        let text=check(&mesh,1);
        assert!(text.contains("maker_tkl_atlas("));
        for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            assert!(fragment_source_for_file_export(&mesh,"",format).is_err());
        }
        if let Some(dir)=&dir{
            std::fs::write(std::path::Path::new(dir).join("knot_mesh_native.glsl"),text).unwrap();
            let mut mesh=mesh.clone();
            let n=mesh.node_mut(producer).unwrap();n.parameters.insert("rpm_y".into(),json!(-15));
            n.parameters.insert("winding_p".into(),json!(5));n.parameters.insert("winding_q".into(),json!(5));
            let animated=check(&mesh,1);
            std::fs::write(std::path::Path::new(dir).join("knot_mesh_link_animated_native.glsl"),animated).unwrap();
        }
        let (rotated,_,_,_)=demo(TORUS_KNOT,true);check(&rotated,2);
        let mut buffered=Graph::blank();let terminal=buffered.nodes[0].id;
        let producer=buffered.add(TORUS_KNOT,[0.,0.]).unwrap();
        wire(&mut buffered,producer,"rgb_buffer",terminal,"rgb_buffer");
        let text=fragment_source_for_file_export(&buffered,"",ExportFormat::Native).unwrap();
        assert!(text.contains("Screenshaver-Multipass-v1:"));
        let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
        assert!(errors.is_empty(),"{errors:?}");
    }
    #[test]
    fn dupin_cyclide_upgrade_preserves_callable_and_native_mesh(){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let n=g.add(DUPIN,[0.,0.]).unwrap();
        let node=g.node(n).unwrap();
        assert_eq!(node.callable_spec(),Some((0,"field3d")));
        assert_eq!(node.callable_output_index(),Some(4));
        assert_eq!(node.legacy_output_count(),8);
        for (i,id) in ["residual","shell","negative_mask","valid","callable_field","color","normal","mask",PORT_ID,"rgb_buffer","mask_buffer"].iter().enumerate(){
            assert_eq!(node.output_port(i).unwrap().id,*id);
        }
        for axis in ["x","y","z"]{
            let p=node.definition().parameters.iter().find(|p|p.id==format!("rpm_{axis}")).unwrap();
            assert_eq!((p.min,p.max),(-120.,120.));assert_eq!(p.default,json!(0));
        }
        let normal=g.add("screenshaver.geometry.sdf_normal_estimation",[0.,0.]).unwrap();
        g.connect(n,4,normal,0).unwrap();g.connect(normal,0,out,0).unwrap();
        for named in [true,false]{
            let mut saved=crate::maker::project_graph_to_wire(&g);
            let record=saved["nodes"].as_array_mut().unwrap().iter_mut().find(|v|v["id"]==json!(n)).unwrap();
            record["saved_inputs"].as_array_mut().unwrap().truncate(2);
            record["saved_outputs"].as_array_mut().unwrap().truncate(4);
            record["parameters"].as_object_mut().unwrap().retain(|k,_|matches!(k.as_str(),"major_radius"|"minor_radius"|"inversion_offset"|"inversion_radius"|"width"));
            if !named{
                for c in saved["connections"].as_array_mut().unwrap(){
                    let c=c.as_object_mut().unwrap();
                    for key in ["from_port_id","to_port_id","from_callable_output_id"]{c.remove(key);}
                }
            }
            let restored=crate::maker::project_graph_from_wire(&saved).unwrap();
            assert_eq!(restored.connections,g.connections);
            assert!(restored.unresolved_connections.is_empty());
            let src=fragment_source(&restored).unwrap();
            assert!(src.contains(&format!("maker_callable_{n}_0(")));
            assert_eq!(restored.node(n).unwrap().parameters["rpm_z"],json!(0));
        }
        let mut direct=Graph::blank();let terminal=direct.nodes[0].id;
        let src=direct.add(DUPIN,[0.,0.]).unwrap();
        wire(&mut direct,src,"color",terminal,"color");
        crate::maker_ui::candidate_admission(&direct).unwrap();
        for format in ExportFormat::ALL{
            let text=fragment_source_for_file_export(&direct,"",format).unwrap();
            assert!(text.contains("maker_dc_render("));
            assert!(!text.contains("Screenshaver-Multipass-v1:"));
            if format==ExportFormat::Native{
                let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
                assert!(errors.is_empty(),"{errors:?}");
                crate::maker::candidate_complexity_gate(&text).unwrap();
                if let Ok(dir)=std::env::var("MAKER_DUPIN_TEST_EXPORT_DIR"){
                    std::fs::write(std::path::Path::new(&dir).join("dupin_direct_native.glsl"),text).unwrap();
                }
            }
        }
        let (mesh,producer,_,_)=demo(DUPIN,false);
        let text=check(&mesh,1);
        assert!(text.contains("maker_dc_atlas("));
        for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            assert!(fragment_source_for_file_export(&mesh,"",format).is_err());
        }
        if let Ok(dir)=std::env::var("MAKER_DUPIN_TEST_EXPORT_DIR"){
            std::fs::write(std::path::Path::new(&dir).join("dupin_mesh_native.glsl"),text).unwrap();
            let mut mesh=mesh.clone();
            mesh.node_mut(producer).unwrap().parameters.insert("rpm_y".into(),json!(-15));
            let animated=check(&mesh,1);
            std::fs::write(std::path::Path::new(&dir).join("dupin_mesh_animated_native.glsl"),animated).unwrap();
        }
        let (rotated,_,_,_)=demo(DUPIN,true);
        check(&rotated,2);
        let mut buffered=Graph::blank();let terminal=buffered.nodes[0].id;
        let producer=buffered.add(DUPIN,[0.,0.]).unwrap();
        wire(&mut buffered,producer,"rgb_buffer",terminal,"rgb_buffer");
        let text=fragment_source_for_file_export(&buffered,"",ExportFormat::Native).unwrap();
        assert!(text.contains("Screenshaver-Multipass-v1:"));
        let (_,errors)=crate::preprocess_shader::analyze_native_shader(&text);
        assert!(errors.is_empty(),"{errors:?}");
    }
    #[test]
    fn boy_surface_direct_and_mesh_exports(){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let boy=g.add(BOY,[0.,0.]).unwrap();
        let n=g.node(boy).unwrap();
        assert_eq!(n.definition().outputs.len(),7);
        assert_eq!(n.callable_spec(),Some((2,"field2d")));
        assert_eq!(n.legacy_output_count(),8);
        assert_eq!(output_slot(n.definition()),Some(8));
        for key in ["rpm_x","rpm_y","rpm_z"]{
            let p=n.definition().parameters.iter().find(|p|p.id==key).unwrap();
            assert_eq!((p.min,p.max),(-120.,120.));
        }
        wire(&mut g,boy,"color",out,"color");
        crate::maker_ui::candidate_admission(&g).unwrap();
        let (work,_)=crate::maker_ui::safety_work(&g).unwrap();
        assert!(work>=2048);
        for mode in [0,1,2]{
            g.node_mut(boy).unwrap().parameters.insert("render_mode".into(),json!(mode));
            for format in ExportFormat::ALL{
                let src=fragment_source_for_file_export(&g,"",format).unwrap();
                assert!(src.contains("maker_boy_render")&&src.contains("maker_boy_intersect"));
                assert!(!src.contains("Screenshaver-Multipass-v1:"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&src);
                    assert!(errors.is_empty(),"{errors:?}");
                    crate::maker::candidate_complexity_gate(&src).unwrap();
                }
            }
        }
        let saved=crate::maker::project_graph_to_wire(&g);
        let restored=crate::maker::project_graph_from_wire(&saved).unwrap();
        assert_eq!(fragment_source(&g).unwrap(),fragment_source(&restored).unwrap());
        let (mesh,_,_,_)=demo(BOY,false);
        check(&mesh,1);
        for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            assert!(fragment_source_for_file_export(&mesh,"",format).is_err());
        }
    }
    #[test]
    fn morin_surface_direct_and_mesh_exports(){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let morin=g.add(MORIN,[0.,0.]).unwrap();
        let n=g.node(morin).unwrap();
        assert_eq!(n.definition().outputs.len(),7);
        assert_eq!(n.callable_spec(),Some((2,"field2d")));
        assert_eq!(n.legacy_output_count(),8);
        assert_eq!(output_slot(n.definition()),Some(8));
        for key in ["rpm_x","rpm_y","rpm_z"]{
            let p=n.definition().parameters.iter().find(|p|p.id==key).unwrap();
            assert_eq!((p.min,p.max),(-120.,120.));
        }
        wire(&mut g,morin,"color",out,"color");
        crate::maker_ui::candidate_admission(&g).unwrap();
        let (work,_)=crate::maker_ui::safety_work(&g).unwrap();
        assert!(work>=2304);
        let detail=g.node(morin).unwrap().definition().parameters.iter().find(|p|p.id=="surface_detail").unwrap();
        assert_eq!((detail.min,detail.max),(14.,22.));
        for mode in [0,1,2]{
            g.node_mut(morin).unwrap().parameters.insert("render_mode".into(),json!(mode));
            for format in ExportFormat::ALL{
                let src=fragment_source_for_file_export(&g,"",format).unwrap();
                assert!(src.contains("maker_morin_render")&&src.contains("maker_morin_intersect"));
                assert!(!src.contains("Screenshaver-Multipass-v1:"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&src);
                    assert!(errors.is_empty(),"{errors:?}");
                    crate::maker::candidate_complexity_gate(&src).unwrap();
                }
            }
        }
        let saved=crate::maker::project_graph_to_wire(&g);
        let restored=crate::maker::project_graph_from_wire(&saved).unwrap();
        assert_eq!(fragment_source(&g).unwrap(),fragment_source(&restored).unwrap());
        let (mesh,_,_,_)=demo(MORIN,false);
        check(&mesh,1);
        for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            assert!(fragment_source_for_file_export(&mesh,"",format).is_err());
        }
    }
    #[test]
    fn geometry_batch3_convex_meshes_native_only(){
        for (id,outputs,prefix) in [(ROLLER,5,"maker_or_atlas"),(ARCHIM,7,"maker_ac_atlas")]{
            let (g,a,_,_)=demo(id,false);
            let n=g.node(a).unwrap();
            assert_eq!(n.callable_spec(),Some((0,"field3d")));
            assert_eq!(n.legacy_output_count(),outputs+1);
            assert_eq!(output_slot(n.definition()),Some(outputs+1));
            assert!(check(&g,1).contains(prefix));
            for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
                assert!(fragment_source_for_file_export(&g,"",format).is_err());
            }
            let (rotated,_,_,_)=demo(id,true);
            check(&rotated,2);
        }
    }
    #[test]
    fn geometry_batch2_parametric_meshes_native_only(){
        for (id,outputs,prefix) in [(KLEIN,6,"maker_kb_point"),(CATENOID,7,"maker_ch_point"),(COSTA,6,"maker_costa_atlas")]{
            let (g,a,_,_)=demo(id,false);
            let n=g.node(a).unwrap();
            assert_eq!(n.callable_spec(),Some((2,"field2d")));
            assert_eq!(n.legacy_output_count(),outputs+1);
            assert_eq!(output_slot(n.definition()),Some(outputs+1));
            let source=check(&g,1);
            assert!(source.contains(prefix));
            for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
                assert!(fragment_source_for_file_export(&g,"",format).is_err());
            }
            let (rotated,_,_,_)=demo(id,true);
            check(&rotated,2);
        }
    }
    #[test]
    fn jitterbug_indexed_mesh_is_append_only_and_native_only(){
        let (g,a,_,_)=demo(JITTERBUG,false);
        let node=g.node(a).unwrap();
        assert_eq!(node.callable_spec(),Some((0,"field3d")));
        assert_eq!(node.legacy_output_count(),8);
        assert_eq!(output_slot(node.definition()),Some(8));
        let src=check(&g,1);
        assert!(src.contains("maker_jb_atlas("));
        for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            assert!(fragment_source_for_file_export(&g,"",format).is_err());
        }
        let (rotated,_,_,_)=demo(JITTERBUG,true);
        check(&rotated,2);
    }

    #[test]
    fn prism_retroprism_direct_distance_and_mesh_exports(){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let prism=g.add(PRISM,[0.,0.]).unwrap();
        let n=g.node(prism).unwrap();
        assert_eq!(n.definition().outputs.len(),8);
        assert_eq!(n.callable_spec(),Some((0,"field3d")));
        assert_eq!(n.legacy_output_count(),9);
        assert_eq!(output_slot(n.definition()),Some(9));
        for key in ["rpm_x","rpm_y","rpm_z"]{
            let p=n.definition().parameters.iter().find(|p|p.id==key).unwrap();
            assert_eq!((p.min,p.max),(-120.,120.));
        }
        wire(&mut g,prism,"color",out,"color");
        crate::maker_ui::candidate_admission(&g).unwrap();
        assert!(crate::maker_ui::safety_work(&g).unwrap().0>0);
        for (family,order,density,mode) in [(2,5,2,2),(0,7,2,0),(1,7,2,1),(2,7,3,3)]{
            let n=g.node_mut(prism).unwrap();
            for (key,v) in [("family",family),("order",order),("density",density),("mode",mode)]{
                n.parameters.insert(key.into(),json!(v));
            }
            for format in ExportFormat::ALL{
                let src=fragment_source_for_file_export(&g,"",format).unwrap();
                assert!(src.contains("maker_prism_render")&&src.contains("maker_prism_tube"));
                assert!(!src.contains("Screenshaver-Multipass-v1:"));
                if format==ExportFormat::Native{
                    let (_,errors)=crate::preprocess_shader::analyze_native_shader(&src);
                    assert!(errors.is_empty(),"{errors:?}");
                    crate::maker::candidate_complexity_gate(&src).unwrap();
                }
            }
        }
        let saved=crate::maker::project_graph_to_wire(&g);
        let restored=crate::maker::project_graph_from_wire(&saved).unwrap();
        assert_eq!(fragment_source(&g).unwrap(),fragment_source(&restored).unwrap());
        let mut field=Graph::blank();let out=field.nodes[0].id;
        let source=field.add(PRISM,[0.,0.]).unwrap();
        let probe=field.add("screenshaver.test.universal_test",[0.,0.]).unwrap();
        wire(&mut field,source,"callable_field",probe,"field3d");
        wire(&mut field,probe,"preview_color",out,"color");
        let callable=fragment_source(&field).unwrap();
        assert!(callable.contains("return maker_prism_cage(maker_position,"));
        let (mesh,_,_,_)=demo(PRISM,false);
        assert!(check(&mesh,1).contains("fragColor=maker_prism_atlas"));
        let (rotated,_,_,_)=demo(PRISM,true);
        assert!(check(&rotated,2).contains("338+(slot-626)*18+j"));
        for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            assert!(fragment_source_for_file_export(&mesh,"",format).is_err());
        }
    }
    #[test]
    fn batch18_registry_and_compatibility(){
        for id in [ENNEPER,PETAL,RULED,MOBIUS,WAVE,BOY,MORIN]{
            let (mut g,a,b,r)=demo(id,true);let r=r.unwrap();check(&g,2);
            let n=g.node(a).unwrap();
            let old_mesh_slot=match id{ENNEPER|PETAL|RULED|MOBIUS=>5,WAVE=>6,_=>n.legacy_output_count()};
            assert_eq!(output_slot(n.definition()).unwrap(),old_mesh_slot);
            if id==WAVE{assert_eq!(n.output_port(5).unwrap().id,"height_buffer");}
            let rot=g.node(r).unwrap();assert_eq!(rot.input_port(rot.legacy_input_count()).unwrap().id,"particles_in3d");
            assert_eq!(rot.output_port(rot.legacy_output_count()).unwrap().id,"particles_out3d");
            assert_eq!(input_slot(rot.definition()).unwrap(),rot.legacy_input_count()+1);
            assert_eq!(output_slot(rot.definition()).unwrap(),rot.legacy_output_count()+1);
            assert!(g.check_connection(a,0,b,0).is_err());
            assert!(g.check_connection(a,0,r,0).is_err());
            let rot_slot=input_slot(rot.definition()).unwrap();
            g.disconnect_input(r,rot_slot);assert!(g.validate_renderable().is_err());
            g.connect(a,0,r,0).unwrap();assert!(g.check_connection(a,slot(&g,a,PORT_ID,false),r,rot_slot).is_err());
        }
        let (mut g,a,b,_)=demo(PETAL,false);check(&g,1);
        let out=g.nodes[0].id;
        crate::maker_ui::candidate_admission(&g).unwrap();
        for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{assert!(fragment_source_for_file_export(&g,"",format).is_err());}
        for k in ["from_resource_type","to_resource_type"]{
            let mut saved=crate::maker::project_graph_to_wire(&g);
            saved["connections"].as_array_mut().unwrap().iter_mut().find(|w|w[k]==PORT_TYPE).unwrap()[k]=json!("render_buffer_2d");
            assert_eq!(crate::maker::project_graph_from_wire(&saved).unwrap().unresolved_connections.len(),1);
        }
        let source=g.add("screenshaver.coordinates.coordinate_rotation_3d",[0.,0.]).unwrap();
        assert!(g.check_connection(source,0,a,0).is_err()); // vec3 vs vec2
        // Two consumers share the same current-frame producer.
        let b2=g.add(RASTER,[600.,300.]).unwrap();
        let mix=g.add("screenshaver.compositing.masked_color_blend",[900.,100.]).unwrap();
        wire(&mut g,a,PORT_ID,b2,PORT_ID);g.disconnect_input(out,0);
        wire(&mut g,b,"color",mix,"color_a");wire(&mut g,b2,"color",mix,"color_b");wire(&mut g,mix,"color",out,"color");check(&g,1);
        // The existing native pass limit remains enforced for transforms.
        let (mut g,a,b,_)=demo(ENNEPER,false);let mut prev=a;
        for _ in 0..4{let r=g.add(ROTATE,[0.,0.]).unwrap();wire(&mut g,prev,PORT_ID,r,PORT_ID);prev=r;}
        g.disconnect_input(b,0);wire(&mut g,prev,PORT_ID,b,PORT_ID);
        assert!(resources::discovery_plan_info(&g,96,72).is_err());
        assert!(fragment_source(&g).is_err());
    }
    #[test]
    fn batch18_examples(){
        for (name,g) in [("34_Rotating_Enneper_Mesh",demo(ENNEPER,true).0),("35_Twisted_Mobius_Mesh",demo(MOBIUS,true).0),("36_Animated_Gerstner_Mesh",demo(WAVE,true).0)]{
            let s=check(&g,2);
            if let Some(path)=std::env::var_os("MAKER_RESOURCE_TEST_DIR"){
                let dir=std::path::Path::new(&path);
                std::fs::write(dir.join(format!("{name}.glsl")),s).unwrap();
                std::fs::write(dir.join(format!("{name}.smprj")),serde_json::to_string_pretty(&json!({"format":"screenshaver-maker-project","version":1,"graph":crate::maker::project_graph_to_wire(&g)})).unwrap()).unwrap();
            }
        }
    }
    #[test]
    #[ignore="requires offscreen OpenGL 3.3 context"]
    fn batch18_native_gl_indexed_mesh(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker mesh atlas",96,72).hidden().opengl().build().unwrap();
        let _ctx=win.gl_create_context().unwrap();gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        // Synthetic two overlapping triangles, farther record first, nearer
        // record with reversed winding; verify exact depth and miss handling.
        let vertex="#version 330 core\nvoid main(){vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));gl_Position=vec4(p*2.0-1.0,0.0,1.0);}";
        let fragment=format!("#version 330 core\nuniform vec2 u_resolution;uniform sampler2D atlas;out vec4 fragColor;\n{RASTER_GLSL}\n{}",r#"
void main(){
 MakerMeshHit h=maker_mesh_draw(atlas,vec2(0),1.,vec3(.4),vec3(1),vec3(.02),0.,0.,.2,0.,72.);
 MakerMeshHit m=maker_mesh_draw(atlas,vec2(.75,0),1.,vec3(.4),vec3(1),vec3(.02),0.,0.,.2,0.,72.);
 bool ok=h.mask==1.&&abs(h.surface_z-.6)<.00001&&h.normal.z>.99&&m.mask==0.&&m.surface_z==0.;
 fragColor=ok?vec4(1):vec4(0,0,0,1);
}"#);
        let prog=crate::compile_shader::build_program(vertex,&fragment).unwrap();
        let mut data=[[0f32;4];WIDTH as usize];
        for (i,xy) in [[-0.5f32,-0.5],[0.5,-0.5],[0.,0.5]].into_iter().enumerate(){
            data[i]=[xy[0],xy[1],-0.25,1.];data[i+3]=[xy[0],xy[1],0.6,1.];
            data[169+i]=[0.,0.,1.,1.];data[172+i]=[0.,0.,1.,1.];
        }
        data[338]=[0.,1.,2.,1.];data[339]=[3.,5.,4.,1.];data[626]=[-0.5,-0.5,0.5,0.5];
        for x in &mut data[627..642]{*x=[1e20,1e20,-1e20,-1e20];}
        unsafe{
            let(mut vao,mut tex)=(0,0);gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenTextures(1,&mut tex);gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,tex);
            gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA32F as i32,WIDTH as i32,1,0,gl::RGBA,gl::FLOAT,data.as_ptr().cast());
            for p in [gl::TEXTURE_MIN_FILTER,gl::TEXTURE_MAG_FILTER]{gl::TexParameteri(gl::TEXTURE_2D,p,gl::NEAREST as i32);}
            gl::Viewport(0,0,96,72);gl::UseProgram(prog);
            gl::Uniform1i(gl::GetUniformLocation(prog,c"atlas".as_ptr()),0);
            gl::Uniform2f(gl::GetUniformLocation(prog,c"u_resolution".as_ptr()),96.,72.);
            gl::DrawArrays(gl::TRIANGLES,0,3);
            let mut pixel=[0u8;4];gl::ReadPixels(48,36,1,1,gl::RGBA,gl::UNSIGNED_BYTE,pixel.as_mut_ptr().cast());assert_eq!(pixel,[255;4]);
            assert_eq!(gl::GetError(),gl::NO_ERROR);
            gl::DeleteTextures(1,&tex);gl::DeleteVertexArrays(1,&vao);gl::DeleteProgram(prog);
        }

        // Independently inspect the actual generated FP32 atlas passes.
        let (mut g,_,_,rotation)=demo(ENNEPER,true);
        let node=g.node_mut(rotation.unwrap()).unwrap();
        node.parameters.insert("angle_x".into(),json!(90.));
        node.parameters.insert("speed_y".into(),json!(0.));
        node.parameters.insert("speed_z".into(),json!(0.));
        let exported=fragment_source(&g).unwrap();
        let manifest:serde_json::Value=serde_json::from_str(exported.lines().find_map(|l|l.strip_prefix("// Screenshaver-Multipass-v1: ")).unwrap()).unwrap();
        let buffers=manifest["buffers"].as_array().unwrap();
        assert_eq!(buffers.len(),2);
        let programs=buffers.iter().map(|b|crate::compile_shader::build_program(vertex,b["source"].as_str().unwrap()).unwrap()).collect::<Vec<_>>();
        let mut samples=[[[0f32;4];WIDTH as usize];2];
        unsafe{
            let(mut vao,mut fbo)=(0,0);let mut tex=[0;2];
            gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenFramebuffers(1,&mut fbo);gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);
            gl::GenTextures(2,tex.as_mut_ptr());gl::ActiveTexture(gl::TEXTURE0);
            for i in 0..2{
                gl::BindTexture(gl::TEXTURE_2D,tex[i]);
                gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA32F as i32,WIDTH as i32,1,0,gl::RGBA,gl::FLOAT,std::ptr::null());
                for p in [gl::TEXTURE_MIN_FILTER,gl::TEXTURE_MAG_FILTER]{gl::TexParameteri(gl::TEXTURE_2D,p,gl::LINEAR as i32);}
                gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex[i],0);
                assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
                if i==1{gl::BindTexture(gl::TEXTURE_2D,tex[0]);}
                gl::Viewport(0,0,WIDTH as i32,1);gl::UseProgram(programs[i]);
                gl::Uniform3f(gl::GetUniformLocation(programs[i],c"iResolution".as_ptr()),WIDTH as f32,1.,1.);
                gl::Uniform1f(gl::GetUniformLocation(programs[i],c"iTime".as_ptr()),0.);
                gl::Uniform1i(gl::GetUniformLocation(programs[i],c"iChannel0".as_ptr()),0);
                gl::DrawArrays(gl::TRIANGLES,0,3);
                gl::ReadPixels(0,0,WIDTH as i32,1,gl::RGBA,gl::FLOAT,samples[i].as_mut_ptr().cast());
                assert_eq!(gl::GetError(),gl::NO_ERROR);
            }
            gl::BindFramebuffer(gl::FRAMEBUFFER,0);gl::DeleteFramebuffers(1,&fbo);gl::DeleteTextures(2,tex.as_ptr());gl::DeleteVertexArrays(1,&vao);
            for p in programs{gl::DeleteProgram(p);}
        }
        let [base,moved]=samples;
        let near=|a:f32,b:f32|(a-b).abs()<0.0002;
        assert!(near(base[0][0],-5./6.)&&near(base[0][1],-5./6.)&&near(base[0][2],0.));
        assert!(near(base[84][0],0.)&&near(base[84][1],0.)&&near(base[84][2],0.));
        for i in 0..338{
            assert_eq!(base[i][3],1.);
            assert!(near(moved[i][0],base[i][0])&&near(moved[i][1],-base[i][2])&&near(moved[i][2],base[i][1]),"record {i}");
        }
        assert_eq!(base[338],[0.,1.,14.,1.]);assert_eq!(base[339],[0.,14.,13.,1.]);
        assert_eq!(base[338..626],moved[338..626]);
        for atlas in [base,moved]{
            for group in 0..16{
                let b=atlas[626+group];let x=(group%4)*3;let y=(group/4)*3;
                for j in 0..16{
                    let p=atlas[(y+j/4)*13+x+j%4];
                    assert!(p[0]>=b[0]-0.0002&&p[1]>=b[1]-0.0002&&p[0]<=b[2]+0.0002&&p[1]<=b[3]+0.0002);
                }
            }
        }
        eprintln!("BATCH18_NATIVE_GL raw positions, normals, topology and bounds verified");
        for source in [ENNEPER,PETAL,RULED,MOBIUS,WAVE,BOY,MORIN,PRISM,JITTERBUG,KLEIN,CATENOID,COSTA]{
            let (g,_,_,_)=demo(source,true);let mut frames=Vec::new();
            crate::maker_preview::render_mp4_frames(&g,96,72,3,2,|_,p|{frames.push(p.to_vec());Ok(())}).unwrap_or_else(|e|panic!("{source}: {e}"));
            assert!(frames[0].chunks_exact(4).all(|p|p[3]==255));
            assert!(frames[0].chunks_exact(4).any(|p|p[0]>80||p[1]>80||p[2]>80),"{source}: no surface");
            assert!(frames[0].iter().zip(&frames[2]).any(|(a,b)|a.abs_diff(*b)>12),"{source}: static");
            eprintln!("BATCH18_NATIVE_GL {source}: visible animated mesh");
        }
    }
}
