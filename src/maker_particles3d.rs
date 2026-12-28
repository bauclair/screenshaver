//! Fixed-capacity spatial particle records; no temporal GPU storage.
use super::resources::{self,Binding,Direction,PortDeclaration,ResourceContract};
use crate::maker_graph::{Connection,Graph,Node,NodeId};
use crate::maker_module::{Module,Trust};
use crate::manage_localization::runtime_text_or_factory_english as tr;
use std::collections::{HashMap,HashSet};
pub(crate) const PORT_TYPE:&str="particle_stream3d";
pub(crate) const BEZIER:&str=super::curves3d::PARTICLES;
pub(crate) const SPHERES:&str="screenshaver.geometry.animated_smooth_sphere_union_field_3d";
pub(crate) const ROTATE:&str="screenshaver.coordinates.coordinate_rotation_3d";
pub(crate) const ENVELOPE:&str=super::particles2d::ENVELOPE;
// The other two modules are already in the registry's earlier cohorts.
pub(super) const MODULES:[&str;2]=[SPHERES,ROTATE];
pub(super) const IN:PortDeclaration=PortDeclaration{id:"particles_in3d",contract:ResourceContract::ParticleStream3D,binding:Binding::ParticleInput};
pub(super) const OUT:PortDeclaration=PortDeclaration{id:"particles_out3d",contract:ResourceContract::ParticleStream3D,binding:Binding::ParticleOutput};
const PORTS:[PortDeclaration;2]=[IN,OUT];
const BEZIER_PORTS:[PortDeclaration;3]=[PortDeclaration{id:"curve_path3d",contract:ResourceContract::CurveStream3D,binding:Binding::CurveInput},IN,OUT];
const ENVELOPE_PORTS:[PortDeclaration;4]=[
    PortDeclaration{id:"particles_in2d",contract:ResourceContract::ParticleStream2D,binding:Binding::ParticleInput},
    PortDeclaration{id:"particles_out2d",contract:ResourceContract::ParticleStream2D,binding:Binding::ParticleOutput},IN,OUT];
pub(super) fn declarations(m:&Module)->&'static [PortDeclaration]{
    if m.trust!=Trust::Official{return &[]}
    match m.id.as_str(){BEZIER=>&BEZIER_PORTS,ENVELOPE=>&ENVELOPE_PORTS,SPHERES|ROTATE=>&PORTS,_=>&[]}
}
fn slot(m:&Module,d:Direction,name:&str)->Option<usize>{
    if declarations(m).is_empty(){return None}
    resources::port_id(m,d,name).filter(|p|p.declaration.contract==ResourceContract::ParticleStream3D).map(|p|p.slot)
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
    if !source.is_some_and(|p|p.declaration==OUT)||!target.is_some_and(|p|p.declaration==IN){return Err(tr("maker.particle3.invalid"))}
    Ok(())
}
pub(super) fn alternative_inputs(m:&Module,port:usize)->Option<[Option<usize>;6]>{
    let stream=slot(m,Direction::Input,IN.id)?;
    let names:&[&str]=match m.id.as_str(){BEZIER=>&["time","a","b","c","d"],SPHERES=>&["center","time_offset"],_=>return None};
    let mut others=[None;6];
    for (dest,(i,_)) in others.iter_mut().zip(m.inputs.iter().enumerate().filter(|(_,p)|names.contains(&p.id.as_str()))){*dest=Some(i);}
    if m.id==BEZIER{others[5]=resources::port_id(m,Direction::Input,"curve_path3d").map(|p|p.slot);}
    if port==stream{return Some(others)}
    if others.contains(&Some(port)){
        // Preserve the existing curve-vs-control exclusions as well.
        let mut result=[None;6];result[0]=Some(stream);
        if let Some(prior)=super::curves3d::alternative_inputs(m,port){result[1..5].copy_from_slice(&prior);}
        return Some(result)
    }
    None
}
pub(crate) fn validate_use(graph:&Graph,reachable:&HashSet<NodeId>)->Result<(),String>{
    for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)&&matches!(n.module_id.as_str(),ENVELOPE|ROTATE)){
        if output_used(graph,n.id,reachable)&&input_wire(graph,n.id).is_none(){return Err(tr("maker.particle3.required"))}
    }
    Ok(())
}
pub(super) fn fixed_anchor(m:&Module,name:&str)->bool{
    (m.id==BEZIER&&matches!(name,"a"|"b"|"c"|"d"))||(m.id==SPHERES&&name=="center")
}
pub(crate) const GLSL:&str=r#"
struct MakerParticle3D { vec3 position; vec3 velocity; vec4 appearance; float lifetime; float ramp; int id; };
struct MakerParticleStream3D { MakerParticle3D records[64]; int count; };
float maker_particle3_safe(float x){return isnan(x)||isinf(x)?0.0:clamp(x,-10000.0,10000.0);}
float maker_particle3_clock(float t){return isnan(t)||isinf(t)?0.0:t;}
vec3 maker_particle3_finite(vec3 p){return vec3(maker_particle3_safe(p.x),maker_particle3_safe(p.y),maker_particle3_safe(p.z));}
MakerParticle3D maker_particle3_empty(){return MakerParticle3D(vec3(0.0),vec3(0.0),vec4(0.0),-1.0,0.0,-1);}
float maker_particle3_progress(float clock,int mode){return mode==1?1.0-abs(2.0*clock-1.0):clock;}
float maker_particle3_rate(float clock,int mode,float speed){return mode==1?(clock<0.5?2.0:-2.0)*speed:speed;}
vec3 maker_particle3_lateral(vec3 tangent,float spread,float id){
    float angle=id*2.39996323;
    vec3 direction=normalize(vec3(cos(angle),sin(angle),cos(angle*1.61)));
    float n=dot(tangent,tangent);
    return spread*sqrt(fract(id*0.618033989+0.38))*(direction*n-tangent*dot(direction,tangent))/(n+1e-7);
}
MakerParticle3D maker_particle3_path_record(vec3 p,vec3 v,float id,float clock,float radius,float speed,int mode,float ramp){
    float progress=maker_particle3_progress(clock,mode);
    float opacity=mode==0?smoothstep(0.0,0.075,progress)*(1.0-smoothstep(0.925,1.0,progress)):1.0;
    float age=speed<0.0?1.0-clock:clock;
    float life=mode==0?(abs(speed)>1e-6?1.0/abs(speed):0.0):-1.0;
    return MakerParticle3D(maker_particle3_finite(p),maker_particle3_finite(v),vec4(max(0.0001,radius*(0.73+0.27*fract(id*0.754877666+0.44))),opacity,1.0,age),life,clamp(ramp,0.0,1.0),int(id));
}
"#;
const BEZIER_GLSL:&str=r#"
vec3 maker_particle3_cubic_point(vec3 a,vec3 b,vec3 c,vec3 d,float t,bool closedPath,float spread,float id){
    vec3 p=maker_bezier_path(a,b,c,d,t,closedPath);
    if(spread>0.0){
        vec3 tangent=t<=1.0?maker_bezier_tangent(a,b,c,d,t):maker_bezier_tangent(d,2.0*d-c,2.0*a-b,a,t-1.0);
        p+=maker_particle3_lateral(tangent,spread,id);
    }
    return p;
}
MakerParticleStream3D maker_particle3_bezier(float time,vec3 a,vec3 b,vec3 c,vec3 d,float count,float radius,float speed,float spread,float travelMode){
    MakerParticleStream3D s;s.count=int(clamp(floor(count+0.5),1.0,64.0));
    a=maker_particle3_finite(a);b=maker_particle3_finite(b);c=maker_particle3_finite(c);d=maker_particle3_finite(d);
    int mode=int(clamp(floor(travelMode+0.5),0.0,2.0));bool closedPath=mode==2;
    int steps=closedPath?24:12;float arc[25];arc[0]=0.0;vec3 previous=a;
    for(int i=1;i<25;++i){if(i>steps){arc[i]=arc[i-1];continue;}vec3 next=maker_bezier_path(a,b,c,d,float(i)/12.0,closedPath);arc[i]=arc[i-1]+length(next-previous);previous=next;}
    float total=maker_bezier_arc_entry(arc,steps);
    for(int i=0;i<64;++i){
        if(i>=s.count){s.records[i]=maker_particle3_empty();continue;}
        float id=float(i),clock=fract(maker_particle3_clock(time)*speed+id/float(s.count)+0.125);
        float progress=maker_particle3_progress(clock,mode),target=progress*total;
        int lo=0,hi=steps;
        for(int j=0;j<5;++j){if(hi-lo<=1)break;int mid=(lo+hi)/2;if(maker_bezier_arc_entry(arc,mid)<=target)lo=mid;else hi=mid;}
        float arcLo=maker_bezier_arc_entry(arc,lo),arcHi=maker_bezier_arc_entry(arc,hi);
        float len=arcHi-arcLo;
        float t=(float(lo)+clamp((target-arcLo)/max(len,1e-6),0.0,1.0))/12.0;
        vec3 p=maker_particle3_cubic_point(a,b,c,d,t,closedPath,spread,id);
        float l=max(0.0,t-0.0005),r=min(float(steps)/12.0,t+0.0005);
        vec3 derivative=(maker_particle3_cubic_point(a,b,c,d,r,closedPath,spread,id)-maker_particle3_cubic_point(a,b,c,d,l,closedPath,spread,id))/max(r-l,1e-6);
        vec3 v=derivative*(len>1e-6?maker_particle3_rate(clock,mode,speed)*total/(12.0*len):0.0);
        s.records[i]=maker_particle3_path_record(p,v,id,clock,radius,speed,mode,closedPath?1.0-abs(t-1.0):progress);
    }
    return s;
}
MakerBezierParticles maker_particle3_draw(vec2 position,MakerParticleStream3D s,float yaw,float pitch,vec3 startColor,vec3 endColor,vec3 background){
    float x=radians(yaw),y=radians(pitch),aa=0.75/max(u_resolution.y,1.0);
    vec2 yawCS=vec2(cos(x),sin(x)),pitchCS=vec2(cos(y),sin(y));
    float nearest=-1e20,coverage=0.0;vec3 ink=vec3(0.0);
    for(int i=0;i<64;++i){
        if(i>=s.count)break;
        MakerParticle3D a=s.records[i];if(a.appearance.y<=0.0)continue;
        vec3 p=maker_bezier_view(a.position,yawCS,pitchCS);
        float scale=2.8/max(1.1,2.8-p.z),r=max(a.appearance.x*scale,1e-5);
        vec2 d=position-p.xy*scale;float q=dot(d,d);
        if(q>(r+aa)*(r+aa))continue;
        float lit=sqrt(max(0.0,1.0-q/max(r*r,1e-10))),depth=p.z+lit*r;
        float visibility=a.appearance.y*(1.0-smoothstep(max(0.0,r-aa),r+aa,sqrt(q)));
        if(visibility<=0.0||depth<=nearest)continue;
        nearest=depth;coverage=visibility;
        ink=a.appearance.z*(mix(startColor,endColor,a.ramp)*(0.64+0.38*lit)+0.14*lit*lit*lit);
    }
    return MakerBezierParticles(mix(background,ink,coverage),coverage);
}
"#;
const CURVE_GLSL:&str=r#"
MakerParticleStream3D maker_particle3_curve(MakerCurveStream3D path,float time,float count,float radius,float speed,float spread,float travelMode){
    MakerParticleStream3D s;s.count=int(clamp(floor(count+0.5),1.0,64.0));
    int mode=int(clamp(floor(travelMode+0.5),0.0,2.0));if(mode==2&&!path.closed)mode=1;
    int steps=clamp(path.count-1,1,128);float arc[129];arc[0]=0.0;
    for(int i=1;i<129;++i){arc[i]=arc[i-1];if(i<=steps)arc[i]+=length(path.points[i]-path.points[i-1]);}
    float total=arc[steps];
    for(int i=0;i<64;++i){
        if(i>=s.count){s.records[i]=maker_particle3_empty();continue;}
        float id=float(i),clock=fract(maker_particle3_clock(time)*speed+id/float(s.count)+0.125);
        float progress=maker_particle3_progress(clock,mode),target=progress*total;
        int lo=0,hi=steps;
        for(int j=0;j<8;++j){if(hi-lo<=1)break;int mid=(lo+hi)/2;if(arc[mid]<=target)lo=mid;else hi=mid;}
        float len=arc[hi]-arc[lo],f=clamp((target-arc[lo])/max(len,1e-6),0.0,1.0);
        vec3 tangent=path.points[hi]-path.points[lo];
        vec3 p=mix(path.points[lo],path.points[hi],f)+maker_particle3_lateral(tangent,spread,id);
        vec3 v=tangent*(len>1e-6?maker_particle3_rate(clock,mode,speed)*total/len:0.0);
        s.records[i]=maker_particle3_path_record(p,v,id,clock,radius,speed,mode,mode==2?1.0-abs(2.0*progress-1.0):progress);
    }
    return s;
}
"#;
const SPHERES_GLSL:&str=r#"
MakerParticleStream3D maker_particle3_spheres(vec3 center,float offset,float multiplier,float count,float lo,float hi,vec3 extent,float amplitude,float speed,float variation,float pattern,float seed){
    MakerParticleStream3D s;s.count=int(clamp(round(count),1.0,32.0));center=maker_particle3_finite(center);
    for(int i=0;i<64;++i){
        if(i>=s.count){s.records[i]=maker_particle3_empty();continue;}
        float f=float(i)+seed*37.1;vec3 h=fract(sin(vec3(f*19.17+1.,f*73.29+2.,f*41.73+3.))*19341.17);
        float a=6.2831853*h.x,w=speed*(1.0+variation*(2.0*h.z-1.0)),t=maker_particle3_clock(u_time+offset)*w;
        vec3 theta=vec3(t,1.3*t,0.7*t)+6.2831853*h;
        vec3 m=pattern<0.5?sin(theta):(pattern<1.5?vec3(cos(a+t),sin(a+t),0.0):vec3(0.0,sin(a+t),0.0));
        vec3 v=w*(pattern<0.5?cos(theta)*vec3(1.,1.3,0.7):(pattern<1.5?vec3(-sin(a+t),cos(a+t),0.):vec3(0.,cos(a+t),0.)));
        s.records[i]=MakerParticle3D(center+(h-0.5)*extent+amplitude*m,amplitude*v,vec4(max(0.0001,mix(lo,hi,h.y)*abs(multiplier)),1.,1.,0.),-1.,float(i)/max(float(s.count-1),1.0),i);
    }
    return s;
}
MakerB354AnimatedSmoothSphereUnionField3D maker_particle3_union(vec3 p,MakerParticleStream3D s,float multiplier,float smoothing){
    float field=1e20,nearest=1e20,idx=-1.0,br=0.0;vec3 bc=vec3(0.0);
    for(int i=0;i<64;++i){
        if(i>=s.count)break;
        MakerParticle3D a=s.records[i];if(a.appearance.y<=1e-6)continue;
        // Solid geometry has no alpha: fade volume, not distance values.
        float r=max(0.0001,a.appearance.x*abs(multiplier)*pow(clamp(a.appearance.y,0.0,1.0),1.0/3.0));
        float d=length(p-a.position)-r;
        if(d<nearest){nearest=d;idx=float(a.id);bc=a.position;br=r;}
        float k=smoothing;
        if(field>1e19||k<1e-6)field=min(field,d);else{float h=max(k-abs(field-d),0.0)/k;field=min(field,d)-0.25*k*h*h;}
    }
    return MakerB354AnimatedSmoothSphereUnionField3D(field,nearest,idx,bc,br,1.0-step(0.0,field));
}
"#;
const ROTATION_GLSL:&str=r#"
MakerParticleStream3D maker_particle3_rotate(MakerParticleStream3D s,float time,vec3 modulation,vec3 axis,float am,vec3 angles,vec3 speed,float mode,float angle,float rate){
    float t=maker_particle3_clock(time);
    vec3 a=radians(mod(angles+t*speed+modulation,360.0)),w=radians(speed);
    float x=radians(mod(angle+t*rate+am,360.0)),omega=radians(rate);
    for(int i=0;i<64;++i){
        if(i>=s.count)break;
        vec3 p=s.records[i].position,v=s.records[i].velocity,q,vrot;
        if(mode<0.5){
            // Product rule for Rz*Ry*Rx, including the signed angular
            // velocity of each successive rotation. No time-difference
            // precision loss during long wallpaper runs.
            q=maker_coordinate_rotation_xyz(p,vec3(a.x,0.,0.));
            vrot=maker_coordinate_rotation_xyz(v,vec3(a.x,0.,0.))+cross(vec3(w.x,0.,0.),q);
            q=maker_coordinate_rotation_xyz(q,vec3(0.,a.y,0.));
            vrot=maker_coordinate_rotation_xyz(vrot,vec3(0.,a.y,0.))+cross(vec3(0.,w.y,0.),q);
            q=maker_coordinate_rotation_xyz(q,vec3(0.,0.,a.z));
            vrot=maker_coordinate_rotation_xyz(vrot,vec3(0.,0.,a.z))+cross(vec3(0.,0.,w.z),q);
        }else{
            q=maker_axis_angle_rotation(p,axis,x);vrot=maker_axis_angle_rotation(v,axis,x);
            float n=length(axis);if(n>1e-8)vrot+=omega*cross(axis/n,q);
        }
        s.records[i].position=maker_particle3_finite(q);s.records[i].velocity=maker_particle3_finite(vrot);
    }
    return s;
}
"#;
const ENVELOPE_GLSL:&str=r#"
MakerParticleStream3D maker_particle3_envelope(MakerParticleStream3D s,float fs,float fe,float mode,float ats,float ate,float curve){
    for(int i=0;i<64;++i){
        if(i>=s.count)break;if(s.records[i].lifetime<0.0)continue;
        float age=s.records[i].appearance.w;
        float fade=mode<0.5&&curve>0.5&&curve<1.5&&fs!=fe
            ?1.0-smoothstep(min(fs,fe),max(max(fs,fe),min(fs,fe)+0.00001),age)
            :(mode<0.5?1.0:maker_lifetime_stage(age,ats,ate,curve))*(1.0-maker_lifetime_stage(age,fs,fe,curve));
        s.records[i].appearance.y*=clamp(fade,0.0,1.0);
    }
    return s;
}
"#;
pub(crate) fn helpers(graph:&Graph,reachable:&HashSet<NodeId>)->String{
    let mut s=String::new();
    for (module,code) in [(BEZIER,BEZIER_GLSL),(SPHERES,SPHERES_GLSL),(ROTATE,ROTATION_GLSL),(ENVELOPE,ENVELOPE_GLSL)]{
        if graph.nodes.iter().any(|n|n.module_id==module&&reachable.contains(&n.id)&&(input_wire(graph,n.id).is_some()||output_used(graph,n.id,reachable))){s.push_str(code);}
    }
    if graph.nodes.iter().any(|n|n.module_id==BEZIER&&reachable.contains(&n.id)&&output_used(graph,n.id,reachable)&&super::curves3d::input_wires(graph,n.id)[0].is_some()){
        s.push_str(CURVE_GLSL);
    }
    s
}
type Vars=HashMap<String,String>;
pub(super) fn output_expression(m:&Module,vars:&Vars,path:Option<&str>,curve:Option<&str>)->Result<String,String>{
    let template=match (m.id.as_str(),path){
        (BEZIER|SPHERES,Some(s))=>return Ok(s.to_owned()),
        (BEZIER,None) if curve.is_some()=>"maker_particle3_curve({curve_path},{time},{count},{radius},{speed},{spread},{mode})",
        (BEZIER,None)=>"maker_particle3_bezier({time},{a},{b},{c},{d},{count},{radius},{speed},{spread},{mode})",
        (SPHERES,None)=>"maker_particle3_spheres({center},{time_offset},{radius_multiplier},{sphere_count},{minimum_radius},{maximum_radius},vec3({distribution_width},{distribution_height},{distribution_depth}),{motion_amplitude},{animation_speed},{speed_variation},{motion_pattern},{seed})",
        (ROTATE,Some(_))=>"maker_particle3_rotate({particle_path},{time},{rotation_modulation},{rotation_axis},{angle_modulation},vec3({angle_x},{angle_y},{angle_z}),vec3({speed_x},{speed_y},{speed_z}),{rotation_mode},{axis_angle},{axis_speed})",
        (ENVELOPE,Some(_))=>"maker_particle3_envelope({particle_path},{fade_start},{fade_end},{envelope_mode},{attack_start},{attack_end},{envelope_curve})",
        (ROTATE|ENVELOPE,None)=>return Err(tr("maker.particle3.required")),
        _=>return Err(tr("maker.particle3.invalid"))
    };
    let mut vars=vars.clone();if let Some(s)=path{vars.insert("particle_path".into(),s.into());}
    if let Some(s)=curve{vars.insert("curve_path".into(),s.into());}
    super::substitute(template,&vars)
}
pub(super) fn bind_input(graph:&Graph,id:NodeId,setup:&mut String,mut resolve:impl FnMut(Connection)->Result<String,String>)->Result<Option<String>,String>{
    let Some(c)=input_wire(graph,id)else{return Ok(None)};let name=format!("maker_particle3_path_{id}");
    setup.push_str(&format!("  MakerParticleStream3D {name}={};\n",resolve(c)?));Ok(Some(name))
}
pub(super) fn bind_consumer(id:NodeId,m:&Module,vars:&Vars,setup:&mut String,path:Option<&str>)->Result<Option<String>,String>{
    let Some(path)=path else{return Ok(None)};
    let (result,template)=match m.id.as_str(){
        BEZIER=>("MakerBezierParticles","maker_particle3_draw({position},{particle_path},{yaw},{pitch},{start_color},{end_color},{background})"),
        SPHERES=>("MakerB354AnimatedSmoothSphereUnionField3D","maker_particle3_union({position},{particle_path},{radius_multiplier},{union_smoothing})"),
        ROTATE|ENVELOPE=>return Ok(None),_=>return Err(tr("maker.particle3.invalid"))
    };
    let mut vars=vars.clone();vars.insert("particle_path".into(),path.into());let name=format!("maker_particle3_result_{id}");
    setup.push_str(&format!("  {result} {name}={};\n",super::substitute(template,&vars)?));Ok(Some(name))
}
pub(crate) fn capacity(graph:&Graph,mut id:NodeId)->u64{
    let mut seen=HashSet::new();
    while seen.insert(id){
        let Some(n)=graph.node(id)else{return 64};
        if let Some(c)=input_wire(graph,id){id=c.from;continue}
        let (key,max)=match n.module_id.as_str(){BEZIER=>("count",64),SPHERES=>("sphere_count",32),_=>return 64};
        return n.parameters.get(key).and_then(|v|v.as_f64()).filter(|v|v.is_finite()).unwrap_or(max as f64).round().clamp(1.0,max as f64) as u64
    }
    64
}

// Batch 2C: fixed, current-frame spatial preparation. Analytic and stream
// records are deliberately separate; their historical arithmetic differs.
// The catalog, graph semantics and third-party formats remain untouched.
const BEZIER_CACHE_PARAMS:&[&str]=&["count","radius","speed","spread","mode","yaw","pitch"];
const SPHERE_CACHE_PARAMS:&[&str]=&["sphere_count","minimum_radius","maximum_radius","distribution_width","distribution_height","distribution_depth","motion_amplitude","animation_speed","speed_variation","union_smoothing","motion_pattern","seed"];
const BEZIER_CACHE_ANCHORS:&[(&str,&str)]=&[("time","u_time"),("a","vec3(-0.35, -0.11, -0.13)"),("b","vec3(-0.32, 0.67, 0.25)"),("c","vec3(0.27, -0.58, -0.24)"),("d","vec3(0.36, 0.15, 0.12)")];
const SPHERE_CACHE_ANCHORS:&[(&str,&str)]=&[("center","vec3(0.0)"),("time_offset","0.0"),("radius_multiplier","1.0")];

pub(super) fn cache_producer(graph:&Graph)->Option<&Node>{
    use sha2::{Sha256,Digest};
    if !graph.nodes.iter().any(|n|matches!(n.module_id.as_str(),BEZIER|SPHERES))||resources::active(graph){return None}
    let reachable=graph.output_reachable_ids();
    if super::particles2d::active_in(graph,&reachable){return None}
    let mut producer=None;
    for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)){
        let m=n.resolved_definition()?;
        if m.trust!=Trust::Official||super::is_multipass_module(&m.id)||m.helpers.contains("iChannel")
            ||m.glsl_outputs.iter().any(|s|s.contains("iChannel"))||m.inputs.iter().any(|p|p.default.contains("iChannel")){return None}
        if !matches!(m.id.as_str(),BEZIER|SPHERES)||input_wire(graph,n.id).is_some(){continue}
        if producer.is_some(){return None}
        let (params,anchors,hash,count_key,minimum)=if m.id==BEZIER{
            (BEZIER_CACHE_PARAMS,BEZIER_CACHE_ANCHORS,"433ec7d6303a6ee712028ff57b4f0da987bf8e2a4a52bb4be7a9242bb4974c5d","count",32)
        }else{
            (SPHERE_CACHE_PARAMS,SPHERE_CACHE_ANCHORS,"088e4bf84140c08c9be0020884a234e6a107e4ace7d142954b3eb232b5b37d1c","sphere_count",16)
        };
        if format!("{:x}",Sha256::digest(m.helpers.as_bytes()))!=hash{return None}
        for (id,default) in anchors{
            let i=m.inputs.iter().position(|p|p.id==*id&&p.default==*default)?;
            if graph.input_connection(n.id,i).is_some(){return None}
        }
        if m.id==BEZIER&&super::curves3d::input_wires(graph,n.id)[0].is_some(){return None}
        for key in params{
            let p=m.parameters.iter().find(|p|p.id==*key)?;
            let v=n.parameters.get(*key)?.as_f64()? as f32;
            if !v.is_finite()||(if p.ty=="choice"{v.fract()!=0.0||v<0.0||v>=p.options.len() as f32}else{v<p.min||v>p.max}){return None}
        }
        let count=n.parameters.get(count_key)?.as_f64()? as f32;
        if (count+0.5).floor()<minimum as f32||(m.id==SPHERES&&count.fract()==0.5){return None}
        producer=Some(n);
    }
    let p=producer?;
    for c in graph.connections.iter().filter(|c|reachable.contains(&c.from)&&reachable.contains(&c.to)){
        if graph.node(c.from).and_then(Node::resolved_definition).and_then(output_slot)==Some(c.from_port)
            && (c.from!=p.id||!matches!(graph.node(c.to)?.module_id.as_str(),BEZIER|SPHERES)){return None}
        // Ordinary callable evaluations can rebind a disconnected object
        // anchor to the sample position. This is not a fixed world-space
        // emitter. Preserve that historical behavior without a useless pass.
        if c.from==p.id&&Some(c.from_port)!=output_slot(p.resolved_definition()?){
            let target=graph.node(c.to)?;
            if p.callable_output_index()==Some(c.from_port)
                ||super::deferred_input(&target.module_id,c.to_port)
                ||(target.module_id=="screenshaver.fields.sdf_raymarch"&&c.to_port<2){return None}
        }
    }
    Some(p)
}
pub(crate) fn cache_fixed_work(graph:&Graph)->u64{
    if super::particles2d::cache_producer(graph).is_some(){return 0}
    cache_producer(graph).map_or(0,|node|{
        let lanes=u64::from(bin_analytic(graph,node))+u64::from(bin_stream_reader(graph,node).is_some());
        256*2*256+if lanes>0{
            let key=if node.module_id==BEZIER{"count"}else{"sphere_count"};
            let n=(super::particle_bins::number(node,key).unwrap_or(64.0)+0.5).floor() as u64;
            super::particle_bins::fixed_work(n,lanes)
        }else{0}
    })
}

const CACHE_UNIFORMS:&str=r#"
#ifdef MAKER_IFP_USE_CACHE
uniform sampler2D iChannel0;
uniform bool screenshaverParticleCacheReady;
bool maker_spatial_cache_ready(float t){
    return screenshaverParticleCacheReady&&!isnan(t)&&!isinf(t)&&t==iTime&&all(equal(textureSize(iChannel0,0),ivec2(256,2)));
}
#endif
"#;
const BEZIER_CACHE_PASS:&str=r#"
float maker_spatial_safe(float x){return isnan(x)||isinf(x)?0.0:clamp(x,-10000.0,10000.0);}
void main(){
    int xIndex=int(gl_FragCoord.x),row=int(gl_FragCoord.y);
    bool stream=xIndex>=64;
    int i=stream?xIndex-64:xIndex;
    int countValue=int(clamp(floor(count+0.5),1.0,64.0));
    if(i>=countValue){fragColor=vec4(0.0);return;}
    vec3 a=vec3(-0.35,-0.11,-0.13),b=vec3(-0.32,0.67,0.25),c=vec3(0.27,-0.58,-0.24),d=vec3(0.36,0.15,0.12);
    int md=int(clamp(floor(mode+0.5),0.0,2.0));bool closedPath=md==2;
    int steps=closedPath?24:12;
    float arc[25];
    arc[0]=0.0;
    vec3 previous=a;
    for (int i=1; i<=24; ++i) {
        if (i>steps) break;
        vec3 next=maker_bezier_path(a,b,c,d,float(i)/12.0,closedPath);
        arc[i]=arc[i-1]+length(next-previous);
        previous=next;
    }
    float total=maker_bezier_arc_entry(arc,steps);
    float id=float(i);
    float time=stream&&(isnan(iTime)||isinf(iTime))?0.0:iTime;
    float clock=fract(time*speed+id/float(countValue)+0.125);
    float progress=md==1?1.0-abs(2.0*clock-1.0):clock;
        float target=progress*total;
        int lo=0,hi=steps;
        for(int j=0;j<5;++j) {
            if(hi-lo<=1) break;
            int mid=(lo+hi)/2;
            if(maker_bezier_arc_entry(arc,mid)<=target) lo=mid; else hi=mid;
        }
        float arcLo=maker_bezier_arc_entry(arc,lo),arcHi=maker_bezier_arc_entry(arc,hi);
        float f=clamp((target-arcLo)/max(arcHi-arcLo,1e-6),0.0,1.0);
        float t=(float(lo)+f)/12.0;
        vec3 point=maker_bezier_path(a,b,c,d,t,closedPath);
        if(spread>0.0) {
            vec3 tangent=t<=1.0
                ? maker_bezier_tangent(a,b,c,d,t)
                : maker_bezier_tangent(d,2.0*d-c,2.0*a-b,a,t-1.0);
            float angle=id*2.39996323;
            vec3 direction=normalize(vec3(cos(angle),sin(angle),cos(angle*1.61)));
            // Project the fixed offset onto the tangent plane. Soften it at
            // stationary points to keep it continuous even for coincident handles.
            float lengthSquared=dot(tangent,tangent);
            vec3 lateral=(direction*lengthSquared-tangent*dot(direction,tangent))
                         / (lengthSquared+1e-7);
            float radial=spread*sqrt(fract(id*0.618033989+0.38));
            point+=radial*lateral;
        }
    float ramp=closedPath?1.0-abs(t-1.0):progress;
    float opacity=md==0?smoothstep(0.0,0.075,progress)*(1.0-smoothstep(0.925,1.0,progress)):1.0;
    if(stream){
        // Stream uses a different lateral expression and clamps its position/radius.
        vec3 p=maker_bezier_path(a,b,c,d,t,closedPath);
        if(spread>0.0){
            vec3 tangent=t<=1.0?maker_bezier_tangent(a,b,c,d,t):maker_bezier_tangent(d,2.0*d-c,2.0*a-b,a,t-1.0);
            float angle=id*2.39996323;
            vec3 direction=normalize(vec3(cos(angle),sin(angle),cos(angle*1.61)));
            float n=dot(tangent,tangent);
            p+=spread*sqrt(fract(id*0.618033989+0.38))*(direction*n-tangent*dot(direction,tangent))/(n+1e-7);
        }
        p=vec3(maker_spatial_safe(p.x),maker_spatial_safe(p.y),maker_spatial_safe(p.z));
        float r=max(0.0001,radius*(0.73+0.27*fract(id*0.754877666+0.44)));
        fragColor=row==0?vec4(p,r):vec4(opacity,1.0,clamp(ramp,0.0,1.0),id);
    }else{
        float x=radians(yaw),y=radians(pitch);
        vec2 yawCS=vec2(cos(x),sin(x)),pitchCS=vec2(cos(y),sin(y));
        vec3 p=maker_bezier_view(point,yawCS,pitchCS);
        float perspective=2.8/max(1.1,2.8-p.z);
        float r=radius*perspective*(0.73+0.27*fract(id*0.754877666+0.44));
        fragColor=row==0?vec4(p.xy*perspective,p.z,r):vec4(opacity,ramp,0.0,0.0);
    }
}

"#;
const SPHERE_CACHE_PASS:&str=r#"
void main(){
    int xIndex=int(gl_FragCoord.x),row=int(gl_FragCoord.y);
    bool stream=xIndex>=64;
    int j=stream?xIndex-64:xIndex,n=int(clamp(round(sphere_count),1.,32.));
    if(j>=n){fragColor=vec4(0.0);return;}
    float f=float(j)+seed*37.1;
    vec3 h=fract(sin(vec3(f*19.17+1.,f*73.29+2.,f*41.73+3.))*19341.17);
    float a=6.2831853*h.x;
    float t;
    if(stream){
        float w=animation_speed*(1.0+speed_variation*(2.0*h.z-1.0));
        t=(isnan(iTime)||isinf(iTime)?0.0:iTime)*w;
    }else{
        t=(iTime+0.0)*animation_speed*(1.+speed_variation*(2.*h.z-1.));
    }
    vec3 m=motion_pattern<.5?sin(vec3(t,1.3*t,.7*t)+6.2831853*h):(motion_pattern<1.5?vec3(cos(a+t),sin(a+t),0.):vec3(0.,sin(a+t),0.));
    vec3 c=vec3(0.0)+(h-.5)*vec3(distribution_width,distribution_height,distribution_depth)+motion_amplitude*m;
    float r=max(.0001,mix(minimum_radius,maximum_radius,h.y)*abs(1.0));
    fragColor=row==0?vec4(c,r):vec4(1.,1.,float(j)/max(float(n-1),1.0),float(j));
}

"#;
const BEZIER_CACHE_WRAPPER:&str=r#"
#ifdef MAKER_IFP_USE_CACHE
#undef maker_bezier_particles
MakerBezierParticles maker_bezier_particles(vec2 position,float time,vec3 a,vec3 b,vec3 c,vec3 d,
        float countValue,float radius,float speed,float spread,float travelMode,float yaw,float pitch,
        vec3 startColor,vec3 endColor,vec3 background) {
    if(!maker_spatial_cache_ready(time) || a!=vec3(-0.35,-0.11,-0.13) || b!=vec3(-0.32,0.67,0.25)
        || c!=vec3(0.27,-0.58,-0.24) || d!=vec3(0.36,0.15,0.12))
        return maker_bezier_particles_analytic(position,time,a,b,c,d,countValue,radius,speed,spread,travelMode,yaw,pitch,startColor,endColor,background);
    int mode=int(clamp(floor(travelMode+0.5),0.0,2.0));
    bool closedPath=mode==2;
    float x=radians(yaw),y=radians(pitch);
    vec2 yawCS=vec2(cos(x),sin(x)),pitchCS=vec2(cos(y),sin(y));
    int count=int(clamp(floor(countValue+0.5),1.0,64.0));
    float aa=0.75/max(u_resolution.y,1.0);
    // A cubic stays inside the convex hull of its control points.
    vec3 points[6];
    points[0]=a; points[1]=b; points[2]=c; points[3]=d;
    points[4]=2.0*d-c; points[5]=2.0*a-b;
    vec3 lower=maker_bezier_view(a,yawCS,pitchCS),upper=lower;
    for(int i=1;i<6;++i) { if (!closedPath && i>=4) break;
        vec3 p=maker_bezier_view(points[i],yawCS,pitchCS);
        lower=min(lower,p);
        upper=max(upper,p);
    }
    lower-=spread;
    upper+=spread;
    float minScale=2.8/max(1.1,2.8-lower.z);
    float maxScale=2.8/max(1.1,2.8-upper.z);
    float margin=radius*maxScale+aa;
    vec2 loScreen=min(lower.xy*minScale,lower.xy*maxScale)-margin;
    vec2 hiScreen=max(upper.xy*minScale,upper.xy*maxScale)+margin;
    if(any(lessThan(position,loScreen)) || any(greaterThan(position,hiScreen))) {
        return MakerBezierParticles(background,0.0);
    }

    float nearest=-1e10, coverage=0.0;
    vec3 ink=vec3(0.0);
    for(int i=0;i<64;++i){
        if(i>=count)break;
        vec4 rec=texelFetch(iChannel0,ivec2(i,0),0);
        vec2 appearance=texelFetch(iChannel0,ivec2(i,1),0).xy;
        vec2 delta=position-rec.xy;
        float r=rec.w;
        float distanceSquared=dot(delta,delta);
        if(distanceSquared>(r+aa)*(r+aa)) continue;
        float lit=sqrt(max(0.0,1.0-distanceSquared/max(r*r,1e-10)));
        float depth=rec.z+lit*r;
        float visibility=1.0-smoothstep(max(0.0,r-aa),r+aa,sqrt(distanceSquared));
        if(mode==0) visibility*=appearance.x;
        if(visibility<=0.0 || depth<=nearest) continue;
        nearest=depth;
        coverage=visibility;
        ink=mix(startColor,endColor,appearance.y)*(0.64+0.38*lit)+0.14*lit*lit*lit;
    }
    return MakerBezierParticles(mix(background,ink,coverage),coverage);
}

#endif
"#;
const SPHERE_CACHE_WRAPPER:&str=r#"
#ifdef MAKER_IFP_USE_CACHE
#undef maker_b354_animated_smooth_sphere_union_field_3d
MakerB354AnimatedSmoothSphereUnionField3D maker_b354_animated_smooth_sphere_union_field_3d(vec3 position,vec3 center,float time_offset,float radius_multiplier,float sphere_count,float minimum_radius,float maximum_radius,float distribution_width,float distribution_height,float distribution_depth,float motion_amplitude,float animation_speed,float speed_variation,float union_smoothing,float motion_pattern,float seed,float tm){
if(!maker_spatial_cache_ready(tm)||center!=vec3(0.0)||time_offset!=0.0||radius_multiplier!=1.0)
    return maker_b354_animated_smooth_sphere_union_field_3d_analytic(position,center,time_offset,radius_multiplier,sphere_count,minimum_radius,maximum_radius,distribution_width,distribution_height,distribution_depth,motion_amplitude,animation_speed,speed_variation,union_smoothing,motion_pattern,seed,tm);
int n=int(clamp(round(sphere_count),1.,32.));float field=1e20,nearv=1e20,idx=0.,br=0.;vec3 bc=center;
for(int j=0;j<32;j++){
    if(j>=n)break;
    vec4 rec=texelFetch(iChannel0,ivec2(j,0),0);
    vec3 c=rec.xyz;float r=rec.w,d=length(position-c)-r;if(d<nearv){nearv=d;idx=float(j);bc=c;br=r;}float k=union_smoothing;if(j==0||k<1e-6)field=min(field,d);else{float h2=max(k-abs(field-d),0.)/k;field=min(field,d)-.25*k*h2*h2;}}return MakerB354AnimatedSmoothSphereUnionField3D(field,nearv,idx,bc,br,1.-step(0.,field));
}
#endif
"#;
const BEZIER_CACHE_READER:&str=r#"
#ifdef MAKER_IFP_USE_CACHE
MakerBezierParticles maker_spatial_cached_draw(vec2 position,int count,float yaw,float pitch,vec3 startColor,vec3 endColor,vec3 background){
    float x=radians(yaw),y=radians(pitch),aa=0.75/max(u_resolution.y,1.0);
    vec2 yawCS=vec2(cos(x),sin(x)),pitchCS=vec2(cos(y),sin(y));
    float nearest=-1e20,coverage=0.0;vec3 ink=vec3(0.0);
    for(int i=0;i<64;++i){
        if(i>=count)break;
        vec4 rec=texelFetch(iChannel0,ivec2(i+64,0),0),appearance=texelFetch(iChannel0,ivec2(i+64,1),0);if(appearance.x<=0.0)continue;
        vec3 p=maker_bezier_view(rec.xyz,yawCS,pitchCS);
        float scale=2.8/max(1.1,2.8-p.z),r=max(rec.w*scale,1e-5);
        vec2 d=position-p.xy*scale;float q=dot(d,d);
        if(q>(r+aa)*(r+aa))continue;
        float lit=sqrt(max(0.0,1.0-q/max(r*r,1e-10))),depth=p.z+lit*r;
        float visibility=appearance.x*(1.0-smoothstep(max(0.0,r-aa),r+aa,sqrt(q)));
        if(visibility<=0.0||depth<=nearest)continue;
        nearest=depth;coverage=visibility;
        ink=appearance.y*(mix(startColor,endColor,appearance.z)*(0.64+0.38*lit)+0.14*lit*lit*lit);
    }
    return MakerBezierParticles(mix(background,ink,coverage),coverage);
}
#endif
"#;
const SPHERE_CACHE_READER:&str=r#"
#ifdef MAKER_IFP_USE_CACHE
MakerB354AnimatedSmoothSphereUnionField3D maker_spatial_cached_union(vec3 p,int count,float multiplier,float smoothing){
    float field=1e20,nearest=1e20,idx=-1.0,br=0.0;vec3 bc=vec3(0.0);
    for(int i=0;i<64;++i){
        if(i>=count)break;
        vec4 rec=texelFetch(iChannel0,ivec2(i+64,0),0),appearance=texelFetch(iChannel0,ivec2(i+64,1),0);if(appearance.x<=1e-6)continue;
        // Solid geometry has no alpha: fade volume, not distance values.
        float r=max(0.0001,rec.w*abs(multiplier)*pow(clamp(appearance.x,0.0,1.0),1.0/3.0));
        float d=length(p-rec.xyz)-r;
        if(d<nearest){nearest=d;idx=appearance.w;bc=rec.xyz;br=r;}
        float k=smoothing;
        if(field>1e19||k<1e-6)field=min(field,d);else{float h=max(k-abs(field-d),0.0)/k;field=min(field,d)-0.25*k*h*h;}
    }
    return MakerB354AnimatedSmoothSphereUnionField3D(field,nearest,idx,bc,br,1.0-step(0.0,field));
}
#endif
"#;

// The narrowly audited substitution also covers callable function bodies.
// Declarations can begin after an opening brace on the same line, so match
// entire semicolon-terminated statements rather than whole lines.
fn cache_stream_source(graph:&Graph,node:&Node,image:&str)->Option<String>{
    let reachable=graph.output_reachable_ids();
    let a=node.id;
    let port=output_slot(node.resolved_definition()?)?;
    let name=format!("v{a}_p{port}");
    let callable=format!("maker_callable_{a}_{port}(maker_position)");
    let consumers:Vec<_>=graph.connections.iter().filter(|c|c.from==a&&c.from_port==port&&reachable.contains(&c.to)).map(|c|c.to).collect();
    if consumers.is_empty(){return None}
    let mut src=image.to_owned();
    let mut flat_uses=0;
    let (key,max)=if node.module_id==BEZIER{("count",64)}else{("sphere_count",32)};
    let v=node.parameters.get(key)?.as_f64()? as f32;
    let count=(if node.module_id==BEZIER{(v+0.5).floor()}else{v.round()}).clamp(1.0,max as f32) as u32;
    // GLSL's round permits either choice at a half-integer; don't change it
    // for the sphere stream (the prepass and original must agree).
    if node.module_id==SPHERES&&(node.parameters.get(key)?.as_f64()? as f32).fract()==0.5{return None}
    let mut draw=false;let mut union=false;
    for b in consumers{
        let path=format!("maker_particle3_path_{b}");
        let flat=format!("  MakerParticleStream3D {path}={name};");
        let nested=format!("  MakerParticleStream3D {path}={callable};");
        let nflat=image.matches(&flat).count();let nnested=image.matches(&nested).count();
        let n=nflat+nnested;
        if n==0||image.matches(&path).count()!=2*n{return None}
        flat_uses+=nflat;
        let (ty,old_fn,new_fn)=match graph.node(b)?.module_id.as_str(){
            BEZIER=>{draw=true;("MakerBezierParticles","maker_particle3_draw","maker_spatial_cached_draw")},
            SPHERES=>{union=true;("MakerB354AnimatedSmoothSphereUnionField3D","maker_particle3_union","maker_spatial_cached_union")},
            _=>return None
        };
        let stem=format!("  {ty} maker_particle3_result_{b}={old_fn}(");
        let old:Vec<_>=image.match_indices(&stem).map(|(i,_)|{
            let tail=&image[i..];tail.find(';').map(|end|&tail[..=end])
        }).collect::<Option<Vec<_>>>()?;
        if old.len()!=n{return None}
        for statement in old.into_iter().collect::<HashSet<_>>(){
            if statement.matches(&format!(",{path},")).count()!=1{return None}
            let new=statement.replacen(&format!("{old_fn}("),&format!("{new_fn}("),1).replacen(&format!(",{path},"),&format!(",{count},"),1);
            src=src.replace(statement,&format!("\n#ifdef MAKER_IFP_USE_CACHE\n{new}\n#else\n{statement}\n#endif\n"));
        }
        for bind in [&flat,&nested]{
            src=src.replace(bind,&format!("\n#ifndef MAKER_IFP_USE_CACHE\n{bind}\n#endif\n"));
        }
    }
    let stem=format!("  MakerParticleStream3D {name}=");
    if flat_uses>0{
        if image.matches(&name).count()!=flat_uses+1||image.matches(&stem).count()!=1{return None}
        let start=image.find(&stem)?;let tail=&image[start..];let emit=&tail[..=tail.find(';')?];
        if !emit.contains(if node.module_id==BEZIER{"maker_particle3_bezier("}else{"maker_particle3_spheres("}){return None}
        src=src.replacen(emit,&format!("\n#ifndef MAKER_IFP_USE_CACHE\n{emit}\n#endif\n"),1);
    }else if image.contains(&name){return None}
    for (used,helper,reader) in [(draw,BEZIER_GLSL,BEZIER_CACHE_READER),(union,SPHERES_GLSL,SPHERE_CACHE_READER)]{
        if used{
            if src.matches(helper).count()!=1{return None}
            src=src.replacen(helper,&format!("{helper}{reader}"),1);
        }
    }
    Some(src)
}
// The projected sphere/disc kernels have finite support, unlike the
// distance/metadata and smooth union outputs. Only optimize the former.
fn bin_stream_reader<'a>(graph:&'a Graph,node:&Node)->Option<&'a Node>{
    use super::particle_bins as bins;
    let reachable=graph.output_reachable_ids();
    let port=output_slot(node.resolved_definition()?)?;
    let reader=graph.connections.iter().filter(|c|c.from==node.id&&c.from_port==port&&reachable.contains(&c.to))
        .filter_map(|c|graph.node(c.to)).filter(|n|n.module_id==BEZIER).min_by_key(|n|n.id)?;
    bins::number(reader,"yaw")?;bins::number(reader,"pitch")?;
    let r=if node.module_id==BEZIER{bins::number(node,"radius")?}
        else{bins::number(node,"minimum_radius")?.max(bins::number(node,"maximum_radius")?)};
    if r>=0.35{return None}
    Some(reader)
}
fn bin_analytic(graph:&Graph,node:&Node)->bool{
    let reachable=graph.output_reachable_ids();
    node.module_id==BEZIER&&super::particle_bins::number(node,"radius").is_some_and(|r|r<0.35)
        &&graph.connections.iter().any(|c|c.from==node.id&&reachable.contains(&c.to)
             &&Some(c.from_port)!=node.resolved_definition().and_then(output_slot))
}
const SPATIAL_BIN_PASS:&str=r#"
vec3 maker_bins_view(vec3 p,vec2 yaw,vec2 pitch){
 p.xz=mat2(yaw.x,yaw.y,-yaw.y,yaw.x)*p.xz;
 p.yz=mat2(pitch.x,pitch.y,-pitch.y,pitch.x)*p.yz;
 return p;
}
void main(){
 int first,lane;vec2 tile;maker_bins_address(first,lane,tile);
 uvec4 mask=uvec4(0u);
 if(first!=0||(lane==0&&!analytic)||(lane==1&&!streamed)){fragColor=vec4(0.0);return;}
 float x=radians(stream_yaw),y=radians(stream_pitch);
 vec2 yawCS=vec2(cos(x),sin(x)),pitchCS=vec2(cos(y),sin(y));
 // Height >=32 is required by the runtime; this margin includes the
 // largest possible AA width 0.75/32 and conservative floating slack.
 for(int i=0;i<64;++i){
  if(i>=n)break;
  vec4 rec=texelFetch(iChannel0,ivec2(i+lane*64,0),0);
  vec2 center=rec.xy;float r=rec.w;
  if(lane==1){
   vec3 p=maker_bins_view(rec.xyz,yawCS,pitchCS);
   float scale=2.8/max(1.1,2.8-p.z);
   center=p.xy*scale;r=max(rec.w*scale,1e-5);
  }
  if(!maker_bins_overlap(tile-center,vec2(r+0.75/32.0)))continue;
  mask[i/16]|=1u<<uint(i%16);
 }
 fragColor=vec4(mask);
}
"#;
fn add_spatial_bins(graph:&Graph,node:&Node,image:&str,manifest:&mut serde_json::Value)->Option<String>{
    use super::particle_bins as bins;
    let analytic=bin_analytic(graph,node);
    let reader=bin_stream_reader(graph,node);
    if !analytic&&reader.is_none(){return None}
    let mut image=image.to_owned();
    if analytic{
        let changed=bins::indexed_loop(BEZIER_CACHE_WRAPPER,"for(int i=0;i<64;++i){","position",0,1,"true")?;
        if image.matches(BEZIER_CACHE_WRAPPER).count()!=1{return None}
        image=image.replacen(BEZIER_CACHE_WRAPPER,&changed,1);
    }
    let(yaw,pitch)=if let Some(reader)=reader{
        let yaw=bins::literal(reader,"yaw")?;let pitch=bins::literal(reader,"pitch")?;
        let guard=format!("yaw=={yaw}&&pitch=={pitch}");
        let changed=bins::indexed_loop(BEZIER_CACHE_READER,"for(int i=0;i<64;++i){","position",1,1,&guard)?;
        if image.matches(BEZIER_CACHE_READER).count()!=1{return None}
        image=image.replacen(BEZIER_CACHE_READER,&changed,1);
        (yaw,pitch)
    }else{("0.0".into(),"0.0".into())};
    let count=if node.module_id==BEZIER{
        format!("int(clamp(floor({}+0.5),1.,64.))",bins::literal(node,"count")?)
    }else{
        format!("int(clamp(round({}),1.,32.))",bins::literal(node,"sphere_count")?)
    };
    let streamed=reader.is_some();
    let prep=format!("{}\nconst bool analytic={analytic},streamed={streamed};\nconst int n={count};\nconst float stream_yaw={yaw},stream_pitch={pitch};\n{}",bins::PREP_HEADER,SPATIAL_BIN_PASS);
    bins::augment(image,"uniform float iTime;\n",prep,manifest)
}

pub(super) fn cache_source(graph:&Graph,node:&Node,ordinary:&str)->Option<String>{
    cache_source_impl(graph,node,ordinary,true)
}
fn cache_source_impl(graph:&Graph,node:&Node,ordinary:&str,enable_bins:bool)->Option<String>{
    use crate::compile_shader::multipass as mp;
    if ordinary.contains(mp::MARKER)||ordinary.lines().any(|l|{
        let l=l.trim();l.starts_with("uniform ")&&l!="uniform float iTime;"&&l!="uniform vec3 iResolution;"
    }){return None}
    let m=node.resolved_definition()?;
    let helper=super::particle_module_helpers(m);
    let (params,body,entry,wrapper)=if node.module_id==BEZIER{
        (BEZIER_CACHE_PARAMS,BEZIER_CACHE_PASS,"maker_bezier_particles",BEZIER_CACHE_WRAPPER)
    }else{
        (SPHERE_CACHE_PARAMS,SPHERE_CACHE_PASS,"maker_b354_animated_smooth_sphere_union_field_3d",SPHERE_CACHE_WRAPPER)
    };
    let mut pass="#version 330 core\nuniform float iTime;\nout vec4 fragColor;\n".to_owned();
    for key in params{
        let value=super::export_float(node.parameters.get(*key)).ok()?;
        pass.push_str(&format!("const float {key} = {value};\n"));
    }
    if node.module_id==BEZIER{pass.push_str(helper.split_once("struct MakerBezierParticles")?.0);}
    pass.push_str(body);
    if ordinary.matches(helper.as_ref()).count()!=1{return None}
    let reachable=graph.output_reachable_ids();
    let uses_analytic=graph.connections.iter().any(|c|c.from==node.id&&reachable.contains(&c.to)&&Some(c.from_port)!=output_slot(m));
    let mut image=ordinary.to_owned();
    if uses_analytic{
        // Also catch indirect callable use through another field. The
        // producer's synthetic callable port is mapped to a legacy scalar
        // output by the compiler, so audit every conventional definition.
        if (0..m.outputs.len()).any(|port|ordinary.contains(&format!("maker_callable_{}_{}(",node.id,port))){return None}
        // If the same type also receives the stream, its analytic helper
        // must never be invoked with different parameters. Readers bypass it.
        let wrapped=format!("#ifdef MAKER_IFP_USE_CACHE\n#define {entry} {entry}_analytic\n#endif\n{helper}{wrapper}");
        image=image.replacen(helper.as_ref(),&wrapped,1);
    }
    let anchor="uniform float iTime;\n";
    if image.matches(anchor).count()!=1{return None}
    image=image.replacen(anchor,&format!("{anchor}{CACHE_UNIFORMS}"),1);
    if active_in(graph,&reachable){image=cache_stream_source(graph,node,&image)?;}
    let mut manifest=serde_json::json!({"spatial":true,"buffers":[{"source":pass,"size":[256,2],"channels":[null,null,null,null]}],"image":[{"buffer":0,"previous":false},null,null,null]});
    if enable_bins{if let Some(indexed)=add_spatial_bins(graph,node,&image,&mut manifest){image=indexed;}}
    image.push_str(mp::PARTICLE_CACHE_MARKER);image.push('\n');image.push_str(mp::MARKER);image.push_str(&manifest.to_string());image.push('\n');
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
    fn port(g:&Graph,n:NodeId,id:&str,input:bool)->usize{
        let n=g.node(n).unwrap();
        (0..if input{n.input_count()}else{n.output_count()}).find(|&i|if input{n.input_port(i)}else{n.output_port(i)}.unwrap().id==id).unwrap()
    }
    fn wire(g:&mut Graph,a:NodeId,o:&str,b:NodeId,i:&str){let f=port(g,a,o,false);let t=port(g,b,i,true);g.connect(a,f,b,t).unwrap();}
    fn stream(g:&mut Graph,a:NodeId,b:NodeId){wire(g,a,OUT.id,b,IN.id);}
    fn draw()->(Graph,NodeId,NodeId,NodeId){
        let mut g=init();let a=add(&mut g,BEZIER,0.,0.);
        let e=add(&mut g,ENVELOPE,300.,0.);let r=add(&mut g,ROTATE,600.,0.);let b=add(&mut g,BEZIER,900.,0.);
        let out=g.nodes[0].id;g.node_mut(out).unwrap().pos=[1200.,0.];
        set(&mut g,a,"count",json!(24));set(&mut g,a,"radius",json!(0.033));set(&mut g,a,"speed",json!(0.23));set(&mut g,a,"spread",json!(0.045));
        set(&mut g,e,"fade_start",json!(0.6));set(&mut g,e,"fade_end",json!(0.94));
        set(&mut g,r,"speed_y",json!(-46.0));set(&mut g,r,"speed_x",json!(24.0));set(&mut g,r,"angle_z",json!(19.0));
        set(&mut g,b,"start_color",json!([0.08,0.85,1.0]));set(&mut g,b,"end_color",json!([1.0,0.28,0.14]));
        stream(&mut g,a,e);stream(&mut g,e,r);stream(&mut g,r,b);wire(&mut g,b,"color",out,"color");
        (g,a,e,b)
    }
    fn geometry()->(Graph,NodeId,NodeId){
        let mut g=init();let a=add(&mut g,SPHERES,0.,0.);let r=add(&mut g,ROTATE,300.,0.);
        let b=add(&mut g,SPHERES,600.,0.);let ray=add(&mut g,"screenshaver.fields.sdf_raymarch",900.,0.);
        let out=g.nodes[0].id;g.node_mut(out).unwrap().pos=[1200.,0.];
        for (k,x) in [("sphere_count",7.),("minimum_radius",0.13),("maximum_radius",0.19),("distribution_width",0.85),("distribution_height",0.7),("distribution_depth",0.65),("motion_amplitude",0.15),("animation_speed",0.7)]{set(&mut g,a,k,json!(x));}
        set(&mut g,r,"speed_y",json!(32.0));set(&mut g,b,"union_smoothing",json!(0.12));
        set(&mut g,ray,"speed",json!(0.0));set(&mut g,ray,"max_distance",json!(8.0));
        stream(&mut g,a,r);stream(&mut g,r,b);wire(&mut g,b,"smooth_union_field",ray,"distance");wire(&mut g,ray,"color",out,"color");
        (g,a,b)
    }
    fn curve()->Graph{
        let mut g=init();let c=add(&mut g,"screenshaver.fields.viviani_curve_field_3d",0.,0.);
        let a=add(&mut g,BEZIER,300.,0.);let b=add(&mut g,BEZIER,600.,0.);let out=g.nodes[0].id;
        set(&mut g,c,"radius",json!(0.35));set(&mut g,a,"mode",json!(2));set(&mut g,a,"count",json!(32));set(&mut g,a,"radius",json!(0.022));set(&mut g,a,"speed",json!(-0.23));set(&mut g,a,"spread",json!(0.0));
        wire(&mut g,c,"curve_stream3d",a,"curve_path3d");stream(&mut g,a,b);wire(&mut g,b,"color",out,"color");g.node_mut(out).unwrap().pos=[900.,0.];g
    }
    fn mixed_dimensions()->Graph{
        let (mut g,_,e,b)=draw();
        let a2=add(&mut g,super::super::particles2d::STREAK,0.,440.);
        let b2=add(&mut g,super::super::particles2d::FLOATING,600.,440.);
        let gradient=add(&mut g,"screenshaver.color.linear_rgb_gradient",900.,440.);
        let blend=add(&mut g,"screenshaver.compositing.masked_color_blend",1200.,240.);
        let out=g.nodes[0].id;
        set(&mut g,a2,"density",json!(12));set(&mut g,a2,"width",json!(0.02));
        wire(&mut g,a2,"particles_out2d",e,"particles_in2d");wire(&mut g,e,"particles_out2d",b2,"particles_in2d");
        wire(&mut g,b2,"combined",gradient,"value");g.disconnect_input(out,0);
        wire(&mut g,b,"color",blend,"color_a");wire(&mut g,gradient,"color",blend,"color_b");wire(&mut g,blend,"color",out,"color");
        g
    }
    fn check(g:&Graph)->String{
        g.validate_renderable().unwrap();let s=fragment_source_for_file_export(g,"",ExportFormat::Native).unwrap();assert!(s.contains("struct MakerParticleStream3D"));
        let (_,r)=crate::preprocess_shader::analyze_native_shader(&s);assert!(r.is_empty(),"{r:?}");
        let saved=crate::maker::project_graph_to_wire(g);let restored=crate::maker::project_graph_from_wire(&saved).unwrap();assert_eq!(restored.connections,g.connections);
        assert_eq!(fragment_source(g).unwrap(),fragment_source(&restored).unwrap());crate::maker_ui::safety_work(g).unwrap();s
    }
    fn example(g:&Graph,name:&str){
        let s=check(g);assert!(!resources::active(g));assert!(!s.contains("Screenshaver-Multipass-v1:"));
        if let Some(path)=std::env::var_os("MAKER_RESOURCE_TEST_DIR"){
            let dir=std::path::Path::new(&path);
            std::fs::write(dir.join(format!("{name}.glsl")),s).unwrap();
            std::fs::write(dir.join(format!("{name}.smprj")),serde_json::to_string_pretty(&json!({"format":"screenshaver-maker-project","version":1,"graph":crate::maker::project_graph_to_wire(g)})).unwrap()).unwrap();
        }
    }
    fn spatial_cache_graph(source:&str,reader:Option<&str>,mode:u32,speed:f32,raymarch:bool)->(Graph,NodeId){
        let mut g=init();let a=add(&mut g,source,0.,0.);
        if source==BEZIER{
            for(k,v)in[("count",64.),("radius",0.033),("spread",0.065),("speed",speed as f64),("mode",mode as f64)]{set(&mut g,a,k,json!(v));}
        }else{
            for (k,v) in [("sphere_count",24.),("minimum_radius",0.09),("maximum_radius",0.16),("distribution_width",0.85),("distribution_height",0.7),("distribution_depth",0.65),("motion_amplitude",0.15),("animation_speed",speed as f64),("motion_pattern",mode as f64),("seed",37.)]{set(&mut g,a,k,json!(v));}
        }
        let b=if let Some(id)=reader{let b=add(&mut g,id,350.,0.);stream(&mut g,a,b);b}else{a};
        let out=g.nodes[0].id;g.node_mut(out).unwrap().pos=[1250.,0.];
        if g.node(b).unwrap().module_id==BEZIER{wire(&mut g,b,"color",out,"color");}
        else if raymarch{
            let ray=add(&mut g,"screenshaver.fields.sdf_raymarch",700.,0.);
            set(&mut g,ray,"speed",json!(0.0));set(&mut g,ray,"max_distance",json!(8.0));
            wire(&mut g,b,"smooth_union_field",ray,"distance");wire(&mut g,ray,"color",out,"color");
        }else{
            let palette=add(&mut g,"screenshaver.color.linear_rgb_gradient",700.,0.);
            set(&mut g,palette,"input_min",json!(-0.25));set(&mut g,palette,"input_max",json!(0.25));
            wire(&mut g,b,"smooth_union_field",palette,"value");wire(&mut g,palette,"color",out,"color");
        }
        (g,a)
    }
    #[test]
    fn particle_batch2c_spatial_cache_contract(){
        use crate::compile_shader::multipass as mp;
        for (source,reader,ray) in [(BEZIER,None,false),(SPHERES,None,false),(BEZIER,Some(BEZIER),false),(SPHERES,Some(BEZIER),false),(SPHERES,Some(SPHERES),false),(SPHERES,Some(SPHERES),true),(BEZIER,Some(SPHERES),true)]{
            for mode in 0..3{
                let (g,a)=spatial_cache_graph(source,reader,mode,-0.43,ray);
                assert_eq!(cache_producer(&g).unwrap().id,a);
                let node=g.node(a).unwrap();
                let indexed=bin_analytic(&g,node)||bin_stream_reader(&g,node).is_some();
                assert_eq!(cache_fixed_work(&g),256*2*256+if indexed{super::super::particle_bins::fixed_work(if source==BEZIER{64}else{24},1)}else{0});
                let saved=crate::maker::project_graph_to_wire(&g);
                let record=crate::deconstruct_shader::export_comment(&g).unwrap();
                for s in [fragment_source(&g).unwrap(),fragment_source_for_file_export(&g,"",ExportFormat::Native).unwrap()]{
                    assert!(s.contains(mp::PARTICLE_CACHE_MARKER),"{source} {reader:?} {ray} {mode}");
                    assert!(s.contains(&record));mp::validate_manifest_header(&s).unwrap();
                    let (_,r)=crate::preprocess_shader::analyze_native_shader(&s);assert!(r.is_empty(),"{r:?}");
                    let manifest:serde_json::Value=serde_json::from_str(s.lines().find_map(|l|l.strip_prefix(mp::MARKER)).unwrap()).unwrap();
                    assert_eq!(manifest["buffers"][0]["size"],json!([256,2]));
                    assert_eq!(manifest["buffers"].as_array().unwrap().len(),if indexed{2}else{1});
                    if reader==Some(BEZIER){assert!(s.contains("maker_spatial_cached_draw"));}
                    if reader==Some(SPHERES){assert!(s.contains("maker_spatial_cached_union"));}
                }
                let restored=crate::maker::project_graph_from_wire(&saved).unwrap();
                assert_eq!(fragment_source(&g).unwrap(),fragment_source(&restored).unwrap());
                assert_eq!(crate::maker::project_graph_to_wire(&g),saved);
                for fmt in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
                    assert_eq!(fragment_source_for_file_export(&g,"",fmt),super::super::fragment_source_stage(&g,"",Some(fmt),true,false,None,None));
                }
                let mut low=g.clone();set(&mut low,a,if source==BEZIER{"count"}else{"sphere_count"},json!(8));
                assert!(cache_producer(&low).is_none());assert!(!fragment_source(&low).unwrap().contains(mp::PARTICLE_CACHE_MARKER));
            }
        }
        let(g,_)=spatial_cache_graph(SPHERES,None,1,0.5,true);
        assert!(cache_producer(&g).is_none());assert!(!fragment_source(&g).unwrap().contains(mp::PARTICLE_CACHE_MARKER));
        let(mut g,a,_,_)=draw();set(&mut g,a,"count",json!(64));assert!(cache_producer(&g).is_none());
        let g=curve();assert!(cache_producer(&g).is_none());
        let(mut g,a)=spatial_cache_graph(BEZIER,None,0,0.5,false);
        let t=add(&mut g,"screenshaver.animation.looping_time_controller",0.,300.);
        // Find the time output by type rather than depending on its label.
        let n=g.node(t).unwrap();let o=(0..n.output_count()).find(|&i|n.output_port(i).unwrap().ty=="float").unwrap();
        let input=port(&g,a,"time",true);g.connect(t,o,a,input).unwrap();
        assert!(cache_producer(&g).is_none());
    }
    #[test]
    #[ignore="requires an offscreen or desktop OpenGL 3.3 context"]
    fn particle_batch3_spatial_bins_against_batch2(){
        let mut cases=Vec::new();
        for(source,reader,mode,speed)in[
            (BEZIER,None,0,0.43),(BEZIER,None,1,-0.65),(BEZIER,None,2,0.0),
            (BEZIER,Some(BEZIER),0,-0.43),(BEZIER,Some(BEZIER),2,0.53),
            (SPHERES,Some(BEZIER),1,0.54),(SPHERES,Some(BEZIER),2,-0.65),
        ]{
            let(mut g,a)=spatial_cache_graph(source,reader,mode,speed,false);
            if reader.is_some(){
                let b=g.connections.iter().find(|c|c.from==a&&Some(c.from_port)==output_slot(g.node(a).unwrap().definition())).unwrap().to;
                set(&mut g,b,"yaw",json!(-51.0));set(&mut g,b,"pitch",json!(37.0));
            }
            let node=g.node(a).unwrap();
            let ordinary=super::super::fragment_source_stage(&g,"",Some(ExportFormat::Native),false,false,None,None).unwrap();
            let legacy=cache_source_impl(&g,node,&ordinary,false).unwrap();
            cases.push((format!("{} {} mode={mode} speed={speed}",if source==BEZIER{"bezier"}else{"sphere"},if reader.is_some(){"stream"}else{"analytic"}),legacy,fragment_source(&g).unwrap()));
        }
        // Two independent lanes in the same pass: an analytic projection
        // and its differently rotated direct stream reader.
        let(mut g,a)=spatial_cache_graph(BEZIER,Some(BEZIER),2,-0.52,false);
        let b=g.connections.iter().find(|c|c.from==a&&Some(c.from_port)==output_slot(g.node(a).unwrap().definition())).unwrap().to;
        let out=g.nodes[0].id;let blend=add(&mut g,"screenshaver.compositing.masked_color_blend",950.,0.);
        g.disconnect_input(out,0);wire(&mut g,a,"color",blend,"color_a");wire(&mut g,b,"color",blend,"color_b");
        wire(&mut g,blend,"color",out,"color");
        set(&mut g,a,"radius",json!(0.065));set(&mut g,a,"spread",json!(0.16));
        set(&mut g,b,"yaw",json!(180.0));set(&mut g,b,"pitch",json!(-85.0));
        let ordinary=super::super::fragment_source_stage(&g,"",Some(ExportFormat::Native),false,false,None,None).unwrap();
        cases.push(("bezier two lanes limit controls".into(),cache_source_impl(&g,g.node(a).unwrap(),&ordinary,false).unwrap(),fragment_source(&g).unwrap()));
        let(mut g,a)=spatial_cache_graph(SPHERES,Some(BEZIER),1,0.5,false);
        set(&mut g,a,"minimum_radius",json!(1.0));set(&mut g,a,"maximum_radius",json!(5.0));
        let ordinary=super::super::fragment_source_stage(&g,"",Some(ExportFormat::Native),false,false,None,None).unwrap();
        assert_eq!(fragment_source(&g).unwrap(),cache_source_impl(&g,g.node(a).unwrap(),&ordinary,false).unwrap());
        super::super::particle_bins::render_probes(cases);
    }
    #[test]
    #[ignore="requires an offscreen or desktop OpenGL 3.3 context"]
    fn particle_batch2c_spatial_cache_pixels_and_fallback(){
        use crate::compile_shader::{self,multipass as mp};
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let w=video.window("Maker spatial particle cache",16,16).hidden().opengl().build().unwrap();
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
            for(source,reader,mode,speed,ray)in[
                (BEZIER,None,0,0.43,false),(BEZIER,None,1,-0.65,false),(BEZIER,None,2,0.0,false),
                (SPHERES,None,0,0.54,false),(SPHERES,None,1,-0.65,false),(SPHERES,None,2,0.39,false),
                (BEZIER,Some(BEZIER),0,-0.43,false),(SPHERES,Some(BEZIER),1,0.54,false),
                (SPHERES,Some(SPHERES),2,-0.65,true),(BEZIER,Some(SPHERES),2,0.43,true),
            ]{
                let (g,_)=spatial_cache_graph(source,reader,mode,speed,ray);
                let old=super::super::fragment_source_stage(&g,"",Some(ExportFormat::Native),false,false,None,None).unwrap();
                let optimized=fragment_source(&g).unwrap();
                assert!(optimized.contains(mp::PARTICLE_CACHE_MARKER),"{source} {reader:?} {mode} {ray}");
                let pa=compile_shader::build_program(vertex,&old).unwrap();
                let(pb,mut rt)=mp::build(vertex,&optimized).unwrap();let rt=rt.as_mut().unwrap();
                assert!(rt.particle_cache_enabled(),"{source} {reader:?} {mode} {ray}");
                for(w,h)in if ray{vec![(96,72),(192,108)]}else{vec![(192,108),(640,360)]}{
                    setup(w,h);let(mut before,mut after)=(Vec::new(),Vec::new());
                    let(mut max_delta,mut max_differing)=(0u8,0usize);
                    for(i,t)in[0.0,0.5,2.0,-1.25,250000.5,0.0].into_iter().enumerate(){
                        let(ma,a)=frame(pa,None,w,h,t);let(mb,b)=frame(pb,Some(rt),w,h,t);
                        let diff=a.iter().zip(&b).filter(|(a,b)|a!=b).count();
                        let max=a.iter().zip(&b).map(|(a,b)|a.abs_diff(*b)).max().unwrap();
                        // Separate GLSL programs may round a final floating-point
                        // color differently. Never accept a visible color shift.
                        assert!(max<=1&&diff<=a.len()/1000,"{source} {reader:?} mode={mode} speed={speed} ray={ray} {w}x{h} t={t}: {diff} differing bytes max={max}");
                        max_delta=max_delta.max(max);max_differing=max_differing.max(diff);
                        if i>0{before.push(ma);after.push(mb);}
                    }
                    before.sort_by(f64::total_cmp);after.sort_by(f64::total_cmp);
                    eprintln!("PARTICLE_BATCH2C {source} {reader:?} mode={mode} ray={ray} {w}x{h}: original={:.3}ms cached={:.3}ms max_delta={max_delta} max_differing_bytes={max_differing}",before[2],after[2]);
                }
                rt.particle_cache_test_bad_allocation();setup(96,72);
                let(_,a)=frame(pa,None,96,72,0.8);let(_,b)=frame(pb,Some(rt),96,72,0.8);
                assert_eq!(a,b);assert!(!rt.particle_cache_enabled());
                let mut fork=rt.fork().unwrap();assert!(!fork.particle_cache_enabled());
                let(_,b)=frame(pb,Some(&mut fork),96,72,-0.5);let(_,a)=frame(pa,None,96,72,-0.5);assert_eq!(a,b);
                if source==BEZIER&&mode==0{
                    let line=optimized.lines().find(|l|l.starts_with(mp::MARKER)).unwrap();
                    let mut manifest:serde_json::Value=serde_json::from_str(line.strip_prefix(mp::MARKER).unwrap()).unwrap();
                    manifest["buffers"][0]["source"]=json!("#version 330 core\ninvalid glsl;\n");
                    for bad in [
                        optimized.replacen(line,&format!("{}{}",mp::MARKER,manifest),1),
                        optimized.replacen("#version 330 core\n","#version 330 core\n#ifdef MAKER_IFP_USE_CACHE\ninvalid glsl;\n#endif\n",1)
                    ]{
                        let(program,mut runtime)=mp::build(vertex,&bad).unwrap();
                        let runtime=runtime.as_mut().unwrap();assert!(!runtime.particle_cache_enabled());
                        let(_,b)=frame(program,Some(runtime),96,72,0.5);
                        let(_,a)=frame(pa,None,96,72,0.5);assert_eq!(a,b);
                        gl::DeleteProgram(program);
                    }
                }
                gl::DeleteProgram(pa);gl::DeleteProgram(pb);
            }
            gl::DeleteTextures(1,&tex);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
        }
    }
    #[test]
    fn batch16_registry_and_compatibility(){
        let (mut g,a,e,b)=draw();let s=check(&g);assert!(s.contains("maker_particle3_rotate(")&&s.contains("maker_particle3_draw("));
        let n=g.node(a).unwrap();assert_eq!(port(&g,a,"curve_path3d",true),n.legacy_input_count());assert_eq!(port(&g,a,IN.id,true),n.legacy_input_count()+1);
        let n=g.node(e).unwrap();assert_eq!(port(&g,e,"particles_in2d",true),n.legacy_input_count());assert_eq!(port(&g,e,"particles_out2d",false),n.legacy_output_count());
        let a2=add(&mut g,super::super::particles2d::FLOATING,0.,-300.);
        assert!(g.check_connection(a2,port(&g,a2,"particles_out2d",false),e,port(&g,e,IN.id,true)).is_err());
        let time=add(&mut g,"screenshaver.animation.looping_time_controller",0.,-600.);
        let ctrl=add(&mut g,"screenshaver.geometry.spherical_orbital_path_3d",0.,-900.);
        let c=add(&mut g,"screenshaver.fields.viviani_curve_field_3d",0.,-1200.);
        let input=port(&g,b,IN.id,true);
        let wire_in=g.input_connection(b,input).unwrap();
        for (src,op,target) in [(time,0,1),(ctrl,0,2),(ctrl,0,3),(ctrl,0,4),(ctrl,0,5),(c,port(&g,c,"curve_stream3d",false),port(&g,b,"curve_path3d",true))]{
            assert!(g.check_connection(src,op,b,target).is_err());
            let mut x=g.clone();x.disconnect_input(b,input);x.connect(src,op,b,target).unwrap();
            assert!(x.check_connection(wire_in.from,wire_in.from_port,b,input).is_err());
            x.connections.push(wire_in);assert!(x.validate().is_err());
            for _ in 0..2{let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&x)).unwrap();assert_eq!(restored.unresolved_connections.len(),1);x.connections.reverse();}
        }
        for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{assert!(fragment_source_for_file_export(&g,"",format).is_err());}
        let mut broken=g.clone();broken.disconnect_input(e,port(&g,e,IN.id,true));assert!(broken.validate_renderable().is_err());
        let mut legacy=g.clone();legacy.disconnect_input(b,input);assert!(!fragment_source(&legacy).unwrap().contains("MakerParticleStream3D"));
        for key in ["from_resource_type","to_resource_type"]{
            let mut saved=crate::maker::project_graph_to_wire(&g);
            saved["connections"].as_array_mut().unwrap().iter_mut().find(|r|r[key]==PORT_TYPE).unwrap()[key]=json!(super::super::particles2d::PORT_TYPE);
            assert_eq!(crate::maker::project_graph_from_wire(&saved).unwrap().unresolved_connections.len(),1);
        }
    }
    #[test]
    fn batch16_examples_and_callable(){
        let (g,_,_,_)=draw();example(&g,"28_Spatial_Particle_Choreography");
        let (g,_,_)=geometry();let s=check(&g);assert!(s.contains("maker_particle3_union(maker_position,")&&s.contains("MakerParticleStream3D maker_callable_"));
        example(&g,"29_Rotating_Particle_Sphere_Union");
        let g=curve();let s=check(&g);assert!(s.contains("maker_particle3_curve(")&&s.contains("MakerCurveStream3D"));
        example(&g,"30_Curve_Stream_Spatial_Particles");
        let g=mixed_dimensions();let s=check(&g);
        assert!(s.contains("maker_particle2_envelope(")&&s.contains("maker_particle3_envelope("));
    }
    #[test]
    #[ignore="requires offscreen OpenGL 3.3 context"]
    fn batch16_native_gl_spatial_particles(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker spatial particle test",96,72).hidden().opengl().build().unwrap();
        let _ctx=win.gl_create_context().unwrap();gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let render=|src:&str,time:f32|{
            let vertex="#version 330 core\nvoid main(){vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));gl_Position=vec4(p*2.0-1.0,0.0,1.0);}";
            let program=crate::compile_shader::build_program(vertex,src).unwrap();let mut pixels=vec![0u8;96*72*4];
            unsafe{let mut vao=0;gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
                gl::BindFramebuffer(gl::FRAMEBUFFER,0);gl::Viewport(0,0,96,72);gl::Disable(gl::SCISSOR_TEST);gl::Disable(gl::DEPTH_TEST);gl::Disable(gl::BLEND);gl::UseProgram(program);
                gl::Uniform3f(gl::GetUniformLocation(program,c"iResolution".as_ptr()),96.0,72.0,1.0);
                gl::Uniform1f(gl::GetUniformLocation(program,c"iTime".as_ptr()),time);
                gl::DrawArrays(gl::TRIANGLES,0,3);gl::Finish();gl::ReadPixels(0,0,96,72,gl::RGBA,gl::UNSIGNED_BYTE,pixels.as_mut_ptr().cast());assert_eq!(gl::GetError(),gl::NO_ERROR);gl::DeleteVertexArrays(1,&vao);gl::DeleteProgram(program);}
            pixels
        };
        let _=init();let lib=crate::maker_library::get();
        let authored=[BEZIER,SPHERES,ROTATE,ENVELOPE].map(|id|lib.module(id).unwrap().helpers.as_str()).join("\n");
        let probe=format!("#version 330 core\nuniform float u_time; uniform vec3 u_resolution;\n{GLSL}\n{authored}\n{BEZIER_GLSL}\n{SPHERES_GLSL}\n{ROTATION_GLSL}\n{ENVELOPE_GLSL}\nout vec4 fragColor;\n{}",r#"
void main(){
    vec3 a=vec3(-0.35,-0.1,0.0),b=vec3(-0.1,0.6,0.2),c=vec3(0.2,-0.5,-0.2),d=vec3(0.4,0.1,0.1);
    MakerParticleStream3D s=maker_particle3_bezier(0.25,a,b,c,d,64.,.025,.2,.02,0.);
    MakerParticleStream3D next=maker_particle3_bezier(0.2501,a,b,c,d,64.,.025,.2,.02,0.);
    bool ok=s.count==64&&s.records[63].id==63&&abs(s.records[0].lifetime-5.)<0.0001;
    ok=ok&&length((next.records[0].position-s.records[0].position)/0.0001-s.records[0].velocity)<0.02;
    MakerParticleStream3D rev=maker_particle3_bezier(-0.25,a,b,c,d,64.,.025,-.2,.02,0.);
    ok=ok&&length(rev.records[0].position-s.records[0].position)<0.0001&&length(rev.records[0].velocity+s.records[0].velocity)<0.001;
    MakerBezierParticles expected=maker_bezier_particles(s.records[0].position.xy,0.25,a,b,c,d,64.,.025,.2,.02,0.,0.,0.,vec3(.4),vec3(.8),vec3(0.));
    MakerBezierParticles observed=maker_particle3_draw(s.records[0].position.xy,s,0.,0.,vec3(.4),vec3(.8),vec3(0.));
    ok=ok&&abs(expected.mask-observed.mask)<.0001&&length(expected.color-observed.color)<.0001;
    MakerParticleStream3D cloud=maker_particle3_spheres(vec3(0.1),0.,1.,32.,.15,.25,vec3(.6),.1,.4,.2,0.,2.);
    ok=ok&&cloud.count==32&&cloud.records[31].id==31&&cloud.records[32].id==-1&&cloud.records[0].lifetime<0.;
    vec3 samplePos=cloud.records[0].position+vec3(.15,0.,0.);
    MakerB354AnimatedSmoothSphereUnionField3D old=maker_b354_animated_smooth_sphere_union_field_3d(samplePos,vec3(.1),0.,1.,32.,.15,.25,.6,.6,.6,.1,.4,.2,.05,0.,2.,u_time);
    MakerB354AnimatedSmoothSphereUnionField3D nu=maker_particle3_union(samplePos,cloud,1.,.05);
    ok=ok&&abs(old.smooth_union_field-nu.smooth_union_field)<0.0001&&abs(old.nearest_sphere_radius-nu.nearest_sphere_radius)<0.0001;
    MakerParticleStream3D turned=maker_particle3_rotate(s,0.,vec3(0.),vec3(0.,1.,0.),0.,vec3(0.,0.,90.),vec3(0.),0.,0.,0.);
    vec3 q=s.records[0].position,v=s.records[0].velocity;
    ok=ok&&length(turned.records[0].position-vec3(-q.y,q.x,q.z))<0.0001&&length(turned.records[0].velocity-vec3(-v.y,v.x,v.z))<0.0001;
    MakerParticleStream3D animated=maker_particle3_rotate(s,0.,vec3(0.),vec3(0.,0.,1.),0.,vec3(0.),vec3(0.),1.,0.,90.);
    ok=ok&&length(animated.records[0].velocity-v-1.5707963*cross(vec3(0.,0.,1.),q))<0.001;
    MakerParticleStream3D long1=maker_particle3_bezier(25000.,a,b,c,d,4.,.025,.2,0.,0.);
    MakerParticleStream3D long2=maker_particle3_bezier(25000.5,a,b,c,d,4.,.025,.2,0.,0.);
    ok=ok&&length(long1.records[0].position-long2.records[0].position)>.005;
    MakerParticleStream3D rlong=maker_particle3_rotate(s,25000.,vec3(0.),vec3(0.,0.,1.),0.,vec3(0.),vec3(0.),1.,0.,90.);
    MakerParticleStream3D rlong2=maker_particle3_rotate(s,25000.5,vec3(0.),vec3(0.,0.,1.),0.,vec3(0.),vec3(0.),1.,0.,90.);
    ok=ok&&length(rlong.records[0].position-rlong2.records[0].position)>.005;
    ok=ok&&length(rlong.records[0].velocity-v-1.5707963*cross(vec3(0.,0.,1.),q))<.001;
    s.records[0].appearance.w=.75;s.records[0].appearance.y=1.;
    MakerParticleStream3D faded=maker_particle3_envelope(s,.5,1.,0.,0.,.1,1.);
    ok=ok&&abs(faded.records[0].appearance.y-.5)<0.001;
    MakerParticleStream3D persistent=maker_particle3_envelope(cloud,0.,.1,0.,0.,.1,1.);
    ok=ok&&all(equal(persistent.records[0].appearance,cloud.records[0].appearance));
    faded.count=1;MakerB354AnimatedSmoothSphereUnionField3D solid=maker_particle3_union(q,faded,1.,0.);
    ok=ok&&abs(solid.nearest_sphere_radius-s.records[0].appearance.x*pow(.5,1./3.))<.0001;
    faded.records[0].appearance.y=0.;solid=maker_particle3_union(q,faded,1.,0.);
    ok=ok&&solid.interior_mask==0.&&solid.nearest_sphere_identifier==-1.;
    fragColor=ok?vec4(1.):vec4(0.,0.,0.,1.);
}"#);
        assert!(render(&probe,0.).chunks_exact(4).all(|p|p==[255,255,255,255]));
        let (g,_,_,_)=draw();let s=check(&g);let a=render(&s,0.);assert!(a.chunks_exact(4).any(|p|p[2]>70));assert_ne!(a,render(&s,0.7));
        let g=curve();let s=check(&g);let a=render(&s,0.);assert!(a.chunks_exact(4).any(|p|p[2]>70));assert_ne!(a,render(&s,0.7));
        let (g,_,_)=geometry();let s=check(&g);let a=render(&s,0.);assert!(a.chunks_exact(4).map(|p|p[0]).max().unwrap()>20);assert_ne!(a,render(&s,0.7));
        let g=mixed_dimensions();let s=check(&g);assert_ne!(render(&s,0.0),render(&s,0.7));
        let (mut mixed,_,_,b)=draw();let out=mixed.nodes[0].id;let mask=add(&mut mixed,"screenshaver.compositing.masked_color_blend",1400.,0.);
        mixed.disconnect_input(out,0);wire(&mut mixed,b,"color",mask,"color_a");wire(&mut mixed,mask,"rgb_buffer",out,"rgb_buffer");
        let mut frames=Vec::new();crate::maker_preview::render_mp4_frames(&mixed,96,72,2,30,|_,p|{frames.push(p.to_vec());Ok(())}).unwrap();
        assert_ne!(frames[0],frames[1]);
        eprintln!("BATCH16_NATIVE_GL capacity, signed velocity, sphere parity, rotation, long-running clock, lifetime, opacity-to-volume, curve path, raymarch and mixed MP4 frames passed");
    }
}
