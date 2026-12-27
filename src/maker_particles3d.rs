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
