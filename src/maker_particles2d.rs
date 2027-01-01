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

// Batches 2A/2B: one frame-uniform floating or perspective-streak emitter,
// with the original analytic and inline-stream paths retained. These records
// are internal execution data, not a graph port, user texture or simulation.
const CACHE_MIN_COUNT:u32=128;
const CACHE_PARAMS:[&str;10]=["count","extent_x","extent_y","radius_min","radius_max","speed","variation","sway","frequency","seed"];
const STREAK_CACHE_MIN_ANALYTIC:u32=48;
const STREAK_CACHE_MIN_STREAM:u32=32;
const STREAK_CACHE_PARAMS:[&str;6]=["density","speed","trail_length","width","spread","seed"];
const STREAK_HELPER_SHA256:&str="e3041b0031688035bb5d1efd72354b55e77b0be48c05a4fc37ffc75482a64f8b";
const IFP_HELPER_SHA256:&str="e1bea7af209d8f06c75cdc75129a3dd0878a5661b456d5be07e734d3b689c7f9";

/// Prefer the accepted Batch 2A floating path. Only one independently
/// prepared emitter owns the internal texture. Existing multipass layouts,
/// wired Time/Vanishing Point, transformed/forwarded streams, unaudited
/// helpers and invalid values retain their original evaluation.
pub(super) fn cache_producer(graph:&Graph)->Option<&Node>{
    if !graph.nodes.iter().any(|n|matches!(n.module_id.as_str(),FLOATING|STREAK)){return None}
    if resources::active(graph){return None}
    cache_candidate(graph,FLOATING).or_else(||cache_candidate(graph,STREAK))
}

fn cache_candidate<'a>(graph:&'a Graph,kind:&str)->Option<&'a Node>{
    use sha2::{Sha256,Digest};
    if !graph.nodes.iter().any(|n|n.module_id==kind){return None}
    let reachable=graph.output_reachable_ids();
    let mut producer=None;
    let (params,hash,input,default,count_key)=if kind==FLOATING{
        (&CACHE_PARAMS[..],IFP_HELPER_SHA256,"time","u_time","count")
    }else{
        (&STREAK_CACHE_PARAMS[..],STREAK_HELPER_SHA256,"vanishing_point","vec2(0.0)","density")
    };
    let stream_active=active_in(graph,&reachable);
    let minimum=if kind==FLOATING{CACHE_MIN_COUNT}else if stream_active{STREAK_CACHE_MIN_STREAM}else{STREAK_CACHE_MIN_ANALYTIC};
    for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)){
        let m=n.resolved_definition()?;
        if m.trust!=Trust::Official || super::is_multipass_module(&m.id)
            || m.helpers.contains("iChannel") || m.glsl_outputs.iter().any(|s|s.contains("iChannel"))
            || m.inputs.iter().any(|p|p.default.contains("iChannel")){return None}
        if m.id!=kind||input_wire(graph,n.id).is_some(){continue}
        if producer.is_some(){return None}
        let anchor=m.inputs.iter().position(|p|p.id==input && p.default==default)?;
        if graph.input_connection(n.id,anchor).is_some(){return None}
        if format!("{:x}",Sha256::digest(m.helpers.as_bytes()))!=hash{return None}
        for key in params{
            let p=m.parameters.iter().find(|p|p.id==*key)?;
            let v=n.parameters.get(*key)?.as_f64()? as f32;
            if !v.is_finite()||v<p.min||v>p.max{return None}
        }
        let count=n.parameters.get(count_key)?.as_f64()? as f32;
        if (count+0.5).floor()<minimum as f32{return None}
        producer=Some(n);
    }
    let p=producer?;
    // Direct disc/streak readers only. Every stream edge in the reachable
    // graph must originate at this producer and end at a supported reader.
    // More complex chains keep the original array semantics.
    for c in graph.connections.iter().filter(|c|reachable.contains(&c.from)&&reachable.contains(&c.to)){
        if graph.node(c.from).and_then(Node::resolved_definition).and_then(output_slot)==Some(c.from_port)
            && (c.from!=p.id || !matches!(graph.node(c.to)?.module_id.as_str(),FLOATING|STREAK)){return None}
    }
    Some(p)
}

// Charge a bounded preparation pass once in the native admission estimate.
// Keep the ordinary per-pixel estimate as a conservative floor: runtime
// fallback must still be safe, even when the cache cannot be allocated.
pub(crate) fn cache_fixed_work(graph:&Graph)->u64{
    cache_producer(graph).map_or(0,|node|{
        // The tile preparation is bounded by 128 tiles * 64 particles.
        // Retain the ordinary per-pixel work estimate as the fallback floor.
        256*2*256 + (if node.module_id==STREAK&&cache_uses_analytic(graph,node){128*64*128}else{0}) + if stream_bin_reader(graph,node).is_some(){
            let key=if node.module_id==FLOATING{"count"}else{"density"};
            let n=(super::particle_bins::number(node,key).unwrap_or(256.0)+0.5).floor() as u64;
            super::particle_bins::fixed_work(n,1)
        }else{0}
    })
}
fn cache_uses_analytic(graph:&Graph,node:&Node)->bool{
    let reachable=graph.output_reachable_ids();
    let stream=node.resolved_definition().and_then(output_slot);
    graph.connections.iter().any(|c|c.from==node.id&&reachable.contains(&c.to)&&Some(c.from_port)!=stream)
}

// Prepass rows are deliberately distinct: historical analytic coordinates
// are unwrapped and use the original arithmetic order; the stream contract
// uses wrapped centers, clamped clocks, and signed velocities. Preserve both
// rather than silently substituting the slightly different stream math.
// Integer texelFetch, exact RGBA32F storage, no blending/dithering/quantization.
const CACHE_PASS:&str=r#"
uint maker_ifp_cache_hash(uint x){x ^= x >> 16u; x *= 0x7feb352du; x ^= x >> 15u; x *= 0x846ca68bu; return x ^ (x >> 16u);}
float maker_ifp_cache_rand(uint x){return float(maker_ifp_cache_hash(x)>>8u)*(1.0/16777216.0);}
void main(){
 int i=int(gl_FragCoord.x), row=int(gl_FragCoord.y);
 int n=int(clamp(floor(count+0.5),1.0,256.0));
 if(i>=n){fragColor=vec4(0.0);return;}
 vec2 halfExtent=max(vec2(extent_x,extent_y),vec2(0.1)),span=2.0*halfExtent;
 float lo=max(min(radius_min,radius_max),0.001),hi=max(max(radius_min,radius_max),lo);
 uint k=uint(i)*8u+uint(clamp(floor(seed+0.5),0.0,1000.0))*2048u;
 float v=speed*(1.0+clamp(variation,0.0,1.0)*(2.0*maker_ifp_cache_rand(k+2u)-1.0));
 float phase=6.28318530718*maker_ifp_cache_rand(k+3u);
 float r=mix(lo,hi,maker_ifp_cache_rand(k+4u));
 if(row==0){
  vec2 center=vec2(maker_ifp_cache_rand(k),maker_ifp_cache_rand(k+1u))*span-halfExtent;
  center.y+=iTime*v;
  center.x+=sway*sin(6.28318530718*frequency*iTime+phase);
  fragColor=vec4(center,r,1.0);
 }else{
  float t=isnan(iTime)||isinf(iTime)?0.0:clamp(iTime,-100000.0,100000.0);
  float omega=6.28318530718*frequency,theta=omega*t+phase;
  vec2 p=(vec2(maker_ifp_cache_rand(k),maker_ifp_cache_rand(k+1u))-0.5)*span+vec2(sway*sin(theta),t*v);
  vec2 vel=vec2(sway*omega*cos(theta),v);
  fragColor=vec4(mod(p+0.5*span,span)-0.5*span,vel);
 }
}
"#;
// Keep the accepted 256x2 RGBA32F layout and fallback runtime unchanged.
// Columns 0..63 hold the exact analytic head/segment and fade/brightness,
// 64..127 the distinct stream motion/appearance. Row 1, columns 128..255
// hold 16x8 conservative tile masks over [-2,2] x [-1,1]. Each RGBA32F
// component stores an exact unsigned 16-bit integer (no NaN bit packing).
// Analytic and stream clocks deliberately retain their different clamps.
const STREAK_CACHE_PASS:&str=r#"
float maker_streak_cache_random(uint particle,uint seed){
 uint x=particle*747796405u+seed*2891336453u+1u;
 x^=x>>16u;x*=2246822519u;x^=x>>13u;
 return float(x&65535u)/65536.0;
}
vec4 maker_streak_cache_geom(uint id,uint seed,float travel){
 float angle=6.2831853*maker_streak_cache_random(id,seed);
 float radius=spread*sqrt(mix(0.002,1.0,maker_streak_cache_random(id+1u,seed)));
 vec2 lateral=radius*vec2(cos(angle),sin(angle));
 float phase=fract(maker_streak_cache_random(id+2u,seed)-travel*0.25),depth=0.25+4.0*phase;
 float tail_depth=max(depth+(speed<0.0?-trail_length:trail_length),0.25);
 vec2 head=lateral/depth,segment=lateral/tail_depth-head;
 return vec4(head,segment);
}
void main(){
 int column=int(gl_FragCoord.x),row=int(gl_FragCoord.y);
 int sector=column/64,i=column%64;
 bool streamed=sector==1;
 int n=int(clamp(density+0.5,1.0,64.0));
 uint stream=uint(clamp(seed,0.0,1024.0));
 if(sector>=2){
  if(!prepare_analytic||row!=1){fragColor=vec4(0.0);return;}
  int tile=column-128;
  vec2 lo=vec2(-2.0,-1.0)+vec2(float(tile%16),float(tile/16))*0.25,hi=lo+0.25;
  uvec4 masks=uvec4(0u);
  float travel=mod(clamp(iTime,-1e6,1e6)*speed,4.0);
  // The projected trail is contained in the endpoint AABB expanded
  // by 1.15*width. The larger margin conservatively covers rounding
  // and tile boundaries even at extreme spread and width.
  float margin=1.2*width+0.0001;
  for(int j=0;j<64;++j){
   if(j>=n)break;
   vec4 geom=maker_streak_cache_geom(uint(j)*4u,stream,travel);
   vec2 head=geom.xy,tail=head+geom.zw;
   vec2 bmin=min(head,tail)-margin,bmax=max(head,tail)+margin;
   if(any(lessThan(bmax,lo))||any(greaterThan(bmin,hi)))continue;
   masks[j/16]|=1u<<uint(j%16);
  }
  fragColor=vec4(masks);return;
 }
 if(i>=n||(!streamed&&!prepare_analytic)){fragColor=vec4(0.0);return;}
 uint id=uint(i)*4u;
 float t=streamed?(isnan(iTime)||isinf(iTime)?0.0:clamp(iTime,-100000.0,100000.0)):clamp(iTime,-1e6,1e6);
 float travel=mod(t*speed,4.0);
 float angle=6.2831853*maker_streak_cache_random(id,stream);
 float radius=spread*sqrt(mix(0.002,1.0,maker_streak_cache_random(id+1u,stream)));
 vec2 lateral=radius*vec2(cos(angle),sin(angle));
 float phase=fract(maker_streak_cache_random(id+2u,stream)-travel*0.25),depth=0.25+4.0*phase;
 float fade=smoothstep(0.0,0.10,phase)*(1.0-smoothstep(0.85,1.0,phase));
 float brightness=mix(0.35,1.0,maker_streak_cache_random(id+3u,stream));
 if(streamed){
  vec2 p=vec2(0.0)+lateral/depth,vel=lateral*speed/(depth*depth);
  fragColor=row==0?vec4(p,vel):vec4(max(width,0.0005),fade,brightness,0.0);
 }else{
  fragColor=row==0?maker_streak_cache_geom(id,stream,travel):vec4(fade,brightness,0.0,0.0);
 }
}
"#;
const CACHE_UNIFORMS:&str=r#"
#ifdef MAKER_IFP_USE_CACHE
uniform sampler2D iChannel0;
uniform bool screenshaverParticleCacheReady;
bool maker_ifp_cache_ready(float t){
 return screenshaverParticleCacheReady && !isnan(t) && !isinf(t) && t==iTime && all(equal(textureSize(iChannel0,0),ivec2(256,2)));
}
#endif
"#;
const CACHE_ANALYTIC_WRAPPER:&str=r#"
#ifdef MAKER_IFP_USE_CACHE
#undef maker_ifp_evaluate
vec2 maker_ifp_evaluate(vec2 p,float t,float count,float ex,float ey,float rmin,float rmax,float speed,float variation,float sway,float frequency,float softness,float glow,float falloff,float seed,int mode){
 if(!maker_ifp_cache_ready(t))
  return maker_ifp_evaluate_analytic(p,t,count,ex,ey,rmin,rmax,speed,variation,sway,frequency,softness,glow,falloff,seed,mode);
 vec2 halfExtent=max(vec2(ex,ey),vec2(0.1)),span=2.0*halfExtent;
 int n=int(clamp(floor(count+0.5),1.0,256.0));vec2 total=vec2(0.0);
 for(int i=0;i<256;++i){if(i>=n)break;
  vec3 record=texelFetch(iChannel0,ivec2(i,0),0).xyz;
  vec2 delta=mod(p-record.xy+halfExtent,span)-halfExtent;
  float r=record.z,q=dot(delta,delta)/(r*r);
  if(mode!=1 && q<1.0){float inner=1.0-clamp(softness,0.01,1.0);total.x+=1.0-smoothstep(inner,1.0,sqrt(q));}
  if(mode!=0 && glow>0.0){float denom=abs(falloff-2.0)<0.0001?q:pow(max(q,0.0),0.5*clamp(falloff,0.5,8.0));total.y+=glow/(1.0+denom);}
 }
 return total;
}
#endif
"#;
const STREAK_ANALYTIC_WRAPPER:&str=r#"
#ifdef MAKER_IFP_USE_CACHE
#undef maker_perspective_streak_field
vec2 maker_perspective_streak_field(vec2 position,vec2 vanishing_point,float clock,
                                    float density,float speed,float trail_length,float width,float spread,float seed){
 if(!maker_ifp_cache_ready(clock)||any(notEqual(vanishing_point,vec2(0.0))))
  return maker_perspective_streak_field_analytic(position,vanishing_point,clock,density,speed,trail_length,width,spread,seed);
 vec2 p=position-vanishing_point;
 if(any(isnan(p))||any(isinf(p)))return vec2(0.0);
 // Out-of-grid callable/transformed coordinates retain the exact analytic
 // evaluator instead of imposing a new scene bound.
 if(any(lessThan(p,vec2(-2.0,-1.0)))||any(greaterThanEqual(p,vec2(2.0,1.0))))
  return maker_perspective_streak_field_analytic(position,vanishing_point,clock,density,speed,trail_length,width,spread,seed);
 ivec2 tile=clamp(ivec2(floor((p+vec2(2.0,1.0))*4.0)),ivec2(0),ivec2(15,7));
 uvec4 masks=uvec4(texelFetch(iChannel0,ivec2(128+tile.y*16+tile.x,1),0));
 int count=int(clamp(density+0.5,1.0,64.0));
 float mask=0.0,intensity=0.0;
 // Walk the set bits from low to high to preserve accumulation order.
 // The binary search works in GLSL 330 without findLSB (GLSL 400).
 for(int group=0;group<4;++group){
  uint word=masks[group];
  for(int bitIndex=0;bitIndex<16;++bitIndex){
   if(word==0u)break;
   uint x=word;int bit=0;
   if((x&255u)==0u){bit+=8;x>>=8u;}
   if((x&15u)==0u){bit+=4;x>>=4u;}
   if((x&3u)==0u){bit+=2;x>>=2u;}
   if((x&1u)==0u){bit+=1;}
   word&=word-1u;
   int i=group*16+bit;if(i>=count)break;
   vec4 geom=texelFetch(iChannel0,ivec2(i,0),0);
   vec2 appearance=texelFetch(iChannel0,ivec2(i,1),0).xy;
   vec2 head=geom.xy,segment=geom.zw;
   float along=clamp(dot(p-head,segment)/max(dot(segment,segment),1e-8),0.0,1.0);
   float distance_to_trail=length(p-head-along*segment);
   float half_width=width*mix(1.15,0.5,along);
   float coverage=appearance.x*(1.0-smoothstep(0.25*half_width,half_width,distance_to_trail));
   mask=max(mask,coverage);
   intensity+=coverage*appearance.y*mix(1.0,0.28,along);
  }
 }
 return vec2(mask,intensity);
}
#endif
"#;
const CACHE_STREAM_READER:&str=r#"
#ifdef MAKER_IFP_USE_CACHE
MakerParticle2DiscResult maker_ifp_cached_discs(vec2 p,float count,float ex,float ey,float softness,float glow,float falloff){
    int n=int(clamp(floor(count+0.5),1.0,256.0));
    vec2 span=2.0*max(vec2(ex,ey),vec2(0.1));
    float core=0.0,halo=0.0;
    for(int i=0;i<256;++i){
        if(i>=n)break;
        vec2 center=texelFetch(iChannel0,ivec2(i,1),0).xy;
        vec2 d=maker_particle2_wrap(p-center,span);
        float r=max(texelFetch(iChannel0,ivec2(i,0),0).z,0.0001),q=dot(d,d)/(r*r);
        if(q<1.0)core+=1.0-smoothstep(1.0-clamp(softness,0.01,1.0),1.0,sqrt(q));
        if(glow>0.0){
            float denom=abs(falloff-2.0)<0.0001?q:pow(max(q,0.0),0.5*clamp(falloff,0.5,8.0));
            halo+=glow/(1.0+denom);
        }
    }
    return MakerParticle2DiscResult(core,halo,core+halo);
}
#endif
"#;

// Stream receivers use the original local tangent math, not the perspective
// tail projection above. The source kind is a literal at each call, allowing
// the GLSL compiler to remove the periodic/nonperiodic choice where possible.
const STREAK_STREAM_READER:&str=r#"
#ifdef MAKER_IFP_USE_CACHE
MakerParticle2DiscResult maker_streak_cached_discs(vec2 p,float count,float softness,float glow,float falloff){
 int n=int(clamp(count+0.5,1.0,64.0));
 float core=0.0,halo=0.0;
 for(int i=0;i<64;++i){
  if(i>=n)break;
  vec3 a=texelFetch(iChannel0,ivec2(i+64,1),0).xyz;
  if(a.y<=0.0)continue;
  vec2 d=p-texelFetch(iChannel0,ivec2(i+64,0),0).xy;
  float r=max(a.x,0.0001),q=dot(d,d)/(r*r),w=a.y*a.z;
  if(q<1.0)core+=w*(1.0-smoothstep(1.0-clamp(softness,0.01,1.0),1.0,sqrt(q)));
  if(glow>0.0){
   float denom=abs(falloff-2.0)<0.0001?q:pow(max(q,0.0),0.5*clamp(falloff,0.5,8.0));
   halo+=w*glow/(1.0+denom);
  }
 }
 return MakerParticle2DiscResult(core,halo,core+halo);
}
MakerParticle2StreakResult maker_cached_stream_streaks(vec2 p,float count,float ex,float ey,bool floating,float seconds,float width){
 int n=floating?int(clamp(floor(count+0.5),1.0,256.0)):int(clamp(count+0.5,1.0,64.0));
 vec2 span=floating?2.0*max(vec2(ex,ey),vec2(0.1)):vec2(0.0);
 float mask=0.0,intensity=0.0;
 for(int i=0;i<256;++i){
  if(i>=n)break;
  vec4 motion=floating?texelFetch(iChannel0,ivec2(i,1),0):texelFetch(iChannel0,ivec2(i+64,0),0);
  vec3 a=floating?vec3(texelFetch(iChannel0,ivec2(i,0),0).z,1.0,1.0):texelFetch(iChannel0,ivec2(i+64,1),0).xyz;
  if(a.y<=0.0)continue;
  vec2 segment=-motion.zw*max(seconds,0.0);
  float cap=20.0;
  if(all(greaterThan(span,vec2(0.0))))cap=0.45*min(span.x,span.y);
  segment*=min(1.0,cap/max(length(segment),1e-8));
  bool periodic=all(greaterThan(span,vec2(0.0)));
  vec2 base=maker_particle2_wrap(p-motion.xy-0.5*segment,span)+0.5*segment;
  float particleMask=0.0,particleInk=0.0;
  for(int image=0;image<9;++image){
   if(!periodic&&image>0)break;
   vec2 delta=base+(periodic?vec2(float(image%3)-1.0,float(image/3)-1.0)*span:vec2(0.0));
   float along=clamp(dot(delta,segment)/max(dot(segment,segment),1e-8),0.0,1.0);
   float d=length(delta-along*segment);
   float r=max(a.x,0.0001)*max(width,0.0005)/0.004*mix(1.15,0.5,along);
   float coverage=a.y*(1.0-smoothstep(0.25*r,r,d));
   particleMask=max(particleMask,coverage);
   particleInk=max(particleInk,coverage*a.z*mix(1.0,0.28,along));
  }
  mask=max(mask,particleMask);intensity+=particleInk;
 }
 return MakerParticle2StreakResult(mask,intensity);
}
#endif
"#;

/// Only rewrite fully audited flat emitter/disc or streak bindings. A different
/// compiler layout, callable closure or forwarding path is not optimized.
fn cache_stream_source(graph:&Graph,node:&Node,image:&str)->Option<String>{
    let reachable=graph.output_reachable_ids();
    let a=node.id;
    let port=output_slot(node.resolved_definition()?)?;
    let name=format!("v{a}_p{port}");
    let consumers:Vec<_>=graph.connections.iter().filter(|c|c.from==a&&c.from_port==port&&reachable.contains(&c.to)).map(|c|c.to).collect();
    if consumers.is_empty()||image.matches(&name).count()!=1+consumers.len(){return None}
    let floating=node.module_id==FLOATING;
    let emitter=if floating{"maker_particle2_floating"}else{"maker_particle2_streak"};
    let stem=format!("  MakerParticleStream2D {name}={emitter}(");
    let emit=image.lines().find(|l|l.starts_with(&stem))?;
    if image.matches(emit).count()!=1{return None}
    let mut src=image.replacen(emit,&format!("#ifndef MAKER_IFP_USE_CACHE\n{emit}\n#endif"),1);
    let mut floating_disc=false;
    let mut streak_reader=false;
    let values=|keys:&[&str]|keys.iter().map(|k|super::export_float(node.parameters.get(*k)).ok())
        .collect::<Option<Vec<_>>>().map(|v|v.join(","));
    for b in consumers{
        let path=format!("maker_particle2_path_{b}");
        let bind=format!("  MakerParticleStream2D {path}={name};");
        if image.matches(&bind).count()!=1||image.matches(&path).count()!=2{return None}
        let kind=graph.node(b)?.module_id.as_str();
        let (ty,old_fn,new_fn,args)=match(kind,floating){
            (FLOATING,true)=>{
                floating_disc=true;
                ("MakerParticle2DiscResult","maker_particle2_discs","maker_ifp_cached_discs",values(&["count","extent_x","extent_y"])?)
            },
            (FLOATING,false)=>{
                streak_reader=true;
                ("MakerParticle2DiscResult","maker_particle2_discs","maker_streak_cached_discs",values(&["density"])?)
            },
            (STREAK,true)=>{
                streak_reader=true;
                ("MakerParticle2StreakResult","maker_particle2_streaks","maker_cached_stream_streaks",format!("{},true",values(&["count","extent_x","extent_y"])?))
            },
            (STREAK,false)=>{
                streak_reader=true;
                ("MakerParticle2StreakResult","maker_particle2_streaks","maker_cached_stream_streaks",format!("{},0.0,0.0,false",values(&["density"])?))
            },
            _=>return None,
        };
        let stem=format!("  {ty} maker_particle2_result_{b}={old_fn}(");
        let old=image.lines().find(|l|l.starts_with(&stem))?;
        if image.matches(old).count()!=1||old.matches(&format!(",{path},")).count()!=1{return None}
        let new=old.replacen(&format!("{old_fn}("),&format!("{new_fn}("),1)
            .replacen(&format!(",{path},"),&format!(",{args},"),1);
        src=src.replacen(&bind,&format!("#ifndef MAKER_IFP_USE_CACHE\n{bind}\n#endif"),1);
        src=src.replacen(old,&format!("#ifdef MAKER_IFP_USE_CACHE\n{new}\n#else\n{old}\n#endif"),1);
    }
    if src.matches(GLSL).count()!=1{return None}
    let disc=if floating_disc{CACHE_STREAM_READER}else{""};
    let streak=if streak_reader{STREAK_STREAM_READER}else{""};
    Some(src.replacen(GLSL,&format!("{GLSL}{disc}{streak}"),1))
}

/// Turn an already validated snapshot-native Image source into an optional
/// two-row native pass. All changes are in emitted GLSL; the official module
/// catalog remains identical. If an audited anchor or budget fails, do not
/// optimize. The identical ordinary image is still the fallback.
// Index only direct finite-support streak readers with a bounded profile.
// The exact cached loop is retained for other widths, graphs and coordinates.
fn stream_bin_reader<'a>(graph:&'a Graph,node:&Node)->Option<&'a Node>{
    use super::particle_bins as bins;
    let reachable=graph.output_reachable_ids();
    let port=output_slot(node.resolved_definition()?)?;
    let reader=graph.connections.iter().filter(|c|c.from==node.id&&c.from_port==port&&reachable.contains(&c.to))
        .filter_map(|c|graph.node(c.to)).filter(|n|n.module_id==STREAK)
        .min_by_key(|n|n.id)?;
    let width=bins::number(reader,"width")?;
    bins::number(reader,"trail_length")?;
    let radius=if node.module_id==FLOATING{
        let r=bins::number(node,"radius_min")?.max(bins::number(node,"radius_max")?).max(0.001);
        let sx=2.0*bins::number(node,"extent_x")?.max(0.1);
        let sy=2.0*bins::number(node,"extent_y")?.max(0.1);
        // A tile covering the whole repeating domain cannot cull any ID.
        if sx<=0.25&&sy<=0.25{return None}
        let span=sx.min(sy);
        if r*width.max(0.0005)/0.004*1.15>=0.5*span{return None}
        r
    }else{bins::number(node,"width")?.max(0.0005)};
    if radius*width.max(0.0005)/0.004*1.15>=0.25{return None}
    Some(reader)
}
const STREAM_BIN_PASS:&str=r#"
void main(){
 int first,lane;vec2 tile;maker_bins_address(first,lane,tile);
 uvec4 mask=uvec4(0u);
 if(lane!=0){fragColor=vec4(0.0);return;}
 for(int k=0;k<64;++k){
  int i=first+k;if(i>=n)break;
  vec4 motion=floating?texelFetch(iChannel0,ivec2(i,1),0):texelFetch(iChannel0,ivec2(i+64,0),0);
  vec3 a=floating?vec3(texelFetch(iChannel0,ivec2(i,0),0).z,1.,1.):texelFetch(iChannel0,ivec2(i+64,1),0).xyz;
  if(a.y<=0.)continue;
  vec2 segment=-motion.zw*max(seconds,0.);
  float cap=floating?0.45*min(span.x,span.y):20.;
  segment*=min(1.,cap/max(length(segment),1e-8));
  // A capsule is contained by its segment AABB expanded by maximum
  // tapered radius. For periodic particles the closest image of its
  // midpoint in each axis bounds every one of the nine original images.
  vec2 d=tile-motion.xy-0.5*segment;
  if(floating)d=mod(d+0.5*span,span)-0.5*span;
  float r=max(a.x,0.0001)*max(width,0.0005)/0.004*1.15;
  if(!maker_bins_overlap(d,0.5*abs(segment)+r))continue;
  mask[k/16]|=1u<<uint(k%16);
 }
 fragColor=vec4(mask);
}
"#;
fn add_stream_bins(graph:&Graph,node:&Node,image:&str,manifest:&mut serde_json::Value)->Option<String>{
    use super::particle_bins as bins;
    let reader=stream_bin_reader(graph,node)?;
    let floating=node.module_id==FLOATING;
    let count=bins::literal(node,if floating{"count"}else{"density"})?;
    let(ex,ey)=if floating{(bins::literal(node,"extent_x")?,bins::literal(node,"extent_y")?)}else{("0.0".into(),"0.0".into())};
    let seconds=bins::literal(reader,"trail_length")?;
    let width=bins::literal(reader,"width")?;
    let prep=format!("{}\nconst bool floating={floating};\nconst int n=int(clamp(floor({count}+0.5),1.0,{}.0));\nconst vec2 span=2.0*max(vec2({ex},{ey}),vec2(0.1));\nconst float seconds={seconds},width={width};\n{}",bins::PREP_HEADER,if floating{256}else{64},STREAM_BIN_PASS);
    let start=STREAK_STREAM_READER.find("MakerParticle2StreakResult maker_cached_stream_streaks(")?;
    let suffix=&STREAK_STREAM_READER[start..];
    let guard=format!("floating=={floating}&&count=={count}&&ex=={ex}&&ey=={ey}&&seconds=={seconds}&&width=={width}");
    let changed=bins::indexed_loop(suffix,"for(int i=0;i<256;++i){","p",0,if floating{4}else{1},&guard)?;
    if image.matches(suffix).count()!=1{return None}
    bins::augment(image.replacen(suffix,&changed,1),"uniform float iTime;\n",prep,manifest)
}

pub(super) fn cache_source(graph:&Graph,node:&Node,ordinary:&str)->Option<String>{
    cache_source_impl(graph,node,ordinary,true)
}
fn cache_source_impl(graph:&Graph,node:&Node,ordinary:&str,enable_bins:bool)->Option<String>{
    use crate::compile_shader::multipass as mp;
    let m=node.resolved_definition()?;
    if ordinary.contains(mp::MARKER)||ordinary.lines().any(|l|{
        let l=l.trim();l.starts_with("uniform ") && l!="uniform float iTime;" && l!="uniform vec3 iResolution;"
    }){return None}
    let mut pass="#version 330 core\nuniform float iTime;\nout vec4 fragColor;\n".to_owned();
    let floating=node.module_id==FLOATING;
    let (params,body,helper,wrapper)=if floating{
        (&CACHE_PARAMS[..],CACHE_PASS,"maker_ifp_evaluate",CACHE_ANALYTIC_WRAPPER)
    }else{
        (&STREAK_CACHE_PARAMS[..],STREAK_CACHE_PASS,"maker_perspective_streak_field",STREAK_ANALYTIC_WRAPPER)
    };
    for name in params{
        let v=super::export_float(node.parameters.get(*name)).ok()?;
        pass.push_str(&format!("const float {name} = {v};\n"));
    }
    if !floating{
        pass.push_str(&format!("const bool prepare_analytic = {};\n",cache_uses_analytic(graph,node)));
    }
    pass.push_str(body);
    if ordinary.matches(&m.helpers).count()!=1{return None}
    // The guard compiles the *unmodified* original functions if the enhanced
    // image fails to link or the host needs a strictly analytic shader.
    let wrapped=if floating||cache_uses_analytic(graph,node){
        format!("#ifdef MAKER_IFP_USE_CACHE\n#define {helper} {helper}_analytic\n#endif\n{}{wrapper}",m.helpers)
    }else{m.helpers.clone()};
    let mut image=ordinary.replacen(&m.helpers,&wrapped,1);
    // Stream helpers precede module helpers, so declare the common guard
    // at the native uniform block, before either variant can be used.
    let anchor="uniform float iTime;\n";
    if image.matches(anchor).count()!=1{return None}
    image=image.replacen(anchor,&format!("{anchor}{CACHE_UNIFORMS}"),1);
    if active_in(graph,&graph.output_reachable_ids()){
        image=cache_stream_source(graph,node,&image)?;
    }
    let mut manifest=serde_json::json!({"spatial":true,"buffers":[{"source":pass,"size":[256,2],"channels":[null,null,null,null]}],"image":[{"buffer":0,"previous":false},null,null,null]});
    if enable_bins{if let Some(indexed)=add_stream_bins(graph,node,&image,&mut manifest){image=indexed;}}
    image.push_str(mp::PARTICLE_CACHE_MARKER);image.push('\n');
    image.push_str(mp::MARKER);image.push_str(&manifest.to_string());image.push('\n');
    // Preserve existing candidate structural limits; don't make an otherwise
    // acceptable graph fail just because optional code added a loop or bytes.
    if image.len()>64*1024||image.matches("for(int ").count()>24||mp::validate_manifest_header(&image).is_err(){return None}
    Some(image)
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
    fn cache_graph(count:u32,streamed:bool)->(Graph,NodeId){
        let mut g=init();let a=add(&mut g,FLOATING,0.,0.);
        for (k,x) in [("count",count as f64),("extent_x",0.85),("extent_y",0.5),("radius_min",0.009),("radius_max",0.025),
            ("speed",-0.31),("variation",0.8),("sway",0.10),("frequency",0.7),("glow",0.45),("falloff",2.0),("seed",37.0)]{set(&mut g,a,k,json!(x));}
        if streamed{
            let b=add(&mut g,FLOATING,350.,0.);stream(&mut g,a,b);
            set(&mut g,b,"glow",json!(0.45));set(&mut g,b,"falloff",json!(2.0));
            color(&mut g,b,"combined",3.0);
        }else{
            color(&mut g,a,"combined",3.0);
        }
        (g,a)
    }
    #[test]
    fn particle_batch2a_optional_native_cache_contract(){
        use crate::compile_shader::multipass as mp;
        for streamed in [false,true]{
            let (g,a)=cache_graph(256,streamed);
            assert_eq!(cache_producer(&g).unwrap().id,a);
            assert_eq!(cache_fixed_work(&g),131072);
            assert!(!resources::active(&g));
            let orig=crate::maker::project_graph_to_wire(&g);
            let graph_record=crate::deconstruct_shader::export_comment(&g).unwrap();
            let preview=fragment_source(&g).unwrap();
            let native=fragment_source_for_file_export(&g,"",ExportFormat::Native).unwrap();
            for source in [&preview,&native]{
                assert!(source.contains(mp::PARTICLE_CACHE_MARKER),"{source}");
                assert!(source.contains(&graph_record));
                assert!(source.contains("maker_ifp_cache_ready"));
                mp::validate_manifest_header(source).unwrap();
                let header=source.lines().find_map(|l|l.strip_prefix(mp::MARKER)).unwrap();
                let v:serde_json::Value=serde_json::from_str(header).unwrap();
                assert_eq!(v["spatial"],true);
                assert_eq!(v["buffers"].as_array().unwrap().len(),1);
                assert_eq!(v["buffers"][0]["size"],json!([256,2]));
                assert_eq!(v["image"],json!([{"buffer":0,"previous":false},null,null,null]));
                let (_,reject)=crate::preprocess_shader::analyze_native_shader(source);
                assert!(reject.is_empty(),"{reject:?}");
                if streamed{assert!(source.contains("maker_ifp_cached_discs"));}
            }
            assert_eq!(crate::maker::project_graph_to_wire(&g),orig);
            for fmt in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
                let actual=fragment_source_for_file_export(&g,"",fmt);
                let legacy=super::super::fragment_source_stage(&g,"",Some(fmt),true,false,None,None);
                assert_eq!(actual,legacy,"{fmt:?}");
                if let Ok(s)=actual{assert!(!s.contains(mp::PARTICLE_CACHE_MARKER));}
            }
            let mut low=g.clone();set(&mut low,a,"count",json!(64));
            assert!(cache_producer(&low).is_none());
            assert!(!fragment_source(&low).unwrap().contains(mp::PARTICLE_CACHE_MARKER));
            let mut missing=g.clone();missing.node_mut(a).unwrap().parameters.remove("seed");
            assert!(cache_producer(&missing).is_none());
            // A time wire is never hoisted, even when its source is uniform.
            let mut timed=g.clone();let t=add(&mut timed,"screenshaver.animation.looping_time_controller",0.,0.);
            let idx=timed.node(a).unwrap().definition().inputs.iter().position(|p|p.id=="time").unwrap();
            timed.connect(t,0,a,idx).unwrap();
            assert!(cache_producer(&timed).is_none());
            assert!(!fragment_source(&timed).unwrap().contains(mp::PARTICLE_CACHE_MARKER));
            let mut fan=g.clone();
            if streamed{
                // A forwarded/transformed path is deliberately outside
                // this pilot even when the ultimate consumer is a disc.
                let mut chain=g.clone();
                let reader=chain.connections.iter().find(|c|c.from==a&&output_slot(chain.node(a).unwrap().definition())==Some(c.from_port)).unwrap().to;
                let v=add(&mut chain,VORTEX,150.,150.);
                stream(&mut chain,a,v);stream(&mut chain,v,reader);
                assert!(cache_producer(&chain).is_none());
                assert!(!fragment_source(&chain).unwrap().contains(mp::PARTICLE_CACHE_MARKER));
                let b=add(&mut fan,FLOATING,500.,0.);stream(&mut fan,a,b);
                let current=fan.input_connection(fan.nodes[0].id,0).unwrap().from;
                let blend=add(&mut fan,"screenshaver.compositing.masked_color_blend",650.,0.);
                fan.connect(current,0,blend,0).unwrap();fan.connect(b,1,blend,2).unwrap();
                let root=fan.nodes[0].id;fan.connect(blend,0,root,0).unwrap();
                let src=fragment_source(&fan).unwrap();
                assert_eq!(src.matches(mp::MARKER).count(),1);
                assert_eq!(cache_producer(&fan).unwrap().id,a);
            }
        }
    }
    #[test]
    #[ignore="requires an offscreen or desktop OpenGL 3.3 context"]
    fn particle_batch2a_native_cache_pixels_and_fallback(){
        use crate::compile_shader::{self,multipass as mp};
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let w=video.window("Maker floating particle cache",16,16).hidden().opengl().build().unwrap();
        let _ctx=w.gl_create_context().unwrap();gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let vertex="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
        unsafe{
            let(mut vao,mut fbo,mut texture)=(0,0,0);
            gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut texture);
            gl::Disable(gl::BLEND);gl::Disable(gl::SCISSOR_TEST);gl::Disable(gl::DEPTH_TEST);gl::Disable(gl::DITHER);
            let setup=|w,h|{
                gl::BindTexture(gl::TEXTURE_2D,texture);
                gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA8 as i32,w,h,0,gl::RGBA,gl::UNSIGNED_BYTE,std::ptr::null());
                gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);
                gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,texture,0);
                assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
                gl::Viewport(0,0,w,h);gl::BindTexture(gl::TEXTURE_2D,0);
            };
            let frame=|program:u32,rt:Option<&mut mp::Runtime>,w:i32,h:i32,t:f32|{
                gl::Finish();let start=std::time::Instant::now();
                if let Some(rt)=rt{rt.draw(program,(w,h),t).unwrap();}
                else{
                    gl::UseProgram(program);
                    gl::Uniform3f(gl::GetUniformLocation(program,c"iResolution".as_ptr()),w as f32,h as f32,1.0);
                    gl::Uniform1f(gl::GetUniformLocation(program,c"iTime".as_ptr()),t);
                    gl::DrawArrays(gl::TRIANGLES,0,3);
                }
                gl::Finish();let ms=start.elapsed().as_secs_f64()*1000.;
                let mut pixels=vec![0u8;(w*h*4)as usize];
                gl::ReadPixels(0,0,w,h,gl::RGBA,gl::UNSIGNED_BYTE,pixels.as_mut_ptr().cast());
                assert_eq!(gl::GetError(),gl::NO_ERROR);
                (ms,pixels)
            };
            for (count,streamed) in [(128,false),(256,false),(128,true),(256,true)]{
                let(g,_)=cache_graph(count,streamed);
                let old=super::super::fragment_source_stage(&g,"",Some(ExportFormat::Native),false,false,None,None).unwrap();
                // No watermark in the visual comparison; file export tested above.
                let optimized=fragment_source(&g).unwrap();
                let pa=compile_shader::build_program(vertex,&old).unwrap();
                let(pb,mut rt)=mp::build(vertex,&optimized).unwrap();let rt=rt.as_mut().unwrap();
                assert!(rt.particle_cache_enabled());
                for(w,h)in[(192,108),(640,360),(128,96)]{
                    setup(w,h);let(mut before,mut after)=(Vec::new(),Vec::new());
                    for(i,t)in[0.0,0.5,2.0,-1.25,25000.5,0.0].into_iter().enumerate(){
                        let(ma,a)=frame(pa,None,w,h,t);let(mb,b)=frame(pb,Some(rt),w,h,t);
                        let diff=a.iter().zip(&b).filter(|(a,b)|a!=b).count();
                        let max=a.iter().zip(&b).map(|(a,b)|a.abs_diff(*b)).max().unwrap();
                        assert_eq!(a,b,"count={count} streamed={streamed} {w}x{h} t={t}: {diff} differing bytes max={max}");
                        assert!(rt.particle_cache_enabled());
                        if i>0{before.push(ma);after.push(mb);}
                    }
                    before.sort_by(f64::total_cmp);after.sort_by(f64::total_cmp);
                    eprintln!("PARTICLE_BATCH2A count={count} stream={streamed} {w}x{h}: before={:.3}ms with_cache={:.3}ms pixel_exact=yes",before[2],after[2]);
                }
                // Simulate a resource-budget failure after a working frame.
                // The runtime must fall back and stay disabled, including forks.
                rt.particle_cache_test_bad_allocation();setup(96,72);
                let(_,a)=frame(pa,None,96,72,0.8);let(_,b)=frame(pb,Some(rt),96,72,0.8);
                assert_eq!(a,b);assert!(!rt.particle_cache_enabled());
                let mut fork=rt.fork().unwrap();assert!(!fork.particle_cache_enabled());
                let(_,b)=frame(pb,Some(&mut fork),96,72,-0.5);let(_,a)=frame(pa,None,96,72,-0.5);assert_eq!(a,b);
                // A failed optional prepass uses a completely independent
                // analytic program, not the texture-bound accelerated Image.
                // Exercise both compile-failure branches as well as allocation.
                if count==128{
                    let manifest_line=optimized.lines().find(|l|l.starts_with(mp::MARKER)).unwrap();
                    let mut manifest:serde_json::Value=serde_json::from_str(manifest_line.strip_prefix(mp::MARKER).unwrap()).unwrap();
                    manifest["buffers"][0]["source"]=json!("#version 330 core\ninvalid glsl;\n");
                    let bad_pass=optimized.replacen(manifest_line,&format!("{}{}",mp::MARKER,manifest),1);
                    let bad_image=optimized.replacen("#version 330 core\n","#version 330 core\n#ifdef MAKER_IFP_USE_CACHE\ninvalid glsl;\n#endif\n",1);
                    for bad in [bad_pass,bad_image]{
                        let (program,mut runtime)=mp::build(vertex,&bad).unwrap();
                        let runtime=runtime.as_mut().unwrap();assert!(!runtime.particle_cache_enabled());
                        let(_,b)=frame(program,Some(runtime),96,72,0.5);let(_,a)=frame(pa,None,96,72,0.5);
                        assert_eq!(a,b);
                        gl::DeleteProgram(program);
                    }
                }
                gl::DeleteProgram(pa);gl::DeleteProgram(pb);
            }
            // The native export/MP4 code builds the same fixed-frame runtime.
            let (g,_)=cache_graph(128,false);let mut frames=Vec::new();
            crate::maker_preview::render_mp4_frames(&g,96,72,2,30,|_,p|{frames.push(p.to_vec());Ok(())}).unwrap();
            assert_ne!(frames[0],frames[1]);
            gl::DeleteTextures(1,&texture);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
        }
    }

    // A perspective emitter can use its own projected streak outputs or
    // supply native particle records to either type of direct reader.
    fn streak_cache_graph(source:&str,reader:Option<&str>,count:u32,speed:f32)->(Graph,NodeId){
        let mut g=init();let a=add(&mut g,source,0.,0.);
        if source==STREAK{
            for(k,v)in[("density",count as f64),("speed",speed as f64),("trail_length",0.47),("width",0.015),("spread",0.65),("seed",37.0)]{set(&mut g,a,k,json!(v));}
        }else{
            for(k,v)in[("count",count as f64),("speed",speed as f64),("extent_x",0.85),("extent_y",0.5),("radius_min",0.006),("radius_max",0.018),("sway",0.1),("frequency",0.7),("variation",0.8),("seed",37.0)]{set(&mut g,a,k,json!(v));}
        }
        let b=if let Some(id)=reader{
            let b=add(&mut g,id,350.,0.);stream(&mut g,a,b);
            if id==STREAK{set(&mut g,b,"width",json!(0.008));set(&mut g,b,"trail_length",json!(0.32));}
            else{set(&mut g,b,"glow",json!(0.45));set(&mut g,b,"falloff",json!(2.3));}
            b
        }else{a};
        let streak=g.node(b).unwrap().module_id==STREAK;
        let palette=color(&mut g,b,if streak{"intensity"}else{"combined"},if streak{1.4}else{3.0});
        // Test both perspective outputs and native stream outputs in one
        // Image rather than accidentally testing only the intensity result.
        if streak{
            let mix=add(&mut g,"screenshaver.compositing.masked_color_blend",1100.,150.);
            g.connect(palette,0,mix,0).unwrap();
            wire(&mut g,b,"streak_mask",mix,"mask");
            let root=g.nodes[0].id;g.connect(mix,0,root,0).unwrap();
        }
        (g,a)
    }

    #[test]
    fn particle_batch2b_streak_cache_contract(){
        use crate::compile_shader::multipass as mp;
        for(source,reader,count)in[(STREAK,None,64),(STREAK,Some(STREAK),32),(STREAK,Some(FLOATING),64),(FLOATING,Some(STREAK),128)]{
            let(g,a)=streak_cache_graph(source,reader,count,-0.65);
            assert_eq!(cache_producer(&g).unwrap().id,a);
            let indexed=stream_bin_reader(&g,g.node(a).unwrap()).is_some();
            let expected_work=(if source==STREAK&&reader.is_none(){256*2*256+128*64*128}else{256*2*256})
                + if indexed{super::super::particle_bins::fixed_work(u64::from(count),1)}else{0};
            assert_eq!(cache_fixed_work(&g),expected_work);
            let original=crate::maker::project_graph_to_wire(&g);
            let record=crate::deconstruct_shader::export_comment(&g).unwrap();
            for src in [fragment_source(&g).unwrap(),fragment_source_for_file_export(&g,"",ExportFormat::Native).unwrap()]{
                assert!(src.contains(mp::PARTICLE_CACHE_MARKER),"missing cache: {source} {reader:?}");
                assert!(src.contains(&record));
                mp::validate_manifest_header(&src).unwrap();
                let manifest:serde_json::Value=serde_json::from_str(src.lines().find_map(|l|l.strip_prefix(mp::MARKER)).unwrap()).unwrap();
                assert_eq!(manifest["buffers"].as_array().unwrap().len(),if indexed{2}else{1});
                assert_eq!(manifest["buffers"][0]["size"],json!([256,2]));
                assert_eq!(manifest["image"],if indexed{json!([{"buffer":0,"previous":false},{"buffer":1,"previous":false},null,null])}else{json!([{"buffer":0,"previous":false},null,null,null])});
                if source==STREAK{
                    assert_eq!(manifest["buffers"][0]["source"].as_str().unwrap().contains("const bool prepare_analytic = true;"),reader.is_none());
                    if reader.is_none(){assert!(src.contains("maker_perspective_streak_field_analytic"));}
                }
                if reader==Some(STREAK){assert!(src.contains("maker_cached_stream_streaks"));}
                if reader==Some(FLOATING){assert!(src.contains("maker_streak_cached_discs"));}
                let (_,reject)=crate::preprocess_shader::analyze_native_shader(&src);
                assert!(reject.is_empty(),"{reject:?}");
            }
            assert_eq!(crate::maker::project_graph_to_wire(&g),original);
            let restored=crate::maker::project_graph_from_wire(&original).unwrap();
            assert_eq!(fragment_source(&g).unwrap(),fragment_source(&restored).unwrap());
            for fmt in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
                let actual=fragment_source_for_file_export(&g,"",fmt);
                let legacy=super::super::fragment_source_stage(&g,"",Some(fmt),true,false,None,None);
                assert_eq!(actual,legacy,"{source} {reader:?} {fmt:?}");
                if let Ok(s)=actual{assert!(!s.contains(mp::PARTICLE_CACHE_MARKER));}
            }
            let mut low=g.clone();set(&mut low,a,if source==STREAK{"density"}else{"count"},json!(8));
            assert!(cache_producer(&low).is_none());
            assert!(!fragment_source(&low).unwrap().contains(mp::PARTICLE_CACHE_MARKER));
            if source==STREAK{
                let mut wired=g.clone();let uv=add(&mut wired,"screenshaver.coordinates.uv",0.,-300.);
                wire(&mut wired,uv,"uv",a,"vanishing_point");
                assert!(cache_producer(&wired).is_none());
                assert!(!fragment_source(&wired).unwrap().contains(mp::PARTICLE_CACHE_MARKER));
                let mut missing=g.clone();missing.node_mut(a).unwrap().parameters.remove("seed");
                assert!(cache_producer(&missing).is_none());
            }
            if reader.is_some(){
                let mut chain=g.clone();
                let b=chain.connections.iter().find(|c|c.from==a&&output_slot(chain.node(a).unwrap().definition())==Some(c.from_port)).unwrap().to;
                let e=add(&mut chain,ENVELOPE,150.,150.);stream(&mut chain,a,e);stream(&mut chain,e,b);
                assert!(cache_producer(&chain).is_none());
                assert!(!fragment_source(&chain).unwrap().contains(mp::PARTICLE_CACHE_MARKER));
            }
        }
        // Preserve one cache for a direct mixed-reader fanout and reject
        // two independent perspective sources sharing an analytic helper.
        let (mut g,a)=streak_cache_graph(STREAK,Some(FLOATING),64,0.7);
        let b=add(&mut g,STREAK,500.,0.);stream(&mut g,a,b);
        let root=g.nodes[0].id;let c=g.input_connection(root,0).unwrap().from;
        let mix=add(&mut g,"screenshaver.compositing.masked_color_blend",650.,0.);
        g.connect(c,0,mix,0).unwrap();g.connect(b,0,mix,2).unwrap();g.connect(mix,0,root,0).unwrap();
        let src=fragment_source(&g).unwrap();
        assert_eq!(src.matches(mp::MARKER).count(),1);
        assert!(src.contains("maker_cached_stream_streaks")&&src.contains("maker_streak_cached_discs"));
        let (mut g,a)=streak_cache_graph(STREAK,None,64,0.7);
        let b=add(&mut g,STREAK,500.,0.);set(&mut g,b,"density",json!(64));
        let root=g.nodes[0].id;let c=g.input_connection(root,0).unwrap().from;
        let mix=add(&mut g,"screenshaver.compositing.masked_color_blend",650.,0.);
        g.connect(c,0,mix,0).unwrap();g.connect(b,0,mix,2).unwrap();g.connect(mix,0,root,0).unwrap();
        assert!(cache_producer(&g).is_none());assert!(!fragment_source(&g).unwrap().contains(mp::PARTICLE_CACHE_MARKER));
        let _=a;
    }

    #[test]
    #[ignore="requires an offscreen or desktop OpenGL 3.3 context"]
    fn particle_batch3_planar_bins_against_batch2(){
        let mut cases=Vec::new();
        for (source,count,speed) in [(STREAK,32,0.54),(STREAK,64,-0.65),(FLOATING,128,-0.31),(FLOATING,256,0.65),(STREAK,64,0.0)]{
            let(g,a)=streak_cache_graph(source,Some(STREAK),count,speed);
            let node=g.node(a).unwrap();
            let ordinary=super::super::fragment_source_stage(&g,"",Some(ExportFormat::Native),false,false,None,None).unwrap();
            let legacy=cache_source_impl(&g,node,&ordinary,false).unwrap();
            let indexed=fragment_source(&g).unwrap();
            cases.push((format!("{} count={count} speed={speed}",if source==STREAK{"streak->streak"}else{"floating->streak"}),legacy,indexed));
        }
        // Dense wrapped stream at limits of extent/travel: periodic seams,
        // overlapping masks, maximum count and a capped long segment.
        let(mut g,a)=streak_cache_graph(FLOATING,Some(STREAK),256,-3.0);
        for (k,v) in [("extent_x",0.1),("extent_y",0.1),("variation",1.0),("radius_min",0.002),("radius_max",0.005),("frequency",10.0)]{set(&mut g,a,k,json!(v));}
        let b=g.connections.iter().find(|c|c.from==a&&Some(c.from_port)==output_slot(g.node(a).unwrap().definition())).unwrap().to;
        set(&mut g,b,"trail_length",json!(1.5));set(&mut g,b,"width",json!(0.0005));
        let ordinary=super::super::fragment_source_stage(&g,"",Some(ExportFormat::Native),false,false,None,None).unwrap();
        // Both periods fit inside a single tile: this is intentionally
        // unindexed. A one-axis seam still profits from the other axis.
        assert_eq!(fragment_source(&g).unwrap(),cache_source_impl(&g,g.node(a).unwrap(),&ordinary,false).unwrap());
        set(&mut g,a,"extent_y",json!(0.5));
        let ordinary=super::super::fragment_source_stage(&g,"",Some(ExportFormat::Native),false,false,None,None).unwrap();
        cases.push(("floating narrow-axis seams max count".into(),cache_source_impl(&g,g.node(a).unwrap(),&ordinary,false).unwrap(),fragment_source(&g).unwrap()));
        // Extreme trails and widths have no useful culling advantage; preserve the first pass.
        let(mut g,a)=streak_cache_graph(STREAK,Some(STREAK),64,4.0);
        let b=g.connections.iter().find(|c|c.from==a&&Some(c.from_port)==output_slot(g.node(a).unwrap().definition())).unwrap().to;
        set(&mut g,a,"width",json!(0.03));set(&mut g,b,"width",json!(0.03));
        let old=super::super::fragment_source_stage(&g,"",Some(ExportFormat::Native),false,false,None,None).unwrap();
        assert_eq!(fragment_source(&g).unwrap(),cache_source_impl(&g,g.node(a).unwrap(),&old,false).unwrap());
        super::super::particle_bins::render_probes(cases);
    }
    #[test]
    #[ignore="requires an offscreen or desktop OpenGL 3.3 context"]
    fn particle_batch2b_streak_cache_pixels_and_fallback(){
        use crate::compile_shader::{self,multipass as mp};
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let w=video.window("Maker perspective streak cache",16,16).hidden().opengl().build().unwrap();
        let _ctx=w.gl_create_context().unwrap();gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let vertex="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
        unsafe{
            let(mut vao,mut fbo,mut tex)=(0,0,0);
            gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);
            gl::Disable(gl::BLEND);gl::Disable(gl::SCISSOR_TEST);gl::Disable(gl::DEPTH_TEST);gl::Disable(gl::DITHER);
            let setup=|w,h|{
                gl::BindTexture(gl::TEXTURE_2D,tex);
                gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA8 as i32,w,h,0,gl::RGBA,gl::UNSIGNED_BYTE,std::ptr::null());
                gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);
                gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
                assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
                gl::Viewport(0,0,w,h);gl::BindTexture(gl::TEXTURE_2D,0);
            };
            let frame=|program:u32,rt:Option<&mut mp::Runtime>,w:i32,h:i32,t:f32|{
                gl::Finish();let start=std::time::Instant::now();
                if let Some(rt)=rt{rt.draw(program,(w,h),t).unwrap();}
                else{
                    gl::UseProgram(program);
                    gl::Uniform3f(gl::GetUniformLocation(program,c"iResolution".as_ptr()),w as f32,h as f32,1.0);
                    gl::Uniform1f(gl::GetUniformLocation(program,c"iTime".as_ptr()),t);
                    gl::DrawArrays(gl::TRIANGLES,0,3);
                }
                gl::Finish();let ms=start.elapsed().as_secs_f64()*1000.;
                let mut pixels=vec![0u8;(w*h*4)as usize];
                gl::ReadPixels(0,0,w,h,gl::RGBA,gl::UNSIGNED_BYTE,pixels.as_mut_ptr().cast());
                assert_eq!(gl::GetError(),gl::NO_ERROR);
                (ms,pixels)
            };
            for(source,reader,count,speed)in[
                (STREAK,None,48,0.54),(STREAK,None,64,-0.65),
                (STREAK,Some(STREAK),32,0.54),(STREAK,Some(STREAK),64,-0.65),
                (STREAK,Some(FLOATING),32,0.54),(STREAK,Some(FLOATING),64,-0.65),
                (FLOATING,Some(STREAK),128,-0.31),
                (STREAK,None,64,0.0),(STREAK,Some(STREAK),64,0.0),
                (STREAK,None,64,-4.0),(STREAK,None,64,4.0)
            ]{
                let(mut g,producer)=streak_cache_graph(source,reader,count,speed);
                if speed.abs()==4.0{
                    set(&mut g,producer,"spread",json!(3.0));
                    set(&mut g,producer,"width",json!(if speed<0.0{0.0005}else{0.03}));
                    set(&mut g,producer,"trail_length",json!(1.5));
                    set(&mut g,producer,"seed",json!(1024));
                }
                let old=super::super::fragment_source_stage(&g,"",Some(ExportFormat::Native),false,false,None,None).unwrap();
                let optimized=fragment_source(&g).unwrap();
                assert!(optimized.contains(mp::PARTICLE_CACHE_MARKER),"{source} {reader:?}");
                let pa=compile_shader::build_program(vertex,&old).unwrap();
                let(pb,mut rt)=mp::build(vertex,&optimized).unwrap();let rt=rt.as_mut().unwrap();
                assert!(rt.particle_cache_enabled());
                let mut sizes=vec![(192,108),(640,360),(128,96)];
                if speed==0.0||speed.abs()==4.0{sizes=vec![(192,108)];}
                if source==STREAK&&reader.is_none()&&speed==-0.65{sizes.push((960,96));}
                for(w,h)in sizes{
                    setup(w,h);let(mut before,mut after)=(Vec::new(),Vec::new());
                    for(i,t)in[0.0,0.5,2.0,-1.25,250000.5,-1200000.0,0.0].into_iter().enumerate(){
                        let(ma,a)=frame(pa,None,w,h,t);let(mb,b)=frame(pb,Some(rt),w,h,t);
                        let diff=a.iter().zip(&b).filter(|(a,b)|a!=b).count();
                        let max=a.iter().zip(&b).map(|(a,b)|a.abs_diff(*b)).max().unwrap();
                        assert_eq!(diff,0,"{source} {reader:?} count={count} speed={speed} {w}x{h} t={t}: {diff} differing bytes max={max}");
                        assert!(rt.particle_cache_enabled());
                        if i>1{before.push(ma);after.push(mb);}
                    }
                    before.sort_by(f64::total_cmp);after.sort_by(f64::total_cmp);
                    eprintln!("PARTICLE_BATCH2B source={source} reader={reader:?} count={count} speed={speed} {w}x{h}: before={:.3}ms with_cache={:.3}ms pixel_exact=yes",before[2],after[2]);
                }
                rt.particle_cache_test_bad_allocation();setup(96,72);
                let(_,a)=frame(pa,None,96,72,0.8);let(_,b)=frame(pb,Some(rt),96,72,0.8);
                assert_eq!(a,b);assert!(!rt.particle_cache_enabled());
                let mut fork=rt.fork().unwrap();assert!(!fork.particle_cache_enabled());
                let(_,b)=frame(pb,Some(&mut fork),96,72,-0.5);let(_,a)=frame(pa,None,96,72,-0.5);assert_eq!(a,b);
                if source==STREAK&&count==48{
                    let line=optimized.lines().find(|l|l.starts_with(mp::MARKER)).unwrap();
                    let mut manifest:serde_json::Value=serde_json::from_str(line.strip_prefix(mp::MARKER).unwrap()).unwrap();
                    manifest["buffers"][0]["source"]=json!("#version 330 core\ninvalid glsl;\n");
                    for bad in [
                        optimized.replacen(line,&format!("{}{}",mp::MARKER,manifest),1),
                        optimized.replacen("#version 330 core\n","#version 330 core\n#ifdef MAKER_IFP_USE_CACHE\ninvalid glsl;\n#endif\n",1)
                    ]{
                        let(program,mut runtime)=mp::build(vertex,&bad).unwrap();
                        let runtime=runtime.as_mut().unwrap();assert!(!runtime.particle_cache_enabled());
                        let(_,b)=frame(program,Some(runtime),96,72,0.5);let(_,a)=frame(pa,None,96,72,0.5);assert_eq!(a,b);
                        gl::DeleteProgram(program);
                    }
                }
                gl::DeleteProgram(pa);gl::DeleteProgram(pb);
            }
            // A single source may be visible both as the historical
            // perspective field and as a direct stream consumer. This
            // must prepare BOTH contracts without a second pass.
            let(mut both,a)=streak_cache_graph(STREAK,Some(FLOATING),64,-0.65);
            let root=both.nodes[0].id;let c=both.input_connection(root,0).unwrap().from;
            let mix=add(&mut both,"screenshaver.compositing.masked_color_blend",650.,0.);
            both.connect(c,0,mix,0).unwrap();wire(&mut both,a,"streak_mask",mix,"mask");both.connect(mix,0,root,0).unwrap();
            let src=fragment_source(&both).unwrap();
            assert_eq!(src.matches(mp::MARKER).count(),1);
            assert!(src.contains("maker_perspective_streak_field_analytic")&&src.contains("maker_streak_cached_discs"));
            let old=super::super::fragment_source_stage(&both,"",Some(ExportFormat::Native),false,false,None,None).unwrap();
            let pa=compile_shader::build_program(vertex,&old).unwrap();
            let(pb,mut rt)=mp::build(vertex,&src).unwrap();let rt=rt.as_mut().unwrap();
            assert!(rt.particle_cache_enabled());
            for(w,h)in[(320,180),(960,96)]{
                setup(w,h);
                for t in [0.0,0.5,-1.25,250000.5,0.0]{
                    let(_,a)=frame(pa,None,w,h,t);let(_,b)=frame(pb,Some(rt),w,h,t);
                    assert_eq!(a,b,"mixed analytic/stream at {w}x{h}, time {t}");
                    assert!(rt.particle_cache_enabled());
                }
            }
            gl::DeleteProgram(pa);gl::DeleteProgram(pb);
            let(g,_)=streak_cache_graph(STREAK,Some(STREAK),64,-0.65);
            let mut frames=Vec::new();
            crate::maker_preview::render_mp4_frames(&g,96,72,2,30,|_,p|{frames.push(p.to_vec());Ok(())}).unwrap();
            assert_ne!(frames[0],frames[1]);
            gl::DeleteTextures(1,&tex);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
        }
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
