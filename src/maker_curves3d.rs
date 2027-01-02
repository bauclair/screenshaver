//! Compiler-owned single ordered spatial paths, with an explicit closure bit.
//! No implicit conversion from scalar fields or planar paths.
use super::resources::{self,Binding,Direction,PortDeclaration,ResourceContract};
use crate::maker_graph::{Connection,Graph,Node,NodeId};
use crate::maker_module::{Module,Trust};
use crate::manage_localization::runtime_text_or_factory_english as tr;
use std::collections::{HashMap,HashSet};

pub(crate) const PORT_TYPE:&str="curve_stream3d";
pub(super) const VIVIANI:&str="screenshaver.fields.viviani_curve_field_3d";
pub(super) const SPLINE:&str="screenshaver.geometry.cyclic_spline_path_3d";
pub(super) const BRIDGE:&str="screenshaver.geometry.parametric_bridge_tube_field_3d";
pub(super) const STITCH:&str="screenshaver.geometry.curve_stitching_field_3d";
pub(super) const PARTICLES:&str="screenshaver.particles.bezier_curve_particle_system_3d";
pub(super) const MODULES:[&str;5]=[VIVIANI,SPLINE,BRIDGE,STITCH,PARTICLES];
const PATH:&str="curve_path3d";
const A:&str="curve_a3d";
const B:&str="curve_b3d";
const fn decl(id:&'static str,binding:Binding)->PortDeclaration{
    PortDeclaration{id,contract:ResourceContract::CurveStream3D,binding}
}
pub(super) const OUT:PortDeclaration=decl("curve_stream3d",Binding::CurveOutput);
pub(super) const IN:PortDeclaration=decl(PATH,Binding::CurveInput);
pub(super) const RAILS:[PortDeclaration;2]=[decl(A,Binding::CurveInput),decl(B,Binding::CurveInput)];
pub(super) fn declarations(m:&Module)->&'static [PortDeclaration]{
    if m.trust!=Trust::Official{return &[]}
    match m.id.as_str(){
        VIVIANI|SPLINE=>&[OUT],BRIDGE=>&[IN,OUT],STITCH=>&RAILS,PARTICLES=>&[IN],_=>&[]
    }
}
fn slot(m:&Module,d:Direction,name:&str)->Option<usize>{
    resources::port_id(m,d,name).filter(|p|p.declaration.contract==ResourceContract::CurveStream3D).map(|p|p.slot)
}
pub(crate) fn output_slot(m:&Module)->Option<usize>{
    if declarations(m).is_empty(){return None}
    slot(m,Direction::Output,OUT.id)
}
const BRIDGE_CONTROLS:&[&str]=&["start_point","end_point","bend_offset"];
const PARTICLE_CONTROLS:&[&str]=&["a","b","c","d"];
const RAIL_A_CONTROLS:&[&str]=&["a_start","a_end","a_bend"];
const RAIL_B_CONTROLS:&[&str]=&["b_start","b_end","b_bend"];
fn groups(m:&Module)->&'static [(&'static str,&'static [&'static str])]{
    if declarations(m).is_empty(){return &[]}
    match m.id.as_str(){
        BRIDGE=>&[(PATH,BRIDGE_CONTROLS)],PARTICLES=>&[(PATH,PARTICLE_CONTROLS)],
        STITCH=>&[(A,RAIL_A_CONTROLS),(B,RAIL_B_CONTROLS)],_=>&[]
    }
}
pub(crate) fn input_wires(graph:&Graph,id:NodeId)->[Option<Connection>;2]{
    let Some(m)=graph.node(id).and_then(Node::resolved_definition)else{return [None;2]};
    let mut result=[None;2];
    for (i,(name,_)) in groups(m).iter().enumerate(){
        result[i]=slot(m,Direction::Input,name).and_then(|s|graph.input_connection(id,s));
    }
    result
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
    let target=graph.node(c.to).and_then(Node::resolved_definition).and_then(|m|resources::port_at(m,Direction::Input,c.to_port));
    let source=graph.node(c.from).and_then(Node::resolved_definition).and_then(|m|resources::port_at(m,Direction::Output,c.from_port));
    if !source.is_some_and(|p|p.declaration.contract==ResourceContract::CurveStream3D&&p.declaration.binding==Binding::CurveOutput)
        || !target.is_some_and(|p|p.declaration.contract==ResourceContract::CurveStream3D&&p.declaration.binding==Binding::CurveInput){
        return Err(tr("maker.curve3d.invalid"))
    }
    Ok(())
}
// Stream and ordinary control groups are mutually exclusive in BOTH orders.
// Return all slots so that live wiring and the project loader share the rule.
pub(super) fn alternative_inputs(m:&Module,port:usize)->Option<[Option<usize>;4]>{
    for (name,controls) in groups(m){
        let Some(stream)=slot(m,Direction::Input,name)else{continue};
        if port==stream{
            let mut result=[None;4];
            for (dest,(i,_)) in result.iter_mut().zip(m.inputs.iter().enumerate().filter(|(_,p)|controls.contains(&p.id.as_str()))){
                *dest=Some(i);
            }
            return Some(result)
        }
        if m.inputs.get(port).is_some_and(|p|controls.contains(&p.id.as_str())){
            return Some([Some(stream),None,None,None])
        }
    }
    None
}
pub(crate) fn conflicting_input(graph:&Graph,id:NodeId,port:usize,m:&Module)->bool{
    alternative_inputs(m,port).is_some_and(|slots|slots.into_iter().flatten().any(|s|graph.input_connection(id,s).is_some()))
}
// Preserve fixed default anchors in the new path callables only.
pub(super) fn fixed_anchor(m:&Module,name:&str)->bool{
    (m.id==SPLINE&&name.starts_with("point_")) ||
    (m.id==BRIDGE&&BRIDGE_CONTROLS.contains(&name)) ||
    (m.id==STITCH&&(RAIL_A_CONTROLS.contains(&name)||RAIL_B_CONTROLS.contains(&name))) ||
    (m.id==PARTICLES&&PARTICLE_CONTROLS.contains(&name))
}

pub(crate) const GLSL:&str=r#"
struct MakerCurveStream3D { vec3 points[129]; int count; bool closed; };
float maker_curve3_safe(float x){return isnan(x)||isinf(x)?0.0:clamp(x,-10000.0,10000.0);}
vec3 maker_curve3_finite(vec3 p){return vec3(maker_curve3_safe(p.x),maker_curve3_safe(p.y),maker_curve3_safe(p.z));}
vec3 maker_curve3_point_at(MakerCurveStream3D path,float t){
    float s=clamp(t,0.0,1.0)*float(path.count-1);
    int a=int(floor(s)),b=min(a+1,path.count-1);
    return mix(path.points[a],path.points[b],fract(s));
}
MakerCurveStream3D maker_curve3_viviani(float radius,float phase){
    MakerCurveStream3D p;p.count=129;p.closed=true;
    for(int i=0;i<129;++i){
        float t=phase+12.5663706144*float(i)/128.0;
        p.points[i]=i==128?p.points[0]:maker_curve3_finite(radius*vec3(0.5*(1.0+cos(t)),0.5*sin(t),sin(0.5*t)));
    }
    return p;
}
MakerCurveStream3D maker_curve3_spline(float count,float tension,float mode,vec3 p0,vec3 p1,vec3 p2,vec3 p3,vec3 p4,vec3 p5){
    MakerCurveStream3D path;
    int n=int(clamp(floor(count+0.5),4.0,6.0)),segments=n*16;
    path.count=segments+1;path.closed=true;
    vec3 points[6]=vec3[6](p0,p1,p2,p3,p4,p5);
    for(int i=0;i<129;++i){
        if(i>=segments){path.points[i]=path.points[0];continue;}
        int j=i/16;float u=float(i-j*16)/16.0,u2=u*u,u3=u2*u;
        vec3 a=points[(j+n-1)%n],b=points[j],c=points[(j+1)%n],d=points[(j+2)%n];
        vec3 m=(1.0-clamp(tension,0.0,1.0))*0.5*(c-a),k=(1.0-clamp(tension,0.0,1.0))*0.5*(d-b);
        vec3 v=mode<0.5?mix(b,c,u):(2.0*u3-3.0*u2+1.0)*b+(u3-2.0*u2+u)*m+(-2.0*u3+3.0*u2)*c+(u3-u2)*k;
        path.points[i]=maker_curve3_finite(v);
    }
    return path;
}
MakerCurveStream3D maker_curve3_bridge(vec3 a,vec3 d,vec3 bend){
    MakerCurveStream3D p;p.count=17;p.closed=false;
    vec3 b=mix(a,d,1.0/3.0)+bend,c=mix(a,d,2.0/3.0)-bend;
    for(int i=0;i<129;++i){
        float t=float(min(i,16))/16.0,s=1.0-t;
        p.points[i]=maker_curve3_finite(s*s*s*a+3.0*s*s*t*b+3.0*s*t*t*c+t*t*t*d);
    }
    return p;
}
MakerCurveStream3D maker_curve3_orient(MakerCurveStream3D path,mat3 rot){
    for(int i=0;i<129;++i){if(i>=path.count)break;path.points[i]=rot*path.points[i];}
    return path;
}
vec2 maker_curve3_tube(vec3 pos,MakerCurveStream3D path,float radius){
    vec3 delta=pos-path.points[0];float best=dot(delta,delta),nearest=0.0,total=0.0;
    for(int i=1;i<129;++i){
        if(i>=path.count)break;
        vec3 a=path.points[i-1],edge=path.points[i]-a,q=pos-a;
        float l2=dot(edge,edge),len=sqrt(l2),t=clamp(dot(q,edge)/max(l2,1e-20),0.0,1.0);
        vec3 residual=q-edge*t;float d2=dot(residual,residual);
        if(d2<best){best=d2;nearest=total+len*t;}
        total+=len;
    }
    return vec2(sqrt(best)-max(radius,0.0),nearest/max(total,1e-10));
}
"#;
type Vars=HashMap<String,String>;
pub(super) fn output_expression(m:&Module,vars:&Vars,forward:Option<&str>)->Result<String,String>{
    if m.id==BRIDGE{
        let path=forward.map(str::to_owned).unwrap_or_else(||"maker_curve3_bridge({start_point},{end_point},{bend_offset})".into());
        return super::substitute(&format!("maker_curve3_orient({path},maker_cv_rotation(vec3({{angle_x}},{{angle_y}},{{angle_z}}),vec3({{rpm_x}},{{rpm_y}},{{rpm_z}}),u_time))"),vars);
    }
    let expression=match m.id.as_str(){
        VIVIANI=>"maker_curve3_orient(maker_curve3_viviani({radius},{phase}),maker_cv_rotation(vec3({angle_x},{angle_y},{angle_z}),vec3({rpm_x},{rpm_y},{rpm_z}),u_time))",
        SPLINE=>"maker_curve3_spline({count},{tension},{interpolation},{point_1},{point_2},{point_3},{point_4},{point_5},{point_6})",
        BRIDGE=>"maker_curve3_bridge({start_point},{end_point},{bend_offset})",
        _=>return Err(tr("maker.curve3d.invalid"))
    };
    super::substitute(expression,vars)
}
fn replace_once(s:&mut String,old:&str,new:&str)->Result<(),String>{
    if s.matches(old).count()!=1{return Err(tr("maker.curve3d.invalid"))}
    *s=s.replacen(old,new,1);Ok(())
}
fn replace_section(s:&mut String,start:&str,end:&str,new:&str)->Result<(),String>{
    if s.matches(start).count()!=1||s.matches(end).count()!=1{return Err(tr("maker.curve3d.invalid"))}
    let a=s.find(start).unwrap();let b=s.find(end).unwrap();
    if b<=a{return Err(tr("maker.curve3d.invalid"))}
    s.replace_range(a..b,new);Ok(())
}
// Reuse the audited spatial stitch and particle shading functions, changing
// only the path traversal; never modify module helpers for legacy projects.
pub(crate) fn helper(graph:&Graph,id:NodeId,m:&Module)->Result<Option<String>,String>{
    let wires=input_wires(graph,id);
    if wires.iter().all(Option::is_none){return Ok(None)}
    if m.id==BRIDGE{
        return Ok(Some(format!(r#"
MakerCVResult maker_curve3_view_{id}(vec2 q,vec3 startPoint,vec3 endPoint,vec3 bend,float radius,float viewSize,mat3 rot,float mode,float lineWidth,vec3 front,vec3 back,vec3 wire,vec3 bg,MakerCurveStream3D path){{
    MakerCVHit hit=maker_cv_empty();float aa=.65/max(u_resolution.y,1.);
    vec3 a=rot*path.points[0]*viewSize;
    for(int i=1;i<129;++i){{if(i>=path.count)break;
        vec3 b=rot*path.points[i]*viewSize;
        float t=(float(i)-.5)/float(max(path.count-1,1));
        maker_cv_add(hit,q,a,b,radius*viewSize,aa,mode,lineWidth,mix(front,back,t),wire);a=b;
    }}
    return maker_cv_finish(hit,bg);
}}
"#)));
    }
    let (result,func)=if m.id==STITCH{("MakerSpatialStitches","maker_spatial_stitches")}else if m.id==PARTICLES{("MakerBezierParticles","maker_bezier_particles")}else{return Err(tr("maker.curve3d.invalid"))};
    let start=format!("{result} {func}(");
    let (_,body)=m.helpers.split_once(&start).ok_or_else(||tr("maker.curve3d.invalid"))?;
    let mut body=if m.id==STITCH{body.split_once("#ifndef MAKER_GEOMETRY_CAPSULE_VIEW_V1").ok_or_else(||tr("maker.curve3d.invalid"))?.0.to_owned()}else{body.to_owned()};
    let mut direct=String::new();
    if m.id==STITCH{
        direct=m.helpers.split_once("MakerCVResult maker_stitch_view(").ok_or_else(||tr("maker.curve3d.invalid"))?.1.to_owned();
        let mut args=String::new();
        for i in 0..2{
            if wires[i].is_none(){continue}
            let (old,t)=if i==0{("maker_stitch_rail_3d(a_start,a_control,a_end,t)","t")}else{("maker_stitch_rail_3d(b_start,b_control,b_end,u)","u")};
            replace_once(&mut body,old,&format!("maker_curve3_point_at(rail{i},{t})"))?;
            replace_once(&mut direct,old,&format!("maker_curve3_point_at(rail{i},{t})"))?;
            args.push_str(&format!(", MakerCurveStream3D rail{i}"));
        }
        replace_once(&mut body,"float spacing, float tube_radius) {",&format!("float spacing, float tube_radius{args}) {{"))?;
        replace_once(&mut direct,"vec3 wire,vec3 bg){",&format!("vec3 wire,vec3 bg{args}){{"))?;
        direct=format!("MakerCVResult maker_curve3_view_{id}({direct}\n");
    }else{
        replace_once(&mut body,"vec3 startColor,vec3 endColor,vec3 background) {","vec3 startColor,vec3 endColor,vec3 background, MakerCurveStream3D path) {")?;
        replace_once(&mut body,"bool closedPath=mode==2;","if(mode==2&&!path.closed)mode=1; bool closedPath=path.closed&&mode==2;")?;
        replace_section(&mut body,"    // A cubic stays","    lower-=spread;",r#"    vec3 lower=maker_bezier_view(path.points[0],yawCS,pitchCS),upper=lower;
    for(int i=1;i<129;++i){
        if(i>=path.count)break;
        vec3 p=maker_bezier_view(path.points[i],yawCS,pitchCS);
        lower=min(lower,p);upper=max(upper,p);
    }
"#)?;
        replace_section(&mut body,"    int steps=closedPath?24:12;","    float nearest=",r#"    int steps=path.count-1;
    float arc[129];arc[0]=0.0;
    for(int i=1;i<129;++i){
        if(i>steps)break;
        arc[i]=arc[i-1]+length(path.points[i]-path.points[i-1]);
    }
    float total=arc[steps];
"#)?;
        replace_section(&mut body,"        for(int j=0;j<5;++j)","            float angle=",r#"        for(int j=0;j<8;++j){
            if(hi-lo<=1)break;
            int mid=(lo+hi)/2;
            if(arc[mid]<=target)lo=mid;else hi=mid;
        }
        float f=clamp((target-arc[lo])/max(arc[hi]-arc[lo],1e-6),0.0,1.0);
        vec3 point=mix(path.points[lo],path.points[hi],f);
        if(spread>0.0){
            vec3 tangent=path.points[hi]-path.points[lo];
"#)?;
        replace_once(&mut body,"float ramp=closedPath?1.0-abs(t-1.0):progress;","float ramp=closedPath?1.0-abs(2.0*progress-1.0):progress;")?;
    }
    Ok(Some(format!("{result} maker_curve3_consumer_{id}({body}\n{direct}")))
}
pub(super) fn bind_inputs(graph:&Graph,id:NodeId,setup:&mut String,mut resolve:impl FnMut(Connection)->Result<String,String>)->Result<[Option<String>;2],String>{
    let mut values=[None,None];
    for (i,c) in input_wires(graph,id).into_iter().enumerate(){
        if let Some(c)=c{
            let value=resolve(c)?;let name=format!("maker_curve3_path_{id}_{i}");
            setup.push_str(&format!("  MakerCurveStream3D {name}={value};\n"));
            values[i]=Some(name);
        }
    }
    Ok(values)
}
pub(super) fn bind_consumer(id:NodeId,m:&Module,vars:&Vars,setup:&mut String,paths:&[Option<String>;2])->Result<Option<String>,String>{
    if paths.iter().all(Option::is_none){return Ok(None)}
    let name=format!("maker_curve3_result_{id}");
    if m.id==BRIDGE{
        let p=paths[0].as_ref().ok_or_else(||tr("maker.curve3d.invalid"))?;
        let expression=super::substitute(&format!("maker_curve3_tube(maker_cv_inverse(maker_cv_rotation(vec3({{angle_x}},{{angle_y}},{{angle_z}}),vec3({{rpm_x}},{{rpm_y}},{{rpm_z}}),u_time),{{position}}),{p},{{tube_radius}})"),vars)?;
        setup.push_str(&format!("  vec2 maker_curve3_tube_{id}={expression};\n  MakerBridgeTubeResult {name}=MakerBridgeTubeResult(maker_curve3_tube_{id}.x,maker_curve3_tube_{id}.y);\n"));
    }else{
        let (result,func)=if m.id==STITCH{("MakerSpatialStitches","maker_spatial_stitches")}else if m.id==PARTICLES{("MakerBezierParticles","maker_bezier_particles")}else{return Err(tr("maker.curve3d.invalid"))};
        let expr=super::substitute(&m.glsl_outputs[0],vars)?;
        let (head,_)=expr.rsplit_once(").").ok_or_else(||tr("maker.curve3d.invalid"))?;
        let mut args=head.strip_prefix(&format!("{func}(")).ok_or_else(||tr("maker.curve3d.invalid"))?.to_owned();
        for p in paths.iter().flatten(){args.push(',');args.push_str(p);}
        setup.push_str(&format!("  {result} {name}=maker_curve3_consumer_{id}({args});\n"));
    }
    Ok(Some(name))
}

// Direct rendering of the stitched rails uses the same native paths as the
// callable field, but has a different return structure and screen domain.
pub(super) fn direct_curve_output(m:&Module,port:usize)->bool{
    matches!(m.id.as_str(),STITCH|BRIDGE) && m.outputs.get(port).is_some_and(|p|matches!(p.id.as_str(),"color"|"surface_normal"|"coverage_mask"))
}
pub(super) fn direct_curve_expression(id:NodeId,m:&Module,port:usize,vars:&Vars,paths:&[Option<String>;2])->Result<String,String>{
    let expr=super::substitute(&m.glsl_outputs[port],vars)?;
    if paths.iter().all(Option::is_none){return Ok(expr)}
    let (head,field)=expr.rsplit_once(").").ok_or_else(||tr("maker.curve3d.invalid"))?;
    let args=head.strip_prefix(if m.id==BRIDGE{"maker_bridge_view("}else{"maker_stitch_view("}).ok_or_else(||tr("maker.curve3d.invalid"))?;
    let extra=paths.iter().flatten().map(|p|format!(",{p}")).collect::<String>();
    Ok(format!("maker_curve3_view_{id}({args}{extra}).{field}"))
}

// Current-frame preparation for independent, audited spatial paths. No new
// public port: the native planner owns this tiny private RGBA32F record pass.
pub(super) const CACHE_PORT:&str="__maker_curve_particle_records";
pub(super) const CACHE_SIZE:(u32,u32)=(64,3);
pub(crate) const CACHE_FIXED_WORK:u64=64*3*32768;
pub(super) fn cache_pair(graph:&Graph)->Option<(NodeId,NodeId)>{
    use sha2::{Digest,Sha256};
    if !graph.nodes.iter().any(|n|n.module_id==PARTICLES){return None}
    let reachable=graph.output_reachable_ids();
    let mut found=None;
    for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)&&n.module_id==PARTICLES){
        let Some(w)=input_wires(graph,n.id)[0] else{continue};
        let source=graph.node(w.from)?;
        let m=n.resolved_definition()?;let sm=source.resolved_definition()?;
        let hash=match sm.id.as_str(){
            VIVIANI=>"0b24ed2d297c97becca34a01709853b6947f0bd9ca187f9906cb85775c4db423",
            SPLINE=>"f5ba3b3023744316e3d6beaad2aa79f162c1ed9abe16a11ac9a79c5aac85a8f4",
            BRIDGE=>"19c23583a4765606b1b558e40db2c64ddf3893ea64265d1b7ddf0c4e98080e80",
            _=>continue
        };
        if m.trust!=Trust::Official||sm.trust!=Trust::Official
            ||format!("{:x}",Sha256::digest(m.helpers.as_bytes()))!="433ec7d6303a6ee712028ff57b4f0da987bf8e2a4a52bb4be7a9242bb4974c5d"
            ||format!("{:x}",Sha256::digest(sm.helpers.as_bytes()))!=hash
            ||m.inputs.iter().find(|p|p.id=="time")?.default!="u_time"
            ||m.glsl_outputs.len()!=2 {continue}
        // For this initial cohort require every consumer input except the
        // independent curve stream to retain its canonical default.
        if graph.connections.iter().any(|c|reachable.contains(&c.to)&&(
            c.to==source.id || (c.to==n.id&&*c!=w)
            ||(c.from==source.id&&*c!=w)
            ||(c.from==n.id&&(c.from_port>=m.outputs.len()
                  ||super::deferred_input(&graph.node(c.to).unwrap().module_id,c.to_port))))){continue}
        let valid=|node:&Node,module:&Module|module.parameters.iter().all(|p|{
            let v=node.parameters.get(&p.id);
            if p.ty=="color3"{return v.and_then(|v|v.as_array()).is_some_and(|a|a.len()==3&&a.iter().all(|x|x.as_f64().is_some_and(|x|(x as f32).is_finite())))}
            v.and_then(|v|v.as_f64()).is_some_and(|x|{let f=x as f32;f.is_finite()&&if p.ty=="choice"{f.fract()==0.0&&f>=0.0&&f<p.options.len() as f32}else{f>=p.min&&f<=p.max}})
        });
        if !valid(n,m)||!valid(source,sm){continue}
        if found.is_some(){return None}
        found=Some((source.id,n.id));
    }
    found
}
fn slice<'a>(s:&'a str,start:&str,end:&str)->Option<&'a str>{
    let s=&s[s.find(start)?..];Some(&s[..s.find(end)?])
}
pub(super) fn cache_source(graph:&Graph,source:NodeId,particle:NodeId)->Option<String>{
    let c=graph.node(source)?;let p=graph.node(particle)?;
    let cm=c.definition();let pm=p.definition();
    let mut vars=Vars::new();
    for i in &cm.inputs{vars.insert(i.id.clone(),i.default.clone());}
    for param in &cm.parameters{
        if param.ty=="color3"{continue}
        vars.insert(param.id.clone(),super::export_float(c.parameters.get(&param.id)).ok()?);
    }
    let source_rotation=if matches!(cm.id.as_str(),BRIDGE|VIVIANI){
        slice(&cm.helpers,"mat3 maker_cv_rotation(","vec3 maker_cv_inverse(")?
    }else{""};
    let path=output_expression(cm,&vars,None).ok()?;
    let body=helper(graph,particle,pm).ok()??;
    let bounds=slice(&body,"    vec3 lower=maker_bezier_view","    float minScale=")?;
    let arc=slice(&body,"    int steps=path.count-1;","    float nearest=")?;
    let calc=slice(&body,"        float id=float(i);","        vec2 delta=")?;
    let radius=slice(&body,"        float r=radius*perspective","        float distanceSquared=")?;
    let mut params=String::new();
    for (var,key) in [("countValue","count"),("radius","radius"),("speed","speed"),("spread","spread"),("travelMode","mode"),("yaw","yaw"),("pitch","pitch")]{
        params.push_str(&format!("const float {var}={};\n",super::export_float(p.parameters.get(key)).ok()?));
    }
    Some(format!(r#"#version 330 core
// Maker current-frame spatial curve particle preparation.
out vec4 fragColor;
uniform float iTime;
uniform vec3 iResolution;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
{GLSL}
{source_rotation}
{helpers}
{params}
void main(){{
    int i=int(gl_FragCoord.x),row=int(gl_FragCoord.y);
    int count=int(clamp(floor(countValue+0.5),1.0,64.0));
    if((row==2&&i>1)||(row!=2&&i>=count)){{fragColor=vec4(0.0);return;}}
    MakerCurveStream3D path={path};
    float time=iTime;
    int mode=int(clamp(floor(travelMode+0.5),0.0,2.0));
    if(mode==2&&!path.closed)mode=1;bool closedPath=path.closed&&mode==2;
    float x=radians(yaw),y=radians(pitch);
    vec2 yawCS=vec2(cos(x),sin(x)),pitchCS=vec2(cos(y),sin(y));
    if(row==2){{
{bounds}
        fragColor=vec4(i==0?lower:upper,1.0);return;
    }}
{arc}
{calc}
{radius}
    float ramp=closedPath?1.0-abs(2.0*progress-1.0):progress;
    fragColor=row==0?vec4(p.xy*perspective,p.z,r):vec4(progress,ramp,float(mode),1.0);
}}
"#,helpers=pm.helpers))
}
pub(super) fn cache_reader(graph:&Graph,source:NodeId,particle:NodeId,channel:usize,stage:&str)->Option<String>{
    let node=graph.node(particle)?;
    let body=helper(graph,particle,node.definition()).ok()??;
    let mut reader=body.clone();
    replace_once(&mut reader,", MakerCurveStream3D path) {",") {").ok()?;
    replace_once(&mut reader,"if(mode==2&&!path.closed)mode=1; bool closedPath=path.closed&&mode==2;","").ok()?;
    replace_section(&mut reader,"    vec3 lower=maker_bezier_view","    float minScale=",
        &format!("    vec3 lower=texelFetch(iChannel{channel},ivec2(0,2),0).xyz,upper=texelFetch(iChannel{channel},ivec2(1,2),0).xyz;\n")).ok()?;
    replace_section(&mut reader,"    int steps=path.count-1;","    float nearest=","").ok()?;
    replace_section(&mut reader,"        float id=float(i);","        float distanceSquared=",&format!(r#"        vec4 record=texelFetch(iChannel{channel},ivec2(i,0),0);
        vec3 p=vec3(0.0,0.0,record.z);
        vec2 delta=position-record.xy;
        float r=record.w;
"#)).ok()?;
    replace_once(&mut reader,"        if(mode==0) visibility*=",
        &format!("        vec4 state=texelFetch(iChannel{channel},ivec2(i,1),0);\n        float progress=state.x;\n        if(state.z==0.0) visibility*=")).ok()?;
    replace_once(&mut reader,"float ramp=closedPath?1.0-abs(2.0*progress-1.0):progress;","float ramp=state.y;").ok()?;
    // Don’t keep the 129-point constructor as a dead argument at the call site.
    let mut out=stage.replace(body.trim_end(),reader.trim_end());
    if out==stage{return None}
    let curve_prefix=format!("  MakerCurveStream3D v{source}_p");
    let path_prefix=format!("  MakerCurveStream3D maker_curve3_path_{particle}_0=");
    let mut removed=0;
    out=out.lines().filter(|l|{let keep=!l.starts_with(&curve_prefix)&&!l.starts_with(&path_prefix);if !keep{removed+=1;}keep}).collect::<Vec<_>>().join("\n")+"\n";
    if removed!=2{return None}
    let arg=format!(",maker_curve3_path_{particle}_0)");
    if out.matches(&arg).count()!=1{return None}
    Some(out.replacen(&arg,")",1))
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
    fn particles(closed:bool,forward:bool)->(Graph,NodeId,NodeId){
        let mut g=init();let a=add(&mut g,if closed{VIVIANI}else{BRIDGE},0.,0.);
        if closed{set(&mut g,a,"radius",json!(0.36));}
        let mut source=a;
        if forward{
            source=add(&mut g,BRIDGE,300.,0.);wire(&mut g,a,OUT.id,source,PATH);
        }
        let p=add(&mut g,PARTICLES,600.,0.);let out=g.nodes[0].id;g.node_mut(out).unwrap().pos=[960.,0.];
        set(&mut g,p,"count",json!(15));set(&mut g,p,"radius",json!(0.024));set(&mut g,p,"speed",json!(0.19));
        set(&mut g,p,"mode",json!(2));set(&mut g,p,"spread",json!(0.025));
        wire(&mut g,source,OUT.id,p,PATH);wire(&mut g,p,"color",out,"color");(g,a,p)
    }
    #[test]
    fn geometry_retrofit_batch3c_viviani_native_stream_and_cache(){
        let (mut g,a,p)=particles(true,false);
        assert_eq!(output_slot(g.node(a).unwrap().definition()),Some(5));
        set(&mut g,a,"rpm_x",json!(-8.));
        set(&mut g,a,"rpm_z",json!(12.));
        assert_eq!(cache_pair(&g),Some((a,p)));
        let source=cache_source(&g,a,p).unwrap();
        assert!(source.contains("maker_curve3_orient(maker_curve3_viviani("));
        assert!(source.contains("maker_cv_rotation"));
        let text=fragment_source(&g).unwrap();
        assert!(text.contains("maker_curve3_orient(maker_curve3_viviani("));
        let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&g)).unwrap();
        assert_eq!(fragment_source(&restored).unwrap(),text);
        let mut old=crate::maker::graph_to_wire(&g);
        for node in old["nodes"].as_array_mut().unwrap(){
            if node["module_id"]==VIVIANI{
                node["saved_outputs"].as_array_mut().unwrap().truncate(4);
                for key in ["rpm_x","rpm_y","rpm_z","angle_x","angle_y","angle_z","view_size","render_mode","wire_width","front","back","wire","background"]{node["parameters"].as_object_mut().unwrap().remove(key);}
            }
        }
        for c in old["connections"].as_array_mut().unwrap(){for key in ["from_port_id","to_port_id","from_callable_output_id","from_port_type","to_port_type"]{c.as_object_mut().unwrap().remove(key);}}
        let restored=crate::maker::graph_from_wire(&old).unwrap();
        assert_eq!(restored.connections,g.connections);
        assert_eq!(restored.node(a).unwrap().parameters["rpm_x"],json!(0));
        assert_eq!(cache_pair(&restored),Some((a,p)));
        if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT3C_EXPORT_DIR"){
            let root=std::path::Path::new(&dir);
            std::fs::write(root.join("viviani_stream_Native.glsl"),text).unwrap();
            std::fs::write(root.join("viviani_cache_helper.glsl"),source).unwrap();
        }
    }
    fn ray(g:&mut Graph,source:NodeId){
        let rot=add(g,"screenshaver.geometry.rotation_3d",590.,0.);
        let ray=add(g,"screenshaver.fields.sdf_raymarch",870.,0.);
        let out=g.nodes[0].id;g.node_mut(out).unwrap().pos=[1180.,0.];
        set(g,rot,"speed",json!(0.23));set(g,ray,"speed",json!(0.0));set(g,ray,"max_distance",json!(8.0));
        wire(g,source,"distance",rot,"field");wire(g,rot,"distance",ray,"distance");wire(g,ray,"color",out,"color");
    }
    fn tube()->Graph{
        let mut g=init();let a=add(&mut g,VIVIANI,0.,0.);let b=add(&mut g,BRIDGE,300.,0.);
        set(&mut g,a,"radius",json!(0.8));set(&mut g,b,"tube_radius",json!(0.07));
        wire(&mut g,a,OUT.id,b,PATH);ray(&mut g,b);g
    }
    fn stitch()->(Graph,NodeId){
        let mut g=init();let a=add(&mut g,SPLINE,0.,0.);let b=add(&mut g,VIVIANI,0.,320.);
        let c=add(&mut g,STITCH,320.,0.);
        set(&mut g,a,"count",json!(4));set(&mut g,b,"radius",json!(0.72));set(&mut g,c,"count",json!(12));set(&mut g,c,"tube_radius",json!(0.045));
        // The original fixed control points remain valid in callable evaluation.
        wire(&mut g,a,OUT.id,c,A);wire(&mut g,b,OUT.id,c,B);
        ray(&mut g,c);(g,c)
    }
    #[test]
    fn geometry_retrofit_batch3b_bridge_native_stream_and_cache(){
        let mut g=init();let a=add(&mut g,VIVIANI,0.,0.);let b=add(&mut g,BRIDGE,300.,0.);
        wire(&mut g,a,OUT.id,b,PATH);set(&mut g,b,"rpm_y",json!(-12.));
        let out=g.nodes[0].id;g.connect(b,4,out,0).unwrap();
        let s=check(&g);assert!(s.contains(&format!("maker_curve3_view_{b}(")));
        if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT3B_EXPORT_DIR"){
            std::fs::write(std::path::Path::new(&dir).join("bridge_stream_Native.glsl"),s).unwrap();
        }
        let (mut path,bridge,particle)=particles(false,false);
        assert_eq!(path.node(bridge).unwrap().module_id,BRIDGE);
        assert_eq!(output_slot(path.node(bridge).unwrap().definition()),Some(3));
        set(&mut path,bridge,"rpm_z",json!(8.));
        let s=check(&path);assert!(s.contains("maker_curve3_orient(maker_curve3_bridge("));
        assert_eq!(cache_pair(&path),Some((bridge,particle)));
        let cached=cache_source(&path,bridge,particle).unwrap();
        assert!(cached.contains("maker_curve3_orient(")&&cached.contains("mat3 maker_cv_rotation("));
        if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT3B_EXPORT_DIR"){
            std::fs::write(std::path::Path::new(&dir).join("bridge_cache_helper.glsl"),cached).unwrap();
        }
        let mut wire=crate::maker::project_graph_to_wire(&path);
        for node in wire["nodes"].as_array_mut().unwrap(){
            if node["module_id"]==BRIDGE{
                node["saved_outputs"].as_array_mut().unwrap().truncate(2);
                node["parameters"].as_object_mut().unwrap().retain(|k,_|k=="tube_radius");
            }
        }
        let restored=crate::maker::project_graph_from_wire(&wire).unwrap();
        assert_eq!(restored.connections,path.connections);
        assert_eq!(restored.node(bridge).unwrap().parameters["rpm_z"],json!(0));
    }
    #[test]
    fn geometry_retrofit_batch3a_stitched_view_with_rail_streams(){
        let (mut g,c)=stitch();
        let out=g.nodes[0].id;
        g.disconnect_input(out,0);
        g.connect(c,5,out,0).unwrap();
        let s=check(&g);
        assert!(s.contains(&format!("maker_curve3_view_{c}(")));
        assert!(s.contains("maker_curve3_point_at(rail0,t)"));
        assert!(s.contains("maker_curve3_point_at(rail1,u)"));
        if let Some(dir)=std::env::var_os("MAKER_GEOMETRY_RETROFIT3_EXPORT_DIR"){
            std::fs::write(std::path::Path::new(&dir).join("stitched_streams_Native.glsl"),s).unwrap();
        }
    }
    fn check(g:&Graph)->String{
        g.validate_renderable().unwrap();
        let s=fragment_source_for_file_export(g,"",ExportFormat::Native).unwrap();
        assert!(s.contains("struct MakerCurveStream3D"));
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
    fn batch14_spatial_curve_registry_and_conflicting_controls(){
        let (mut g,a,p)=particles(true,false);
        let output=output_slot(g.node(a).unwrap().definition()).unwrap();
        let input=slot(g.node(p).unwrap().definition(),Direction::Input,PATH).unwrap();
        // Viviani retains its pre-retrofit stream slot even though new
        // direct value outputs now follow it.
        assert_eq!(output,5);
        assert_eq!(g.node(a).unwrap().legacy_output_count(),9);
        assert_eq!(input,g.node(p).unwrap().legacy_input_count());
        assert_eq!(g.node(a).unwrap().output_port(output).unwrap().ty,PORT_TYPE);
        let other=add(&mut g,"screenshaver.geometry.spherical_orbital_path_3d",0.,-300.);
        for i in 2..6{
            assert!(g.check_connection(other,0,p,i).is_err());
            let mut x=g.clone();x.disconnect_input(p,input);x.connect(other,0,p,i).unwrap();
            assert!(x.check_connection(a,output,p,input).is_err());
            x.connections.push(Connection{from:a,from_port:output,to:p,to_port:input});
            assert!(x.validate().is_err());
            let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&x)).unwrap();
            assert_eq!(restored.unresolved_connections.len(),1);
            // Also test the reverse saved order: first valid wire wins.
            x.connections.reverse();
            let restored=crate::maker::project_graph_from_wire(&crate::maker::project_graph_to_wire(&x)).unwrap();
            assert_eq!(restored.unresolved_connections.len(),1);
        }
        let mut x=g.clone();let source2=add(&mut x,"screenshaver.geometry.bezier_curve_field_2d",0.,-600.);
        let target2=add(&mut x,"screenshaver.geometry.curve_stitching_field_2d",300.,-600.);
        let p2=super::super::curves::output_slot(x.node(source2).unwrap().definition()).unwrap();
        let i2=resources::port_id(x.node(target2).unwrap().definition(),Direction::Input,"curve_a2d").unwrap().slot;
        assert!(x.check_connection(source2,p2,p,input).is_err());
        assert!(x.check_connection(a,output,target2,i2).is_err());
        assert!(x.check_connection(a,output,x.nodes[0].id,0).is_err());
        for key in ["from_resource_type","to_resource_type"]{
            let mut corrupted=crate::maker::project_graph_to_wire(&g);
            let r=corrupted["connections"].as_array_mut().unwrap().iter_mut().find(|r|r[key]==PORT_TYPE).unwrap();
            r[key]=json!(super::super::curves::PORT_TYPE);
            let result=crate::maker::project_graph_from_wire(&corrupted).unwrap();
            assert_eq!(result.unresolved_connections.len(),1);
        }
        let mut old=g.clone();old.disconnect_input(p,input);
        assert!(!fragment_source(&old).unwrap().contains("MakerCurveStream3D"));
        for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            assert!(fragment_source_for_file_export(&g,"",format).is_err());
        }
    }
    #[test]
    fn batch14_examples_and_callable(){
        let (g,_,_)=particles(true,false);example(&g,"23_Viviani_Stream_Particles");
        let g=tube();example(&g,"24_Viviani_Stream_Tube");
        let s=check(&g);assert!(s.contains("MakerCurveStream3D maker_callable_")&&s.contains("maker_curve3_tube("));
        let (g,c)=stitch();example(&g,"25_Spatial_Spline_Stitched_Web");
        let s=check(&g);assert!(s.contains("maker_curve3_point_at(rail0,t)")&&s.contains("maker_curve3_point_at(rail1,u)"));
        for name in [A,B]{
            let mut one=g.clone();let i=slot(one.node(c).unwrap().definition(),Direction::Input,name).unwrap();one.disconnect_input(c,i);check(&one);
        }
        let (g,_,_)=particles(false,true);
        let s=check(&g);assert!(s.contains("if(mode==2&&!path.closed)mode=1;"));
        let (mut g,_,p)=particles(true,false);
        let root=g.nodes[0].id;let mask=add(&mut g,"screenshaver.compositing.masked_color_blend",940.,300.);
        g.disconnect_input(root,0);g.connect(p,0,mask,0).unwrap();wire(&mut g,mask,"rgb_buffer",root,"rgb_buffer");
        let s=check(&g);assert!(resources::active(&g));assert!(s.contains("Screenshaver-Multipass-v1:"));
    }
    #[test]
    #[ignore="requires offscreen OpenGL 3.3 context"]
    fn batch14_native_gl_spatial_curve_streams(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker spatial curve test",96,72).hidden().opengl().build().unwrap();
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
        let probe=format!("#version 330 core\n{GLSL}\nout vec4 fragColor;\n{}",r#"
void main(){
    MakerCurveStream3D a=maker_curve3_bridge(vec3(0.0),vec3(1.0,0.0,0.0),vec3(0.0));
    MakerCurveStream3D b=maker_curve3_viviani(1.0,0.13);
    MakerCurveStream3D c=maker_curve3_spline(4.,0.0,1.0,vec3(0.,0.,0.),vec3(1.,0.,0.),vec3(1.,1.,0.),vec3(0.,1.,0.),vec3(0.),vec3(0.));
    MakerCurveStream3D z=maker_curve3_bridge(vec3(0.2),vec3(0.2),vec3(0.0));
    bool ok=a.count==17&&!a.closed&&b.count==129&&b.closed&&c.count==65&&c.closed;
    ok=ok&&length(maker_curve3_point_at(a,0.23)-vec3(0.23,0.,0.))<0.0001;
    ok=ok&&all(equal(b.points[0],b.points[128]))&&all(equal(c.points[0],c.points[64]));
    ok=ok&&length(maker_curve3_point_at(c,0.25)-vec3(1.,0.,0.))<0.0001;
    ok=ok&&length(maker_curve3_tube(vec3(.4,.3,0.),a,.1)-vec2(.2,.4))<0.0001;
    ok=ok&&length(maker_curve3_tube(vec3(.2),z,.1)-vec2(-.1,0.))<0.0001;
    fragColor=ok?vec4(1.0):vec4(0.0,0.0,0.0,1.0);
}"#);
        assert!(render_native(&probe,0.0).chunks_exact(4).all(|p|p==[255,255,255,255]));
        let (g,_,p)=particles(true,false);let s=check(&g);
        let f=render_native(&s,0.0);assert!(f.chunks_exact(4).filter(|p|p[0]>50).count()>10);
        assert_ne!(f,render_native(&s,1.0));
        let frames=render(&g,3);assert_ne!(frames[0],frames[2]);
        let mut reversed=g.clone();set(&mut reversed,p,"speed",json!(-0.19));assert_ne!(render_native(&s,0.4),render_native(&check(&reversed),0.4));
        let (g,_,_)=particles(false,true);assert!(render_native(&check(&g),0.0).chunks_exact(4).any(|p|p[0]>50));
        let s=check(&tube());let p=render_native(&s,0.0);assert!(p.chunks_exact(4).any(|p|p[0]>50));assert_ne!(p,render_native(&s,1.0));
        let (g,c)=stitch();let s=check(&g);let p=render_native(&s,0.0);assert!(p.chunks_exact(4).any(|p|p[0]>50));
        let mut one=g.clone();let i=slot(one.node(c).unwrap().definition(),Direction::Input,A).unwrap();one.disconnect_input(c,i);
        assert_ne!(p,render_native(&check(&one),0.0));
        let (mut mixed,_,p)=particles(true,false);let out=mixed.nodes[0].id;
        let mask=add(&mut mixed,"screenshaver.compositing.masked_color_blend",940.,300.);
        mixed.disconnect_input(out,0);mixed.connect(p,0,mask,0).unwrap();wire(&mut mixed,mask,"rgb_buffer",out,"rgb_buffer");
        assert!(render(&mixed,1)[0].chunks_exact(4).any(|p|p[0]>50));
        eprintln!("BATCH14_NATIVE_GL contract, three sources, particle animation, open-path forwarding, tube, stitching, callable, and buffer/MP4-frame rendering passed");
    }
}
