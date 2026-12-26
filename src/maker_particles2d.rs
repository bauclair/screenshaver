//! Bounded, deterministic current-frame particle collections. No GPU image
//! captures, persistent simulation state or inferred particles from masks.
use super::resources::{self,Binding,Direction,PortDeclaration,ResourceContract};
use crate::maker_graph::{Connection,Graph,Node,NodeId};
use crate::maker_module::{Module,Trust};
use crate::manage_localization::runtime_text_or_factory_english as tr;
use std::collections::{HashMap,HashSet};

pub(crate) const PORT_TYPE:&str="particle_stream2d";
pub(super) const FLOATING:&str="screenshaver.fields.independent_floating_particle_field_2d";
pub(super) const STREAK:&str="screenshaver.patterns.perspective_streak_field_2d";
pub(super) const ENVELOPE:&str="screenshaver.animation.particle_lifetime_envelope";
pub(super) const VORTEX:&str="screenshaver.fields.periodic_vortex_vector_field_2d";
pub(super) const MODULES:[&str;4]=[FLOATING,STREAK,ENVELOPE,VORTEX];
const IN:PortDeclaration=PortDeclaration{id:"particles_in2d",contract:ResourceContract::ParticleStream2D,binding:Binding::ParticleInput};
const OUT:PortDeclaration=PortDeclaration{id:"particles_out2d",contract:ResourceContract::ParticleStream2D,binding:Binding::ParticleOutput};
const PORTS:[PortDeclaration;2]=[IN,OUT];
pub(super) fn declarations(m:&Module)->&'static [PortDeclaration]{
    if m.trust==Trust::Official&&MODULES.contains(&m.id.as_str()){&PORTS}else{&[]}
}
fn slot(m:&Module,d:Direction,name:&str)->Option<usize>{
    if declarations(m).is_empty(){return None}
    resources::port_id(m,d,name).filter(|p|p.declaration.contract==ResourceContract::ParticleStream2D).map(|p|p.slot)
}
pub(crate) fn output_slot(m:&Module)->Option<usize>{slot(m,Direction::Output,OUT.id)}
pub(crate) fn input_wire(graph:&Graph,id:NodeId)->Option<Connection>{
    let m=graph.node(id)?.resolved_definition()?;
    slot(m,Direction::Input,IN.id).and_then(|s|graph.input_connection(id,s))
}
pub(super) fn output_used(graph:&Graph,id:NodeId,reachable:&HashSet<NodeId>)->bool{
    graph.node(id).and_then(Node::resolved_definition).and_then(output_slot)
        .is_some_and(|p|graph.connections.iter().any(|c|c.from==id&&c.from_port==p&&reachable.contains(&c.to)))
}
pub(crate) fn active_in(graph:&Graph,reachable:&HashSet<NodeId>)->bool{
    graph.connections.iter().any(|c|reachable.contains(&c.from)&&reachable.contains(&c.to)
        &&graph.node(c.from).and_then(Node::resolved_definition).and_then(output_slot)==Some(c.from_port))
}
pub(crate) fn validate_connection(graph:&Graph,c:Connection)->Result<(),String>{
    let source=graph.node(c.from).and_then(Node::resolved_definition).and_then(|m|resources::port_at(m,Direction::Output,c.from_port));
    let target=graph.node(c.to).and_then(Node::resolved_definition).and_then(|m|resources::port_at(m,Direction::Input,c.to_port));
    if !source.is_some_and(|p|p.declaration==OUT)||!target.is_some_and(|p|p.declaration==IN){
        return Err(tr("maker.particle2.invalid"))
    }
    Ok(())
}
// The source clock/vanishing point are unused in renderer mode. The other
// two modules' ordinary outputs remain independent of their stream output.
pub(super) fn alternative_inputs(m:&Module,port:usize)->Option<[Option<usize>;4]>{
    if declarations(m).is_empty(){return None}
    let name=match m.id.as_str(){FLOATING=>"time",STREAK=>"vanishing_point",_=>return None};
    let legacy=m.inputs.iter().position(|p|p.id==name)?;
    let stream=slot(m,Direction::Input,IN.id)?;
    if port==legacy{Some([Some(stream),None,None,None])}
    else if port==stream{Some([Some(legacy),None,None,None])}
    else{None}
}
pub(crate) fn validate_use(graph:&Graph,reachable:&HashSet<NodeId>)->Result<(),String>{
    for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)&&matches!(n.module_id.as_str(),ENVELOPE|VORTEX)){
        if output_used(graph,n.id,reachable)&&input_wire(graph,n.id).is_none(){
            return Err(tr("maker.particle2.required"))
        }
    }
    Ok(())
}
// A vanishing point is an authored anchor, not a second query coordinate.
pub(super) fn fixed_anchor(m:&Module,name:&str)->bool{m.id==STREAK&&name=="vanishing_point"}

// Motion = position.xy, velocity.zw, in Maker planar units and units/second.
// Appearance = radius, opacity, brightness, normalized age. Lifetime -1
// means persistent (not periodically respawned), 0 means a frozen cycle.
pub(crate) const GLSL:&str=r#"
struct MakerParticle2D { vec4 motion; vec4 appearance; float lifetime; int id; };
struct MakerParticleStream2D { MakerParticle2D records[256]; int count; vec2 span; };
float maker_particle2_safe(float x){return isnan(x)||isinf(x)?0.0:clamp(x,-100000.0,100000.0);}
vec2 maker_particle2_finite(vec2 p){return vec2(maker_particle2_safe(p.x),maker_particle2_safe(p.y));}
MakerParticle2D maker_particle2_empty(){return MakerParticle2D(vec4(0.0),vec4(0.0),-1.0,-1);}
vec2 maker_particle2_wrap(vec2 p,vec2 span){
    return all(greaterThan(span,vec2(0.0)))?mod(p+0.5*span,span)-0.5*span:p;
}
// Match the existing native deterministic source formulas and IDs.
uint maker_particle2_ifp_hash(uint x){x ^= x >> 16u; x *= 0x7feb352du; x ^= x >> 15u; x *= 0x846ca68bu; return x ^ (x >> 16u);}
float maker_particle2_ifp_random(uint x){return float(maker_particle2_ifp_hash(x)>>8u)*(1.0/16777216.0);}
MakerParticleStream2D maker_particle2_floating(float t,float count,float ex,float ey,float rmin,float rmax,float speed,float variation,float sway,float frequency,float seed){
    MakerParticleStream2D s;s.count=int(clamp(floor(count+0.5),1.0,256.0));s.span=2.0*max(vec2(ex,ey),vec2(0.1));
    uint base=uint(clamp(floor(seed+0.5),0.0,1000.0))*2048u;
    float lo=max(min(rmin,rmax),0.001),hi=max(max(rmin,rmax),lo),omega=6.28318530718*frequency;
    t=maker_particle2_safe(t);
    for(int i=0;i<256;++i){
        if(i>=s.count){s.records[i]=maker_particle2_empty();continue;}
        uint k=uint(i)*8u+base;
        float v=speed*(1.0+clamp(variation,0.0,1.0)*(2.0*maker_particle2_ifp_random(k+2u)-1.0));
        float theta=omega*t+6.28318530718*maker_particle2_ifp_random(k+3u);
        vec2 p=(vec2(maker_particle2_ifp_random(k),maker_particle2_ifp_random(k+1u))-0.5)*s.span+vec2(sway*sin(theta),t*v);
        vec2 vel=vec2(sway*omega*cos(theta),v);
        float radius=mix(lo,hi,maker_particle2_ifp_random(k+4u));
        s.records[i]=MakerParticle2D(vec4(maker_particle2_wrap(p,s.span),vel),vec4(radius,1.0,1.0,0.0),-1.0,i);
    }
    return s;
}
float maker_particle2_streak_random(uint particle,uint seed){
    uint x=particle*747796405u+seed*2891336453u+1u;x ^= x >> 16u;x*=2246822519u;x ^= x >> 13u;
    return float(x&65535u)/65536.0;
}
MakerParticleStream2D maker_particle2_streak(vec2 anchor,float clock,float density,float speed,float width,float spread,float seed){
    MakerParticleStream2D s;s.count=int(clamp(density+0.5,1.0,64.0));s.span=vec2(0.0);
    uint stream=uint(clamp(seed,0.0,1024.0));float travel=mod(maker_particle2_safe(clock)*speed,4.0);
    anchor=maker_particle2_finite(anchor);
    for(int i=0;i<256;++i){
        if(i>=s.count){s.records[i]=maker_particle2_empty();continue;}
        uint id=uint(i)*4u;
        float angle=6.2831853*maker_particle2_streak_random(id,stream);
        float radius=spread*sqrt(mix(0.002,1.0,maker_particle2_streak_random(id+1u,stream)));
        vec2 lateral=radius*vec2(cos(angle),sin(angle));
        float phase=fract(maker_particle2_streak_random(id+2u,stream)-travel*0.25),depth=0.25+4.0*phase;
        vec2 p=anchor+lateral/depth,vel=lateral*speed/(depth*depth);
        float opacity=smoothstep(0.0,0.10,phase)*(1.0-smoothstep(0.85,1.0,phase));
        float brightness=mix(0.35,1.0,maker_particle2_streak_random(id+3u,stream));
        float age=speed<0.0?phase:1.0-phase,duration=abs(speed)>0.000001?4.0/abs(speed):0.0;
        s.records[i]=MakerParticle2D(vec4(p,vel),vec4(max(width,0.0005),opacity,brightness,age),duration,i);
    }
    return s;
}
struct MakerParticle2DiscResult {float core;float glow_intensity;float combined;};
MakerParticle2DiscResult maker_particle2_discs(vec2 p,MakerParticleStream2D s,float softness,float glow,float falloff){
    float core=0.0,halo=0.0;
    for(int i=0;i<256;++i){
        if(i>=s.count)break;
        MakerParticle2D a=s.records[i];if(a.appearance.y<=0.0)continue;
        vec2 d=maker_particle2_wrap(p-a.motion.xy,s.span);
        float r=max(a.appearance.x,0.0001),q=dot(d,d)/(r*r),w=a.appearance.y*a.appearance.z;
        if(q<1.0)core+=w*(1.0-smoothstep(1.0-clamp(softness,0.01,1.0),1.0,sqrt(q)));
        if(glow>0.0){
            float denom=abs(falloff-2.0)<0.0001?q:pow(max(q,0.0),0.5*clamp(falloff,0.5,8.0));
            halo+=w*glow/(1.0+denom);
        }
    }
    return MakerParticle2DiscResult(core,halo,core+halo);
}
struct MakerParticle2StreakResult {float streak_mask;float intensity;};
MakerParticle2StreakResult maker_particle2_streaks(vec2 p,MakerParticleStream2D s,float seconds,float width){
    float mask=0.0,intensity=0.0;
    for(int i=0;i<256;++i){
        if(i>=s.count)break;
        MakerParticle2D a=s.records[i];if(a.appearance.y<=0.0)continue;
        // Local tangent segment behind the particle, not a stored trail.
        vec2 segment=-a.motion.zw*max(seconds,0.0);
        float cap=20.0;
        if(all(greaterThan(s.span,vec2(0.0))))cap=0.45*min(s.span.x,s.span.y);
        segment*=min(1.0,cap/max(length(segment),1e-8));
        // A bounded segment may straddle either periodic seam. Evaluate
        // neighboring images around the nearest midpoint, taking the maximum
        // contribution for this record rather than counting it repeatedly.
        bool periodic=all(greaterThan(s.span,vec2(0.0)));
        vec2 base=maker_particle2_wrap(p-a.motion.xy-0.5*segment,s.span)+0.5*segment;
        float particleMask=0.0,particleInk=0.0;
        for(int image=0;image<9;++image){
            if(!periodic&&image>0)break;
            vec2 delta=base+(periodic?vec2(float(image%3)-1.0,float(image/3)-1.0)*s.span:vec2(0.0));
            float along=clamp(dot(delta,segment)/max(dot(segment,segment),1e-8),0.0,1.0);
            float d=length(delta-along*segment);
            float r=max(a.appearance.x,0.0001)*max(width,0.0005)/0.004*mix(1.15,0.5,along);
            float coverage=a.appearance.y*(1.0-smoothstep(0.25*r,r,d));
            particleMask=max(particleMask,coverage);
            particleInk=max(particleInk,coverage*a.appearance.z*mix(1.0,0.28,along));
        }
        mask=max(mask,particleMask);intensity+=particleInk;
    }
    return MakerParticle2StreakResult(mask,intensity);
}
"#;
// These two helpers are only emitted when the corresponding ordinary module
// helpers have been emitted. Keep the legacy implementations unchanged.
const ENVELOPE_GLSL:&str=r#"
MakerParticleStream2D maker_particle2_envelope(MakerParticleStream2D s,float fs,float fe,float mode,float ats,float ate,float curve){
    for(int i=0;i<256;++i){
        if(i>=s.count)break;
        if(s.records[i].lifetime<0.0)continue; // no invented lifetime for persistent particles
        float age=s.records[i].appearance.w;
        float fade=mode<0.5&&curve>0.5&&curve<1.5&&fs!=fe
            ?1.0-smoothstep(min(fs,fe),max(max(fs,fe),min(fs,fe)+0.00001),age)
            :(mode<0.5?1.0:maker_lifetime_stage(age,ats,ate,curve))*(1.0-maker_lifetime_stage(age,fs,fe,curve));
        s.records[i].appearance.y*=clamp(fade,0.0,1.0);
    }
    return s;
}
"#;
const VORTEX_GLSL:&str=r#"
MakerParticleStream2D maker_particle2_vortex(MakerParticleStream2D s,float offset,vec2 phase,float fx,float fy,float sx,float sy,float px,float py,float orientation,float rotation,float rpm,float strength,float displacement,float mode){
    if(abs(displacement)<1e-8||strength==0.0)return s;
    // A general displacement is not periodic over the producer's span.
    s.span=vec2(0.0);
    const float dt=0.002;
    for(int i=0;i<256;++i){
        if(i>=s.count)break;
        vec2 p=s.records[i].motion.xy,v=s.records[i].motion.zw;
        vec2 q=maker_pvf_eval(p,offset,phase,fx,fy,sx,sy,px,py,orientation,rotation,rpm,strength,displacement,mode).displaced;
        vec2 plus=maker_pvf_eval(p+dt*v,offset+dt,phase,fx,fy,sx,sy,px,py,orientation,rotation,rpm,strength,displacement,mode).displaced;
        vec2 minus=maker_pvf_eval(p-dt*v,offset-dt,phase,fx,fy,sx,sy,px,py,orientation,rotation,rpm,strength,displacement,mode).displaced;
        s.records[i].motion=vec4(maker_particle2_finite(q),maker_particle2_finite((plus-minus)/(2.0*dt)));
    }
    return s;
}
"#;
pub(crate) fn helpers(graph:&Graph,reachable:&HashSet<NodeId>)->String{
    let mut s=String::new();
    for (module,code) in [(ENVELOPE,ENVELOPE_GLSL),(VORTEX,VORTEX_GLSL)]{
        if graph.nodes.iter().any(|n|n.module_id==module&&reachable.contains(&n.id)&&output_used(graph,n.id,reachable)){
            s.push_str(code);
        }
    }
    s
}
type Vars=HashMap<String,String>;
pub(super) fn output_expression(m:&Module,vars:&Vars,path:Option<&str>)->Result<String,String>{
    let template=match (m.id.as_str(),path){
        (FLOATING|STREAK,Some(s))=>return Ok(s.to_owned()),
        (FLOATING,None)=>"maker_particle2_floating({time},{count},{extent_x},{extent_y},{radius_min},{radius_max},{speed},{variation},{sway},{frequency},{seed})",
        (STREAK,None)=>"maker_particle2_streak({vanishing_point},u_time,{density},{speed},{width},{spread},{seed})",
        (ENVELOPE,Some(_))=>"maker_particle2_envelope({particle_path},{fade_start},{fade_end},{envelope_mode},{attack_start},{attack_end},{envelope_curve})",
        (VORTEX,Some(_))=>"maker_particle2_vortex({particle_path},{time_offset},{phase_offset},{fx},{fy},{sx},{sy},{px},{py},{orientation},{rotation},{rotation_speed},{strength},{displacement},{mode})",
        (ENVELOPE|VORTEX,None)=>return Err(tr("maker.particle2.required")),
        _=>return Err(tr("maker.particle2.invalid"))
    };
    let mut vars=vars.clone();if let Some(s)=path{vars.insert("particle_path".into(),s.into());}
    super::substitute(template,&vars)
}
pub(super) fn bind_input(graph:&Graph,id:NodeId,setup:&mut String,mut resolve:impl FnMut(Connection)->Result<String,String>)->Result<Option<String>,String>{
    let Some(c)=input_wire(graph,id)else{return Ok(None)};
    let name=format!("maker_particle2_path_{id}");
    setup.push_str(&format!("  MakerParticleStream2D {name}={};\n",resolve(c)?));
    Ok(Some(name))
}
pub(super) fn bind_consumer(id:NodeId,m:&Module,vars:&Vars,setup:&mut String,path:Option<&str>)->Result<Option<String>,String>{
    let Some(path)=path else{return Ok(None)};
    let (result,template)=match m.id.as_str(){
        FLOATING=>("MakerParticle2DiscResult","maker_particle2_discs({position},{particle_path},{softness},{glow},{falloff})"),
        STREAK=>("MakerParticle2StreakResult","maker_particle2_streaks({position},{particle_path},{trail_length},{width})"),
        ENVELOPE|VORTEX=>return Ok(None),
        _=>return Err(tr("maker.particle2.invalid"))
    };
    let mut vars=vars.clone();vars.insert("particle_path".into(),path.into());
    let name=format!("maker_particle2_result_{id}");
    setup.push_str(&format!("  {result} {name}={};\n",super::substitute(template,&vars)?));
    Ok(Some(name))
}
// Follow the single incoming stream to its source for a conservative
// work estimate. Invalid/cyclic graphs use the maximum capacity.
pub(crate) fn capacity(graph:&Graph,mut id:NodeId)->u64{
    let mut seen=HashSet::new();
    while seen.insert(id){
        let Some(n)=graph.node(id)else{return 256};
        if let Some(c)=input_wire(graph,id){id=c.from;continue}
        let (key,max)=match n.module_id.as_str(){FLOATING=>("count",256),STREAK=>("density",64),_=>return 256};
        return n.parameters.get(key).and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(max as f64).round().clamp(1.0,max as f64) as u64
    }
    256
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::maker_compiler::{fragment_source,fragment_source_for_file_export,ExportFormat};
    use serde_json::json;
    fn init()->Graph{let _=crate::maker_library::initialize();Graph::blank()}
    fn add(g:&mut Graph,m:&str,x:f32,y:f32)->NodeId{g.add(m,[x,y]).unwrap()}
    fn set(g:&mut Graph,n:NodeId,p:&str,v:serde_json::Value){g.node_mut(n).unwrap().parameters.insert(p.into(),v);}
    fn wire(g:&mut Graph,a:NodeId,o:&str,b:NodeId,i:&str){
        let n=g.node(a).unwrap();let from=(0..n.output_count()).find(|&p|n.output_port(p).unwrap().id==o).unwrap();
        let n=g.node(b).unwrap();let to=(0..n.input_count()).find(|&p|n.input_port(p).unwrap().id==i).unwrap();
        g.connect(a,from,b,to).unwrap();
    }
    fn stream(g:&mut Graph,a:NodeId,b:NodeId){wire(g,a,OUT.id,b,IN.id);}
    fn color(g:&mut Graph,n:NodeId,out:&str,high:f64)->NodeId{
        let root=g.nodes[0].id;
        let c=add(g,"screenshaver.color.linear_rgb_gradient",940.,20.);
        set(g,c,"start_color",json!([0.012,0.017,0.035]));
        set(g,c,"end_color",json!([0.97,0.64,0.16]));
        set(g,c,"input_max",json!(high));
        wire(g,n,out,c,"value");wire(g,c,"color",root,"color");g.node_mut(root).unwrap().pos=[1240.,20.];c
    }
    fn streaks()->(Graph,NodeId,NodeId,NodeId){
        let mut g=init();let a=add(&mut g,FLOATING,0.,0.);let v=add(&mut g,VORTEX,320.,0.);
        let b=add(&mut g,STREAK,640.,0.);
        for (k,x) in [("count",30.0),("extent_x",0.65),("extent_y",0.46),("radius_min",0.006),("radius_max",0.018),("speed",0.36),("variation",0.85),("sway",0.09),("frequency",0.5)]{set(&mut g,a,k,json!(x));}
        for (k,x) in [("strength",0.72),("displacement",0.18),("fx",5.5),("fy",6.7),("sx",0.6),("sy",-0.3),("rotation",35.0)]{set(&mut g,v,k,json!(x));}
        set(&mut g,b,"trail_length",json!(0.24));set(&mut g,b,"width",json!(0.005));
        stream(&mut g,a,v);stream(&mut g,v,b);color(&mut g,b,"intensity",1.0);
        (g,a,v,b)
    }
    fn discs()->(Graph,NodeId,NodeId,NodeId){
        let mut g=init();let a=add(&mut g,STREAK,0.,0.);let e=add(&mut g,ENVELOPE,320.,0.);
        let b=add(&mut g,FLOATING,640.,0.);
        for (k,x) in [("density",46.0),("speed",0.66),("spread",0.6),("width",0.019),("seed",19.0)]{set(&mut g,a,k,json!(x));}
        set(&mut g,e,"envelope_mode",json!(1));set(&mut g,e,"attack_end",json!(0.18));set(&mut g,e,"fade_start",json!(0.72));set(&mut g,e,"fade_end",json!(0.97));
        set(&mut g,b,"glow",json!(0.8));set(&mut g,b,"falloff",json!(3.2));
        stream(&mut g,a,e);stream(&mut g,e,b);let c=color(&mut g,b,"combined",1.45);
        set(&mut g,c,"end_color",json!([0.34,0.87,1.0]));
        (g,a,e,b)
    }
    fn check(g:&Graph)->String{
        g.validate_renderable().unwrap();
        let s=fragment_source_for_file_export(g,"",ExportFormat::Native).unwrap();
        assert!(s.contains("struct MakerParticleStream2D"));
        let (_,rejections)=crate::preprocess_shader::analyze_native_shader(&s);
        assert!(rejections.is_empty(),"{rejections:?}");
        let saved=crate::maker::project_graph_to_wire(g);
        let r=crate::maker::project_graph_from_wire(&saved).unwrap();
        assert_eq!(r.connections,g.connections);
        assert_eq!(fragment_source(g).unwrap(),fragment_source(&r).unwrap());
        crate::maker_ui::safety_work(g).unwrap();
        s
    }
    fn example(g:&Graph,name:&str){
        let s=check(g);assert!(!resources::active(g));assert!(!s.contains("Screenshaver-Multipass-v1:"));
        if let Some(path)=std::env::var_os("MAKER_RESOURCE_TEST_DIR"){
            let dir=std::path::Path::new(&path);
            std::fs::write(dir.join(format!("{name}.glsl")),s).unwrap();
            std::fs::write(dir.join(format!("{name}.smprj")),serde_json::to_string_pretty(&json!({
                "format":"screenshaver-maker-project","version":1,"graph":crate::maker::project_graph_to_wire(g)})).unwrap()).unwrap();
        }
    }
    #[test]
    fn batch15_particle_registry_validation_and_roundtrip(){
        let (mut g,a,v,b)=streaks();let s=check(&g);
        for id in [a,v,b]{
            let n=g.node(id).unwrap();let i=slot(n.definition(),Direction::Input,IN.id).unwrap();let o=output_slot(n.definition()).unwrap();
            assert_eq!(i,n.legacy_input_count());assert_eq!(o,n.legacy_output_count());assert_eq!(n.output_port(o).unwrap().ty,PORT_TYPE);
        }
        let o=output_slot(g.node(a).unwrap().definition()).unwrap();let i=slot(g.node(b).unwrap().definition(),Direction::Input,IN.id).unwrap();
        assert!(g.check_connection(a,o,g.nodes[0].id,0).is_err());
        let uv=add(&mut g,"screenshaver.coordinates.uv",0.,-300.);
        assert!(g.check_connection(uv,0,b,i).is_err());
        // The vanishing point is an emitter control, unavailable while an
        // incoming stream supplies the head positions.
        assert!(g.check_connection(uv,0,b,1).is_err());
        let mut x=g.clone();x.disconnect_input(b,i);x.connect(uv,0,b,1).unwrap();
        assert!(x.check_connection(a,o,b,i).is_err());
        x.connections.push(Connection{from:a,from_port:o,to:b,to_port:i});
        assert!(x.validate().is_err());
        for _ in 0..2{
            let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&x)).unwrap();
            assert_eq!(restored.unresolved_connections.len(),1);x.connections.reverse();
        }
        let (mut d,_,_,r)=discs();let time=add(&mut d,"screenshaver.animation.looping_time_controller",0.,-300.);
        assert!(d.check_connection(time,0,r,1).is_err());
        // Wrong family and wrong dimension cannot be coerced.
        let c=add(&mut g,"screenshaver.geometry.bezier_curve_field_2d",0.,-600.);
        let co=super::super::curves::output_slot(g.node(c).unwrap().definition()).unwrap();
        assert!(g.check_connection(c,co,b,i).is_err());
        let ci=slot(g.node(a).unwrap().definition(),Direction::Input,IN.id).unwrap();
        let bo=output_slot(g.node(b).unwrap().definition()).unwrap();
        assert!(g.check_connection(b,bo,a,ci).is_err()); // cycle
        for key in ["from_resource_type","to_resource_type"]{
            let mut record=crate::maker::project_graph_to_wire(&g);
            let r=record["connections"].as_array_mut().unwrap().iter_mut().find(|r|r[key]==PORT_TYPE).unwrap();
            r[key]=json!(super::super::curves::PORT_TYPE);
            let restored=crate::maker::project_graph_from_wire(&record).unwrap();assert_eq!(restored.unresolved_connections.len(),1);
        }
        for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            assert!(fragment_source_for_file_export(&g,"",format).is_err());
        }
        let mut invalid=g.clone();let i=slot(invalid.node(v).unwrap().definition(),Direction::Input,IN.id).unwrap();
        invalid.disconnect_input(v,i);assert!(invalid.validate_renderable().is_err());
        let mut old=g.clone();let i=slot(old.node(b).unwrap().definition(),Direction::Input,IN.id).unwrap();
        old.disconnect_input(b,i);assert!(!fragment_source(&old).unwrap().contains("MakerParticleStream2D"));
        assert!(s.contains("maker_particle2_vortex("));
    }
    #[test]
    fn batch15_examples_callable_and_forwarding(){
        let (g,_,_,_)=streaks();example(&g,"26_Floating_Vortex_Streaks");
        let (g,_,_,b)=discs();example(&g,"27_Perspective_Particle_Bokeh");
        let s=check(&g);assert!(s.contains("maker_particle2_envelope(")&&s.contains("maker_particle2_discs("));
        let (mut g,a,e,b2)=discs();
        let root=g.nodes[0].id;g.disconnect_input(root,0);
        let normal=add(&mut g,"screenshaver.geometry.height_field_normal_2d",970.,330.);
        wire(&mut g,b2,"callable_field",normal,"field");
        wire(&mut g,normal,"normal",root,"color");
        let s=check(&g);
        for id in [a,e]{
            let p=output_slot(g.node(id).unwrap().definition()).unwrap();
            assert!(s.contains(&format!("MakerParticleStream2D maker_callable_{id}_{p}(vec3 maker_position)")));
        }
        // An optional streamed field can be combined with spatial captures.
        let (mut g,_,_,_)=streaks();let root=g.nodes[0].id;
        let c=g.input_connection(root,0).unwrap().from;
        let mask=add(&mut g,"screenshaver.compositing.masked_color_blend",1220.,300.);
        g.disconnect_input(root,0);g.connect(c,0,mask,0).unwrap();wire(&mut g,mask,"rgb_buffer",root,"rgb_buffer");
        assert!(check(&g).contains("Screenshaver-Multipass-v1:"));
        // Stream output of a renderer forwards the original records.
        let (mut g,_,_,b2)=discs();let render=add(&mut g,STREAK,940.,320.);
        stream(&mut g,b2,render);let root=g.nodes[0].id;g.disconnect_input(root,0);color(&mut g,render,"intensity",1.0);
        let s=check(&g);let p=output_slot(g.node(b2).unwrap().definition()).unwrap();
        assert!(s.contains(&format!("MakerParticleStream2D v{b2}_p{p}=maker_particle2_path_{b2};")));
        assert_eq!(capacity(&g,render),46);
        let _=b;
    }
    #[test]
    #[ignore="requires offscreen OpenGL 3.3 context"]
    fn batch15_native_gl_particle_streams(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker planar particle test",96,72).hidden().opengl().build().unwrap();
        let _ctx=win.gl_create_context().unwrap();gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let render_native=|src:&str,time:f32|{
            let vertex="#version 330 core\nvoid main(){vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));gl_Position=vec4(p*2.0-1.0,0.0,1.0);}";
            let program=crate::compile_shader::build_program(vertex,src).unwrap();
            let mut pixels=vec![0u8;96*72*4];
            unsafe{
                let mut vao=0;gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
                gl::BindFramebuffer(gl::FRAMEBUFFER,0);gl::Viewport(0,0,96,72);
                gl::Disable(gl::SCISSOR_TEST);gl::Disable(gl::DEPTH_TEST);gl::Disable(gl::BLEND);
                gl::UseProgram(program);
                gl::Uniform3f(gl::GetUniformLocation(program,c"iResolution".as_ptr()),96.0,72.0,1.0);
                gl::Uniform1f(gl::GetUniformLocation(program,c"iTime".as_ptr()),time);
                gl::DrawArrays(gl::TRIANGLES,0,3);gl::Finish();
                gl::ReadPixels(0,0,96,72,gl::RGBA,gl::UNSIGNED_BYTE,pixels.as_mut_ptr().cast());
                assert_eq!(gl::GetError(),gl::NO_ERROR);
                gl::DeleteVertexArrays(1,&vao);gl::DeleteProgram(program);
            }
            pixels
        };
        let render=|g:&Graph,frames:u32|{
            let mut result=Vec::new();
            crate::maker_preview::render_mp4_frames(g,96,72,frames,30,|_,p|{result.push(p.to_vec());Ok(())}).unwrap();
            assert!(result.iter().all(|p|p.len()==96*72*4&&p.chunks_exact(4).all(|p|p[3]==255)));
            result
        };
        let _=init();
        let lib=crate::maker_library::get();
        let authored=[FLOATING,ENVELOPE,VORTEX].map(|id|lib.module(id).unwrap().helpers.as_str()).join("\n");
        let probe=format!("#version 330 core\nuniform float u_time;\n{GLSL}\n{authored}\n{ENVELOPE_GLSL}\n{VORTEX_GLSL}\nout vec4 fragColor;\n{}",r#"
void main(){
    MakerParticleStream2D a=maker_particle2_floating(0.25,256.,2.,1.,.01,.025,.2,.5,.04,1.,2.);
    MakerParticleStream2D b=maker_particle2_floating(0.251,256.,2.,1.,.01,.025,.2,.5,.04,1.,2.);
    bool ok=a.count==256&&a.records[255].id==255&&all(equal(a.span,vec2(4.,2.)))&&a.records[0].lifetime<0.;
    vec2 velocity=maker_particle2_wrap(b.records[0].motion.xy-a.records[0].motion.xy,a.span)/.001;
    ok=ok&&length(velocity-a.records[0].motion.zw)<.003;
    vec2 p=vec2(.21,-.07);
    vec2 expected=maker_ifp_evaluate(p,.25,256.,2.,1.,.01,.025,.2,.5,.04,1.,.25,.5,2.,2.,2);
    MakerParticle2DiscResult result=maker_particle2_discs(p,a,.25,.5,2.);
    ok=ok&&length(expected-vec2(result.core,result.glow_intensity))<.0001;
    ok=ok&&abs(result.combined-maker_particle2_discs(p+a.span,a,.25,.5,2.).combined)<.0001;
    MakerParticleStream2D seam=a;seam.count=1;seam.span=vec2(1.0);
    seam.records[0]=MakerParticle2D(vec4(0.,0.,.8,.3),vec4(.3,1.,1.,0.),-1.,0);
    MakerParticle2StreakResult left=maker_particle2_streaks(vec2(.404-.00001,.12),seam,.24,.008);
    MakerParticle2StreakResult right=maker_particle2_streaks(vec2(.404+.00001,.12),seam,.24,.008);
    ok=ok&&abs(left.intensity-right.intensity)<.005;
    MakerParticleStream2D positive=maker_particle2_streak(vec2(0.),0.,4.,.5,.01,1.,5.);
    MakerParticleStream2D negative=maker_particle2_streak(vec2(0.),0.,4.,-.5,.01,1.,5.);
    ok=ok&&length(positive.records[0].motion.zw+negative.records[0].motion.zw)<.0001;
    ok=ok&&abs(positive.records[0].appearance.w+negative.records[0].appearance.w-1.)<.0001;
    MakerParticleStream2D immortal=maker_particle2_envelope(a,0.,.1,1.,0.,.1,1.);
    ok=ok&&all(equal(immortal.records[0].appearance,a.records[0].appearance));
    MakerParticleStream2D c=maker_particle2_streak(vec2(.1),.25,64.,.5,.01,1.,5.);
    ok=ok&&c.count==64&&c.records[63].id==63&&c.records[64].id==-1&&abs(c.records[0].lifetime-8.)<.0001;
    ok=ok&&c.records[0].appearance.w>=0.&&c.records[0].appearance.w<=1.;
    c.records[0].appearance.y=1.;c.records[0].appearance.w=.75;
    MakerParticleStream2D faded=maker_particle2_envelope(c,.5,1.,0.,0.,.1,1.);
    ok=ok&&abs(faded.records[0].appearance.y-.5)<.0001&&all(equal(faded.records[0].motion,c.records[0].motion));
    MakerParticleStream2D identity=maker_particle2_vortex(a,0.,vec2(0.),2.,3.,.1,.2,0.,0.,0.,0.,0.,1.,0.,0.);
    ok=ok&&all(equal(identity.records[0].motion,a.records[0].motion))&&all(equal(identity.span,a.span));
    MakerParticleStream2D warped=maker_particle2_vortex(c,0.,vec2(0.),2.,3.,.1,.2,0.,0.,0.,0.,0.,1.,.3,0.);
    vec2 target=maker_pvf_eval(c.records[0].motion.xy,0.,vec2(0.),2.,3.,.1,.2,0.,0.,0.,0.,0.,1.,.3,0.).displaced;
    ok=ok&&length(warped.records[0].motion.xy-target)<.0001&&all(equal(warped.span,vec2(0.)));
    ok=ok&&warped.records[0].id==c.records[0].id&&all(equal(warped.records[0].appearance,c.records[0].appearance));
    fragColor=ok?vec4(1.0):vec4(0.0,0.0,0.0,1.0);
}"#);
        assert!(render_native(&probe,0.0).chunks_exact(4).all(|p|p==[255,255,255,255]));
        let (g,_,v,_)=streaks();let s=check(&g);
        let f=render_native(&s,0.0);assert!(f.chunks_exact(4).filter(|p|p[0]>50).count()>10);
        assert_ne!(f,render_native(&s,0.7));
        let mut flat=g.clone();set(&mut flat,v,"displacement",json!(0.0));assert_ne!(f,render_native(&check(&flat),0.0));
        let (g,_,e,_)=discs();let s=check(&g);let f=render_native(&s,0.0);
        assert!(f.chunks_exact(4).any(|p|p[2]>50));assert_ne!(f,render_native(&s,1.0));
        let mut faded=g.clone();set(&mut faded,e,"fade_start",json!(0.0));set(&mut faded,e,"fade_end",json!(0.1));
        assert_ne!(f,render_native(&check(&faded),0.0));
        let frames=render(&g,3);assert_ne!(frames[0],frames[2]);
        let (mut sampled,_,_,b)=discs();let root=sampled.nodes[0].id;
        sampled.disconnect_input(root,0);
        let normal=add(&mut sampled,"screenshaver.geometry.height_field_normal_2d",970.,330.);
        wire(&mut sampled,b,"callable_field",normal,"field");wire(&mut sampled,normal,"normal",root,"color");
        let s=check(&sampled);assert_ne!(render_native(&s,0.0),render_native(&s,0.6));
        let (mut mixed,_,_,_)=streaks();let out=mixed.nodes[0].id;let c=mixed.input_connection(out,0).unwrap().from;
        let mask=add(&mut mixed,"screenshaver.compositing.masked_color_blend",1200.,300.);
        mixed.disconnect_input(out,0);mixed.connect(c,0,mask,0).unwrap();wire(&mut mixed,mask,"rgb_buffer",out,"rgb_buffer");
        assert!(render(&mixed,1)[0].chunks_exact(4).any(|p|p[0]>50));
        eprintln!("BATCH15_NATIVE_GL capacity, IDs, lifespan, original disc parity, periodicity, velocity, envelope, vortex, both renderers, animation and mixed MP4-frame rendering passed");
    }
}
