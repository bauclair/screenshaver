//! Bounded, ordered 2D polylines, not raster images or callable distance fields.
//! One path per port; count includes its endpoint (duplicated for closed paths).
//! Values are built in the ordinary evaluation context, without an extra pass.
use super::resources::{self, Binding, Direction, PortDeclaration, ResourceContract};
use crate::maker_graph::{Connection, Graph, Node, NodeId};
use crate::maker_module::{Module, Trust};
use crate::manage_localization::runtime_text_or_factory_english as tr;
use std::collections::{HashMap, HashSet};

pub(crate) const PORT_TYPE: &str = "curve_stream";
const BEZIER: &str = "screenshaver.geometry.bezier_curve_field_2d";
const TROCHOID: &str = "screenshaver.geometry.trochoidal_curve_field_2d";
const POLAR: &str = "screenshaver.geometry.classical_polar_curve_field_2d";
const DAMPED: &str = "screenshaver.geometry.damped_harmonic_curve_field_2d";
const STITCH: &str = "screenshaver.geometry.curve_stitching_field_2d";
const BUNDLE: &str = "screenshaver.geometry.parametric_curve_bundle_accumulation_2d";
pub(super) const MODULES: [&str; 6] = [BEZIER, TROCHOID, POLAR, DAMPED, STITCH, BUNDLE];
const RAILS: [&str; 2] = ["curve_a2d", "curve_b2d"];
const fn decl(id: &'static str, binding: Binding) -> PortDeclaration {
    PortDeclaration { id, contract: ResourceContract::CurveStream2D, binding }
}
const OUT: PortDeclaration = decl("curve_stream2d", Binding::CurveOutput);
const IN: [PortDeclaration; 2] = [
    decl(RAILS[0], Binding::CurveInput), decl(RAILS[1], Binding::CurveInput),
];
pub(super) fn declarations(m: &Module) -> &'static [PortDeclaration] {
    if m.trust != Trust::Official { return &[]; }
    match m.id.as_str() {
        BEZIER | TROCHOID | POLAR | DAMPED => &[OUT],
        STITCH | BUNDLE => &IN,
        _ => &[],
    }
}
fn slot(m: &Module, d: Direction, name: &str) -> Option<usize> {
    resources::port_id(m,d,name).filter(|p|p.declaration.contract==ResourceContract::CurveStream2D).map(|p|p.slot)
}
pub(crate) fn output_slot(m: &Module) -> Option<usize> {
    if declarations(m).is_empty() { return None; }
    slot(m,Direction::Output,OUT.id)
}
pub(crate) fn input_wires(graph: &Graph, id: NodeId) -> [Option<Connection>; 2] {
    let Some(m)=graph.node(id).and_then(Node::resolved_definition) else {return [None;2]};
    if declarations(m).is_empty() {return [None;2]}
    RAILS.map(|name|slot(m,Direction::Input,name).and_then(|p|graph.input_connection(id,p)))
}
pub(super) fn output_used(graph: &Graph,id: NodeId,reachable: &HashSet<NodeId>) -> bool {
    graph.node(id).and_then(Node::resolved_definition).and_then(output_slot)
        .is_some_and(|p|graph.connections.iter().any(|c|c.from==id&&c.from_port==p&&reachable.contains(&c.to)))
}
pub(crate) fn active_in(graph: &Graph,reachable: &HashSet<NodeId>) -> bool {
    graph.connections.iter().any(|c|reachable.contains(&c.from)&&reachable.contains(&c.to)
        && graph.node(c.from).and_then(Node::resolved_definition).and_then(output_slot)==Some(c.from_port))
}
// A curve replaces BOTH endpoints of its rail. It does not alter the other
// rail or consumer controls. Check conflict in either connection order.
pub(super) fn alternative_inputs(m: &Module, port: usize) -> Option<[Option<usize>;2]> {
    if !matches!(m.id.as_str(),STITCH|BUNDLE) || declarations(m).is_empty(){return None}
    for (i,rail) in RAILS.iter().enumerate(){
        let s=slot(m,Direction::Input,rail)?;
        let names=if i==0{["a_start","a_end"]}else{["b_start","b_end"]};
        let endpoints=names.map(|name|m.inputs.iter().position(|p|p.id==name));
        if port==s{return Some(endpoints)}
        if endpoints.contains(&Some(port)){return Some([Some(s),None])}
    }
    None
}
pub(crate) fn validate_connection(graph:&Graph,c:Connection)->Result<(),String>{
    let target=graph.node(c.to).and_then(Node::resolved_definition).and_then(|m|resources::port_at(m,Direction::Input,c.to_port));
    let source=graph.node(c.from).and_then(Node::resolved_definition).and_then(|m|resources::port_at(m,Direction::Output,c.from_port));
    if !source.is_some_and(|p|p.declaration.contract==ResourceContract::CurveStream2D&&p.declaration.binding==Binding::CurveOutput)
        || !target.is_some_and(|p|p.declaration.contract==ResourceContract::CurveStream2D&&p.declaration.binding==Binding::CurveInput){
        return Err(tr("maker.curve.invalid"))
    }
    Ok(())
}

pub(crate) const GLSL: &str = r#"
struct MakerCurveStream2D { vec2 points[129]; int count; bool closed; };
float maker_curve_safe(float x){return isnan(x)||isinf(x)?0.0:clamp(x,-10000.0,10000.0);}
vec2 maker_curve_safe_point(vec2 p){return vec2(maker_curve_safe(p.x),maker_curve_safe(p.y));}
int maker_curve_segments(float n){return int(clamp(floor(maker_curve_safe(n)+0.5),16.0,128.0));}
// All 129 entries are initialized, including unused tail entries.
vec2 maker_curve_point_at(MakerCurveStream2D path,float t){
    float s=clamp(t,0.0,1.0)*float(path.count-1);
    int a=int(floor(s)); int b=min(a+1,path.count-1);
    return mix(path.points[a],path.points[b],fract(s));
}
MakerCurveStream2D maker_curve_bezier(vec2 center,float family,vec2 a,vec2 b,vec2 c,vec2 d,float segments){
    MakerCurveStream2D path; int n=maker_curve_segments(segments); path.count=n+1;path.closed=false;
    for(int i=0;i<129;++i){
        if(i>n){path.points[i]=path.points[n];continue;}
        float t=float(min(i,n))/float(n);
        vec2 ab=mix(a,b,t),bc=mix(b,c,t),cd=mix(c,d,t),v=mix(ab,bc,t);
        path.points[i]=maker_curve_safe_point(center+(family<0.5?mix(v,mix(bc,cd,t),t):v));
    }return path;
}
MakerCurveStream2D maker_curve_trochoid(vec2 center,float family,float R,float rr,float pen,float turns,float segments,float orientation){
    MakerCurveStream2D path;int n=maker_curve_segments(segments);path.count=n+1;path.closed=false;
    bool outer=family>0.5&&family<1.5||family>2.5;
    float r=outer?rr:min(rr,R),d=family>1.5?r:pen,k=outer?R+r:R-r;
    float co=cos(orientation),si=sin(orientation);mat2 rot=mat2(co,si,-si,co);
    for(int i=0;i<129;++i){
        if(i>n){path.points[i]=path.points[n];continue;}
        float t=6.2831853*floor(turns+0.5)*float(min(i,n))/float(n),a=k/max(r,0.000001)*t;
        vec2 v=outer?vec2(k*cos(t)-d*cos(a),k*sin(t)-d*sin(a)):vec2(k*cos(t)+d*cos(a),k*sin(t)-d*sin(a));
        path.points[i]=maker_curve_safe_point(center+rot*v);
    }return path;
}
MakerCurveStream2D maker_curve_polar(vec2 center,float family,float radius,float shape,float orientation,float segments){
    MakerCurveStream2D path;int n=maker_curve_segments(segments);path.count=n+1;path.closed=true;
    float co=cos(orientation),si=sin(orientation);mat2 rot=mat2(co,si,-si,co);
    for(int i=0;i<129;++i){
        if(i>n){path.points[i]=path.points[n];continue;}
        float t=float(min(i,n))/float(n),a=6.28318530718*t,r=0.0;vec2 v=vec2(0.0);
        if(family<0.5)r=radius*(1.0+cos(a));
        else if(family<1.5)r=radius*(shape+cos(a));
        else if(family<2.5)v=radius*0.5*vec2(3.0*cos(a)-cos(3.0*a),3.0*sin(a)-sin(3.0*a));
        else if(family<3.5){a*=3.0;float q=cos(a/3.0);r=2.0*radius*q*q*q;}
        else {a*=12.0;float q=sin(a/12.0);r=radius*0.25*(exp(cos(a))-2.0*cos(4.0*a)-q*q*q*q*q);}
        if(family<1.5||family>=2.5)v=r*vec2(cos(a),sin(a));
        path.points[i]=i>=n?path.points[0]:maker_curve_safe_point(center+rot*v);
    }return path;
}
MakerCurveStream2D maker_curve_damped(vec2 center,float radius,float turns,float xf,float yf,float sx,float sy,float weight,float decay,float decay2,float phase,float segments){
    MakerCurveStream2D path;int n=maker_curve_segments(segments);path.count=n+1;path.closed=false;
    for(int i=0;i<129;++i){
        if(i>n){path.points[i]=path.points[n];continue;}
        float t=float(min(i,n))/float(n),a=6.28318530718*turns*t;
        vec2 v=radius*(exp(-decay*t)*vec2(sin(a*xf),sin(a*yf+phase))+weight*exp(-decay2*t)*vec2(sin(a*sx+phase),sin(a*sy)));
        path.points[i]=maker_curve_safe_point(center+v);
    }return path;
}
"#;
type Vars = HashMap<String,String>;
pub(super) fn output_expression(m:&Module,vars:&Vars)->Result<String,String>{
    let expr=match m.id.as_str(){
        BEZIER=>"maker_curve_bezier({center},{family},vec2({p0_x},{p0_y}),vec2({p1_x},{p1_y}),vec2({p2_x},{p2_y}),vec2({p3_x},{p3_y}),{segments})",
        TROCHOID=>"maker_curve_trochoid({center},{family},{fixed_radius},{rolling_radius},{pen_offset},{turns},{segments},{orientation})",
        POLAR=>"maker_curve_polar({center},{family},{radius},{shape},{orientation},{segments})",
        DAMPED=>"maker_curve_damped({center},{radius},{turns},{x_frequency},{y_frequency},{secondary_x},{secondary_y},{secondary_weight},{decay},{secondary_decay},{phase},{segments})",
        _=>return Err(tr("maker.curve.invalid"))
    };
    super::substitute(expr,vars)
}
struct RailSpec {
    function: &'static str,
    result: &'static str,
    signature_end: &'static str,
    points: [&'static str;2],
    parameters: [&'static str;2],
}
fn rail_spec(m:&Module)->Option<RailSpec>{
    match m.id.as_str(){
        STITCH=>Some(RailSpec{function:"maker_curve_stitches",result:"MakerCurveStitches",
            signature_end:"float width, float softness) {",
            points:["maker_stitch_rail(a_start,a_control,a_end,t)","maker_stitch_rail(b_start,b_control,b_end,u)"],parameters:["t","u"]}),
        BUNDLE=>Some(RailSpec{function:"maker_accum_parametric_curve_bundle_accumulation_2d_eval",result:"maker_accum_parametric_curve_bundle_accumulation_2d_Result",
            signature_end:"float half_width, float softness){",
            points:["maker_accum_parametric_curve_bundle_accumulation_2d_rail(a_start,a_end,a_bend,f)","maker_accum_parametric_curve_bundle_accumulation_2d_rail(b_start,b_end,b_bend,u)"],parameters:["f","u"]}),
        _=>None,
    }
}
// Reuse the EXACT existing consumer evaluation, replacing only the rail
// expressions for the explicitly connected inputs. Emit after authored helpers.
// Fail closed if an authored helper's signature or rail expression changes.
pub(crate) fn helper(graph:&Graph,id:NodeId,m:&Module)->Result<Option<String>,String>{
    let wires=input_wires(graph,id);
    if wires.iter().all(Option::is_none){return Ok(None)}
    let spec=rail_spec(m).ok_or_else(||tr("maker.curve.invalid"))?;
    let start=format!("{} {}(",spec.result,spec.function);
    let (_,body)=m.helpers.split_once(&start).ok_or_else(||tr("maker.curve.invalid"))?;
    let mut body=body.to_owned();
    if body.matches(spec.signature_end).count()!=1{return Err(tr("maker.curve.invalid"))}
    let mut args=String::new();
    for i in 0..2{
        if wires[i].is_none(){continue}
        if body.matches(spec.points[i]).count()!=1{return Err(tr("maker.curve.invalid"))}
        args.push_str(&format!(", MakerCurveStream2D rail{i}"));
        body=body.replace(spec.points[i],&format!("maker_curve_point_at(rail{i},{})",spec.parameters[i]));
    }
    let signature=spec.signature_end.replacen(')',&format!("{args})"),1);
    body=body.replacen(spec.signature_end,&signature,1);
    Ok(Some(format!("{} maker_curve_rails_{id}({body}\n",spec.result)))
}
// Evaluate the original result structure once: all ordinary outputs remain
// available, and no redundant per-output curve construction is introduced.
pub(super) fn bind_consumer(
    graph:&Graph,id:NodeId,m:&Module,vars:&Vars,setup:&mut String,
    mut resolve:impl FnMut(Connection)->Result<String,String>,
)->Result<Option<String>,String>{
    let wires=input_wires(graph,id);
    if wires.iter().all(Option::is_none){return Ok(None)}
    let spec=rail_spec(m).ok_or_else(||tr("maker.curve.invalid"))?;
    let expr=super::substitute(&m.glsl_outputs[0],vars)?;
    let (head,_)=expr.rsplit_once(").").ok_or_else(||tr("maker.curve.invalid"))?;
    let args=head.strip_prefix(&format!("{}(",spec.function)).ok_or_else(||tr("maker.curve.invalid"))?;
    let mut args=args.to_owned();
    for (i,c) in wires.into_iter().enumerate(){
        if let Some(c)=c{
            let value=resolve(c)?;
            let name=format!("maker_curve_rail_{id}_{i}");
            setup.push_str(&format!("  MakerCurveStream2D {name}={value};\n"));
            args.push_str(&format!(",{name}"));
        }
    }
    let result=format!("maker_curve_result_{id}");
    setup.push_str(&format!("  {} {result}=maker_curve_rails_{id}({args});\n",spec.result));
    Ok(Some(result))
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
    fn stream(g:&mut Graph,a:NodeId,b:NodeId,i:usize){wire(g,a,OUT.id,b,RAILS[i]);}
    fn color(g:&mut Graph,source:NodeId,port:&str)->NodeId{
        let out=g.nodes[0].id;let c=add(g,"screenshaver.color.linear_rgb_gradient",680.,20.);
        set(g,c,"start_color",json!([0.015,0.022,0.04]));set(g,c,"end_color",json!([0.79,0.91,0.99]));
        wire(g,source,port,c,"value");wire(g,c,"color",out,"color");
        g.node_mut(out).unwrap().pos=[980.,20.];c
    }
    fn stitch()->(Graph,NodeId,NodeId,NodeId){
        let mut g=init();let a=add(&mut g,BEZIER,0.,0.);let b=add(&mut g,POLAR,0.,340.);
        let consumer=add(&mut g,STITCH,340.,20.);
        for (p,v) in [("p0_x",-0.52),("p0_y",-0.36),("p1_x",-0.62),("p1_y",-0.10),("p2_x",-0.40),("p2_y",0.16),("p3_x",-0.48),("p3_y",0.39)]{
            set(&mut g,a,p,json!(v));
        }
        set(&mut g,b,"family",json!(2));set(&mut g,b,"radius",json!(0.19));set(&mut g,b,"orientation",json!(0.8));
        set(&mut g,consumer,"count",json!(43));set(&mut g,consumer,"width",json!(0.003));set(&mut g,consumer,"softness",json!(0.004));
        stream(&mut g,a,consumer,0);stream(&mut g,b,consumer,1);color(&mut g,consumer,"mask");
        (g,a,b,consumer)
    }
    fn bundle()->Graph{
        let mut g=init();let a=add(&mut g,DAMPED,0.,0.);let b=add(&mut g,TROCHOID,0.,380.);
        let c=add(&mut g,BUNDLE,340.,20.);
        set(&mut g,a,"radius",json!(0.29));set(&mut g,a,"turns",json!(1.0));set(&mut g,a,"decay",json!(0.5));
        set(&mut g,b,"fixed_radius",json!(0.16));set(&mut g,b,"rolling_radius",json!(0.07));set(&mut g,b,"pen_offset",json!(0.2));
        set(&mut g,b,"turns",json!(1));set(&mut g,b,"segments",json!(64));
        set(&mut g,c,"count",json!(18));set(&mut g,c,"segments",json!(32));set(&mut g,c,"oscillation",json!(0.52));set(&mut g,c,"speed",json!(3.2));
        stream(&mut g,a,c,0);stream(&mut g,b,c,1);color(&mut g,c,"line_mask");g
    }
    fn check(g:&Graph)->String{
        g.validate_renderable().unwrap();
        let s=fragment_source_for_file_export(g,"",ExportFormat::Native).unwrap();
        assert!(s.contains("struct MakerCurveStream2D"));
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
        let s=check(g);
        assert!(!resources::active(g));assert!(!s.contains("Screenshaver-Multipass-v1:"));
        if let Some(path)=std::env::var_os("MAKER_RESOURCE_TEST_DIR"){
            let dir=std::path::Path::new(&path);
            std::fs::write(dir.join(format!("{name}.glsl")),s).unwrap();
            std::fs::write(dir.join(format!("{name}.smprj")),serde_json::to_string_pretty(&json!({
                "format":"screenshaver-maker-project","version":1,"graph":crate::maker::project_graph_to_wire(g)})).unwrap()).unwrap();
        }
    }
    #[test]
    fn batch13_curve_ports_and_roundtrip(){
        let (g,a,b,c)=stitch();let s=check(&g);
        let n=g.node(a).unwrap();let o=output_slot(n.definition()).unwrap();
        let t=g.node(c).unwrap();let ia=slot(t.definition(),Direction::Input,RAILS[0]).unwrap();
        let ib=slot(t.definition(),Direction::Input,RAILS[1]).unwrap();
        assert_eq!(o,n.legacy_output_count());assert_eq!(ia,t.legacy_input_count());assert_eq!(ib,ia+1);
        assert_eq!(n.output_port(o).unwrap().ty,PORT_TYPE);
        assert!(s.contains("maker_curve_point_at(rail0,t)")&&s.contains("maker_curve_point_at(rail1,u)"));
        assert!(g.check_connection(a,o,g.nodes[0].id,0).is_err());
        assert!(g.check_connection(a,0,c,ia).is_err());
        let mut x=g.clone();let uv=add(&mut x,"screenshaver.coordinates.uv",0.,-300.);
        // Both endpoints are alternatives, on both rails and in either order.
        for (rail,source,endpoints) in [(ia,a,[1,2]),(ib,b,[3,4])]{
            let stream_slot=output_slot(x.node(source).unwrap().definition()).unwrap();
            for endpoint in endpoints{
                assert!(x.check_connection(uv,0,c,endpoint).is_err());
                let mut y=x.clone();y.disconnect_input(c,rail);y.connect(uv,0,c,endpoint).unwrap();
                assert!(y.check_connection(source,stream_slot,c,rail).is_err());
                y.connections.push(Connection{from:source,from_port:stream_slot,to:c,to_port:rail});
                assert!(y.validate().is_err());
            }
        }
        for key in ["from_resource_type","to_resource_type"]{
            let mut saved=crate::maker::project_graph_to_wire(&g);
            let record=saved["connections"].as_array_mut().unwrap().iter_mut().find(|r|r[key]==PORT_TYPE).unwrap();
            record[key]=json!("material3d");
            let r=crate::maker::project_graph_from_wire(&saved).unwrap();
            assert_eq!(r.unresolved_connections.len(),1);
        }
        for format in [ExportFormat::Shadertoy,ExportFormat::Sandbox,ExportFormat::Isf]{
            assert!(fragment_source_for_file_export(&g,"",format).is_err());
        }
        let mut legacy=g.clone();legacy.disconnect_input(c,ia);legacy.disconnect_input(c,ib);
        assert!(!fragment_source(&legacy).unwrap().contains("MakerCurveStream2D"));
        // A single curve input is valid; fallback uses the authored opposite rail.
        let mut one=g.clone();one.disconnect_input(c,ib);let s=check(&one);
        assert!(s.contains("maker_curve_point_at(rail0,t)"));assert!(!s.contains("maker_curve_point_at(rail1,u)"));
    }
    #[test]
    fn batch13_examples_and_callable(){
        let (g,_,_,_)=stitch();example(&g,"21_Curve_Stream_String_Art");
        let g=bundle();example(&g,"22_Curve_Stream_Animated_Bundle");
        let (mut g,a,b,c)=stitch();
        let out=g.nodes[0].id;g.disconnect_input(out,0);
        let normal=add(&mut g,"screenshaver.geometry.height_field_normal_2d",680.,300.);
        wire(&mut g,c,"callable_field",normal,"field");
        wire(&mut g,normal,"normal",out,"color");
        let s=check(&g);
        for n in [a,b]{
            let port=output_slot(g.node(n).unwrap().definition()).unwrap();
            assert!(s.contains(&format!("MakerCurveStream2D maker_callable_{n}_{port}(vec3 maker_position)")));
            assert!(s.contains(&format!("maker_callable_{n}_{port}(maker_position)")));
        }
        assert!(s.contains("maker_curve_rails_"));
        // Spatial capture is optional and independent of the curve contract.
        let (mut g,_,_,_)=stitch();
        let root=g.nodes[0].id;let original=g.input_connection(root,0).unwrap().from;
        let mask=add(&mut g,"screenshaver.compositing.masked_color_blend",940.,0.);
        g.disconnect_input(root,0);g.connect(original,0,mask,0).unwrap();
        wire(&mut g,mask,"rgb_buffer",root,"rgb_buffer");
        let s=check(&g);assert!(resources::active(&g));assert!(s.contains("Screenshaver-Multipass-v1:"));
    }
    #[test]
    #[ignore="requires offscreen OpenGL 3.3 context"]
    fn batch13_native_gl_curve_streams(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker curve stream test",96,72).hidden().opengl().build().unwrap();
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
        // Contract-level shader test: closed endpoint, cap, minimum, and
        // interpolation of a straight quadratic path at a non-index sample.
        let probe=format!("#version 330 core\n{GLSL}\nout vec4 fragColor;\n{}",r#"
void main(){
    MakerCurveStream2D a=maker_curve_bezier(vec2(0.2),1.0,vec2(0.0),vec2(0.5),vec2(1.0),vec2(9.0),16.0);
    MakerCurveStream2D b=maker_curve_polar(vec2(0.0),0.0,0.3,0.5,0.0,512.0);
    bool ok=a.count==17&&!a.closed&&b.count==129&&b.closed;
    ok=ok&&length(maker_curve_point_at(a,0.23)-vec2(0.43))<0.0001;
    ok=ok&&length(maker_curve_point_at(a,1.0)-vec2(1.2))<0.0001;
    ok=ok&&all(equal(b.points[0],b.points[b.count-1]));
    fragColor=ok?vec4(1.0):vec4(0.0,0.0,0.0,1.0);
}"#);
        assert!(render_native(&probe,0.0).chunks_exact(4).all(|p|p==[255,255,255,255]));
        let (g,a,_,_)=stitch();let s=check(&g);
        let p=render_native(&s,0.0);
        assert!(p.chunks_exact(4).filter(|p|p[0]>50).count()>30);
        let preview=render(&g,1);
        assert!(preview[0].chunks_exact(4).filter(|p|p[0]>50).count()>30);
        let mut changed=g.clone();set(&mut changed,a,"p2_y",json!(-0.35));
        assert_ne!(preview,render(&changed,1));
        let g=bundle();let s=check(&g);
        assert_ne!(render_native(&s,0.0),render_native(&s,1.0));
        let frames=render(&g,3);
        assert_ne!(frames[0],frames[2]);
        let (mut g,_,_,c)=stitch();let out=g.nodes[0].id;g.disconnect_input(out,0);
        let normal=add(&mut g,"screenshaver.geometry.height_field_normal_2d",680.,300.);
        wire(&mut g,c,"callable_field",normal,"field");wire(&mut g,normal,"normal",out,"color");
        let p=render_native(&check(&g),0.0);
        assert!(p.chunks_exact(4).any(|p|p[0]!=p[1]));
        // Both partial-rail configurations and the old default fallback
        // compile in ordinary native export; they must not coincide with
        // the fully connected two-rail scene.
        let (g,_,_,c)=stitch();
        let node=g.node(c).unwrap();let a=slot(node.definition(),Direction::Input,RAILS[0]).unwrap();
        let b=slot(node.definition(),Direction::Input,RAILS[1]).unwrap();
        let both=render_native(&check(&g),0.0);
        for disconnected in [a,b]{
            let mut one=g.clone();one.disconnect_input(c,disconnected);
            let p=render_native(&check(&one),0.0);assert_ne!(p,both);
        }
        let mut mixed=g.clone();let out=mixed.nodes[0].id;
        let original=mixed.input_connection(out,0).unwrap().from;
        let mask=add(&mut mixed,"screenshaver.compositing.masked_color_blend",940.,0.);
        mixed.disconnect_input(out,0);mixed.connect(original,0,mask,0).unwrap();
        wire(&mut mixed,mask,"rgb_buffer",out,"rgb_buffer");
        assert!(resources::active(&mixed));
        let pixels=render(&mixed,1);
        assert!(pixels[0].chunks_exact(4).filter(|p|p[0]>50).count()>30);
        eprintln!("BATCH13_NATIVE_GL contract, both consumers, partial rails, all producers, animation, callable, mixed buffer and MP4-frame renderer passed");
    }
}
