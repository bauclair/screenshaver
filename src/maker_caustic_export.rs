//! Current-frame, four-buffer caustic projector. Separate from all feedback
//! modules: no frame-history channels, no new runtime or audio interface.
use super::{ExportFormat, fragment_source_stage, multipass_export, CAUSTIC_ID};
use crate::maker_graph::{Graph,Node};
use crate::manage_localization::runtime_text_or_factory_english as tr;

pub(super) const MAP: i32=192;
const TRACE: &str=include_str!("../assets/maker/runtime/refractive_caustics/trace.glsl");
const BOUNDS: &str=include_str!("../assets/maker/runtime/refractive_caustics/bounds.glsl");
const GATHER: &str=include_str!("../assets/maker/runtime/refractive_caustics/gather.glsl");
const FILTER: &str=include_str!("../assets/maker/runtime/refractive_caustics/filter.glsl");

pub(super) fn nodes(graph:&Graph)->impl Iterator<Item=&Node>{
    let reachable=graph.nodes.iter().any(|n|n.module_id==CAUSTIC_ID).then(||graph.output_reachable_ids());
    graph.nodes.iter().filter(move |n|n.module_id==CAUSTIC_ID&&reachable.as_ref().is_some_and(|ids|ids.contains(&n.id)))
}

fn value(node:&Node,key:&str,default:f32,lo:f32,hi:f32)->f32 {
    node.parameters.get(key).and_then(|v|v.as_f64()).map(|v|v as f32)
        .filter(|v|v.is_finite()).unwrap_or(default).clamp(lo,hi)
}

pub(crate) fn grid_and_bands(node:&Node)->(u64,u64){
    let n=(value(node,"density",48.,24.,64.)/8.).round() as u64*8;
    let bands=if value(node,"dispersion",0.045,0.,0.25)>1e-5{3}else{1};
    (n,bands)
}

struct Settings { grid:i32, tiles:i32, bands:i32, config:String }
impl Settings {
    fn new(node:&Node)->Self{
        let (grid,bands)=grid_and_bands(node);
        let grid=grid as i32;let bands=bands as i32;let tiles=grid/8;
        let aperture=value(node,"aperture",1.05,0.25,3.);
        let half=value(node,"receiver_half",1.65,0.5,5.);
        let soft=value(node,"softness",0.065,0.002,0.15);
        let filter=value(node,"filter",0.65,0.,1.);
        let range=value(node,"filter_range",0.32,0.02,1.5);
        let anisotropy=value(node,"filter_anisotropy",6.,0.,16.);
        let pitch=2.*aperture/grid as f32;
        // World-space kernel radius is never smaller than the receiver texel
        // scale. Limit its largest support so wide caustics cannot flood the
        // full receiver, even at extreme slider settings.
        let min_r=soft.max(2.6*half/MAP as f32).max(0.24*pitch).min(0.18*half);
        let max_r=min_r.max((0.22*half).min(4.*min_r));
        let config=format!(
            "const int MRC_GRID={grid}, MRC_TILES={tiles}, MRC_BANDS={bands}, MRC_MAP={MAP};\n\
             const float MRC_HALF={half:e}, MRC_APERTURE={aperture:e}, MRC_PITCH={pitch:e};\n\
             const float MRC_MIN_R={min_r:e}, MRC_MAX_R={max_r:e};\n\
             const float MRC_FILTER={filter:e}, MRC_RANGE={range:e}, MRC_ANISOTROPY={anisotropy:e};\n");
        Self{grid,tiles,bands,config}
    }
}

pub(super) fn validate(graph:&Graph)->Result<(),String>{
    let mut iter=nodes(graph);
    let Some(node)=iter.next() else{return Ok(())};
    let reachable=graph.output_reachable_ids();
    if iter.next().is_some()||graph.nodes.iter().any(|n|reachable.contains(&n.id)
        &&n.id!=node.id&&super::is_multipass_module(&n.module_id)){
        return Err(tr("maker.optics.refractive_caustics.limit"));
    }
    crate::maker_ui::validate_caustic_geometry_budget(graph,node)
}

pub(super) fn trace_tail(node:&Node,field:Option<String>,format:Option<ExportFormat>)->String{
    let settings=Settings::new(node);
    let source=field.unwrap_or_else(||"maker_rc_preset(q,u_nID_object_bound)".to_owned());
    let helper=TRACE.replace("MAKER_RC_GEOMETRY",&source)
        .replace("nID_",&format!("n{}_",node.id));
    let mut s=settings.config;
    s.push_str(&helper);
    if format==Some(ExportFormat::Shadertoy){
        s.push_str("\nvoid mainImage(out vec4 fragColor,in vec2 fragCoord){fragColor=maker_rc_trace(ivec2(fragCoord));}\n");
    }else{
        s.push_str("\nvoid main(){fragColor=maker_rc_trace(ivec2(gl_FragCoord.xy));}\n");
    }
    s
}

fn pass_source(config:&str,helper:&str,function:&str,format:ExportFormat)->String{
    let mut source=if format==ExportFormat::Native {
        "#version 330 core\nout vec4 fragColor;\nuniform sampler2D iChannel0,iChannel1;\n".to_owned()
    }else{String::new()};
    source.push_str(config);source.push_str(helper);
    if format==ExportFormat::Native{
        source.push_str(&format!("\nvoid main(){{fragColor={function}(ivec2(gl_FragCoord.xy));}}\n"));
    }else{
        source.push_str(&format!("\nvoid mainImage(out vec4 fragColor,in vec2 fragCoord){{fragColor={function}(ivec2(fragCoord));}}\n"));
    }
    source
}

struct Sources { passes:[String;4], image:String, settings:Settings }
fn sources(graph:&Graph,curator:&str,format:ExportFormat,watermark:bool)->Result<Sources,String>{
    graph.validate_renderable()?;
    validate(graph)?;
    if !matches!(format,ExportFormat::Native|ExportFormat::Shadertoy){
        return Err(tr("maker.optics.refractive_caustics.export_format"));
    }
    let node=nodes(graph).next().ok_or_else(||tr("maker.optics.refractive_caustics.limit"))?;
    let settings=Settings::new(node);
    let trace=fragment_source_stage(graph,curator,Some(format),false,false,None,Some(node.id))?;
    let bounds=pass_source(&settings.config,BOUNDS,"maker_rc_bounds",format);
    let gather=pass_source(&settings.config,GATHER,"maker_rc_gather",format);
    let filter=pass_source(&settings.config,FILTER,"maker_rc_filter",format);
    let image=fragment_source_stage(graph,curator,Some(format),watermark,false,None,None)?;
    Ok(Sources{passes:[trace,bounds,gather,filter],image,settings})
}

pub(super) fn native(graph:&Graph,curator:&str,watermark:bool)->Result<String,String>{
    let Sources{passes:[trace,bounds,gather,filter],mut image,settings}=sources(graph,curator,ExportFormat::Native,watermark)?;
    let ray_atlas=settings.grid*2;let tile_atlas=settings.tiles*2;
    let manifest=serde_json::json!({"buffers":[
        {"source":trace,"size":[ray_atlas,ray_atlas],"channels":[null,null,null,null]},
        {"source":bounds,"size":[tile_atlas,tile_atlas],"channels":[{"buffer":0},null,null,null]},
        {"source":gather,"size":[MAP,MAP],"channels":[{"buffer":0},{"buffer":1},null,null]},
        {"source":filter,"size":[MAP,MAP],"channels":[{"buffer":2},null,null,null]}
    ],"image":[{"buffer":3},null,null,null]}).to_string();
    if manifest.len()>512*1024{return Err(tr("maker.optics.refractive_caustics.manifest_budget"));}
    image.push_str("// Screenshaver-Multipass-v1: ");image.push_str(&manifest);image.push('\n');
    Ok(image)
}

pub(super) fn shadertoy(graph:&Graph,curator:&str)->Result<Vec<u8>,String>{
    let Sources{passes:[trace,bounds,gather,filter],image,settings}=sources(graph,curator,ExportFormat::Shadertoy,true)?;
    let highp=|s:String|format!("precision highp float;\nprecision highp int;\nprecision highp sampler2D;\n{s}");
    let readme=format!("Paste each file into the corresponding Shadertoy pass. Leave Common empty.\n\
        Buffer A: no channels. Buffer B iChannel0 = A. Buffer C iChannel0 = A, iChannel1 = B.\n\
        Buffer D iChannel0 = C. Image iChannel0 = D. All connections read the current frame.\n\
        Set all channels to nearest filtering, clamp to edge, and full floating-point RGBA.\n\
        Each buffer uses its lower-left fixed atlas; the canvas must be at least {MAP}x{MAP} pixels.\n\
        Ray atlas: {}x{}, spectral bands: {}. Receiver atlas: {MAP}x{MAP}. No persistent feedback.\n",
        settings.grid*2,settings.grid*2,settings.bands);
    multipass_export::archive(vec![("Buffer_A.glsl",highp(trace)),("Buffer_B.glsl",highp(bounds)),
        ("Buffer_C.glsl",highp(gather)),("Buffer_D.glsl",highp(filter)),("Image.glsl",highp(image)),("README.txt",readme)])
}
