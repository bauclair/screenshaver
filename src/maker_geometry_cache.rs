//! Optional exact, native current-frame preparation of audited geometry.
//! No new public ports or project fields. Retain original helper arithmetic
//! in the fallback and third-party code, including query-specific distance,
//! clipping, accumulation, tie order, and callable sample coordinates.
use crate::maker_graph::{Graph,Node};
use crate::maker_module::{Module,Trust};
use crate::compile_shader::multipass as mp;
use sha2::{Digest,Sha256};
use std::borrow::Cow;

const SP2:&str="screenshaver.geometry.spirographic_gear_curve_field_2d";
const SP3:&str="screenshaver.geometry.spirographic_gear_curve_field_3d";
const CARD:&str="screenshaver.geometry.modular_cardioid_web_2d";
const DAMP:&str="screenshaver.geometry.damped_harmonic_curve_field_2d";
const POLAR:&str="screenshaver.geometry.classical_polar_curve_field_2d";
const TROCH:&str="screenshaver.geometry.trochoidal_curve_field_2d";
const BEZ:&str="screenshaver.geometry.bezier_curve_field_2d";
const HARM:&str="screenshaver.fields.harmonic_radial_curve_accumulation";
const HEAD:&str="#version 330 core\nuniform float iTime;\nout vec4 fragColor;\n";
const UNIFORMS:&str="#ifdef MAKER_GEOMETRY_USE_CACHE\nuniform sampler2D iChannel0;\nuniform int screenshaverGeometryCacheReady;\nbool maker_geom_ready(ivec2 expected){return screenshaverGeometryCacheReady!=0&&all(equal(textureSize(iChannel0,0),expected));}\n#endif\n";
const CARD_PREP:&str=include_str!("../assets/maker/runtime/geometry_cache/cardioid_prep.glsl");

fn known(id:&str)->Option<&'static str>{Some(match id{
    SP2=>"f37070e851059a8fe2b03744e45397aee533eec3b3ab256541c210cf9c74e2b7",
    SP3=>"c3f2e75ff3e00afec9dc4a4fe4476abd219df2a526d3887c023389af5af92e7e",
    CARD=>"79d8ed8714d32ab6802dff2eb0fe5661377a6983ac7d98553517a86de6b5809c",
    DAMP=>"307c0f9853dcc51cdff6a4a41c46a545d9cbb836def56096c05fc2a9650a7e01",
    POLAR=>"02b50f53fe2b051164983300476d86f4c32e7fc74c0f93867e48504270891401",
    TROCH=>"750c79b79451f44dd4cc3a969bf1c735585e90d376f04229a2da9e186b21830a",
    BEZ=>"b2faee064d4b87e7e9ddb5b87ed5c333dba59967253b9f600670d0b7c4e17d7e",
    _=>return None
})}
fn eligible_id(id:&str)->bool{matches!(id,CARD|DAMP|POLAR)}
fn audited(m:&Module)->bool{
    m.trust==Trust::Official&&known(&m.id).is_some_and(|hash|format!("{:x}",Sha256::digest(m.helpers.as_bytes()))==hash)
}
fn checked_parameters(n:&Node,m:&Module)->bool{
    m.parameters.iter().all(|p|{
        let Some(v)=n.parameters.get(&p.id)else{return false};
        if p.ty=="color3"{return v.as_array().is_some_and(|a|a.len()==3&&a.iter().all(|v|v.as_f64().is_some_and(|x|x.is_finite()&&(x as f32).is_finite()&&(0.0..=1.0).contains(&x))))}
        v.as_f64().is_some_and(|x|{let f=x as f32;f.is_finite()&&if p.ty=="choice"{f.fract()==0.0&&f>=0.0&&f<(p.options.len() as f32)}else{p.ty=="float"&&f>=p.min&&f<=p.max}})
    })
}
fn unwired(g:&Graph,n:&Node,id:&str,default:&str)->bool{
    n.definition().inputs.iter().position(|p|p.id==id&&p.default==default)
        .is_some_and(|i|g.input_connection(n.id,i).is_none())
}
fn num(n:&Node,id:&str)->Option<f32>{n.parameters.get(id)?.as_f64().map(|v|v as f32)}
fn literal(n:&Node,id:&str)->Option<String>{super::export_float(n.parameters.get(id)).ok()}
/// Choose one audited independent producer; existing passes, mixed caches,
/// duplicate helpers, and time/modulation wires retain their ordinary path.
pub(super) fn cache_producer(g:&Graph)->Option<&Node>{
    if !g.nodes.iter().any(|n|eligible_id(&n.module_id))||super::resources::active(g){return None}
    let reachable=g.output_reachable_ids();
    let mut candidate=None;
    for n in g.nodes.iter().filter(|n|reachable.contains(&n.id)){
        let m=n.resolved_definition()?;
        if m.trust!=Trust::Official||super::is_multipass_module(&m.id)||m.helpers.contains("iChannel")
            ||m.glsl_outputs.iter().any(|s|s.contains("iChannel"))||m.inputs.iter().any(|p|p.default.contains("iChannel")){return None}
        if !eligible_id(&m.id){continue}
        if candidate.is_some(){return None}
        if !audited(m)||!checked_parameters(n,m){return None}
        let big=match m.id.as_str(){
            CARD=>unwired(g,n,"time","u_time")&&unwired(g,n,"modulation","0.0")
                &&(num(n,"count")?+0.5).floor()>=256.&&num(n,"mapping")?==1.
                &&g.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)).all(|c|c.from_port==0),
            DAMP=>(num(n,"segments")?+0.5).floor()>=128.
                &&!super::curves::output_used(g,n.id,&reachable),
            POLAR=>(num(n,"segments")?+0.5).floor()>=384.&&num(n,"family")?==4.
                &&!super::curves::output_used(g,n.id,&reachable),
            _=>false
        };
        if !big{return None}
        candidate=Some(n);
    }
    candidate
}
fn unique(source:&str,from:&str,to:&str)->Option<String>{
    (source.matches(from).count()==1).then(||source.replacen(from,to,1))
}
fn section<'a>(s:&'a str,start:&str,end:&str)->Option<&'a str>{
    let s=&s[s.find(start)?..];Some(&s[..s.find(end)?])
}
fn guarded(old:&str,new:&str)->String{
    format!("\n#ifdef MAKER_GEOMETRY_USE_CACHE\n{new}\n#else\n{old}\n#endif\n")
}
// Names intentionally match the canonical function's local variables.
fn declarations(n:&Node,pairs:&[(&str,&str)])->Option<String>{
    let mut s=String::new();
    for (name,key) in pairs{s.push_str(&format!("float {name}={};\n",literal(n,key)?));}
    Some(s)
}
fn cardioid(n:&Node,helper:&str)->Option<(String,String,[i32;2])>{
    let mut pass=HEAD.to_owned();
    pass.push_str(section(helper,"vec2 maker_cweb_unit","MakerCardioidWeb maker_cweb_eval")?);
    pass.push_str("void main(){\n");
    pass.push_str(&declarations(n,&[("countRaw","count"),("radiusRaw","radius"),("aspectRaw","aspect"),("multiplier","multiplier"),("sweep","sweep"),("sweepFrequency","sweep_frequency"),("offsetRaw","offset"),("offsetSpeed","offset_speed"),("mapping","mapping"),("rotation","rotation"),("spin","spin")])?);
    pass.push_str("float t=iTime,modulation=0.0;\n");
    pass.push_str(section(helper,"    const float tau=","    float halfWidth=")?);
    pass.push_str(CARD_PREP);pass.push_str("}\n");
    let old=section(helper,"        // Periodically rebase","        vec2 v=end-start;")?;
    // Separation and degeneracy tests retain the same ordering; src/dst
    // recurrence isn't needed when the original geometry is in the cache.
    let new=r#"
        vec2 start,end;
        if(cached){
            float separation=abs(id-target);
            if(min(separation,n-separation)<0.00001)continue;
            vec4 ab=texelFetch(iChannel0,ivec2(i,0),0);
            start=center+ab.xy;end=center+ab.zw;
        }else{
            // Original recurrence, including the exact 32-chord rebasing.
            if(mod(id,32.0)==0.0){src=maker_cweb_unit(tau*id/n);dst=maker_cweb_unit(tau*target/n);}
            vec2 s=src,d=mapping>=0.5?maker_cweb_unit(tau*target/n):dst;
            src=maker_cweb_rotate(src,sourceStep);dst=maker_cweb_rotate(dst,targetStep);
            float separation=abs(id-target);
            if(min(separation,n-separation)<0.00001)continue;
            start=center+maker_cweb_rotate(s*scale,rot);end=center+maker_cweb_rotate(d*scale,rot);
        }
"#;
    let image=unique(helper,old,&guarded(old,new))?;
    let anchor="    float best2=1e20;";
    let image=unique(&image,anchor,&format!("{anchor}\n#ifdef MAKER_GEOMETRY_USE_CACHE\n    bool cached=maker_geom_ready(ivec2(256,1));\n#endif"))?;
    Some((pass,image,[256,1]))
}

// Prepare only expensive conventional curve points. Curve Streams use a
// different discretization and stay on the established analytic path.
fn planar(n:&Node,helper:&str)->Option<(String,String,[i32;2])>{
    let mut pass=HEAD.to_owned();pass.push_str("void main(){\n");
    let m=n.definition();
    for p in &m.parameters{pass.push_str(&format!("float {}={};\n",p.id,literal(n,&p.id)?));}
    pass.push_str("int i=int(gl_FragCoord.x);\nint n=int(clamp(floor(segments+.5),16.,512.));\nif(i>n){fragColor=vec4(0.0);return;}\n");
    let geom=section(helper,"float t=float(i)/float(n);"," v+=center;")?;
    pass.push_str(geom);pass.push_str("\nfragColor=vec4(v,0.0,0.0);\n}\n");
    let old="int n=int(clamp(floor(segments+.5),16.,512.));";
    let mut image=unique(helper,old,&format!("{old}\n#ifdef MAKER_GEOMETRY_USE_CACHE\nbool cached=maker_geom_ready(ivec2(513,1));\n#endif\n"))?;
    let g=geom.replacen("vec2 v;","",1);
    let new=format!("vec2 v;if(cached)v=texelFetch(iChannel0,ivec2(i,0),0).xy;else{{{g}}}");
    image=unique(&image,geom,&guarded(geom,&new))?;
    Some((pass,image,[513,1]))
}

pub(super) fn cache_source(g:&Graph,n:&Node,ordinary:&str)->Option<String>{
    let m=n.resolved_definition()?;
    if ordinary.contains(mp::MARKER)||ordinary.lines().any(|l|{
        let l=l.trim();l.starts_with("uniform ")&&l!="uniform float iTime;"&&l!="uniform vec3 iResolution;"
    })||ordinary.matches(m.helpers.as_str()).count()!=1{return None}
    let (pass,helper,size)=match m.id.as_str(){
        CARD=>cardioid(n,&m.helpers)?,
        DAMP|POLAR=>planar(n,&m.helpers)?,
        _=>return None
    };
    let mut image=unique(ordinary,&m.helpers,&helper)?;
    let anchor="uniform float iTime;\n";
    image=unique(&image,anchor,&format!("{anchor}{UNIFORMS}"))?;
    let manifest=serde_json::json!({"spatial":true,"buffers":[{"source":pass,"size":size,"channels":[null,null,null,null]}],"image":[{"buffer":0,"previous":false},null,null,null]});
    image.push_str(mp::GEOMETRY_CACHE_MARKER);image.push('\n');image.push_str(mp::MARKER);image.push_str(&manifest.to_string());image.push('\n');
    if image.len()>64*1024||image.matches("for(int ").count()>24||mp::validate_manifest_header(&image).is_err(){return None}
    Some(image)
}
// Explicit Optimize-only cohort. The ordinary compiler continues to exclude
// spirographic modules from automatic cache selection. Vertices depend only
// on authored parameters and global time, never on the sampled coordinates.
pub(super) fn spiro_producer(g:&Graph)->Option<&Node>{
    if super::resources::active(g)||super::resources::temporal_active(g){return None}
    let reachable=g.output_reachable_ids();
    let mut chosen=None;
    for n in g.nodes.iter().filter(|n|reachable.contains(&n.id)){
        let m=n.resolved_definition()?;
        if m.trust!=Trust::Official||super::is_multipass_module(&m.id)||m.helpers.contains("iChannel")
            ||m.glsl_outputs.iter().any(|s|s.contains("iChannel"))||m.inputs.iter().any(|p|p.default.contains("iChannel")){return None}
        if !matches!(m.id.as_str(),SP2|SP3){continue}
        if chosen.is_some()||!audited(m)||!checked_parameters(n,m)||!unwired(g,n,"time","u_time"){return None}
        // Color-only conventional uses; distance, tangent and callable
        // consumers have different numerical and quality requirements.
        let color=if m.id==SP3{1}else{0};
        if !g.connections.iter().filter(|c|c.from==n.id&&reachable.contains(&c.to)).all(|c|c.from_port==color){return None}
        chosen=Some(n);
    }
    chosen
}
fn spiro_helper<'a>(m:&'a Module,ordinary:&str)->Option<Cow<'a,str>>{
    let helper=portable_helper(m);
    if ordinary.matches(helper.as_ref()).count()!=1{return None}
    Some(helper)
}
fn spiro_args(n:&Node,keys:&[&str])->Option<String>{
    let mut args=Vec::new();
    for key in keys{
        let p=n.definition().parameters.iter().find(|p|p.id==*key)?;
        if p.ty=="color3"{
            let a=n.parameters.get(*key)?.as_array()?;
            if a.len()!=3{return None}
            args.push(format!("vec3({},{},{})",super::export_float(a.first()).ok()?,
                super::export_float(a.get(1)).ok()?,super::export_float(a.get(2)).ok()?));
        }else{args.push(literal(n,key)?);}
    }
    Some(args.join(","))
}
fn cached_vertex(helper:&str,ty:&str,point:&str,size:[i32;2],anchor:&str)->Option<String>{
    // Only change the audited loop's three endpoint evaluations, including
    // trace restart. Keep the original segment distance and shading math.
    let mut image=unique(helper,anchor,&format!("{anchor}\n#ifdef MAKER_GEOMETRY_USE_CACHE\n    bool cached=maker_geom_ready(ivec2({},{}));\n#endif",size[0],size[1]))?;
    let swizzle=if ty=="vec3"{"xyz"}else{"xy"};
    for (old,index,var) in [
        (format!("{ty} prev={};",point.replace("UU","0.0")),"0","prev"),
        (format!("{ty} next={};",point.replace("UU","u1")),"s+1","next"),
    ]{
        let orig=if var=="prev"{"0.0"}else{"u1"};
        let new=format!("{ty} {var}=cached?texelFetch(iChannel0,ivec2({index},pen),0).{swizzle}:{};",point.replace("UU",orig));
        image=unique(&image,&old,&guarded(&old,&new))?;
    }
    let old=format!("if(!prevReady){{prev={};prevReady=true;}}",point.replace("UU","u0"));
    let new=format!("if(!prevReady){{prev=cached?texelFetch(iChannel0,ivec2(s,pen),0).{swizzle}:{};prevReady=true;}}",point.replace("UU","u0"));
    unique(&image,&old,&guarded(&old,&new))
}
fn spiro3(n:&Node,helper:&str)->Option<(String,String,[i32;2])>{
    let mut pass=HEAD.to_owned();
    pass.push_str(&helper[..helper.find("float maker_sg3_progress(")?]);
    let args=spiro_args(n,&["family","fixed_teeth","rolling_teeth","radius","pen_count","offset","offset_step",
        "pen_step","pen_rpm","offset_mod","tilt","tilt_mod","tilt_lobes","lift","lift_lobes","shape_speed","pulse",
        "pulse_rate","trace_mode","trace_speed","trail_length","segments","tube","tube_scale","tube_pulse",
        "angle_x","angle_y","angle_z","rpm_x","rpm_y","rpm_z","palette_cycles","palette_speed","c0","c1","c2","c3"])?;
    pass.push_str(&format!("void main(){{\nMakerSG3Config c=maker_sg3_config(iTime,{args});\n"));
    pass.push_str("int pen=int(gl_FragCoord.y),s=int(gl_FragCoord.x);\nif(pen>=c.pens||s>c.steps){fragColor=vec4(0);return;}\nfloat spin=maker_sg3_pen_angle(c,pen),b=maker_sg3_pen_offset(c,pen);\nvec3 p=maker_sg3_z(maker_sg3_point(c,float(s)/float(c.steps),b),spin);\nfragColor=vec4(p,1);\n}\n");
    let size=[129,4];
    let image=cached_vertex(helper,"vec3","maker_sg3_z(maker_sg3_point(c,UU,b),spin)",size,
        "MakerSG3Render result=MakerSG3Render(MAKER_SG3_MISS,0.0,vec3(0),MAKER_SG3_MISS,0.0,vec3(0),0.0,vec3(0));")?;
    Some((pass,image,size))
}
fn spiro2(n:&Node,helper:&str)->Option<(String,String,[i32;2])>{
    let mut pass=HEAD.to_owned();
    pass.push_str(section(helper,"const float MAKER_SPIRO_TAU","void maker_spiro_candidate")?);
    pass.push_str(section(helper,"vec2 maker_spiro_point","void maker_spiro_clip")?);
    pass.push_str("void main(){\nfloat time=iTime;\n");
    pass.push_str(&declarations(n,&[("fixedTeeth","fixed_teeth"),("rollingTeeth","rolling_teeth"),("family","family"),
        ("radius","radius"),("penCount","pen_count"),("samples","samples"),("offset","offset"),("offsetStep","offset_step"),
        ("offsetMod","offset_mod"),("pulse","pulse"),("pulseRate","pulse_rate")])?);
    pass.push_str(section(helper,"    int fixedGear=int(floor","    vec2 q=position-center;")?);
    pass.push_str("int pen=int(gl_FragCoord.y),s=int(gl_FragCoord.x);\nif(pen>=pens||s>steps){fragColor=vec4(0);return;}\nfloat fi=float(pen);\n");
    pass.push_str(section(helper,"        float dOffset=clamp","        float best=1e20")?);
    pass.push_str("float invSteps=1.0/float(steps);\nfragColor=vec4(maker_spiro_point(float(s)*invSteps,ratio,outside,a,b),0,1);\n}\n");
    let size=[193,4];
    let image=cached_vertex(helper,"vec2","maker_spiro_point(UU,ratio,outside,a,b)",size,
        "float invSteps=1.0/float(steps);")?;
    Some((pass,image,size))
}
pub(super) fn spiro_cache_source(n:&Node,ordinary:&str)->Option<String>{
    let m=n.resolved_definition()?;
    if mp::has_marker(ordinary)||ordinary.lines().any(|l|{
        let l=l.trim();l.starts_with("uniform ")&&l!="uniform float iTime;"&&l!="uniform vec3 iResolution;"
    }){return None}
    let original=spiro_helper(m,ordinary)?;
    let (pass,helper,size)=match m.id.as_str(){SP3=>spiro3(n,&original)?,SP2=>spiro2(n,&original)?,_=>return None};
    let mut image=unique(ordinary,&original,&helper)?;
    let anchor="uniform float iTime;\n";
    image=unique(&image,anchor,&format!("{anchor}{UNIFORMS}"))?;
    let manifest=serde_json::json!({"spatial":true,"buffers":[{"source":pass,"size":size,"channels":[null,null,null,null]}],"image":[{"buffer":0,"previous":false},null,null,null]});
    image.push_str(mp::GEOMETRY_CACHE_MARKER);image.push('\n');image.push_str(mp::MARKER);image.push_str(&manifest.to_string());image.push('\n');
    if image.len()>64*1024||image.matches("for(int ").count()>24||mp::validate_manifest_header(&image).is_err(){return None}
    Some(image)
}
// Modest, deterministic sample reduction, applied only to the reviewed
// source variant. Never alter public parameters or callable/field outputs.
// Preserve the original 24-sample floor and reduce at most 1/8 of segments.
pub(super) fn spiro_sampling_source(n:&Node,ordinary:&str)->Option<String>{
    let m=n.resolved_definition()?;
    let original=spiro_helper(m,ordinary)?;
    let (anchor,steps,key)=match m.id.as_str(){
        SP3=>("if(c.steps<minimum)c.steps=minimum;","c.steps","segments"),
        SP2=>("if(steps<minimumSteps) steps=minimumSteps;","steps","samples"),
        _=>return None
    };
    // A worthwhile reduction must be possible at the authored sample count.
    if num(n,key)?<32.0{return None}
    let mut reduced=unique(&original,anchor,&format!("{anchor}\n    {steps}=max(24,{steps}-{steps}/8);"))?;
    if num(n,"trace_mode")?==0.0{
        // The trace mode is fixed by the reviewed graph identity. Remove
        // clipping and redundant interval handling only in the direct
        // renderer. Segment ordering and all per-fragment shading remain.
        if m.id==SP3{
            let old=r#"            for(int part=0;part<2;part++){
                vec3 a1,b1;float v0,v1;
                if(maker_sg3_clip(c,part,prev,next,u0,u1,a1,b1,v0,v1))
                    maker_sg3_render_segment(c,ro,rd,light,axis,a1,b1,v0,v1,tube,aa,glow,glowWidth,pen,result);
            }"#;
            reduced=unique(&reduced,old,"            maker_sg3_render_segment(c,ro,rd,light,axis,prev,next,u0,u1,tube,aa,glow,glowWidth,pen,result);")?;
        }else{
            let old=section(&reduced,"            if(traceMode<0.5) {","            prev=next;")?;
            reduced=unique(&reduced,old,"            maker_spiro_segment(p,rho,localTheta,prev,next,sector,count,inverse,u0,u1,best,progress);\n")?;
        }
    }
    unique(ordinary,&original,&reduced)
}

pub(crate) fn cache_fixed_work(g:&Graph)->u64{
    if !g.nodes.iter().any(|n|eligible_id(&n.module_id))||super::particles2d::cache_producer(g).is_some()||super::particles3d::cache_producer(g).is_some(){return 0}
    cache_producer(g).map_or(0,|n|match n.module_id.as_str(){
        CARD=>256*32*32,_=>513*128
    })
}
/// Same-context result reuse applies to every export target (no new port
/// type). Geometry with already shared results, such as spirographics,
/// stays on the existing audited compiler path.
pub(super) fn shared_result(m:&Module)->Option<(&'static str,&'static str)>{
    if !audited(m){return None}
    Some(match m.id.as_str(){
        CARD=>("maker_cweb_eval","MakerCardioidWeb"),
        DAMP=>("maker_damped_harmonic_curve_field_2d","MakerG_damped_harmonic_curve_field_2d"),
        POLAR=>("maker_classical_polar_curve_field_2d","MakerG_classical_polar_curve_field_2d"),
        TROCH=>("maker_trochoidal_curve_field_2d","MakerShape3"),
        BEZ=>("maker_bezier_curve_field_2d","MakerG_bezier_curve_field_2d"),
        _=>return None
    })
}
// Skip only segments that the canonical trace clipping would reject. The
// first endpoint after a gap is evaluated at exactly the earlier u1.
fn trace_helper(m:&Module)->Option<String>{
    if !audited(m){return None}
    let mut image=m.helpers.clone();
    if m.id==SP2{
        let prev="        vec2 prev=maker_spiro_point(0.0,ratio,outside,a,b);";
        image=unique(&image,prev,&format!("{prev}\n        bool prevReady=true;"))?;
        let next="            vec2 next=maker_spiro_point(u1,ratio,outside,a,b);";
        let patch=r#"            if(traceMode>=0.5){
                bool absent=traceMode<1.5
                    ? min(u1,drawEnd)<=max(u0,0.0)
                    : min(u1,trailEnd)<=max(u0,trailStart)
                        &&(trailStart>=0.0||min(u1,1.0)<=max(u0,trailStart+1.0));
                if(absent){prevReady=false;continue;}
            }
            if(!prevReady){prev=maker_spiro_point(u0,ratio,outside,a,b);prevReady=true;}"#;
        image=unique(&image,next,&format!("{patch}\n{next}"))?;
    }else if m.id==SP3{
        for rendered in [false,true]{
            let point=if rendered{"maker_sg3_z(maker_sg3_point(c,0.0,b),spin)"}else{"maker_sg3_point(c,0.0,b)"};
            let prev=format!("        vec3 prev={point};");
            image=unique(&image,&prev,&format!("{prev}\n        bool prevReady=true;"))?;
            let next=format!("            vec3 next={};",point.replace("0.0,b","u1,b"));
            let patch=r#"            if(c.mode!=0){
                bool absent=c.mode==1
                    ? min(u1,c.drawEnd)<=max(u0,0.0)
                    : min(u1,c.trailEnd)<=max(u0,c.trailStart)
                        &&(c.trailStart>=0.0||min(u1,1.0)<=max(u0,c.trailStart+1.0));
                if(absent){prevReady=false;continue;}
            }"#;
            image=unique(&image,&next,&format!("{patch}\n            if(!prevReady){{prev={};prevReady=true;}}\n{next}",point.replace("0.0,b","u0,b")))?;
        }
    }else{return None}
    Some(image)
}
/// No actual curve records exist in the polar-angle harmonic accumulator.
/// Its finite support allows a conservative, portable envelope rejection;
/// within the envelope all layers and their exact original hue math remain.
pub(super) fn portable_helper(m:&Module)->Cow<'_,str>{
    if matches!(m.id.as_str(),SP2|SP3){if let Some(s)=trace_helper(m){return Cow::Owned(s)}}
    if m.trust==Trust::Official&&m.id==HARM&&format!("{:x}",Sha256::digest(m.helpers.as_bytes()))=="6ff4c077740e2bc943120cba7c801d1c9a26d746e24a9976ea36936d0c45fcd1" {
        let old=" float r=length(q);";
        let new=r#" float r=length(q);
 // Conservative slack covers float arithmetic and the cosine extrema.
 // Outside declared finite controls retain the complete original loop.
 if(r<=1e5&&radius>=0.0&&radius<=4.0&&amplitude>=0.0&&amplitude<=4.0
    &&width>=0.0&&width<=0.2&&softness>=0.0&&softness<=0.2
    &&abs(frequency)<=32.0&&abs(phase)<=1e6&&abs(spacing)<=6.284
    &&abs(hueCycles)<=4.0&&gain>=0.0&&gain<=4.0&&count>=1.0&&count<=64.0){
    float reach=max(width,0.0)+max(softness,1e-5)+2e-5;
    if(r>max(0.0,radius+amplitude)+reach || r<max(0.0,radius-amplitude)-reach)return vec3(0.0);
 }"#;
        if let Some(s)=unique(&m.helpers,old,new){return Cow::Owned(s)}
    }
    Cow::Borrowed(&m.helpers)
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::maker_compiler::{fragment_source,fragment_source_for_file_export,ExportFormat};
    use crate::maker_graph::NodeId;
    use serde_json::json;
    fn base(id:&str,port:usize)->(Graph,NodeId){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let output=g.nodes[0].id;let n=g.add(id,[0.,0.]).unwrap();
        let _m=g.node(n).unwrap().definition();
        // Some legacy geometry defaults to the origin, so probe actual pixels.
        if [DAMP,POLAR,BEZ].contains(&id){
            let uv=g.add("screenshaver.coordinates.uv",[0.,0.]).unwrap();g.connect(uv,0,n,0).unwrap();
        }
        let ty=g.node(n).unwrap().output_port(port).unwrap().ty;
        if ty=="vec3"{g.connect(n,port,output,0).unwrap()}
        else{
            let color=g.add("screenshaver.color.linear_rgb_gradient",[0.,0.]).unwrap();
            g.connect(n,port,color,0).unwrap();g.connect(color,0,output,0).unwrap();
        }
        (g,n)
    }
    fn set(g:&mut Graph,n:NodeId,key:&str,val:f64){g.node_mut(n).unwrap().parameters.insert(key.into(),json!(val));}
    fn original(g:&Graph)->String{
        let mut source=super::super::fragment_source_stage(g,"",Some(ExportFormat::Native),false,false,None,None).unwrap();
        for n in &g.nodes{let m=n.definition();if let Cow::Owned(changed)=portable_helper(m){source=source.replace(&changed,&m.helpers);}}
        source
    }
    fn cached(g:&Graph)->String{
        let actual=fragment_source(g).unwrap();
        assert!(actual.contains(mp::GEOMETRY_CACHE_MARKER),"cache not generated: {:?}",g.nodes.iter().map(|n|&n.module_id).collect::<Vec<_>>());
        mp::validate_manifest_header(&actual).unwrap();
        let (_,errors)=crate::preprocess_shader::analyze_native_shader(&actual);
        assert!(errors.is_empty(),"{errors:?}");
        actual
    }
    fn stream_case()->Graph{
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let root=g.nodes[0].id;let n=g.add(DAMP,[0.,0.]).unwrap();
        let stitch=g.add("screenshaver.geometry.curve_stitching_field_2d",[0.,0.]).unwrap();
        let palette=g.add("screenshaver.color.linear_rgb_gradient",[0.,0.]).unwrap();
        let port=super::super::curves::output_slot(g.node(n).unwrap().definition()).unwrap();
        let input=(0..g.node(stitch).unwrap().input_count()).find(|i|g.node(stitch).unwrap().input_port(*i).unwrap().id=="curve_a2d").unwrap();
        g.connect(n,port,stitch,input).unwrap();g.connect(stitch,1,palette,0).unwrap();g.connect(palette,0,root,0).unwrap();
        set(&mut g,n,"radius",0.29);set(&mut g,n,"turns",2.0);set(&mut g,n,"decay",0.3);
        set(&mut g,stitch,"count",43.0);
        g
    }
    fn dense(g:&mut Graph,n:NodeId,id:&str){
        match id {
            CARD=>{set(g,n,"count",256.);set(g,n,"mapping",1.);},
            DAMP=>set(g,n,"segments",512.),
            POLAR=>{set(g,n,"segments",512.);set(g,n,"family",4.);},
            _=>{}
        }
    }
    #[test]
    fn geometry_batch5_layout_portability_and_eligibility(){
        for (id,port) in [(CARD,0),(DAMP,3),(POLAR,3)]{
            let (mut g,n)=base(id,port);dense(&mut g,n,id);
            assert!(cache_producer(&g).is_some(),"{id}: candidate");
            let ordinary=original(&g);
            let actual=cache_source(&g,g.node(n).unwrap(),&ordinary).expect(id);
            assert_eq!(actual,cached(&g));
            let manifest:serde_json::Value=serde_json::from_str(actual.lines().find_map(|l|l.strip_prefix(mp::MARKER)).unwrap()).unwrap();
            let pass=manifest["buffers"][0]["source"].as_str().unwrap();
            let (_,errors)=crate::preprocess_shader::analyze_native_shader(pass);
            assert!(errors.is_empty(),"{id} {errors:?}");
            let invalid=actual.replace(if id==CARD{"[256,1]"}else{"[513,1]"},"[64,64]");
            assert!(mp::validate_manifest_header(&invalid).is_err());
            let wire=crate::maker::project_graph_to_wire(&g);
            let restored=crate::maker::project_graph_from_wire(&wire).unwrap();
            assert_eq!(fragment_source(&restored).unwrap(),actual);
            for fmt in [ExportFormat::Shadertoy,ExportFormat::Isf,ExportFormat::Sandbox]{
                let portable=fragment_source_for_file_export(&g,"",fmt).unwrap();
                assert!(!portable.contains(mp::GEOMETRY_CACHE_MARKER)&&!portable.contains("maker_geom_ready"),"{id} {fmt:?}");
            }
            set(&mut g,n,if id==CARD{"count"}else{"segments"},16.0);
            assert!(cache_producer(&g).is_none());assert!(!fragment_source(&g).unwrap().contains(mp::GEOMETRY_CACHE_MARKER));
        }
        for (id,port) in [(SP2,0),(SP3,1),(TROCH,1),(BEZ,3),(CARD,4)]{
            let (mut g,n)=base(id,port);dense(&mut g,n,id);
            assert!(cache_producer(&g).is_none());
        }
        let (mut g,n)=base(POLAR,3);set(&mut g,n,"segments",512.);assert!(cache_producer(&g).is_none());
        let g=stream_case();assert!(cache_producer(&g).is_none());assert!(!fragment_source(&g).unwrap().contains(mp::GEOMETRY_CACHE_MARKER));
        let(mut g,n)=base(CARD,0);dense(&mut g,n,CARD);
        let controller=g.add("screenshaver.animation.looping_time_controller",[0.,0.]).unwrap();
        g.connect(controller,0,n,3).unwrap();assert!(cache_producer(&g).is_none());
        let(mut g,n)=base(DAMP,3);let b=g.add(DAMP,[0.,0.]).unwrap();
        let blend=g.add("screenshaver.compositing.masked_color_blend",[0.,0.]).unwrap();
        let old=g.input_connection(g.nodes[0].id,0).unwrap().from;g.connect(old,0,blend,0).unwrap();g.connect(b,3,blend,2).unwrap();
        g.connect(blend,0,g.nodes[0].id,0).unwrap();assert!(cache_producer(&g).is_none());assert!(g.node(n).is_some());
    }
    #[test]
    fn geometry_batch5_shared_results_and_portable_envelope(){
        let _=crate::maker_library::initialize();
        for id in [CARD,DAMP,POLAR,TROCH,BEZ]{
            let m=crate::maker_library::get().module(id).unwrap();
            let (fun,_) = shared_result(m).unwrap();
            let mut ex=vec![(0,"float",format!("{fun}(vec2(0.0),a).distance")),(1,"float",format!("{fun}(vec2(0.0),a).progress"))];
            assert!(super::super::reuse_audited_call(&mut ex,fun,"shared").is_some());
            let mut incompatible=vec![(0,"float",format!("{fun}(vec2(0.0),a).distance")),(1,"float",format!("{fun}(vec2(1.0),a).progress"))];
            assert!(super::super::reuse_audited_call(&mut incompatible,fun,"shared").is_none());
        }
        for (id,port) in [(SP2,0),(SP3,1)]{
            let (g,_)=base(id,port);
            for fmt in ExportFormat::ALL{
                let s=fragment_source_for_file_export(&g,"",fmt).unwrap();
                assert!(s.contains("prevReady"));assert!(!s.contains(mp::GEOMETRY_CACHE_MARKER));
            }
        }
        let (g,_)=base(HARM,0);
        for fmt in ExportFormat::ALL{
            let s=fragment_source_for_file_export(&g,"",fmt).unwrap();
            assert!(s.contains("Conservative slack covers float"));
            assert!(!s.contains(mp::GEOMETRY_CACHE_MARKER));
        }
    }
    fn cases()->Vec<(String,Graph)>{
        let mut result=Vec::new();
        for (id,port) in [(SP2,0),(SP3,1),(SP3,2),(CARD,0),(DAMP,3),(POLAR,3),(TROCH,1),(BEZ,3)]{
            let(g,_)=base(id,port);result.push((format!("{id} port={port} default"),g));
            let(mut g,n)=base(id,port);
            match id{
                SP2=>{for (k,v) in [("samples",192.),("pen_count",4.),("fixed_teeth",127.),("rolling_teeth",128.),("family",1.),("offset_mod",0.5),("pulse",0.35),("speed",-180.),("counter_rotate",1.),("trace_mode",2.),("trace_speed",-2.)]{set(&mut g,n,k,v)}},
                SP3=>{for (k,v) in [("segments",96.),("pen_count",3.),("fixed_teeth",79.),("rolling_teeth",35.),("family",0.),("lift",0.5),("tilt_mod",90.),("pulse",0.35),("pen_rpm",-120.),("rpm_x",-120.),("rpm_y",120.),("rpm_z",-60.),("trace_mode",2.),("trace_speed",-2.)]{set(&mut g,n,k,v)}},
                CARD=>{for (k,v) in [("count",256.),("mapping",1.),("aspect",0.25),("multiplier",-13.0),("sweep",12.),("offset_speed",-32.),("spin",-180.),("color_mode",2.)]{set(&mut g,n,k,v)}},
                _=>{set(&mut g,n,"segments",512.);if id==POLAR{set(&mut g,n,"family",4.)}else if id==TROCH{set(&mut g,n,"family",3.);set(&mut g,n,"turns",16.)}else if id==DAMP{set(&mut g,n,"turns",32.)}else if id==BEZ{set(&mut g,n,"family",1.)}}
            }
            result.push((format!("{id} port={port} extreme"),g));
        }
        let(mut g,n)=base(SP2,0);set(&mut g,n,"trace_mode",1.);set(&mut g,n,"samples",96.);result.push(("spiro 2D draw trace".into(),g));
        let(mut g,n)=base(SP3,1);set(&mut g,n,"trace_mode",1.);set(&mut g,n,"segments",48.);result.push(("spiro 3D draw trace".into(),g));
        result.push(("damped Curve Stream to stitching".into(),stream_case()));
        let (mut g,n)=base(HARM,0);set(&mut g,n,"count",64.);set(&mut g,n,"radius",0.25);set(&mut g,n,"amplitude",0.025);
        result.push(("harmonic radial envelope".into(),g));
        let (mut g,n)=base(DAMP,0);dense(&mut g,n,DAMP);
        result.push(("damped dense distance".into(),g));
        let (mut g,n)=base(POLAR,2);dense(&mut g,n,POLAR);
        result.push(("polar dense progress".into(),g));
        let(mut g,n)=base(DAMP,3);dense(&mut g,n,DAMP);
        let normal=g.add("screenshaver.geometry.height_field_normal_2d",[0.,0.]).unwrap();
        let port=g.node(n).unwrap().callable_output_index().unwrap();
        g.connect(n,port,normal,0).unwrap();g.connect(normal,0,g.nodes[0].id,0).unwrap();
        result.push(("damped callable normal".into(),g));
        let(mut g,n)=base(SP3,1);set(&mut g,n,"trace_mode",2.);set(&mut g,n,"trail_length",0.15);
        let march=g.add("screenshaver.fields.sdf_raymarch",[0.,0.]).unwrap();
        g.connect(n,0,march,0).unwrap();g.connect(march,0,g.nodes[0].id,0).unwrap();
        result.push(("spiro callable raymarch".into(),g));
        result
    }
    #[test]
    #[ignore="requires SDL offscreen or desktop OpenGL"]
    fn geometry_batch5_native_render_comparison_and_fallback(){
        use std::time::Instant;
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let win=video.window("Maker geometry cache test",192,108).hidden().opengl().build().unwrap();
        let _context=win.gl_create_context().unwrap();gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let vertex="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
        unsafe{
            let(mut vao,mut fbo,mut tex)=(0,0,0);
            gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);
            gl::Disable(gl::BLEND);gl::Disable(gl::SCISSOR_TEST);gl::Disable(gl::DEPTH_TEST);gl::Disable(gl::DITHER);
            let setup=|w,h|{
                gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,tex);
                gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA8 as i32,w,h,0,gl::RGBA,gl::UNSIGNED_BYTE,std::ptr::null());
                gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
                assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
                gl::Viewport(0,0,w,h);gl::BindTexture(gl::TEXTURE_2D,0);
            };
            let draw=|p:u32,rt:&mut Option<mp::Runtime>,w:i32,h:i32,t:f32|{
                gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);gl::Viewport(0,0,w,h);
                gl::Finish();let start=Instant::now();
                if let Some(rt)=rt{rt.draw(p,(w,h),t).unwrap();}
                else{gl::UseProgram(p);gl::Uniform3f(gl::GetUniformLocation(p,c"iResolution".as_ptr()),w as f32,h as f32,1.0);gl::Uniform1f(gl::GetUniformLocation(p,c"iTime".as_ptr()),t);gl::DrawArrays(gl::TRIANGLES,0,3);}
                gl::Finish();let ms=start.elapsed().as_secs_f64()*1000.0;
                let mut pixels=vec![0u8;(w*h*4)as usize];gl::ReadPixels(0,0,w,h,gl::RGBA,gl::UNSIGNED_BYTE,pixels.as_mut_ptr().cast());assert_eq!(gl::GetError(),gl::NO_ERROR);
                (ms,pixels)
            };
            for (label,g) in cases(){
                if std::env::var("GEOM_SKIP_3D").is_ok()&&label.contains("field_3d"){continue}
                if let Ok(filter)=std::env::var("GEOM_FILTER"){if !label.contains(&filter){continue}}
                let original=original(&g);let accelerated=cache_producer(&g).is_some();let new=if accelerated{cached(&g)}else{super::super::fragment_source_for_export(&g,"",ExportFormat::Native).unwrap()};
                let (a,mut ra)=mp::build(vertex,&original).unwrap();
                let (b,mut rb)=mp::build(vertex,&new).unwrap();
                if accelerated{assert!(rb.as_ref().unwrap().particle_cache_enabled(),"{label}: fallback instead of accelerated");}
                let mut max_diff=0;let mut max_delta=0;
                let sizes=if std::env::var("GEOM_LARGE").is_ok(){[(320,180),(640,360)]}else{[(96,72),(192,108)]};
                let sizes=if label.contains("callable"){[(24,18),(48,32)]}else{sizes};
                for (w,h) in sizes{
                    setup(w,h);let(mut ma,mut mb)=(Vec::new(),Vec::new());
                    for (i,t) in [0.0,0.37,2.125,-0.4,0.37].into_iter().enumerate(){
                        let(ta,pa)=draw(a,&mut ra,w,h,t);let(tb,pb)=draw(b,&mut rb,w,h,t);
                        if accelerated&&label.contains("damped")&&i==1{assert!(!rb.as_ref().unwrap().populated_spatial_cache(),"{label} stationary pass rebuilt");}
                        let diff=pa.iter().zip(&pb).filter(|(a,b)|a!=b).count();
                        let delta=pa.iter().zip(&pb).map(|(a,b)|a.abs_diff(*b)).max().unwrap();
                        assert!(delta<=1&&diff<=pa.len()/1000,"{label} {w}x{h} time {t}: {diff} values max delta {delta}");
                        max_diff=max_diff.max(diff);max_delta=max_delta.max(delta);
                        if i>0{ma.push(ta);mb.push(tb);}
                    }
                    ma.sort_by(f64::total_cmp);mb.sort_by(f64::total_cmp);
                    eprintln!("BATCH5 {label} {w}x{h}: old={:.3}ms new={:.3}ms max_diff={max_diff} max_delta={max_delta}",ma[2],mb[2]);
                }
                if accelerated&&(label.contains("dense distance")||label.contains("dense progress")){
                    let node=g.nodes.iter().find(|n|matches!(n.module_id.as_str(),DAMP|POLAR)).unwrap();
                    let port=if label.contains("distance"){0}else{2};
                    let output=g.input_connection(g.nodes[0].id,0).unwrap();
                    let anchor=format!("  fragColor=vec4(clamp(v{}_p{},0.0,1.0),1.0);",output.from,output.from_port);
                    let probe=format!("  fragColor=vec4(v{}_p{},0.0,0.0,1.0);",node.id,port);
                    let (a_raw,mut ar)=mp::build(vertex,&unique(&original,&anchor,&probe).unwrap()).unwrap();
                    let (b_raw,mut br)=mp::build(vertex,&unique(&new,&anchor,&probe).unwrap()).unwrap();
                    setup(96,72);
                    gl::BindTexture(gl::TEXTURE_2D,tex);gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA32F as i32,96,72,0,gl::RGBA,gl::FLOAT,std::ptr::null());
                    let sample=|p,rt:&mut Option<mp::Runtime>|{
                        let _=draw(p,rt,96,72,0.37);
                        let mut v=vec![0.0f32;96*72*4];gl::ReadPixels(0,0,96,72,gl::RGBA,gl::FLOAT,v.as_mut_ptr().cast());v
                    };
                    let va=sample(a_raw,&mut ar);let vb=sample(b_raw,&mut br);
                    let err=va.iter().zip(&vb).map(|(a,b)|(a-b).abs()).fold(0.0f32,f32::max);
                    assert!(err<=1e-5,"{label} raw max error {err}");eprintln!("BATCH5 {label}: raw max absolute error {err}");
                    gl::DeleteProgram(a_raw);gl::DeleteProgram(b_raw);
                }
                // Failed allocations must render the original geometry, not
                // black/empty output. Runtime forks must retain the cache.
                if accelerated{
                setup(192,108);let mut fork=Some(rb.as_ref().unwrap().fork().unwrap());
                let (_,pa)=draw(a,&mut ra,192,108,0.17);
                let (_,pb)=draw(b,&mut fork,192,108,0.17);assert!(pa.iter().zip(&pb).all(|(a,b)|a.abs_diff(*b)<=1),"{label} fork");
                if label.contains("damped_harmonic_curve_field_2d")&&label.contains("default"){
                    // A damaged optional pass or accelerated Image must fall back
                    // to the normal Image, including if compilation fails.
                    let header=new.lines().find_map(|l|l.strip_prefix(mp::MARKER)).unwrap();
                    let mut bad:serde_json::Value=serde_json::from_str(header).unwrap();
                    bad["buffers"][0]["source"]=json!("#version 330 core\nINVALID_GLSL");
                    let bad_pass=new.replace(header,&bad.to_string());
                    let bad_image=new.replacen("#ifdef MAKER_GEOMETRY_USE_CACHE\n","#ifdef MAKER_GEOMETRY_USE_CACHE\nINVALID_GLSL\n",1);
                    for broken in [bad_pass,bad_image]{
                        let (p,mut rt)=mp::build(vertex,&broken).unwrap();
                        assert!(!rt.as_ref().unwrap().particle_cache_enabled());let (_,actual)=draw(p,&mut rt,192,108,0.17);
                        assert_eq!(pa,actual);gl::DeleteProgram(p);
                    }
                }
                rb.as_mut().unwrap().particle_cache_test_bad_allocation();
                setup(96,72);let(_,pa)=draw(a,&mut ra,96,72,0.17);let(_,pb)=draw(b,&mut rb,96,72,0.17);
                assert!(!rb.as_ref().unwrap().particle_cache_enabled());assert_eq!(pa,pb,"{label} allocation fallback");
                }
                gl::DeleteProgram(a);gl::DeleteProgram(b);
            }
            gl::DeleteTextures(1,&tex);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
        }
    }
}
