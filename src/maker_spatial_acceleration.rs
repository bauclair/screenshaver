//! Batch 6: conservative spatial rejection and exact reuse of audited field
//! evaluations. The original catalog, authored graph, and portable ports
//! are unchanged. Only official helpers with verified digests are optimized.
use crate::maker_graph::{Graph,Node,NodeId};
use crate::maker_module::{Module,Trust};
use sha2::{Digest,Sha256};
use std::borrow::Cow;

const VOXEL:&str="screenshaver.geometry.adaptive_sdf_voxelization_field_3d";
const RING:&str="screenshaver.volumetrics.vortex_smoke_ring_density_field_3d";
const NEB:&str="screenshaver.volumetrics.filamentary_nebula_density_field_3d";
const GAL:&str="screenshaver.volumetrics.spiral_galaxy_gas_dust_field_3d";
const CLOUD:&str="screenshaver.volumetrics.procedural_cloud_bank_density_field_3d";
const SMOKE:&str="screenshaver.volumetrics.buoyant_smoke_plume_density_field_3d";
const FLAME:&str="screenshaver.volumetrics.volumetric_flame_temperature_field_3d";
const SN:&str="screenshaver.volumetrics.supernova_remnant_pulsar_field_3d";
const PLANET:&str="screenshaver.volumetrics.planetary_ring_system_density_field_3d";
pub(crate) const CVI:&str="screenshaver.volumetrics.chromatic_emission_absorption_volume_integrator_3d";
const LVI:&str="screenshaver.volumetrics.volumetric_local_light_integrator_3d";
fn hash(id:&str)->Option<&'static str>{Some(match id{
    NEB=>"6a9a36c425ee9a362725111e86a6c3cac7217003140b277b093fe7d7d8f71b28",
    GAL=>"516d755ecb338729de94ebb9a107a37ce6406f68ad6988b43c631967e0f61bbe",
    CLOUD=>"52f69c9ca7c153f06a66a0172f6dbd251e19cdecf4f8dd643a4078e4a7642e2e",
    SMOKE=>"d18cbd41b757a48d236d782bffc48ecfde09accc71ce58f83d82805e0650f2b7",
    FLAME=>"49ba83ec62aaf04ca5aa1dd2b04f88f4ea876b7194e046c40281bf6860a77373",
    SN=>"86b7008219a3461ecb62f1b3fcd1d58184fd995aef6731034ed3877ef7263cca",
    PLANET=>"8df4d150988d1dbe8c49359c133f984a17171429757db04ba420b5040f0b25e7",
    VOXEL=>"6c5c99630f58302204916323599f92781f49e279d05ae3d475f553252c516620",
    RING=>"b59b23e5493a38121c8c4de4dab4cb34a33c55411652d8653353d46ac1f0f7fc",
    CVI=>"2ac358e4161785822296f776a6ae0619a3e0d5b826692e11b1346bcb168dd3c6",
    LVI=>"bfb38fb7cd7330981c1b4ec69f6492d72360e37b93e147febdb30055b6f789b0",
    _=>return None
})}
pub(super) fn audited(m:&Module)->bool{m.trust==Trust::Official&&hash(&m.id).is_some_and(|s|format!("{:x}",Sha256::digest(m.helpers.as_bytes()))==s)}
fn unique(s:&str,old:&str,new:&str)->Option<String>{(s.matches(old).count()==1).then(||s.replacen(old,new,1))}
fn section<'a>(s:&'a str,start:&str,end:&str)->Option<&'a str>{let t=&s[s.find(start)?..];Some(&t[..t.find(end)?])}

// Exact modular reduction for bounded integer lattice and integer seed.
// Fractional seeds, outside coordinates, and GL ES targets retain
// the eight original hash calls; nonlinear interpolation order is unchanged.
const LATTICE_FAST:&str=r#"
#if !defined(GL_ES)
    if(abs(seed)<=100000.0 && seed==floor(seed) && all(lessThanEqual(abs(i),vec3(100000.0)))){
        float base=mod(dot(mod(i,289.0),vec3(11.0,47.0,131.0))+mod(seed,289.0)*17.0,289.0);
        vec4 lo=mod(base+vec4(0.0,11.0,47.0,58.0),289.0);
        vec4 hi=mod(base+vec4(131.0,142.0,178.0,189.0),289.0);
        lo=fract(mod(lo*(lo*19.0+7.0),289.0)/289.0);
        hi=fract(mod(hi*(hi*19.0+7.0),289.0)/289.0);
        float a=mix(lo.x,lo.y,f.x),b=mix(lo.z,lo.w,f.x);
        float c=mix(hi.x,hi.y,f.x),d=mix(hi.z,hi.w,f.x);
        return mix(mix(a,b,f.y),mix(c,d,f.y),f.z);
    }
#endif
"#;
fn lattice(m:&Module)->Option<String>{
    let old="    vec3 i=floor(p),f=fract(p);f=f*f*(3.0-2.0*f);";
    unique(&m.helpers,old,&format!("{old}\n{LATTICE_FAST}"))
}
// Conservative annular support: the bend is bounded by q.wobble. Apply
// slack well above float rounding error, then keep the original exact
// toroidal distance and material evaluation for the retained queries.
fn ring(m:&Module)->Option<String>{
    let old="    float len=length(v.xy);";
    let new=r#"    float len=length(v.xy);
#if !defined(GL_ES)
    float radialReach=q.wobble+1.55*max(q.thickness,0.001);
    if(abs(len-q.radius)>radialReach+0.0001) return vec2(0.0);
#endif
"#;
    unique(&m.helpers,old,new)
}
// The dust contribution is exactly zero when its envelope or lane is zero.
// No density threshold or change to the original noise or sample lattice.
fn supernova(m:&Module)->Option<String>{
    let old=section(&m.helpers,"            vec3 dustQ=q*vec3(3.45,1.75,3.05)","            // Additional extinction")?;
    let new=r#"            float threshold=mix(.91,.14,c.darkCoverage);
            float gate=smoothstep(threshold-.12,threshold+.12,coarse)*smoothstep(0.,.15,c.darkCoverage);
            float cloud=clamp(.95*shell+.90*gasProfile,0.,1.);
            float carrier=clamp(.40*c.filament+.80*c.gas,0.,1.);
            float dust=0.;
            if(gate!=0. && mature!=0. && cloud!=0. && carrier!=0.){
                vec3 dustQ=q*vec3(3.45,1.75,3.05)+vec3(1.65,-1.2,1.45)*(coarse-.5);
                float field=maker_sn_noise(dustQ+seed.zxy+vec3(31.7,12.4,8.6));
                float width=c.darkWidth;
                float lane=1.-smoothstep(.20*width,width,abs(field-.50));
                if(lane!=0.){
                    float branches=maker_sn_noise(dustQ*vec3(1.43,1.18,1.30)+seed.yxz+vec3(9.3,41.2,17.8));
                    float fork=1.-smoothstep(.15*width,.80*width,abs(branches-.50));
                    float tendril=lane*(.34+.66*fork)*gate;
                    dust=support*c.remnant*mature*carrier*cloud*tendril*c.darkOpacity*1.85;
                }
            }
"#;
    unique(&m.helpers,old,new)
}
pub(super) fn portable_helper(m:&Module)->Option<Cow<'_,str>>{
    if !matches!(m.id.as_str(),NEB|GAL|SN|RING)||!audited(m){return None}
    let s=match m.id.as_str(){SN=>supernova(m)?,RING=>ring(m)?,_=>lattice(m)?};
    Some(Cow::Owned(s))
}
pub(super) fn shared_result(m:&Module)->Option<(&'static str,&'static str)>{
    if !matches!(m.id.as_str(),NEB|GAL|CLOUD|SMOKE|FLAME|PLANET)||!audited(m){return None}
    Some(match m.id.as_str(){
        NEB=>("maker_neb_eval","MakerNebula"),GAL=>("maker_galaxy_eval","MakerGalaxy"),
        CLOUD=>("maker_cloud_eval","MakerCloud"),SMOKE=>("maker_smoke_eval","MakerSmoke"),
        FLAME=>("maker_flame_eval","MakerFlame"),PLANET=>("maker_pring_eval","MakerPlanetRings"),_=>return None
    })
}

// Density and material from the same exact pure function, with identical
// generated arguments and sample position. Independent fields/positions
// and resource-backed density retain separate sampling.
pub(super) fn bundle(g:&Graph,node:&Node,defs:&[String],template:&str)->Option<String>{
    if !audited(node.definition()){return None}
    let c=g.input_connection(node.id,0)?;
    let src=g.node(c.from)?;
    let m=src.resolved_definition()?;
    if !matches!(m.id.as_str(),NEB|GAL|PLANET)||!audited(m){return None}
    let (function,ty)=match m.id.as_str(){
        NEB=>("maker_neb_eval","MakerNebula"),GAL=>("maker_galaxy_eval","MakerGalaxy"),
        PLANET=>("maker_pring_eval","MakerPlanetRings"),_=>return None
    };
    if m.outputs.get(c.from_port)?.id!="density"{return None}
    let mut expressions=Vec::new();let mut ports=Vec::new();
    for (slot,field,t) in [(0,"density","float"),(1,"emission","vec3"),(2,"absorption","vec3")]{
        let Some(edge)=g.input_connection(node.id,slot) else{continue};
        if edge.from!=src.id||m.outputs.get(edge.from_port).is_none_or(|p|p.id!=field){continue}
        let name=super::CallableGenerator::name(src.id,edge.from_port);
        let prefix=format!("{t} {name}(vec3 maker_position){{vec2 maker_uv=maker_position.xy;return ");
        let e=defs.iter().find_map(|d|d.strip_prefix(&prefix)?.strip_suffix(";}\n"))?;
        expressions.push((slot,t,e.to_owned()));ports.push((slot,field));
    }
    if ports.len()<2||ports[0].0!=0{return None}
    let call=super::reuse_audited_call(&mut expressions,function,"maker_shared_sample")?;
    if expressions.iter().zip(&ports).any(|(e,(_,field))|e.2!=format!("maker_shared_sample.{field}")){return None}
    let clip_nebula=m.id==NEB&&ports.iter().any(|(slot,_)|*slot==1)
        &&call.starts_with("maker_neb_eval(maker_position,vec3(0.0),")
        &&call.contains(&format!(",u_n{}_radius_x,u_n{}_radius_y,u_n{}_radius_z,",src.id,src.id,src.id))
        &&m.inputs.iter().enumerate().filter(|(_,p)|matches!(p.id.as_str(),"position"|"center"))
          .all(|(i,_)|g.input_connection(src.id,i).is_none());
    let mut helper=unique(template,"            float rho=maker_cvi_densityAt(p);",
        &format!("            {ty} maker_shared_sample=maker_cvi_bundle(p);\n            float rho=maker_shared_sample.density;"))?;
    for (slot,field) in ports.into_iter().skip(1){
        let (old,name)=if slot==1{("vec3 emField=maker_cvi_emissionAt(p);","emField")}else{("vec3 absField=maker_cvi_absorptionAt(p);","absField")};
        helper=unique(&helper,old,&format!("vec3 {name}=maker_shared_sample.{field};"))?;
    }
    if clip_nebula{
        // Outside the canonical ellipsoid BOTH density and emission are
        // zero. Absorption cannot contribute without density. Retain the
        // original midpoint index and ds, including stop-distance clipping.
        // Any ambiguous, near-parallel or outlying ray uses a wider interval.
        let prefix="        for(int k=0;k<64;++k){\n            if(k>=n||max(T.x,max(T.y,T.z))<0.0001)break;";
        let bounds=format!("vec3(u_n{}_radius_x,u_n{}_radius_y,u_n{}_radius_z)",src.id,src.id,src.id);
        let replacement=format!("{CLIP_BEGIN}\n{}\n{CLIP_END}",NEBULA_CLIP.replace("MAKER_NEBULA_RADII",&bounds));
        helper=unique(&helper,prefix,&replacement)?;
    }
    Some(format!("{ty} maker_cvi_bundle(vec3 maker_position){{vec2 maker_uv=maker_position.xy;return {call};}}\n{helper}"))
}
// Guarded by the exact helper hash, fixed source coordinates and same-source
// emission. Box is larger than the ellipsoid; pad the slab and retain one
// extra midpoint on each side. No density threshold or changed sample count.
const CLIP_BEGIN:&str="// Maker nebula interval begin";
const CLIP_END:&str="// Maker nebula interval end";
const NEBULA_CLIP:&str=r#"
        int first=0,last=n-1;
#if !defined(GL_ES) && __VERSION__ >= 130
        vec3 radii=max(MAKER_NEBULA_RADII,vec3(0.02));
        if(ds>0.000001&&all(lessThan(abs(origin),vec3(1000.0)))&&all(lessThanEqual(radii,vec3(100.0)))){
            vec3 box=1.12*radii+vec3(0.005);
            float enter=0.0,leave=endDistance;
            for(int axis=0;axis<3;++axis){
                if(abs(ray[axis])>0.00001){
                    float a=(-box[axis]-origin[axis])/ray[axis];
                    float b=( box[axis]-origin[axis])/ray[axis];
                    enter=max(enter,min(a,b));leave=min(leave,max(a,b));
                }
            }
            if(enter>leave+0.001){first=n;last=-1;}
            else{
                first=int(clamp(floor(enter/ds-0.5)-1.0,0.0,float(n)));
                last=int(clamp(ceil(leave/ds-0.5)+1.0,-1.0,float(n-1)));
            }
        }
#endif
        for(int sampleIndex=0;sampleIndex<64;++sampleIndex){
            int k=first+sampleIndex;
            if(k>last||k>=n||max(T.x,max(T.y,T.z))<0.0001)break;
"#;
// Adjacent fine cells can lie in a single coarser adaptive leaf. Reuse
// its pure classification and hash, NOT its ray intersection result.
// Keep a strict interior margin: a dyadic fine-cell center cannot be
// closer than half a fine cell to any actual leaf boundary.
pub(super) fn voxel_helper(m:&Module)->Option<String>{
    if m.id!=VOXEL||!audited(m){return None}
    let old="    for (int step=0;step<49;++step) {";
    let new=r#"    bool haveLeaf=false;
    maker_avox_Leaf previousLeaf=maker_avox_Leaf(vec3(0.0),0.0,-1,false,0.0);
    for (int step=0;step<49;++step) {"#;
    let helper=unique(&m.helpers,old,new)?;
    let old="        maker_avox_Leaf l=maker_avox_locate(samplePosition,cfg);";
    let new=r#"        maker_avox_Leaf l;
#if !defined(GL_ES)
        if(haveLeaf&&previousLeaf.halfSize>0.0&&all(lessThan(abs(samplePosition-previousLeaf.center),vec3(previousLeaf.halfSize-0.125*width)))){
            l=previousLeaf;
        }else
#endif
        {
            l=maker_avox_locate(samplePosition,cfg);
            previousLeaf=l;haveLeaf=true;
        }"#;
    unique(&helper,old,new)
}
pub(super) fn extinction_only(g:&Graph,id:NodeId,reachable:&std::collections::HashSet<NodeId>)->bool{
    let Some(n)=g.node(id)else{return false};
    if n.module_id!=LVI||!audited(n.definition()){return false}
    let mut used=false;
    for c in g.connections.iter().filter(|c|c.from==id&&reachable.contains(&c.to)){
        if !n.definition().outputs.get(c.from_port).is_some_and(|p|matches!(p.id.as_str(),"opacity"|"transmittance")){return false}
        used=true;
    }
    used
}
pub(super) fn light_dead_input(g:&Graph,c:&crate::maker_graph::Connection)->bool{
    matches!(c.to_port,1|4|5|6)&&g.node(c.to).is_some_and(|n|n.module_id==LVI&&audited(n.definition()))
}
pub(super) fn extinction_helper(m:&Module)->Option<String>{
    if !audited(m){return None}
    let old=section(&m.helpers,"        vec3 delta=lightPosition-p;","        T*=1.0-alpha;")?;
    unique(&m.helpers,old,"        // Maker output-aware extinction-only; no shadow or lighting query.\n")
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::maker_compiler::{fragment_source,fragment_source_for_file_export,ExportFormat};
    use crate::compile_shader::multipass as mp;
    use serde_json::json;
    fn set(g:&mut Graph,id:NodeId,key:&str,v:f64){
        assert!(g.node(id).unwrap().parameters.contains_key(key),"{key}");
        g.node_mut(id).unwrap().parameters.insert(key.to_string(),json!(v));
    }
    fn graph()->Graph{let _=crate::maker_library::initialize();Graph::blank()}
    fn output(g:&mut Graph,n:NodeId,port:usize){
        let root=g.nodes[0].id;
        if g.node(n).unwrap().output_port(port).unwrap().ty=="vec3"{g.connect(n,port,root,0).unwrap()}
        else{let p=g.add("screenshaver.color.linear_rgb_gradient",[0.,0.]).unwrap();g.connect(n,port,p,0).unwrap();g.connect(p,0,root,0).unwrap()}
    }
    fn direct(id:&str,port:usize)->(Graph,NodeId){let mut g=graph();let n=g.add(id,[0.,0.]).unwrap();output(&mut g,n,port);(g,n)}
    fn volume(id:&str,integrator:&str,port:usize,materials:bool)->(Graph,NodeId,NodeId){
        let mut g=graph();let n=g.add(id,[0.,0.]).unwrap();let v=g.add(integrator,[0.,0.]).unwrap();
        g.connect(n,0,v,0).unwrap();
        if materials{
            for (slot,name) in [(1,"emission"),(2,"absorption")]{
                if let Some(p)=g.node(n).unwrap().definition().outputs.iter().position(|p|p.id==name){g.connect(n,p,v,slot).unwrap()}
            }
        }
        output(&mut g,v,port);(g,n,v)
    }
    fn spheres()->(Graph,NodeId,NodeId){
        let mut g=graph();let n=g.add("screenshaver.geometry.animated_smooth_sphere_union_field_3d",[0.,0.]).unwrap();let march=g.add("screenshaver.fields.sdf_raymarch",[0.,0.]).unwrap();
        set(&mut g,n,"sphere_count",32.);g.connect(n,0,march,0).unwrap();output(&mut g,march,0);(g,n,march)
    }
    fn voxel(solid:bool,complex:bool)->Graph{
        let mut g=graph();let source=g.add(if complex{"screenshaver.geometry.animated_smooth_sphere_union_field_3d"}else{"screenshaver.geometry.sdf_sphere"},[0.,0.]).unwrap();
        if complex{set(&mut g,source,"sphere_count",16.);}
        let n=g.add(VOXEL,[0.,0.]).unwrap();g.connect(source,0,n,0).unwrap();output(&mut g,n,1);
        set(&mut g,n,"max_depth",4.);set(&mut g,n,"min_depth",0.);
        if !solid{set(&mut g,n,"mode",1.);set(&mut g,n,"rot_y",-71.);set(&mut g,n,"gap",0.45);set(&mut g,n,"rounding",0.3);}
        g
    }
    fn ordinary(g:&Graph)->String{
        let mut s=super::super::fragment_source_stage(g,"",Some(ExportFormat::Native),false,false,None,None).unwrap();
        for n in &g.nodes{
            let m=n.definition();if let Some(changed)=portable_helper(m){s=s.replace(changed.as_ref(),&m.helpers)}
            if m.id==CVI{
                if let Some(old)=section(&s,CLIP_BEGIN,CLIP_END){
                    let old=format!("{old}{CLIP_END}");
                    s=s.replace(&old,"        for(int k=0;k<64;++k){\n            if(k>=n||max(T.x,max(T.y,T.z))<0.0001)break;");
                }
                for ty in ["MakerNebula","MakerGalaxy","MakerPlanetRings","MakerSnSample"]{
                    s=s.replace(&format!("{ty} maker_shared_sample=maker_cvi_{}_bundle(p);",n.id),"");
                }
                for (field,fun) in [("density","densityAt"),("emission","emissionAt"),("absorption","absorptionAt")]{
                    s=s.replace(&format!("maker_shared_sample.{field}"),&format!("maker_cvi_{}_{fun}(p)",n.id));
                }
            }
            if m.id==VOXEL{
                let c=g.input_connection(n.id,0).unwrap();
                let specialize=|h:&str|h.replace("MAKER_VOXEL_SOURCE",&format!("maker_callable_{}_{}",c.from,c.from_port)).replace("maker_avox_",&format!("maker_avox_{}_",n.id));
                s=s.replace(&specialize(&voxel_helper(m).unwrap()),&specialize(&m.helpers));
            }
            if m.id==LVI{
                // Restore the original body; all required callable prototypes
                // are present when stage is built from the authored graph.
                let old=section(&m.helpers,"        vec3 delta=lightPosition-p;","        T*=1.0-alpha;").unwrap();
                s=s.replace("        // Maker output-aware extinction-only; no shadow or lighting query.\n",&old.replace("maker_lvi_",&format!("maker_lvi_{}_",n.id)));
            }
        }
        s
    }
    #[test]
    fn spatial_batch6_eligibility_and_exports(){
        for id in [NEB,GAL,SN,RING]{
            let (g,n)=direct(id,0);
            let m=g.node(n).unwrap().definition();
            assert!(portable_helper(m).is_some(),"{id}");
            for fmt in ExportFormat::ALL{
                let s=fragment_source_for_file_export(&g,"",fmt).unwrap();
                assert!(!s.contains(mp::GEOMETRY_CACHE_MARKER));
            }
        }
        for id in [NEB,GAL,PLANET]{
            let(g,n,v)=volume(id,CVI,0,true);
            let s=fragment_source(&g).unwrap();assert!(s.contains(&format!("maker_cvi_{v}_bundle(p)")),"{id}");
            if id==NEB{
                assert!(s.contains(CLIP_BEGIN));
                let mut shifted=g.clone();
                let color=shifted.add("screenshaver.color.linear_rgb_gradient",[0.,0.]).unwrap();
                shifted.connect(color,0,n,1).unwrap();
                let text=fragment_source(&shifted).unwrap();
                assert!(text.contains(&format!("maker_cvi_{v}_bundle(p)"))&&!text.contains(CLIP_BEGIN));
                let mut missing=g.clone();missing.disconnect_input(v,1);
                assert!(!fragment_source(&missing).unwrap().contains(CLIP_BEGIN));
            }
            let (_,errors)=crate::preprocess_shader::analyze_native_shader(&s);
            assert!(errors.is_empty(),"{id}: {errors:?}");
            let original=ordinary(&g);assert!(!original.contains(&format!("maker_cvi_{v}_bundle(p)")));
            let mut other=g.clone();let x=other.add(NEB,[0.,0.]).unwrap();
            other.connect(x,3,v,1).unwrap();if other.input_connection(v,2).is_some(){other.connect(x,4,v,2).unwrap()}
            assert!(!fragment_source(&other).unwrap().contains(&format!("maker_cvi_{v}_bundle(p)")));
            assert!(g.node(n).is_some());
        }
        let(sn,_,v_sn)=volume(SN,CVI,0,true);assert!(!fragment_source(&sn).unwrap().contains(&format!("maker_cvi_{v_sn}_bundle(p)")));
        let(mut g,_,v)=volume(NEB,LVI,2,false);
        let occ=g.add("screenshaver.geometry.sdf_sphere",[0.,0.]).unwrap();g.connect(occ,0,v,1).unwrap();
        let authored=crate::maker::project_graph_to_wire(&g);
        let render=super::super::output_aware_graph(&g);
        assert!(!render.output_reachable_ids().contains(&occ));
        assert!(g.output_reachable_ids().contains(&occ));
        assert_eq!(authored,crate::maker::project_graph_to_wire(&g));
        assert!(fragment_source(&g).unwrap().contains("output-aware extinction-only"));
        let (extinction_work,detail)=crate::maker_ui::safety_work(&g).unwrap();
        assert!(!detail.iter().any(|(id,_,_)|*id==occ));
        let root=g.nodes[0].id;g.connect(v,0,root,0).unwrap();
        assert!(!fragment_source(&g).unwrap().contains("output-aware extinction-only"));
        let (full,detail)=crate::maker_ui::safety_work(&g).unwrap();
        assert!(full>extinction_work&&detail.iter().any(|(id,_,_)|*id==occ));
        let vox=voxel(true,true);
        let code=fragment_source(&vox).unwrap();assert!(code.contains("haveLeaf&&previousLeaf.halfSize"));
        let (_,errors)=crate::preprocess_shader::analyze_native_shader(&code);assert!(errors.is_empty(),"{errors:?}");
        let (mut g,n,_)=spheres();
        let s=fragment_source(&g).unwrap();assert!(!s.contains(mp::GEOMETRY_CACHE_MARKER),"unproven sphere cache");
        let (_,errors)=crate::preprocess_shader::analyze_native_shader(&s);assert!(errors.is_empty(),"{errors:?}");
        for fmt in [ExportFormat::Shadertoy,ExportFormat::Isf,ExportFormat::Sandbox]{
            let s=fragment_source_for_file_export(&g,"",fmt).unwrap();assert!(!s.contains("maker_geom_ready"));
        }
        let time=g.add("screenshaver.animation.looping_time_controller",[0.,0.]).unwrap();
        g.connect(time,0,n,2).unwrap();assert!(!fragment_source(&g).unwrap().contains(mp::GEOMETRY_CACHE_MARKER));
    }
    #[test]
    fn spatial_batch6_same_context_multi_output_reuse(){
        for id in [NEB,GAL,CLOUD,SMOKE,FLAME,PLANET]{
            let mut g=graph();let root=g.nodes[0].id;let n=g.add(id,[0.,0.]).unwrap();
            let b=g.add("screenshaver.compositing.masked_color_blend",[0.,0.]).unwrap();
            for i in 0..2{
                let p=g.add("screenshaver.color.cosine_palette",[0.,0.]).unwrap();
                g.connect(n,i,p,0).unwrap();g.connect(p,0,b,i).unwrap();
            }
            g.connect(b,0,root,0).unwrap();
            let (helper,_)=shared_result(g.node(n).unwrap().definition()).unwrap();
            for fmt in ExportFormat::ALL{
                let code=fragment_source_for_file_export(&g,"",fmt).unwrap();
                assert_eq!(code.matches(&format!("maker_particle_shared_{n}={helper}(")).count(),1,"{id} {fmt:?}");
            }
        }
    }
    #[test]
    #[ignore="requires offscreen or desktop OpenGL"]
    fn spatial_batch6_mp4_frame_path(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker spatial MP4 test",64,48).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let (g,_,_)=volume(NEB,CVI,0,true);
        let (h,_,_)=volume(RING,LVI,2,false);
        for graph in [g,h,voxel(true,false)]{
            let capture=||{
                let mut frames=Vec::new();
                crate::maker_preview::render_mp4_frames(&graph,64,48,4,30,|index,p|{
                    assert_eq!(index as usize,frames.len());assert_eq!(p.len(),64*48*4);frames.push(p.to_vec());Ok(())
                }).unwrap();
                assert!(frames.iter().flatten().any(|v|*v!=0));
                frames
            };
            let a=capture();assert_eq!(a,capture(),"same-clock MP4 replay");
            assert!(a[0].chunks_exact(4).any(|p|p[..3].iter().any(|v|*v>0)));
        }
    }
    #[test]
    #[ignore="requires offscreen or desktop OpenGL"]
    fn spatial_batch6_render_equivalence(){
        use std::time::Instant;
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker spatial regression",192,108).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let vertex="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
        let mut cases=Vec::new();
        for id in [NEB,GAL,CLOUD,SMOKE,FLAME,RING]{
            let(g,_,_)=volume(id,CVI,0,matches!(id,NEB|GAL));cases.push((format!("{id} volume"),g));
            let(mut g,n,_)=volume(id,CVI,0,matches!(id,NEB|GAL));set(&mut g,n,"seed",41.25);
            if id==RING{for(k,v)in[("count",4.),("ax",73.),("ay",-42.),("az",23.),("thickness",0.035),("roll",-120.),("playback",-2.)]{set(&mut g,n,k,v)}}
            cases.push((format!("{id} fractional/rotated"),g));
        }
        for shape in [0.,2.,4.,5.]{
            let(mut g,n)=direct(SN,1);for (k,v) in [("phase",0.55),("nebula_shape",shape),("dark_coverage",0.85),("dark_opacity",8.)]{set(&mut g,n,k,v)}
            cases.push((format!("supernova shape {shape}"),g));
        }
        let(mut g,n,_)=volume(SN,CVI,0,true);set(&mut g,n,"phase",0.58);
        cases.push(("supernova independent materials".into(),g));
        let (g,_,_)=volume(PLANET,CVI,0,true);cases.push(("planet rings bundle".into(),g));
        let (mut g,n,v)=volume(NEB,CVI,0,true);
        for (k,x) in [("radius_x",0.18),("radius_y",0.3),("radius_z",0.4)]{set(&mut g,n,k,x)}
        set(&mut g,v,"samples",64.);cases.push(("nebula thin support".into(),g));
        let (mut g,n,_)=volume(NEB,CVI,0,true);
        let center=g.add("screenshaver.color.linear_rgb_gradient",[0.,0.]).unwrap();
        g.node_mut(center).unwrap().parameters.insert("start_color".into(),json!([0.25,0.12,0.35]));
        g.node_mut(center).unwrap().parameters.insert("end_color".into(),json!([0.25,0.12,0.35]));
        g.connect(center,0,n,1).unwrap();cases.push(("nebula shifted center no clipping".into(),g));
        let (mut g,_,v_inside)=volume(NEB,CVI,0,true);
        let origin=g.add("screenshaver.color.linear_rgb_gradient",[0.,0.]).unwrap(); 
        g.node_mut(origin).unwrap().parameters.insert("start_color".into(),json!([0.1,0.15,0.2]));
        g.node_mut(origin).unwrap().parameters.insert("end_color".into(),json!([0.1,0.15,0.2]));
        g.connect(origin,0,v_inside,3).unwrap();set(&mut g,v_inside,"samples",64.);
        cases.push(("nebula inside-support origin".into(),g));
        let (mut g,_,v)=volume(NEB,LVI,2,false);
        let occ=g.add("screenshaver.geometry.sdf_sphere",[0.,0.]).unwrap();g.connect(occ,0,v,1).unwrap();
        set(&mut g,v,"shadow_samples",6.);cases.push((format!("local extinction {v}"),g));
        let (g,_,_)=volume(RING,LVI,0,false);cases.push(("ring shaded shadows".into(),g));
        cases.push(("voxel solid simple".into(),voxel(true,false)));
        cases.push(("voxel solid smooth union".into(),voxel(true,true)));
        cases.push(("voxel rotated shell".into(),voxel(false,true)));
        for id in [NEB,RING,SN]{
            let(mut g,n)=direct(id,0);
            if id==SN{set(&mut g,n,"phase",0.58);}
            cases.push((format!("raw density {n} {id}"),g));
        }
        let (g,_,_)=spheres();cases.push(("sphere raymarch".into(),g));
        let (mut g,n,_)=spheres();for (k,v) in [("seed",99.),("animation_speed",-2.0),("motion_pattern",1.),("distribution_width",3.),("union_smoothing",0.016)]{set(&mut g,n,k,v)}
        cases.push(("sphere animated orbit".into(),g));
        unsafe{
            let(mut vao,mut fbo,mut tex)=(0,0,0);
            gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);
            gl::Disable(gl::BLEND);gl::Disable(gl::SCISSOR_TEST);gl::Disable(gl::DEPTH_TEST);gl::Disable(gl::DITHER);
            let setup=|w,h|{
                gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,tex);
                gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA32F as i32,w,h,0,gl::RGBA,gl::FLOAT,std::ptr::null());
                gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
                assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
                gl::Viewport(0,0,w,h);gl::BindTexture(gl::TEXTURE_2D,0);
            };
            let draw=|p:u32,rt:&mut Option<mp::Runtime>,w:i32,h:i32,t:f32|{
                gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);gl::Viewport(0,0,w,h);gl::Finish();let start=Instant::now();
                if let Some(rt)=rt{rt.draw(p,(w,h),t).unwrap();}
                else{gl::UseProgram(p);gl::Uniform3f(gl::GetUniformLocation(p,c"iResolution".as_ptr()),w as f32,h as f32,1.0);gl::Uniform1f(gl::GetUniformLocation(p,c"iTime".as_ptr()),t);gl::DrawArrays(gl::TRIANGLES,0,3);}
                gl::Finish();let ms=start.elapsed().as_secs_f64()*1000.0;
                let mut pixels=vec![0f32;(w*h*4)as usize];gl::ReadPixels(0,0,w,h,gl::RGBA,gl::FLOAT,pixels.as_mut_ptr().cast());
                assert_eq!(gl::GetError(),gl::NO_ERROR);(ms,pixels)
            };
            for (label,g) in cases{
                if let Ok(f)=std::env::var("SPATIAL_FILTER"){if !label.contains(&f){continue}}
                let mut old=ordinary(&g);let mut new=super::super::fragment_source_for_export(&g,"",ExportFormat::Native).unwrap();
                if label.starts_with("raw density"){
                    let n=g.nodes.iter().find(|n|matches!(n.module_id.as_str(),NEB|RING|SN)).unwrap();
                    let out=g.input_connection(g.nodes[0].id,0).unwrap();
                    let anchor=format!("  fragColor=vec4(clamp(v{}_p{},0.0,1.0),1.0);",out.from,out.from_port);
                    let probe=format!("  fragColor=vec4(v{}_p0,0.0,0.0,1.0);",n.id);
                    old=unique(&old,&anchor,&probe).unwrap();new=unique(&new,&anchor,&probe).unwrap();
                }
                let(a,mut ra)=mp::build(vertex,&old).unwrap_or_else(|e|panic!("{label} old: {e}"));
                let(b,mut rb)=mp::build(vertex,&new).unwrap_or_else(|e|panic!("{label} new: {e}"));
                let mut ma=Vec::new();let mut mb=Vec::new();let mut error=0.0f32;
                let sizes=if std::env::var("SPATIAL_LARGE").is_ok(){[(120,84),(240,168)]}else{[(40,28),(80,56)]};
                for (w,h) in sizes{
                    setup(w,h);
                    for(i,t)in [0.,0.37,2.125,-0.4,21.7,0.37].into_iter().enumerate(){
                        let(ta,pa)=draw(a,&mut ra,w,h,t);let(tb,pb)=draw(b,&mut rb,w,h,t);
                        assert!(pa.iter().chain(&pb).all(|x|x.is_finite()),"{label}");
                        let err=pa.iter().zip(&pb).map(|(x,y)|(x-y).abs()).fold(0.0f32,f32::max);
                        error=error.max(err);assert!(err<=0.00005,"{label} {w}x{h} {t}: {err}");
                        if i>0&&w==sizes[1].0{ma.push(ta);mb.push(tb);}
                    }
                }
                ma.sort_by(f64::total_cmp);mb.sort_by(f64::total_cmp);
                eprintln!("BATCH6 {label}: old={:.3}ms new={:.3}ms max_error={error}",ma[2],mb[2]);
                if let Some(rt)=rb.as_mut(){
                    rt.particle_cache_test_bad_allocation();setup(40,28);
                    let(_,pa)=draw(a,&mut ra,40,28,0.37);let(_,pb)=draw(b,&mut rb,40,28,0.37);
                    assert_eq!(pa,pb,"{label} fallback");assert!(!rb.as_ref().unwrap().particle_cache_enabled());
                }
                // Compile each supported portable wrapper on the same actual GL context.
                for fmt in [ExportFormat::Shadertoy,ExportFormat::Isf,ExportFormat::Sandbox]{
                    let s=fragment_source_for_file_export(&g,"",fmt).unwrap();
                    let s=match fmt{
                        ExportFormat::Shadertoy=>format!("#version 330 core\nuniform vec3 iResolution;uniform float iTime;out vec4 maker_test_frag;\n{s}\nvoid main(){{mainImage(maker_test_frag,gl_FragCoord.xy);}}"),
                        ExportFormat::Isf=>format!("#version 120\nuniform vec2 RENDERSIZE;uniform float TIME;\n{s}"),
                        _=>format!("#version 120\n{s}")
                    };
                    let v=if fmt==ExportFormat::Shadertoy{vertex}else{"#version 120\nattribute vec2 pos;void main(){gl_Position=vec4(pos,0,1);}"};
                    let(p,_)=mp::build(v,&s).unwrap_or_else(|e|panic!("{label} {fmt:?}: {e}"));gl::DeleteProgram(p);
                }
                gl::DeleteProgram(a);gl::DeleteProgram(b);
            }
            gl::DeleteTextures(1,&tex);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
        }
    }
}

// Prepare the position-independent polygon transforms once per ray. The
// exact outline distance and attenuation are still evaluated at every
// original midpoint; the connected-edge and modulated cases remain canonical.
pub(crate) const POLYGON:&str="screenshaver.geometry.dislocated_polygon_stack_field_3d";
const POLY_PREFIX:&str="maker_suite_dislocated_polygon_stack_field_3d_";
pub(crate) fn polygon_source(g:&Graph,node:&Node)->Option<NodeId>{
    if node.module_id!=CVI||!audited(node.definition())||super::volumes::input_wire(g,node.id).is_some()
        ||!super::resources::active(g){return None}
    let edge=g.input_connection(node.id,0)?;
    let n=g.node(edge.from)?;let m=n.resolved_definition()?;
    if m.id!=POLYGON||m.trust!=Trust::Official||
        format!("{:x}",Sha256::digest(m.helpers.split_once("\n// MAKER_B5B_RAW_ROTATION_START\n").map_or(m.helpers.as_str(),|(prefix,_)|prefix).as_bytes()))!="a63068c2bea645d1881415ed02103dcd5a645f1c0849515d924d379691521157"
        ||m.outputs.get(edge.from_port)?.id!="accumulated"
        ||g.connections.iter().any(|c|c.to==n.id)
        ||n.parameters.get("connect")?.as_f64()? > 0.5{return None}
    for (key,default) in [("anchor","vec3(0.0)"),("time","u_time"),("offset_modulation","vec3(0.0)")]{if !m.inputs.iter().any(|p|p.id==key&&p.default==default){return None}}
    // Fixed native constants allow explicit layer locals instead of a
    // dynamically indexed array (which can spill on fragment hardware).
    let layers=(n.parameters.get("layers")?.as_f64()? as f32+0.5).floor();
    if !(2.0..=8.0).contains(&layers){return None}
    if !m.parameters.iter().take_while(|p|p.id!="view_size").all(|p|n.parameters.get(&p.id).and_then(|v|v.as_f64()).is_some_and(|v|{
        let f=v as f32;f.is_finite()&&if p.ty=="choice"{f.fract()==0.0&&f>=0.0&&f<p.options.len() as f32}else{f>=p.min&&f<=p.max}
    })){return None}
    if ["object_angle_x","object_angle_y","object_angle_z","rpm_x","rpm_y","rpm_z"].iter().any(|key|n.parameters.get(*key).and_then(|v|v.as_f64())!=Some(0.)){return None}
    Some(n.id)
}
const POLY_PREPARED:&str=r#"
struct maker_cvi_polyLayer{vec3 center;vec3 cosine;vec3 sine;float rc;float rs;float weight;};
struct maker_cvi_polyState{vec3 center;vec3 angles;vec3 step_value;vec3 astep;float radius;float scale;float decay;float weight;float ph;float ps;float mode;float fade;float sector;};
vec2 maker_cvi_polyRotate(vec2 q,float c,float s){return vec2(c*q.x-s*q.y,s*q.x+c*q.y);}
maker_cvi_polyState maker_cvi_polyPrepare(vec3 anchor,float time,vec3 offset_modulation,
 float sides,float layers,float radius,float scale_ratio,float offset_x,float offset_y,float offset_z,float offset_decay,
 float mode,float phase_step,float offset_spin,float angle_x,float angle_y,float angle_z,float angle_step_x,float angle_step_y,float angle_step_z,
 float spin_x,float spin_y,float spin_z,float connect,float tube_radius,float proximity_width,float fade){
    maker_cvi_polyState b;
    b.center=anchor;b.step_value=clamp(vec3(offset_x,offset_y,offset_z)+offset_modulation,vec3(-2.),vec3(2.));
    b.radius=max(radius,.02);b.scale=clamp(scale_ratio,.25,1.);b.decay=clamp(offset_decay,0.,1.);b.weight=1.;
    b.angles=radians(mod(vec3(angle_x,angle_y,angle_z)+time*vec3(spin_x,spin_y,spin_z),360.));
    b.astep=radians(vec3(angle_step_x,angle_step_y,angle_step_z));
    b.ph=radians(mod(time*offset_spin,360.));b.ps=radians(phase_step);b.mode=mode;b.fade=clamp(fade,0.,1.);
    int sides_i=int(clamp(floor(sides+.5),3.,16.));b.sector=6.28318530718/float(sides_i);
    return b;
}
maker_cvi_polyLayer maker_cvi_polyNext(inout maker_cvi_polyState b,int k){
    vec3 inverseAngles=vec3(-b.angles.x,b.angles.y,-b.angles.z);
    maker_cvi_polyLayer l=maker_cvi_polyLayer(b.center,cos(inverseAngles),sin(inverseAngles),b.radius*cos(.5*b.sector),b.radius*sin(.5*b.sector),b.weight);
    b.center+=POLY_drift(b.step_value,b.mode,b.ph,b.ps,k);
    b.radius=max(b.radius*b.scale,1e-5);b.angles+=b.astep;b.step_value*=b.decay;b.weight*=b.fade;
    return l;
}
float maker_cvi_polyLayerDensity(vec3 position,maker_cvi_polyLayer l,float sector,float tube,float width){
    vec3 q=position-l.center;
    q.xy=maker_cvi_polyRotate(q.xy,l.cosine.z,l.sine.z);
    q.xz=maker_cvi_polyRotate(q.xz,l.cosine.y,l.sine.y);
    q.yz=maker_cvi_polyRotate(q.yz,l.cosine.x,l.sine.x);
    float rho=length(q.xy),t=rho>1e-10?atan(q.y,q.x):0.;
    float local=mod(t,sector)-.5*sector;
    float normal=rho*cos(local)-l.rc;
    float along=max(abs(rho*sin(local))-l.rs,0.);
    float d=length(vec3(normal,along,q.z))-tube;
    return l.weight*exp(-max(d,0.)/width);
}
"#;
pub(super) fn polygon_ray(g:&Graph,node:&Node,defs:&[String],template:&str)->Option<String>{
    let id=polygon_source(g,node)?;
    let edge=g.input_connection(node.id,0)?;
    let name=super::CallableGenerator::name(id,edge.from_port);
    let prefix=format!("float {name}(vec3 maker_position){{vec2 maker_uv=maker_position.xy;return {POLY_PREFIX}oriented(maker_position,");
    let args=defs.iter().find_map(|d|d.strip_prefix(&prefix)?.strip_suffix(").accumulated;}\n"))?;
    let args=args.rsplit_once(",vec3(")?.0.rsplit_once(",vec3(")?.0;
    if !args.starts_with("vec3(0.0),u_time,vec3(0.0),"){return None}
    let layers=(g.node(id)?.parameters.get("layers")?.as_f64()? as f32+0.5).floor() as usize;
    let old="        float ds=endDistance/float(n);";
    let mut init=format!("{old}\n        maker_cvi_polyState maker_prepared_poly=maker_cvi_polyPrepare({args});\n");
    let mut density=String::from("            float rho=0.0;\n            if(abs(u_time)<=1e6&&all(lessThanEqual(abs(p),vec3(1e4)))){\n");
    for k in 0..layers{
        init.push_str(&format!("        maker_cvi_polyLayer maker_layer_{k}=maker_cvi_polyNext(maker_prepared_poly,{k});\n"));
        density.push_str(&format!("                rho+=maker_cvi_polyLayerDensity(p,maker_layer_{k},maker_prepared_poly.sector,u_n{id}_tube_radius,max(u_n{id}_proximity_width,.001));\n"));
    }
    density.push_str("            }\n");
    let helper=unique(template,old,&init)?;
    let helper=unique(&helper,"            float rho=maker_cvi_densityAt(p);",&density)?;
    Some(format!("{}\n{}",POLY_PREPARED.replace("POLY_",POLY_PREFIX),helper))
}
