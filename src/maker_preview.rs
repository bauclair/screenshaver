//! OpenGL 3.3 preview with computational admission before compilation and drawing.
use std::ffi::CString;
use std::time::{Duration,Instant};
// Round upward: never submit more frequently than 30 Hz.
const LIVE_FRAME_INTERVAL:Duration=Duration::from_nanos(33_333_334);
use std::sync::atomic::{AtomicU64,Ordering};
static THUMBNAIL_ID: AtomicU64=AtomicU64::new(0);
use crate::maker_graph::Graph;
use crate::manage_localization::{runtime_text, runtime_text_with_params};
const VERT:&str="#version 330 core\nconst vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));\nvoid main(){gl_Position=vec4(p[gl_VertexID],0,1);}";
// Explicit legacy and dense-Hilbert admission retain the old ceiling.
const INITIAL_WORK:u64=500_000_000;
// Live preview prioritizes image resolution. Pace submissions independently
// of resolution. Only an explicitly accepted optimization can use the
// 16 ms soft resizing threshold; the independent 33.333 ms guard is unchanged.
const NATIVE_PREVIEW_SOFT_MS:f64=16.0;
const NATIVE_PREVIEW_TARGET_MS:f64=13.0;
const NATIVE_PREVIEW_RECOVER_MS:f64=11.0;
const NATIVE_PREVIEW_RECOVER_FRAMES:u8=30;
fn paced_live_interval(ms:f64)->Duration {
    Duration::from_secs_f64(ms*0.004).max(LIVE_FRAME_INTERVAL)
}

#[path = "maker_murmuration.rs"]
pub(crate) mod murmuration;
mod trace { include!("maker_render_trace.rs"); }
// Native raster/live admission is the production default. Explicit 0 retains
// the legacy admission ceiling and disables the native raster paths.
fn native_preview_enabled()->bool { std::env::var("SCREENSHAVER_MAKER_NATIVE_PREVIEW").as_deref()!=Ok("0") }
fn hardware_size(target:(i32,i32))->(i32,i32){
    let mut tex=0;let mut viewport=[0i32;2];
    unsafe{gl::GetIntegerv(gl::MAX_TEXTURE_SIZE,&mut tex);gl::GetIntegerv(gl::MAX_VIEWPORT_DIMS,viewport.as_mut_ptr());}
    let scale=1.0f64.min(tex.min(viewport[0]).max(1) as f64/target.0 as f64).min(tex.min(viewport[1]).max(1) as f64/target.1 as f64);
    ((target.0 as f64*scale).floor().max(1.0) as i32,(target.1 as f64*scale).floor().max(1.0) as i32)
}
pub(crate) fn identity(graph:&Graph)->serde_json::Value {
    let nodes:Vec<_>=graph.nodes.iter().map(|n|serde_json::json!([n.id,n.module_id,n.parameters,n.invalid_reason])).collect();
    let edges:Vec<_>=graph.connections.iter().map(|c|(c.from,c.from_port,c.to,c.to_port)).collect();
    serde_json::json!([nodes,edges])
}
fn render_identity(graph:&Graph,variant:Option<(&str,&str)>)->serde_json::Value {
    match variant {Some((_,sha))=>serde_json::json!([identity(graph),sha]),None=>identity(graph)}
}
const SPUR_GEARS: &str = "screenshaver.patterns.spur_gear_train_2d";
const POLYTOPE_120: &str = "screenshaver.geometry.polytope_120_cell_3d";

// Use the same packed edge table and rotations as the portable shader.
// The raster stages only need vertex data, so omit the fragment traversal.
fn polytope_raster_helpers(helpers: &str) -> Option<String> {
    // Newer official definitions include an ISF-compatible branch. The
    // native raster shader must use only the packed uint tables/functions,
    // not the earlier ISF vertex decoder or duplicated #else directives.
    if helpers.starts_with("#ifdef MAKER_ISF_120_CELL") {
        let (_, native_and_shared) = helpers.split_once("\n#else\n")?;
        let (native, shared) = native_and_shared.split_once("\n#endif\n")?;
        let (tables, _) = native.split_once("const uint maker_cell_min[")?;
        let (_, decoder) = native.split_once("vec4 maker_cell_vertex(uint index)")?;
        let (shared, _) = shared.split_once("struct MakerCellProjection")?;
        return Some(format!("{tables}\nvec4 maker_cell_vertex(uint index){decoder}\n{shared}"));
    }
    // Older unguarded native-only definitions use the original layout.
    let (tables, _) = helpers.split_once("const uint maker_cell_min[")?;
    let (_, functions) = helpers.split_once("vec4 maker_cell_vertex(")?;
    let (functions, _) = functions.split_once("struct MakerCellProjection")?;
    Some(format!("{tables}\nvec4 maker_cell_vertex({functions}"))
}

fn raster_node(graph: &Graph) -> Option<&crate::maker_graph::Node> {
    if !native_preview_enabled() { return None; }
    let output=graph.nodes.iter().find(|node| node.module_id=="screenshaver.output.color")?;
    let edge=graph.input_connection(output.id,0)?;
    let source=graph.node(edge.from)?;
    let definition=source.resolved_definition()?;
    let supported = match source.module_id.as_str() {
        "screenshaver.geometry.deforming_hilbert_curve_3d" => true,
        SPUR_GEARS => definition.helpers.contains("MakerSpurFrame maker_spur_frame(")
            && output.definition().inputs.len() == 1,
        POLYTOPE_120 => polytope_raster_helpers(&definition.helpers).is_some()
            && output.definition().inputs.len() == 1,
        _ => false,
    };
    if supported
        && definition.outputs.get(edge.from_port).is_some_and(|port| port.id=="color")
        && !(0..definition.inputs.len()).any(|port| graph.input_connection(source.id,port).is_some())
    {
        Some(source)
    } else {
        None
    }
}

pub(crate) fn uses_native_raster(graph:&Graph)->bool{raster_node(graph).is_some()}

fn dense_hilbert(graph: &Graph) -> bool {
    graph.output_reachable_ids().into_iter().any(|id| graph.node(id).is_some_and(|node| {
        node.module_id == "screenshaver.geometry.deforming_hilbert_curve_3d"
            && node.parameters.get("order").and_then(|value| value.as_f64())
                .is_some_and(|order| order >= 2.5)
    }))
}
fn minimum_preview_size(target: (i32, i32)) -> (i32, i32) {
    let scale=(f64::from(target.0.min(32))/f64::from(target.0))
        .max(f64::from(target.1.min(32))/f64::from(target.1));
    ((f64::from(target.0)*scale).ceil() as i32,(f64::from(target.1)*scale).ceil() as i32)
}
fn bounded_size(target:(i32,i32),work:u64,limit:u64,scale:f64)->(i32,i32){
    let pixels=target.0 as f64*target.1 as f64;
    let factor=scale.min(1.0).min((limit as f64/(work.max(1) as f64*pixels)).sqrt());
    ((target.0 as f64*factor).floor().max(1.0) as i32,(target.1 as f64*factor).floor().max(1.0) as i32)
}
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct CandidateAnalysisLine {
    key: String,
    parameters: Vec<(String, String)>,
}

impl CandidateAnalysisLine {
    fn new(key: &str, parameters: &[(&str, String)]) -> Self {
        Self {
            key: key.to_owned(),
            parameters: parameters.iter().map(|(name, value)| {
                ((*name).to_owned(), value.clone())
            }).collect(),
        }
    }

    pub(crate) fn localized(&self) -> String {
        let localized_error = self.parameters.iter().find_map(|(name, value)| {
            (name == "error" && matches!(value.as_str(), WORKER_FRAME_LIMIT | CANDIDATE_FRAMEBUFFER))
                .then(|| crate::manage_localization::runtime_text_or_factory_english(value))
        });
        let parameters = self.parameters.iter().map(|(name, value)| {
            let value = if name == "error" {
                localized_error.as_deref().unwrap_or(value.as_str())
            } else {
                value.as_str()
            };
            (name.as_str(), value)
        })
            .collect::<Vec<_>>();
        let template = crate::manage_localization::runtime_text_or_factory_english(&self.key);
        crate::manage_localization::format_named_parameters(&template, &parameters)
    }
}

const WORKER_FRAME_LIMIT: &str = "maker.preview.frame_limit";

const CANDIDATE_FRAMEBUFFER: &str = "maker.preview.candidate_framebuffer";

pub(crate) fn localize_candidate_frame_error(error: &str) -> String {
    match error {
        WORKER_FRAME_LIMIT | CANDIDATE_FRAMEBUFFER =>
            crate::manage_localization::runtime_text_or_factory_english(error),
        _ => error.to_owned(),
    }
}

struct Adaptive { key:serde_json::Value, target:(i32,i32), hardware:(i32,i32), work:u64, limit:u64, size:(i32,i32), low:u8, reduced:bool, reported_limit:bool, dense_hilbert:bool, allow_recovery:bool }
impl Adaptive {
    // Recovery is opt-in. Native and bounded policies retain their own
    // soft thresholds only within that explicitly authorized session.
    fn resolution_first(&self)->bool { self.limit==u64::MAX && !self.dense_hilbert }

    fn for_view(key:serde_json::Value,target:(i32,i32),hardware:(i32,i32),
                work:u64,limit:u64,dense_hilbert:bool,allow_recovery:bool)->Self {
        // No estimate-based initial downscale. Admission still checks this
        // exact hardware-supported size before any compilation or draw.
        Self { key,target,hardware,work,limit,size:hardware,low:0,reduced:false,
            reported_limit:false,dense_hilbert,allow_recovery }
    }

    fn matches_view(&self,key:&serde_json::Value,target:(i32,i32),allow_recovery:bool)->bool {
        &self.key==key && self.target==target && self.allow_recovery==allow_recovery
    }

    fn observe_native(&mut self,ms:f64)->Result<(),String>{
        let old=self.size;
        let scale=self.size.0 as f64/self.target.0 as f64;
        if ms>NATIVE_PREVIEW_SOFT_MS {
            self.low=0;
            // Approximate pixel-bound work. A subsequent measurement
            // corrects for fixed per-pass work/nonlinear shader costs.
            let shrink=(NATIVE_PREVIEW_TARGET_MS/ms).sqrt().clamp(0.75,0.95);
            let next=bounded_size(self.target,self.work,self.limit,scale*shrink);
            let next=(next.0.min(self.hardware.0),next.1.min(self.hardware.1));
            if next==old || next.0<self.target.0.min(32) || next.1<self.target.1.min(32){
                return Err(runtime_text("maker.preview.status.minimum_workload"))
            }
            self.size=next;self.reduced=true;
        }else if ms<=NATIVE_PREVIEW_RECOVER_MS && self.size!=self.hardware {
            self.low=self.low.saturating_add(1);
            if self.low>=NATIVE_PREVIEW_RECOVER_FRAMES {
                self.low=0;
                // At <=11ms, a 12% linear increase predicts <=13.8ms
                // for pixel-bound work, with headroom below the soft limit.
                let next=bounded_size(self.target,self.work,self.limit,scale*1.12);
                self.size=(next.0.min(self.hardware.0),next.1.min(self.hardware.1));
                // Rounding on narrow panes must not make recovery stall.
                if self.size==old && old!=self.hardware{
                    let factor=(f64::from(old.0+1)/f64::from(self.target.0))
                        .max(f64::from(old.1+1)/f64::from(self.target.1));
                    let next=bounded_size(self.target,self.work,self.limit,factor+1e-8);
                    self.size=(next.0.min(self.hardware.0),next.1.min(self.hardware.1));
                }
                if self.size==self.hardware{self.reduced=false;}
            }
        }else{self.low=0;}
        if old!=self.size{
            self.reported_limit=false;
            crate::maker::operational_log(format_args!("[MAKER ADAPTIVE] {}x{} -> {}x{} gpu_ms={ms:.3}",old.0,old.1,self.size.0,self.size.1));
        }
        Ok(())
    }

    fn observe(&mut self,ms:f64)->Result<(),String>{
        if ms>33.333{return Err(runtime_text_with_params("maker.preview.status.draw_limit", &[("ms", &format!("{ms:.2}"))]))}
        // Ordinary review never changes image resolution in response to timing.
        // Keep the hard timing guard above this authorization check.
        if !self.allow_recovery{return Ok(())}
        if self.resolution_first(){return self.observe_native(ms)}
        let old=self.size;
        let scale=self.size.0 as f64/self.target.0 as f64;
        if ms>8.0 {
            self.low=0;self.reduced=true;
            let next=bounded_size(self.target,self.work,self.limit,scale*0.75);
            if self.dense_hilbert {
                // At the resolution floor, keep presenting frames under the
                // hard limit and pace submissions using the measured GPU time.
                let floor=minimum_preview_size(self.target);
                let clamped=(next.0.max(floor.0).min(self.hardware.0),
                             next.1.max(floor.1).min(self.hardware.1));
                if self.work.saturating_mul(clamped.0 as u64).saturating_mul(clamped.1 as u64)<=self.limit {
                    self.size=clamped;
                }
            } else {
                if next==old || next.0<self.target.0.min(32) || next.1<self.target.1.min(32){return Err(runtime_text("maker.preview.status.minimum_workload"))}
                self.size=next;
            }
        }else if ms < (if self.reduced {2.0} else {4.0}) {
            self.low=self.low.saturating_add(1);
            if self.low >= (if self.reduced {120} else {8}) {
                self.low=0;
                let next=bounded_size(self.target,self.work,self.limit,scale*1.25);
                self.size=(next.0.min(self.hardware.0),next.1.min(self.hardware.1));
                self.reduced=false;
                if self.size==old && old!=self.target && !self.reported_limit {
                    crate::maker::operational_log(format_args!("[MAKER ADAPTIVE] growth constrained size={}x{} target={}x{} limit={} gpu_ms={ms:.3}",old.0,old.1,self.target.0,self.target.1,self.limit));
                    self.reported_limit=true;
                }
            }
        }else{self.low=0;}
        if old!=self.size{self.reported_limit=false;crate::maker::operational_log(format_args!("[MAKER ADAPTIVE] {}x{} -> {}x{} gpu_ms={ms:.3}",old.0,old.1,self.size.0,self.size.1));}
        Ok(())
    }
}
// Keep the timing with the completed texture: adaptive recovery can change
// the next draw's dimensions before the previous image has been presented.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LiveGpuFrame {
    pub(crate) ms: f64,
    pub(crate) size: (i32, i32),
    completed_at: Instant,
}

impl LiveGpuFrame {
    fn is_current(&self, now: Instant) -> bool {
        self.ms.is_finite() && self.ms >= 0.0 && self.size.0 > 0 && self.size.1 > 0
            && now.saturating_duration_since(self.completed_at) <= Duration::from_secs(1)
    }
}

// Borrow the existing render identity instead of cloning the whole graph.
// UI selections can change during the egui frame, after GL has rendered.
#[derive(Clone, Copy)]
pub(crate) struct LivePreviewTiming<'a> {
    sample: LiveGpuFrame,
    render_key: &'a serde_json::Value,
}

impl LivePreviewTiming<'_> {
    pub(crate) fn for_graph(self, graph: &Graph,
        alternative: Option<&crate::maker::optimizer::ValidatedAlternative>) -> Option<LiveGpuFrame> {
        let key = if let Some(variant) = alternative {
            // An edited/closed project must not inherit the timing of an old
            // accepted variant that has not yet been synchronized.
            if graph.optimization_plan.as_ref() != Some(&variant.plan) || !variant.plan.matches_graph(graph) {
                return None;
            }
            render_identity(&variant.graph, Some(("", &variant.source_sha256)))
        } else {
            render_identity(graph, None)
        };
        (self.render_key == &key && self.sample.is_current(Instant::now())).then_some(self.sample)
    }
}

#[derive(Default)]
struct LiveFrame {
    depth: u32,
    fbo: u32,
    texture: u32,
    size: (i32, i32),
    timing: Option<LiveGpuFrame>,
}

pub struct Preview { rasterized_geometry: bool, feedback: Option<crate::compile_shader::multipass::Runtime>, submitted_flock_rows:i32, flock_live: murmuration::Runtime, flock_candidate: murmuration::Runtime, adaptive:Option<Adaptive>, program:u32, vao:u32, revision:Option<(serde_json::Value,i32,i32)>, source:String, admitted:bool, query:u32, first_pending:bool, first_draw:bool, poll_started:Option<Instant>, last_poll:Instant, stats_at:Instant, samples:u64, max_gpu_ms:f64, pub error:Option<String>, draw_frame: LiveFrame, completed_frame: LiveFrame, fence:gl::types::GLsync, submitted:Instant, next_submission:Option<Instant>, ready:bool, suspended:bool, recoverable_workload:bool }
impl Preview {
    pub fn new()->Result<Self,String>{unsafe{let mut vao=0;gl::GenVertexArrays(1,&mut vao);Ok(Self{rasterized_geometry:false,feedback:None,submitted_flock_rows:0,flock_live:Default::default(),flock_candidate:Default::default(),adaptive:None,program:0,vao,revision:None,source:String::new(),admitted:false,query:0,first_pending:false,first_draw:false,poll_started:None,last_poll:Instant::now(),stats_at:Instant::now(),samples:0,max_gpu_ms:0.0,error:None,draw_frame:LiveFrame::default(),completed_frame:LiveFrame::default(),fence:std::ptr::null(),submitted:Instant::now(),next_submission:None,ready:false,suspended:false,recoverable_workload:false})}}
    fn update(&mut self,graph:&Graph,w:i32,h:i32,t:f32,role:&str,variant:Option<(&str,&str)>){
        // Exact render identity, independent of project-local revision counters and layout.
        let key=(render_identity(graph,variant),w,h);
        if self.revision.as_ref()==Some(&key){return}
        self.revision=Some(key);
        self.admitted=false;
        let result=(||->Result<(),String>{
            let limit=self.adaptive.as_ref().map_or(INITIAL_WORK,|a|a.limit);
            crate::maker_ui::rendering_admission_with_limit(graph,w,h,limit)?;
            let raster=raster_node(graph);
            let mut gear_fragment = None;
            let (source, raster_fragment) = match raster {
                Some(node) if node.module_id == SPUR_GEARS => {
                    // Both stages use the same planning and profile routines
                    // as portable GLSL. The unused routines are optimized out.
                    let helpers = &node.definition().helpers;
                    let common = format!("#version 330 core\nuniform vec2 u_resolution;\n{helpers}\n");
                    gear_fragment = Some(format!("{common}{}",
                        include_str!("../assets/maker/runtime/spur_gear_preview/raster.frag")));
                    (format!("{common}{}",
                        include_str!("../assets/maker/runtime/spur_gear_preview/raster.vert")), None)
                }
                Some(node) if node.module_id == POLYTOPE_120 => {
                    let helpers = polytope_raster_helpers(&node.definition().helpers)
                        .ok_or_else(|| runtime_text("maker.preview.status.deferred"))?;
                    (format!("#version 330 core\n{helpers}\n{}",
                        include_str!("../assets/maker/runtime/polytope_120_preview/raster.vert")),
                     Some(include_str!("../assets/maker/runtime/polytope_120_preview/raster.frag")))
                }
                Some(node) => (format!("#version 330 core\nuniform vec2 u_resolution;\n{}\n{}",
                    node.definition().helpers,
                    include_str!("../assets/maker/runtime/hilbert_preview/raster.vert")),
                    Some(include_str!("../assets/maker/runtime/hilbert_preview/raster.frag"))),
                None => (match variant {Some((source,_))=>source.to_owned(),None=>crate::maker_compiler::fragment_source(graph)?}, None),
            };
            if self.program==0 || self.source!=source || self.rasterized_geometry!=raster.is_some() {
                crate::maker::candidate_complexity_gate(&source)?;
                crate::maker::record_activation(role,"before-compile",graph,&source,w,h,t)?;
                if role=="live" {trace::snapshot_best_effort(graph,&source,w,h,t,self.adaptive.as_ref().map_or(0,|a|a.work));}
                trace::mark("live compile/link begin",true);
                let started=Instant::now();
                let (program,feedback)=if let Some(fragment) = raster_fragment.or(gear_fragment.as_deref()) {
                    (link(&source,fragment)?,None)
                } else {
                    build_preview_program(&source)?
                };
                self.rasterized_geometry=raster.is_some();
                self.feedback = feedback;
                trace::mark("live compile/link end",true);
                unsafe{if self.program!=0{gl::DeleteProgram(self.program);}}
                self.program=program;self.source=source;
                crate::maker::operational_log(format_args!("[MAKER GL] live compile/link completed ms={:.2}",started.elapsed().as_secs_f64()*1000.0));
            }
            Ok(())
        })();
        match result{Ok(())=>{self.admitted=true;self.error=None;self.first_draw=true},Err(e)=>{
            if self.error.as_deref()!=Some(e.as_str()){crate::maker::operational_log(format_args!("[MAKER SAFETY] preview deferred: {e}"));}
            self.ready=false;self.error=Some(e)
        }}
    }
    // Poll first, even after presentation stalls. Never infer GPU execution time
    // from time spent away from the polling loop.
    pub fn poll_completion(&mut self){
        if self.suspended || self.fence.is_null(){return}
        unsafe{
            let now=Instant::now();
            let gap=now.duration_since(self.last_poll).as_millis();self.last_poll=now;
            trace::mark("live fence poll begin",false);
            let status=gl::ClientWaitSync(self.fence,0,0);
            trace::mark(&format!("live fence poll returned {status}"),false);
            if status==gl::WAIT_FAILED{self.suspend(&runtime_text("maker.preview.status.fence_failed"));return}
            if status!=gl::ALREADY_SIGNALED && status!=gl::CONDITION_SATISFIED{
                if gap>100 || self.poll_started.is_none(){self.poll_started=Some(now);}
                if self.poll_started.is_some_and(|p|p.elapsed().as_millis()>250){self.suspend(&runtime_text("maker.preview.status.fence_pending"));}
                return
            }
            let mut available=0;
            trace::mark("live query availability begin",false);
            gl::GetQueryObjectiv(self.query,gl::QUERY_RESULT_AVAILABLE,&mut available);
            trace::mark(&format!("live query availability returned {available}"),false);
            if available==0{
                if gap>100 || self.poll_started.is_none(){self.poll_started=Some(now);}
                if self.poll_started.is_some_and(|p|p.elapsed().as_millis()>250){self.suspend(&runtime_text("maker.preview.status.timer_pending"));}
                return
            }
            trace::mark("live query result begin",false);
            let mut ns=0u64;gl::GetQueryObjectui64v(self.query,gl::QUERY_RESULT,&mut ns);
            trace::mark("live query result returned",false);
            gl::DeleteSync(self.fence);self.fence=std::ptr::null();self.poll_started=None;
            let ms=ns as f64/1_000_000.0;
            trace::mark(&format!("live completion gpu_ms={ms:.3}"),self.first_pending);
            if ms>250.0{self.suspend_for_workload(&runtime_text_with_params("maker.preview.status.measured_draw_limit", &[("ms", &format!("{ms:.2}"))]));return}
            // Image resolution does not change the work of advancing flock state.
            // Keep the hard draw/fence limits and reduce the state pass first.
            let reduced_flock = ms > 8.0 && ms <= 33.333
                && self.flock_live.reduce_live_work(self.submitted_flock_rows);
            // A proven static buffer may be expensive to populate, but subsequent
            // frames do not redraw it. Defer only soft downscaling until the next
            // measured frame; retain all hard draw, fence and workload limits.
            let warming_spatial_cache=ms>8.0 && ms<=33.333
                && self.feedback.as_ref().is_some_and(|r|r.populated_spatial_cache());
            if !reduced_flock && !warming_spatial_cache {
                if let Some(a)=self.adaptive.as_mut(){
                    if let Err(e)=a.observe(ms){self.suspend_for_workload(&e);return}
                }
            }
            // Duty-cycle pacing does not reduce image resolution and applies
            // equally to every scope, even with recovery disabled.
            if ms>8.0 {
                self.next_submission=Some(self.submitted+paced_live_interval(ms));
            }
            self.draw_frame.timing = Some(LiveGpuFrame {
                ms, size: self.draw_frame.size, completed_at: now,
            });
            std::mem::swap(&mut self.draw_frame, &mut self.completed_frame);
            self.ready = true;
            self.samples+=1;self.max_gpu_ms=self.max_gpu_ms.max(ms);
            if self.first_pending{crate::maker::operational_log(format_args!("[MAKER GPU] initial frame completed gpu_ms={ms:.3} observed_latency_ms={:.1}",self.submitted.elapsed().as_secs_f64()*1000.0));self.first_pending=false;}
            if self.stats_at.elapsed().as_secs()>=10{crate::maker::operational_log(format_args!("[MAKER GPU] completed_frames={} max_gpu_ms={:.3} interval_ms={:.1}",self.samples,self.max_gpu_ms,now.duration_since(self.stats_at).as_secs_f64()*1000.0));self.stats_at=now;self.samples=0;self.max_gpu_ms=0.0;}
        }
    }
    fn present_completed_frame(&self, x: i32, y: i32, width: i32, height: i32) {
        if !self.ready || !self.admitted {
            return;
        }
        let frame = &self.completed_frame;
        unsafe {
            gl::BindFramebuffer(gl::READ_FRAMEBUFFER, frame.fbo);
            gl::BlitFramebuffer(0, 0, frame.size.0, frame.size.1, x, y,
                                x + width, y + height, gl::COLOR_BUFFER_BIT, gl::LINEAR);
            gl::BindFramebuffer(gl::READ_FRAMEBUFFER, 0);
        }
    }

    pub fn render(&mut self,w:i32,h:i32,scale:f32,rect:egui::Rect,t:f32,graph:&Graph){
        self.render_with_source(w,h,scale,rect,t,graph,None,false);
    }
    pub(crate) fn gpu_idle(&self)->bool{self.fence.is_null()}
    pub(crate) fn is_suspended(&self)->bool{self.suspended}
    pub(crate) fn variant_failed(&self,graph:&Graph,sha:&str)->bool{
        let key=render_identity(graph,Some(("",sha)));
        self.suspended || (self.revision.as_ref().is_some_and(|(identity,_,_)|*identity==key) && !self.admitted && self.error.is_some())
            || (self.adaptive.as_ref().is_none() && self.error.is_some() && !self.admitted)
    }
    pub(crate) fn render_with_source(&mut self,w:i32,h:i32,scale:f32,rect:egui::Rect,t:f32,graph:&Graph,variant:Option<(&str,&str)>,allow_recovery:bool){
        // The original and restored plans never implicitly opt into recovery.
        let allow_recovery=allow_recovery && variant.is_some();
        unsafe{
            gl::Viewport(0,0,w,h);gl::Disable(gl::SCISSOR_TEST);gl::Disable(gl::DEPTH_TEST);
            gl::ClearColor(0.015,0.02,0.04,1.0);gl::Clear(gl::COLOR_BUFFER_BIT);
            // The GLSL shader is confined to the egui preview content rectangle.
            // egui coordinates are top-left origin; OpenGL is bottom-left origin.
            let x=(rect.min.x*scale).round() as i32;
            let y=h-(rect.max.y*scale).round() as i32;
            let pw=((rect.width()*scale).round() as i32).max(0);
            let ph=((rect.height()*scale).round() as i32).max(0);
            let x=x.clamp(0,w);let y=y.clamp(0,h);
            let pw=pw.min(w-x);let ph=ph.min(h-y);
            if pw<=0 || ph<=0{return}
            if self.suspended {
                let can_retry = self.recoverable_workload && self.fence.is_null()
                    && self.adaptive.as_ref().is_some_and(|previous| previous.key != render_identity(graph,variant));
                if !can_retry { return; }
                self.suspended = false;
                self.recoverable_workload = false;
                self.admitted = false;
                self.ready = false;
                self.adaptive = None;
                self.revision = None;
                self.error = None;
                self.flock_live = Default::default();
                crate::maker::operational_log(format_args!("[MAKER SAFETY] preview resumed for a different graph"));
            }
            // A slow draw or its cooldown must not present a cleared preview.
            // The completed texture remains separate from the in-flight draw.
            let key=render_identity(graph,variant);
            if !self.fence.is_null() || self.next_submission.is_some_and(|deadline| Instant::now() < deadline) {
                // Do not show another candidate's (possibly downscaled) frame
                // or its resolution warning while waiting for safe submission.
                if self.adaptive.as_ref().is_some_and(|a|a.matches_view(&key,(pw,ph),allow_recovery)){
                    self.present_completed_frame(x, y, pw, ph);
                }else{
                    self.ready=false;
                }
                return;
            }
            if self.adaptive.as_ref().is_none_or(|a|!a.matches_view(&key,(pw,ph),allow_recovery)){
                self.admitted=false;self.ready=false;self.revision=None;self.adaptive=None;
                let (work,mut limit)=match crate::maker_ui::adaptive_preview_work(graph){Ok(v)=>v,Err(e)=>{self.error=Some(e);return}};
                let hardware=hardware_size((pw,ph));
                let budgeted_hilbert=raster_node(graph).is_none() && dense_hilbert(graph);
                let native=native_preview_enabled();
                if budgeted_hilbert || !native {
                    // Preserve conservative admission for these paths. A
                    // rejected full-size request is not permission to submit
                    // an unsafe draw or silently downscale the candidate.
                    limit=limit.min(INITIAL_WORK);
                } else {
                    limit=u64::MAX;
                }
                if hardware.0<pw.min(32) || hardware.1<ph.min(32){self.error=Some(runtime_text("maker.preview.status.deferred"));return}
                crate::maker::operational_log(format_args!("[MAKER PREVIEW] full-first={}x{} target={}x{} work_per_pixel={work} limit={limit} recovery_authorized={allow_recovery}",hardware.0,hardware.1,pw,ph));
                self.adaptive=Some(Adaptive::for_view(key,(pw,ph),hardware,work,limit,budgeted_hilbert,allow_recovery));
                // update() admits the exact dimensions, caches failures by
                // render identity/size, and never submits a rejected draw.
            }
            let (rw,rh)=self.adaptive.as_ref().unwrap().size;
            self.update(graph,rw,rh,t,"live",variant);
            if !self.admitted || self.program==0{return}
            if self.first_draw {
                trace::snapshot_best_effort(graph,&self.source,rw,rh,t,self.adaptive.as_ref().map_or(0,|a|a.work));
            }
            self.present_completed_frame(x, y, pw, ph);
            let raster=raster_node(graph);
            if self.draw_frame.size != (rw, rh) || (self.draw_frame.depth != 0)!=raster.is_some() {
                trace::mark(&format!("live framebuffer begin {rw}x{rh}"),true);
                let frame = &mut self.draw_frame;
                if frame.fbo == 0 {
                    gl::GenFramebuffers(1, &mut frame.fbo);
                    gl::GenTextures(1, &mut frame.texture);
                }
                gl::BindTexture(gl::TEXTURE_2D, frame.texture);
                gl::TexParameteri(gl::TEXTURE_2D,gl::TEXTURE_MIN_FILTER,gl::LINEAR as i32);
                gl::TexParameteri(gl::TEXTURE_2D,gl::TEXTURE_MAG_FILTER,gl::LINEAR as i32);
                gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA8 as i32,rw,rh,0,gl::RGBA,gl::UNSIGNED_BYTE,std::ptr::null());
                gl::BindFramebuffer(gl::FRAMEBUFFER, frame.fbo);
                gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,frame.texture,0);
                if raster.is_some() {
                    if frame.depth==0 { gl::GenRenderbuffers(1,&mut frame.depth); }
                    gl::BindRenderbuffer(gl::RENDERBUFFER,frame.depth);
                    gl::RenderbufferStorage(gl::RENDERBUFFER,gl::DEPTH_COMPONENT24,rw,rh);
                    gl::FramebufferRenderbuffer(gl::FRAMEBUFFER,gl::DEPTH_ATTACHMENT,gl::RENDERBUFFER,frame.depth);
                    gl::BindRenderbuffer(gl::RENDERBUFFER,0);
                } else if frame.depth!=0 {
                    gl::FramebufferRenderbuffer(gl::FRAMEBUFFER,gl::DEPTH_ATTACHMENT,gl::RENDERBUFFER,0);
                    gl::DeleteRenderbuffers(1,&frame.depth);
                    frame.depth=0;
                }
                let ok = frame.fbo != 0 && frame.texture != 0
                    && (raster.is_none() || frame.depth!=0)
                    && gl::CheckFramebufferStatus(gl::FRAMEBUFFER) == gl::FRAMEBUFFER_COMPLETE;
                gl::BindFramebuffer(gl::FRAMEBUFFER,0);gl::BindTexture(gl::TEXTURE_2D,0);
                if !ok{self.suspend(&runtime_text("maker.preview.status.framebuffer"));return}
                frame.size = (rw, rh);
                trace::mark("live framebuffer end",true);
            }
            if self.query==0{
                if !gl::GenQueries::is_loaded() || !gl::BeginQuery::is_loaded() || !gl::EndQuery::is_loaded() || !gl::GetQueryObjectiv::is_loaded() || !gl::GetQueryObjectui64v::is_loaded() || !gl::DeleteQueries::is_loaded(){self.suspend(&runtime_text("maker.preview.status.timers_unavailable"));return}
                gl::GenQueries(1,&mut self.query);
                if self.query==0{self.suspend(&runtime_text("maker.preview.status.timer_allocation"));return}
            }
            if self.first_draw{
                if let Err(e)=crate::maker::record_activation("live","before-first-draw",graph,&self.source,rw,rh,t){self.suspend(&e);return}
                self.first_draw=false;self.first_pending=true;
            }
            gl::BeginQuery(gl::TIME_ELAPSED,self.query);
            let masks = match self.flock_live.prepare(graph, self.vao, (rw, rh), t, false) {
                Ok(masks) => masks,
                Err(error) => {
                    gl::EndQuery(gl::TIME_ELAPSED);
                    self.admitted = false;
                    self.ready = false;
                    self.error = Some(error);
                    return;
                }
            };
            self.submitted_flock_rows = masks.1;
            gl::BindFramebuffer(gl::FRAMEBUFFER,self.draw_frame.fbo);
            gl::Viewport(0,0,rw,rh);
            gl::UseProgram(self.program);
            uniform_1f(self.program,"u_time",t);uniform_2f(self.program,"u_resolution",rw as f32,rh as f32);
            uniform_2f(self.program,"u_viewport_origin",0.0,0.0);
            for n in &graph.nodes{
                for p in &n.definition().parameters {
                    if let Some(value)=n.parameters.get(&p.id){
                        let name=format!("u_n{}_{}",n.id,p.id);
                        match p.ty.as_str(){
                            "float"|"choice"=>if let Some(v)=value.as_f64(){uniform_1f(self.program,&name,v as f32)},
                            "color3"=>if let Some(a)=value.as_array(){
                                if a.len()==3{uniform_3f(self.program,&name,[
                                    a[0].as_f64().unwrap_or(0.0) as f32,
                                    a[1].as_f64().unwrap_or(0.0) as f32,
                                    a[2].as_f64().unwrap_or(0.0) as f32,
                                ])}
                            },
                            _=>{},
                        }
                    }
                }
            }
            trace::mark(&format!("live draw begin {rw}x{rh} t={t:.6}"),self.first_pending);
            self.submitted=Instant::now();
            self.next_submission=Some(self.submitted+LIVE_FRAME_INTERVAL);
            self.last_poll=self.submitted;self.poll_started=None;
            gl::BindVertexArray(self.vao);
            if let Some(node)=raster {
                draw_raster_geometry(self.program,node,t);
            } else if let Some(feedback) = self.feedback.as_mut() {
                if let Err(error) = feedback.draw(self.program, (rw, rh), t) {
                    gl::EndQuery(gl::TIME_ELAPSED);
                    self.suspend(&error);
                    return;
                }
            } else {
                masks.render(self.program, || gl::DrawArrays(gl::TRIANGLES,0,3));
            }
            trace::mark("live draw returned",false);
            gl::EndQuery(gl::TIME_ELAPSED);
            trace::mark("live fence/flush begin",false);
            self.fence=gl::FenceSync(gl::SYNC_GPU_COMMANDS_COMPLETE,0);gl::Flush();
            trace::mark("live fence/flush returned",false);
            gl::BindVertexArray(0);gl::UseProgram(0);gl::BindFramebuffer(gl::FRAMEBUFFER,0);gl::Viewport(0,0,w,h);
            if self.fence.is_null(){self.suspend(&runtime_text("maker.preview.status.fence_creation"));}
        }
    }
    /// Read-only, non-blocking access to the existing live TIME_ELAPSED
    /// result. No additional GL query, flush, wait, pacing or safety changes.
    pub(crate) fn live_timing(&self) -> Option<LivePreviewTiming<'_>> {
        if self.suspended || !self.admitted || !self.ready || self.error.is_some() {
            return None;
        }
        let sample = self.completed_frame.timing?;
        if !sample.is_current(Instant::now()) { return None; }
        Some(LivePreviewTiming { sample, render_key: &self.adaptive.as_ref()?.key })
    }

    pub fn resolution_warning(&self)->Option<String>{
        let a=self.adaptive.as_ref()?;
        if self.suspended || !self.admitted || !self.ready || self.completed_frame.size.0<=0 || self.completed_frame.size.1<=0 || self.completed_frame.size==a.target{return None}
        let reason=if self.completed_frame.size==a.hardware && a.hardware!=a.target {runtime_text("maker.preview.status.hardware_limit")}else if a.reduced {runtime_text("maker.preview.status.performance")}else if a.limit!=u64::MAX {runtime_text("maker.preview.status.work_budget")}else{runtime_text("maker.preview.status.recovery")};
        Some(runtime_text_with_params("maker.preview.status.resolution", &[
            ("width", &self.completed_frame.size.0.to_string()),
            ("height", &self.completed_frame.size.1.to_string()),
            ("target_width", &a.target.0.to_string()),
            ("target_height", &a.target.1.to_string()),
            ("reason", &reason),
        ]))
    }
    fn suspend_for_workload(&mut self, reason: &str) {
        // This is called only after the fence and timing query have completed.
        self.suspend(reason);
        if self.fence.is_null() && self.adaptive.is_some() {
            self.recoverable_workload = true;
            self.error = Some(runtime_text_with_params(
                "maker.preview.status.workload_suspended",
                &[("reason", reason)],
            ));
        }
    }

    fn suspend(&mut self,reason:&str){
        self.recoverable_workload = false;
        trace::mark(&format!("live suspended: {reason}"),true);
        self.suspended=true;self.error=Some(runtime_text_with_params("maker.preview.status.suspended", &[("reason", reason)]));
        crate::maker::operational_log(format_args!("[MAKER SAFETY] {reason}; live preview suspended"));
    }
    /// Render a candidate without changing the live preview program or framebuffer.
    /// Returns None for invalid/blank/saturated results.
    pub fn candidate_thumbnail(&mut self,graph:&Graph)->Result<Option<Vec<u8>>,String>{
        self.candidate_thumbnail_at(graph,0.0,true,192,108)
    }
    /// Render an evaluated candidate using the GLSL already generated by the
    /// caller. This avoids regenerating the same source on the render path.
    pub fn candidate_thumbnail_with_source(&mut self,graph:&Graph,source:&str)->Result<Option<Vec<u8>>,String>{
        // TEMPORARY DIAGNOSTIC: retain visually uniform frames for inspection.
        // Prefer the first nonuniform frame at t=0,2,5; if none qualifies,
        // display the t=0 image rather than rejecting the candidate.
        // Shader compilation, framebuffer checks, and render errors remain active.
        let mut fallback:Option<Vec<u8>>=None;
        for time in [0.0f32,2.0,5.0] {
            let pixels=self.candidate_thumbnail_at_source(graph,time,false,192,108,source)?
                .ok_or_else(||"Candidate frame unavailable".to_owned())?;
            let first=[pixels[0],pixels[1],pixels[2]];
            let meaningful=pixels.chunks_exact(4).filter(|p|{
                (0..3).any(|i|(p[i] as i16-first[i] as i16).abs()>7)
            }).count();
            let required=((192*108)/1000).max(4);
            crate::maker::operational_log(format_args!("[MAKER CANDIDATE VARIATION] t={time:.1} meaningful={meaningful} required={required} first_rgb={first:?}"));
            if fallback.is_none(){fallback=Some(pixels.clone());}
            if meaningful>=required {
                crate::maker::operational_log(format_args!("[MAKER CANDIDATE ACCEPT] nonuniform frame t={time:.1}"));
                return Ok(Some(pixels));
            }
        }
        crate::maker::operational_log(format_args!("[MAKER CANDIDATE ACCEPT] TEMPORARY uniformity bypass: showing t=0 frame despite uniform t=0,2,5"));
        Ok(fallback)
    }
    /// Resource connection discovery uses the same usability gate as the
    /// gallery, so a few nonuniform pixels cannot prevent trying later times.
    pub fn resource_candidate_thumbnail_with_source(&mut self,graph:&Graph,source:&str)->Result<Option<Vec<u8>>,String>{
        for time in [0.0f32,2.0,5.0] {
            let pixels=self.candidate_thumbnail_at_source(graph,time,false,192,108,source)?
                .ok_or_else(||"Candidate frame unavailable".to_owned())?;
            if crate::maker_ui::candidate_thumbnail_usable(&pixels,192,108){
                return Ok(Some(pixels))
            }
        }
        Ok(None)
    }
    /// Offscreen frame sampling used only when Motion Activity sorting is selected.
    pub fn motion_activity(&mut self,graph:&Graph)->Result<f32,String>{
        let mut previous:Option<Vec<u8>>=None;
        let mut total=0.0f32;
        let mut comparisons=0usize;
        for time in [0.0f32,2.0,5.0,10.0] {
            let frame=self.candidate_thumbnail_at(graph,time,false,192,108)?
                .ok_or_else(||"Motion frame unavailable".to_owned())?;
            if let Some(before)=previous.as_ref(){
                // Compare sampled RGB luminance and chroma; discount tiny pixel noise.
                let mut change=0.0f32;
                let mut samples=0usize;
                for (a,b) in before.chunks_exact(4).zip(frame.chunks_exact(4)).step_by(4){
                    let delta=(0..3).map(|i|(a[i] as f32-b[i] as f32).abs()).sum::<f32>()/765.0;
                    change+=((delta-0.025).max(0.0)*3.0).min(1.0);
                    samples+=1;
                }
                total+=change/samples.max(1) as f32;
                comparisons+=1;
            }
            previous=Some(frame);
        }
        Ok((total/comparisons.max(1) as f32).clamp(0.0,1.0))
    }
    fn candidate_thumbnail_at(&mut self,graph:&Graph,time:f32,reject_uniform:bool,w:i32,h:i32)->Result<Option<Vec<u8>>,String>{
        let source=crate::maker_compiler::fragment_source(graph)?;
        self.candidate_thumbnail_at_source(graph,time,reject_uniform,w,h,&source)
    }
    fn candidate_thumbnail_at_source(&mut self,graph:&Graph,time:f32,reject_uniform:bool,w:i32,h:i32,frag:&str)->Result<Option<Vec<u8>>,String>{
        if w>640 || h>360{return Err(WORKER_FRAME_LIMIT.into())}
        crate::maker_ui::rendering_admission(graph,w,h)?;
        crate::maker::candidate_complexity_gate(frag)?;
        crate::maker::record_activation("worker","before-compile",graph,frag,w,h,time)?;
        let total_started=Instant::now();
        let id=THUMBNAIL_ID.fetch_add(1,Ordering::Relaxed)+1;
        // Source generation is completed by the caller before this GL stage.
        let glsl_ms=0.0;
        crate::maker::operational_log(format_args!("[MAKER GL] id={id} begin compile size={}x{} t={time:.1} glsl_ms={glsl_ms:.1} bytes={}",w,h,frag.len()));
        let compile_started=Instant::now();
        let (program, mut feedback) = build_preview_program(frag)?;
        let program_guard=OffscreenProgram(program);
        crate::maker::operational_log(format_args!("[MAKER GL] id={id} compile finished ms={:.1}",compile_started.elapsed().as_secs_f64()*1000.0));
        self.candidate_frame_with_program(graph,time,reject_uniform,w,h,frag,program_guard.0,&mut feedback,id,total_started,false).map(|(pixels,_)|pixels)
    }

    // Shared offscreen frame path. Ordinary discovery does not allocate or poll
    // timer queries. Benchmark requests reuse a separately compiled program.
    fn candidate_frame_with_program(
        &mut self, graph:&Graph, time:f32, reject_uniform:bool, w:i32, h:i32, frag:&str,
        program:u32, feedback:&mut Option<crate::compile_shader::multipass::Runtime>,
        id:u64, total_started:Instant, timed:bool,
    )->Result<(Option<Vec<u8>>,Option<u64>),String>{
        let (W,H)=(w,h);
        crate::maker::record_activation(if timed{"benchmark"}else{"worker"},"before-draw",graph,frag,w,h,time)?;

        let masks = match self.flock_candidate.prepare(graph, self.vao, (w, h), time, true) {
            Ok(masks) => masks,
            Err(error) => return Err(error),
        };
        let query=if timed{Some(OffscreenTimer::new()?)}else{None};
        unsafe {
            let mut fbo=0;let mut tex=0;
            gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);
            let mut previous_fbo=0;let mut previous_program=0;let mut previous_vao=0;
            let mut previous_viewport=[0i32;4];
            gl::GetIntegerv(gl::FRAMEBUFFER_BINDING,&mut previous_fbo);
            gl::GetIntegerv(gl::CURRENT_PROGRAM,&mut previous_program);
            gl::GetIntegerv(gl::VERTEX_ARRAY_BINDING,&mut previous_vao);
            gl::GetIntegerv(gl::VIEWPORT,previous_viewport.as_mut_ptr());
            let previous_scissor=gl::IsEnabled(gl::SCISSOR_TEST)==gl::TRUE;
            let previous_depth=gl::IsEnabled(gl::DEPTH_TEST)==gl::TRUE;
            let mut previous_texture=0;gl::GetIntegerv(gl::TEXTURE_BINDING_2D,&mut previous_texture);
            gl::BindTexture(gl::TEXTURE_2D,tex);
            gl::TexParameteri(gl::TEXTURE_2D,gl::TEXTURE_MIN_FILTER,gl::LINEAR as i32);
            gl::TexParameteri(gl::TEXTURE_2D,gl::TEXTURE_MAG_FILTER,gl::LINEAR as i32);
            gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA8 as i32,W,H,0,gl::RGBA,gl::UNSIGNED_BYTE,std::ptr::null());
            gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);
            gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
            let complete=gl::CheckFramebufferStatus(gl::FRAMEBUFFER)==gl::FRAMEBUFFER_COMPLETE;
            let mut pixels=vec![0u8;(W*H*4) as usize];
            let mut draw_result = Ok(());
            if complete {
                gl::Viewport(0,0,W,H);gl::Disable(gl::SCISSOR_TEST);gl::Disable(gl::DEPTH_TEST);
                gl::ClearColor(0.0,0.0,0.0,1.0);gl::Clear(gl::COLOR_BUFFER_BIT);
                gl::UseProgram(program);
                uniform_1f(program,"u_time",time);uniform_2f(program,"u_resolution",W as f32,H as f32);
                 uniform_2f(program,"u_viewport_origin",0.0,0.0);
                for n in &graph.nodes {for p in &n.definition().parameters {
                    if let Some(value)=n.parameters.get(&p.id){let name=format!("u_n{}_{}",n.id,p.id);
                        match p.ty.as_str(){
                            "float"|"choice"=>if let Some(v)=value.as_f64(){uniform_1f(program,&name,v as f32)},
                            "color3"=>if let Some(a)=value.as_array(){if a.len()==3{uniform_3f(program,&name,[a[0].as_f64().unwrap_or(0.0) as f32,a[1].as_f64().unwrap_or(0.0) as f32,a[2].as_f64().unwrap_or(0.0) as f32])}},
                            _=>{},
                        }
                    }
                }}
                trace::mark(&format!("worker draw begin {W}x{H}"),true);
                gl::BindVertexArray(self.vao);
                if let Some(q)=&query{gl::BeginQuery(gl::TIME_ELAPSED,q.0);}
                if let Some(feedback) = feedback.as_mut() {
                    // Ordinary candidates start at frame zero. Benchmarks reuse
                    // only admitted current-frame paths; legacy feedback is excluded.
                    draw_result = (|| {
                        if crate::maker_compiler::resources::active(graph) || feedback.is_particle_cache() {
                            // Current-frame native resources (including the
                            // optional internal particle pass) need no simulation warm-up.
                            feedback.draw(program, (W, H), time)
                        } else {
                            for frame in 0..11 {
                                feedback.advance_feedback((W, H), time + frame as f32 / 30.0)?;
                            }
                            feedback.draw(program, (W, H), time + 11.0 / 30.0)
                        }
                    })();
                } else {
                    masks.render(program, || gl::DrawArrays(gl::TRIANGLES,0,3));
                }
                if query.is_some(){gl::EndQuery(gl::TIME_ELAPSED);}
                trace::mark("worker draw returned; readback begin",true);
                crate::maker::operational_log(format_args!("[MAKER GL] id={id} begin readpixels size={}x{}",W,H));
                let read_started=Instant::now();
                gl::ReadPixels(0,0,W,H,gl::RGBA,gl::UNSIGNED_BYTE,pixels.as_mut_ptr() as *mut _);
                trace::mark("worker readback returned",true);
                crate::maker::operational_log(format_args!("[MAKER GL] id={id} readpixels finished ms={:.1}",read_started.elapsed().as_secs_f64()*1000.0));
            }
            gl::BindFramebuffer(gl::FRAMEBUFFER,previous_fbo as u32);
            gl::UseProgram(previous_program as u32);gl::BindVertexArray(previous_vao as u32);
            gl::BindTexture(gl::TEXTURE_2D,previous_texture as u32);
            gl::Viewport(previous_viewport[0],previous_viewport[1],previous_viewport[2],previous_viewport[3]);
            if previous_scissor{gl::Enable(gl::SCISSOR_TEST)}else{gl::Disable(gl::SCISSOR_TEST)}
            if previous_depth{gl::Enable(gl::DEPTH_TEST)}else{gl::Disable(gl::DEPTH_TEST)}
            gl::DeleteFramebuffers(1,&fbo);gl::DeleteTextures(1,&tex);
            draw_result?;
            if !complete{return Err(CANDIDATE_FRAMEBUFFER.into())}
            let gpu_ns=if let Some(q)=&query{
                if gl::GetError()!=gl::NO_ERROR{return Err("OpenGL error during timed offscreen frame".into())}
                Some(q.result()?)
            }else{None};
            // Reject only essentially uniform output. Preserve dark starfields and
            // predominantly bright compositions with sparse visible structure.
            let first=[pixels[0],pixels[1],pixels[2]];
            let meaningful=pixels.chunks_exact(4).filter(|p|{
                (0..3).any(|i|(p[i] as i16-first[i] as i16).abs()>7)
            }).count();
            let required=((W*H) as usize/1000).max(4);
            if reject_uniform {
                crate::maker::operational_log(format_args!("[MAKER CANDIDATE VARIATION] id={id} t={time:.1} meaningful={meaningful} required={required} first_rgb={first:?}"));
                if meaningful<required{return Ok((None,gpu_ns))}
            }
            // OpenGL readback is bottom-up; egui thumbnails are top-down.
            for y in 0..H as usize/2 {
                for x in 0..W as usize*4 {
                    pixels.swap(y*W as usize*4+x,(H as usize-1-y)*W as usize*4+x);
                }
            }
            if total_started.elapsed().as_millis()>=100 {crate::maker::operational_log(format_args!("[MAKER GL] id={id} total_ms={:.1}",total_started.elapsed().as_secs_f64()*1000.0));}
            Ok((Some(pixels),gpu_ns))
        }
    }

    /// Compile once, warm up once, then measure the exact fixed sample schedule
    /// on the same offscreen program/runtime. No live preview object is changed.
    /// Only used by the explicit, supervised Batch-1 identity-control request.
    pub(crate) fn benchmark_variant(
        &mut self, graph:&Graph, source:&str, settings:crate::maker::optimizer::BenchmarkSettings,
    )->Result<crate::maker::optimizer::VariantRun,String>{
        use crate::maker::optimizer::{elapsed_ns,FrameSample,VariantRun};
        settings.validate()?;
        let (w,h)=(settings.width,settings.height);
        if hardware_size((w,h))!=(w,h){return Err("Benchmark size is not supported by the GPU".into())}
        crate::maker_ui::rendering_admission(graph,w,h)?;
        crate::maker::candidate_complexity_gate(source)?;
        crate::maker::record_activation("benchmark","before-compile",graph,source,w,h,settings.time)?;
        let started=Instant::now();
        let (program,mut feedback)=build_preview_program(source)?;
        let program_guard=OffscreenProgram(program);
        let compile_ns=elapsed_ns(started);
        // The ordinary worker deliberately supports feedback warm-up, but
        // reuse across samples is not a validated comparison for legacy history.
        if feedback.as_ref().is_some_and(|r| !crate::maker_compiler::resources::active(graph) && !r.is_particle_cache()){
            return Err("History-dependent multipass benchmark requires a dedicated reset/replay plan".into());
        }
        let reviewed_curve_cache=source.contains("maker_geom_ready(ivec2(129,4))")||
            source.contains("maker_geom_ready(ivec2(193,4))");
        if reviewed_curve_cache && feedback.as_ref().is_none_or(|r|!r.particle_cache_enabled()){
            return Err("Reviewed curve cache could not be activated".into())
        }
        let mut frame=|time:f32|->Result<FrameSample,String>{
            let start=Instant::now();
            let id=THUMBNAIL_ID.fetch_add(1,Ordering::Relaxed)+1;
            let (pixels,gpu_ns)=self.candidate_frame_with_program(graph,time,false,w,h,source,program_guard.0,&mut feedback,id,start,true)?;
            if reviewed_curve_cache&&feedback.as_ref().is_none_or(|r|!r.particle_cache_enabled()){
                return Err("Reviewed curve cache fell back to analytic rendering".into())
            }
            Ok(FrameSample{time,gpu_ns:gpu_ns.ok_or("Missing GPU benchmark timing")?,
                wall_ns:elapsed_ns(start),pixels:pixels.ok_or("Missing benchmark frame")?})
        };
        let warmup=frame(settings.time)?;
        let mut samples=Vec::with_capacity(5);
        for time in settings.sample_times(){samples.push(frame(time)?);}
        Ok(VariantRun{compile_ns,warmup,samples})
    }
    /// Diagnostic-only offscreen checks; never changes the live preview program.
    pub(crate) fn analyze_candidate(
        &mut self, graph: &Graph, live_size: (i32, i32), live_time: f32,
    ) -> Vec<CandidateAnalysisLine> {
        let mut lines=Vec::new();
        match crate::maker_compiler::fragment_source(graph){
            Ok(source)=>{
                let fingerprint=source.bytes().fold(14695981039346656037u64,|h,b|(h^b as u64).wrapping_mul(1099511628211));
                lines.push(CandidateAnalysisLine::new("maker.analysis.generated", &[
                    ("bytes", source.len().to_string()),
                    ("fingerprint", format!("{fingerprint:016x}")),
                ]));
            }
            Err(e)=>{
                lines.push(CandidateAnalysisLine::new("maker.analysis.generation_failed", &[("error", e)]));
                return lines;
            }
        }
        let tests=[(192,108,0.0f32),(192,108,2.0),(192,108,5.0),(192,108,10.0),(192,108,30.0),
            (640,360,0.0),(640,360,10.0),(live_size.0.clamp(1,1920),live_size.1.clamp(1,1080),0.0),
            (live_size.0.clamp(1,1920),live_size.1.clamp(1,1080),live_time)];
        let mut blank=0usize;
        let mut failed=0usize;
        for (w,h,time) in tests {
            match self.candidate_thumbnail_at(graph,time,false,w,h){
                Ok(Some(pixels))=>{
                    let count=pixels.len()/4;
                    let mut sum=0.0f64;let mut sum_sq=0.0f64;
                    let mut min=255u8;let mut max=0u8;
                    for px in pixels.chunks_exact(4){
                        let y=(0.2126*px[0] as f64+0.7152*px[1] as f64+0.0722*px[2] as f64) as u8;
                        min=min.min(y);max=max.max(y);sum+=y as f64;sum_sq+=(y as f64)*(y as f64);
                    }
                    let mean=sum/count.max(1) as f64;
                    let contrast=(sum_sq/count.max(1) as f64-mean*mean).max(0.0).sqrt();
                    let is_blank=max.saturating_sub(min)<8 || (mean<2.0 && contrast<2.0);
                    if is_blank {blank+=1;}
                    let key = if is_blank { "maker.analysis.sample_uniform" } else { "maker.analysis.sample_variation" };
                    lines.push(CandidateAnalysisLine::new(key, &[
                        ("size", format!("{w}×{h}")), ("time", format!("{time:.1}")),
                        ("brightness", format!("{mean:.1}")), ("contrast", format!("{contrast:.1}")),
                        ("range", format!("{min}..{max}")),
                    ]));
                }
                Ok(None) => {
                    failed += 1;
                    lines.push(CandidateAnalysisLine::new("maker.analysis.sample_empty", &[
                        ("size", format!("{w}×{h}")), ("time", format!("{time:.1}")),
                    ]));
                }
                Err(e) => {
                    failed += 1;
                    lines.push(CandidateAnalysisLine::new("maker.analysis.sample_failed", &[
                        ("size", format!("{w}×{h}")), ("time", format!("{time:.1}")),
                        ("error", e),
                    ]));
                }
            }
        }
        lines.push(CandidateAnalysisLine::new("maker.analysis.summary", &[
            ("blank", blank.to_string()), ("failed", failed.to_string()),
            ("samples", tests.len().to_string()),
        ]));
        lines.push(CandidateAnalysisLine::new("maker.analysis.scope", &[]));
        lines.push(CandidateAnalysisLine::new("maker.analysis.next_steps", &[]));
        lines
    }
    pub fn destroy(&mut self) {
        self.flock_live = Default::default();
        self.flock_candidate = Default::default();
        self.feedback = None;
        unsafe {
            if self.query != 0 { gl::DeleteQueries(1, &self.query); }
            if !self.fence.is_null() { gl::DeleteSync(self.fence); }
            for frame in [&self.draw_frame, &self.completed_frame] {
                gl::DeleteFramebuffers(1, &frame.fbo);
                gl::DeleteTextures(1, &frame.texture);
                if frame.depth!=0 { gl::DeleteRenderbuffers(1,&frame.depth); }
            }
            gl::DeleteVertexArrays(1, &self.vao);
            if self.program != 0 { gl::DeleteProgram(self.program); }
        }
    }
}
fn draw_raster_geometry(program: u32, node: &crate::maker_graph::Node, time: f32) {
    if node.module_id == SPUR_GEARS {
        draw_spur_gears(program, node);
        return;
    }
    let number=|key: &str, default: f32, lower: f32, upper: f32| {
        node.parameters.get(key).and_then(|value| value.as_f64())
            .map(|value| value as f32).filter(|value| value.is_finite())
            .unwrap_or(default).clamp(lower,upper)
    };
    let color=|key: &str, default: [f32;3]| -> [f32;3] {
        std::array::from_fn(|i| node.parameters.get(key).and_then(|value| value.get(i))
            .and_then(|value| value.as_f64()).map(|value| value as f32)
            .filter(|value| value.is_finite()).unwrap_or(default[i]).clamp(0.0,1.0))
    };
    let (instances, background) = if node.module_id == POLYTOPE_120 {
        let configuration = number("configuration",0.0,0.0,9.0).round() as usize;
        let instances = [1200,720,720,720,1200,1200,720,720,720,1200][configuration];
        uniform_1f(program,"u_configuration",configuration as f32);
        uniform_1f(program,"u_size",number("size",0.44,0.05,1.2));
        uniform_1f(program,"u_thickness",number("thickness",0.0035,0.001,0.025));
        uniform_1f(program,"u_spin",number("spin",0.09,-0.5,0.5));
        uniform_1f(program,"u_yaw",number("yaw",28.0,-180.0,180.0));
        uniform_1f(program,"u_tilt",number("tilt",17.0,-85.0,85.0));
        uniform_3f(program,"u_near_color",color("near_color",[0.2,0.85,1.0]));
        uniform_3f(program,"u_far_color",color("far_color",[0.65,0.15,0.55]));
        (instances,color("background",[0.01,0.01,0.01]))
    } else {
        let order=number("order",2.0,1.0,4.0).round() as u32;
        uniform_1f(program,"u_order",order as f32);
        uniform_1f(program,"u_form",number("form",0.0,0.0,5.0));
        uniform_1f(program,"u_interval",number("interval",4.0,1.0,45.0));
        uniform_1f(program,"u_spin",number("spin",9.0,-90.0,90.0));
        uniform_1f(program,"u_pitch",number("pitch",20.0,-85.0,85.0));
        uniform_1f(program,"u_scale",number("scale",0.75,0.2,1.2));
        uniform_1f(program,"u_thickness",number("thickness",0.016,0.003,0.045));
        uniform_3f(program,"u_angles",["angle_x","angle_y","angle_z"].map(|key|number(key,0.,-360.,360.)));
        uniform_3f(program,"u_rpm",["rpm_x","rpm_y","rpm_z"].map(|key|number(key,0.,-120.,120.)));
        uniform_1f(program,"u_render_mode",number("render_mode",0.,0.,2.));
        uniform_1f(program,"u_wire_width",number("wire_width",0.23,0.05,0.8));
        uniform_3f(program,"u_wire",color("wire",[0.94,0.85,0.59]));
        uniform_3f(program,"u_a",color("a",[0.05,0.68,0.84]));
        uniform_3f(program,"u_b",color("b",[0.95,0.29,0.5]));
        ((1i32<<(3*order))-1,color("background",[0.013,0.018,0.043]))
    };
    uniform_1f(program,"u_time",time);
    uniform_3f(program,"u_background",background);
    unsafe {
        let mut depth_func=0;
        let mut depth_mask=0;
        gl::GetIntegerv(gl::DEPTH_FUNC,&mut depth_func);
        gl::GetBooleanv(gl::DEPTH_WRITEMASK,&mut depth_mask);
        let blend_enabled=gl::IsEnabled(gl::BLEND)==gl::TRUE;
        gl::Disable(gl::BLEND);
        gl::Enable(gl::DEPTH_TEST);
        gl::DepthFunc(gl::LESS);
        gl::DepthMask(gl::TRUE);
        gl::ClearColor(background[0],background[1],background[2],1.0);
        gl::ClearDepth(1.0);
        gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        gl::DrawArraysInstanced(gl::TRIANGLE_STRIP,0,4,instances);
        gl::Disable(gl::DEPTH_TEST);
        gl::DepthFunc(depth_func as u32);
        gl::DepthMask(depth_mask);
        if blend_enabled { gl::Enable(gl::BLEND); }
    }
}

fn draw_spur_gears(program: u32, node: &crate::maker_graph::Node) {
    let mut count = 4;
    let mut background = [0.015, 0.019, 0.026];
    for parameter in &node.definition().parameters {
        let value = node.parameters.get(&parameter.id).unwrap_or(&parameter.default);
        if parameter.id == "background" {
            for (index, channel) in background.iter_mut().enumerate() {
                if let Some(v) = value.get(index).and_then(|v| v.as_f64()) {
                    *channel = v.clamp(0.0, 1.0) as f32;
                }
            }
        } else {
            let v = value.as_f64().or_else(|| parameter.default.as_f64()).unwrap_or(0.0)
                .clamp(f64::from(parameter.min), f64::from(parameter.max)) as f32;
            uniform_1f(program, &format!("u_gear_{}", parameter.id), v);
            if parameter.id == "count" {
                count = v.round().clamp(2.0, 16.0) as i32;
            }
        }
    }
    unsafe {
        let depth = gl::IsEnabled(gl::DEPTH_TEST) == gl::TRUE;
        let blend = gl::IsEnabled(gl::BLEND) == gl::TRUE;
        let mut state = [0; 6];
        for (value, key) in state.iter_mut().zip([
            gl::BLEND_SRC_RGB, gl::BLEND_DST_RGB, gl::BLEND_SRC_ALPHA,
            gl::BLEND_DST_ALPHA, gl::BLEND_EQUATION_RGB, gl::BLEND_EQUATION_ALPHA,
        ]) {
            gl::GetIntegerv(key, value);
        }
        gl::Disable(gl::DEPTH_TEST);
        gl::Enable(gl::BLEND);
        gl::BlendEquationSeparate(gl::FUNC_ADD, gl::FUNC_ADD);
        gl::BlendFuncSeparate(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA, gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
        gl::ClearColor(background[0], background[1], background[2], 1.0);
        gl::Clear(gl::COLOR_BUFFER_BIT);
        gl::DrawArraysInstanced(gl::TRIANGLE_STRIP, 0, 4, count);
        gl::BlendFuncSeparate(state[0] as u32, state[1] as u32, state[2] as u32, state[3] as u32);
        gl::BlendEquationSeparate(state[4] as u32, state[5] as u32);
        if !blend { gl::Disable(gl::BLEND); }
        if depth { gl::Enable(gl::DEPTH_TEST); }
    }
}

unsafe fn location(p:u32,n:&str)->i32{unsafe{gl::GetUniformLocation(p,CString::new(n).unwrap().as_ptr())}}
fn uniform_1f(p:u32,n:&str,x:f32){unsafe{gl::Uniform1f(location(p,n),x)}}
fn uniform_2f(p:u32,n:&str,x:f32,y:f32){unsafe{gl::Uniform2f(location(p,n),x,y)}}
fn uniform_3f(p:u32,n:&str,v:[f32;3]){unsafe{gl::Uniform3f(location(p,n),v[0],v[1],v[2])}}
// Primary program ownership is separate from the multipass runtime. Its Drop
// runs while the worker's GL context is current, including on early errors.
struct OffscreenProgram(u32);
impl Drop for OffscreenProgram{
    fn drop(&mut self){unsafe{gl::DeleteProgram(self.0)}}
}
struct OffscreenTimer(u32);
impl OffscreenTimer{
    fn new()->Result<Self,String>{
        if !(gl::GenQueries::is_loaded() && gl::DeleteQueries::is_loaded()
            && gl::BeginQuery::is_loaded() && gl::EndQuery::is_loaded()
            && gl::GetQueryiv::is_loaded() && gl::GetQueryObjectiv::is_loaded()
            && gl::GetQueryObjectui64v::is_loaded()){
            return Err("GPU timer queries are unavailable".into());
        }
        unsafe{
            let mut bits=0;
            let mut active=0;
            gl::GetQueryiv(gl::TIME_ELAPSED,gl::QUERY_COUNTER_BITS,&mut bits);
            gl::GetQueryiv(gl::TIME_ELAPSED,gl::CURRENT_QUERY,&mut active);
            if bits<=0 || active!=0{return Err("GPU timer query cannot be started".into())}
            let mut id=0;
            gl::GenQueries(1,&mut id);
            if id==0{return Err("GPU timer query allocation failed".into())}
            Ok(Self(id))
        }
    }
    fn result(&self)->Result<u64,String>{
        // Readback already synchronizes the offscreen frame. Do not make an
        // unbounded GL_QUERY_RESULT wait if a driver still reports unavailable.
        let started=Instant::now();
        loop {
            let mut available=0;
            unsafe{gl::GetQueryObjectiv(self.0,gl::QUERY_RESULT_AVAILABLE,&mut available);}
            if available!=0{
                let mut ns=0;
                unsafe{gl::GetQueryObjectui64v(self.0,gl::QUERY_RESULT,&mut ns);}
                if ns==0{return Err("GPU timer returned zero duration".into())}
                return Ok(ns);
            }
            if started.elapsed()>=Duration::from_millis(100){return Err("GPU timer result unavailable".into())}
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}
impl Drop for OffscreenTimer{
    fn drop(&mut self){unsafe{gl::DeleteQueries(1,&self.0)}}
}

fn build_preview_program(source: &str) -> Result<(u32, Option<crate::compile_shader::multipass::Runtime>), String> {
    if crate::compile_shader::multipass::has_marker(source) {
        crate::compile_shader::multipass::build(VERT, source)
    } else {
        link(VERT, source).map(|program| (program, None))
    }
}

fn link(vertex:&str,fragment:&str)->Result<u32,String>{unsafe{
    let vs=compile(gl::VERTEX_SHADER,vertex)?;
    let fs=match compile(gl::FRAGMENT_SHADER,fragment){Ok(s)=>s,Err(e)=>{gl::DeleteShader(vs);return Err(e)}};
    let p=gl::CreateProgram();gl::AttachShader(p,vs);gl::AttachShader(p,fs);trace::mark("GL link begin",true);gl::LinkProgram(p);trace::mark("GL link returned",true);gl::DeleteShader(vs);gl::DeleteShader(fs);
    let mut ok=0;gl::GetProgramiv(p,gl::LINK_STATUS,&mut ok);
    if ok==0{let err=log_program(p);gl::DeleteProgram(p);Err(err)}else{Ok(p)}
}}
fn compile(kind:u32,src:&str)->Result<u32,String>{unsafe{
    let shader=gl::CreateShader(kind);let c=CString::new(src).map_err(|e|e.to_string())?;
    gl::ShaderSource(shader,1,&c.as_ptr(),std::ptr::null());trace::mark(&format!("GL compile begin kind={kind}"),true);gl::CompileShader(shader);trace::mark("GL compile returned",true);
    let mut ok=0;gl::GetShaderiv(shader,gl::COMPILE_STATUS,&mut ok);
    if ok==0{let err=log_shader(shader);gl::DeleteShader(shader);Err(err)}else{Ok(shader)}
}}
fn log_shader(s:u32)->String{unsafe{let mut len=0;gl::GetShaderiv(s,gl::INFO_LOG_LENGTH,&mut len);let mut buf=vec![0u8;len.max(1) as usize];gl::GetShaderInfoLog(s,len,std::ptr::null_mut(),buf.as_mut_ptr() as *mut _);String::from_utf8_lossy(&buf).into_owned()}}
fn log_program(p:u32)->String{unsafe{let mut len=0;gl::GetProgramiv(p,gl::INFO_LOG_LENGTH,&mut len);let mut buf=vec![0u8;len.max(1) as usize];gl::GetProgramInfoLog(p,len,std::ptr::null_mut(),buf.as_mut_ptr() as *mut _);String::from_utf8_lossy(&buf).into_owned()}}

pub(crate) fn trace_presentation(stage:&str){trace::mark(stage,false);}

// Offline export owns a dedicated GL context in a disposable worker. Reuse the
// same graph compiler, raster optimizations, feedback runtime and flock masks
// as the live preview; never read pixels from the editor's UI framebuffer.
pub(crate) fn render_mp4_frames(
    graph: &Graph, width: i32, height: i32, frames: u32, fps: u32,
    write_frame: impl FnMut(u32, &[u8]) -> Result<(), String>,
) -> Result<(), String> {
    render_mp4_frames_with_source(graph,width,height,frames,fps,None,write_frame)
}

pub(crate) fn render_mp4_frames_with_source(
    graph:&Graph,width:i32,height:i32,frames:u32,fps:u32,variant:Option<(&str,&str)>,
    mut write_frame:impl FnMut(u32,&[u8])->Result<(),String>,
)->Result<(),String>{
    let size = (width, height);
    if hardware_size(size) != size {
        return Err("GPU does not support the MP4 export resolution".into());
    }
    let mut preview = Preview::new()?;
    let result = (|| -> Result<(), String> {
        // Offline rendering need not meet the interactive (33 ms) budget.
        // Structural admission, compiler limits and the process watchdog
        // still apply, and each render uses the exact requested resolution.
        let (work, _) = crate::maker_ui::adaptive_preview_work(graph)?;
        preview.adaptive = Some(Adaptive {
            key: render_identity(graph,variant), target: size, hardware: size, work,
            limit: u64::MAX, size, low: 0, reduced: false,
            reported_limit: false, dense_hilbert: dense_hilbert(graph), allow_recovery: false,
        });
        preview.update(graph, width, height, 0.0, "mp4",variant);
        if !preview.admitted || preview.program == 0 {
            return Err(preview.error.clone().unwrap_or_else(|| "Unable to compile MP4 shader".into()));
        }
        let raster = raster_node(graph);
        let frame = &mut preview.draw_frame;
        unsafe {
            gl::GenFramebuffers(1, &mut frame.fbo);
            gl::GenTextures(1, &mut frame.texture);
            gl::BindTexture(gl::TEXTURE_2D, frame.texture);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR as i32);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
            gl::TexImage2D(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, width, height, 0,
                gl::RGBA, gl::UNSIGNED_BYTE, std::ptr::null());
            gl::BindFramebuffer(gl::FRAMEBUFFER, frame.fbo);
            gl::FramebufferTexture2D(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0,
                gl::TEXTURE_2D, frame.texture, 0);
            if raster.is_some() {
                gl::GenRenderbuffers(1, &mut frame.depth);
                gl::BindRenderbuffer(gl::RENDERBUFFER, frame.depth);
                gl::RenderbufferStorage(gl::RENDERBUFFER, gl::DEPTH_COMPONENT24, width, height);
                gl::FramebufferRenderbuffer(gl::FRAMEBUFFER, gl::DEPTH_ATTACHMENT,
                    gl::RENDERBUFFER, frame.depth);
                gl::BindRenderbuffer(gl::RENDERBUFFER, 0);
            }
            if frame.fbo == 0 || frame.texture == 0 || (raster.is_some() && frame.depth == 0)
                || gl::CheckFramebufferStatus(gl::FRAMEBUFFER) != gl::FRAMEBUFFER_COMPLETE {
                return Err("Unable to allocate MP4 export framebuffer".into());
            }
            gl::BindTexture(gl::TEXTURE_2D, 0);
            gl::PixelStorei(gl::PACK_ALIGNMENT, 1);
            gl::Disable(gl::DITHER);
        }
        frame.size = size;
        let fbo = frame.fbo;
        let program = preview.program;
        let stride = width as usize * 4;
        let mut pixels = vec![0u8; stride * height as usize];
        for index in 0..frames {
            let time = index as f32 / fps as f32;
            // Persistent simulation state advances one frame per fixed tick.
            let masks = preview.flock_live.prepare(graph, preview.vao, size, time, false)?;
            unsafe {
                gl::BindFramebuffer(gl::FRAMEBUFFER, fbo);
                gl::Viewport(0, 0, width, height);
                gl::Disable(gl::SCISSOR_TEST);
                gl::Disable(gl::DEPTH_TEST);
                gl::Disable(gl::BLEND);
                gl::ColorMask(gl::TRUE, gl::TRUE, gl::TRUE, gl::TRUE);
                gl::ClearColor(0.0, 0.0, 0.0, 1.0);
                gl::Clear(gl::COLOR_BUFFER_BIT);
                gl::UseProgram(program);
                gl::BindVertexArray(preview.vao);
            }
            uniform_1f(program, "u_time", time);
            uniform_2f(program, "u_resolution", width as f32, height as f32);
            uniform_2f(program, "u_viewport_origin", 0.0, 0.0);
            for node in &graph.nodes {
                for parameter in &node.definition().parameters {
                    if let Some(value) = node.parameters.get(&parameter.id) {
                        let name = format!("u_n{}_{}", node.id, parameter.id);
                        match parameter.ty.as_str() {
                            "float" | "choice" => if let Some(v) = value.as_f64() {
                                uniform_1f(program, &name, v as f32);
                            },
                            "color3" => if let Some(a) = value.as_array().filter(|a| a.len() == 3) {
                                uniform_3f(program, &name, [
                                    a[0].as_f64().unwrap_or(0.0) as f32,
                                    a[1].as_f64().unwrap_or(0.0) as f32,
                                    a[2].as_f64().unwrap_or(0.0) as f32,
                                ]);
                            },
                            _ => {}
                        }
                    }
                }
            }
            if let Some(node) = raster {
                draw_raster_geometry(program, node, time);
            } else if let Some(feedback) = preview.feedback.as_mut() {
                feedback.draw(program, size, time)?;
            } else {
                masks.render(program, || unsafe { gl::DrawArrays(gl::TRIANGLES, 0, 3) });
            }
            unsafe {
                gl::BindFramebuffer(gl::READ_FRAMEBUFFER, fbo);
                gl::ReadBuffer(gl::COLOR_ATTACHMENT0);
                gl::ReadPixels(0, 0, width, height, gl::RGBA, gl::UNSIGNED_BYTE,
                    pixels.as_mut_ptr().cast());
                let error = gl::GetError();
                if error != gl::NO_ERROR {
                    return Err(format!("OpenGL MP4 readback error 0x{error:x}"));
                }
            }
            // GL rows run bottom to top; video rows run top to bottom.
            for y in 0..height as usize / 2 {
                let other = height as usize - 1 - y;
                let (top, bottom) = pixels.split_at_mut(other * stride);
                top[y * stride..(y + 1) * stride].swap_with_slice(&mut bottom[..stride]);
            }
            write_frame(index, &pixels)?;
        }
        Ok(())
    })();
    preview.destroy();
    result
}

#[cfg(test)]
mod mp4_raster_regression {
    use super::*;
    #[test]
    fn polytope_native_raster_excludes_isf_and_bvh() {
        let asset: serde_json::Value = serde_json::from_str(include_str!(
            "../assets/maker/modules/geometry/polytope_120_cell_3d.smmod")).unwrap();
        let source = polytope_raster_helpers(asset["helpers"].as_str().unwrap()).unwrap();
        assert!(source.contains("vec4 maker_cell_vertex(uint index)"));
        assert!(source.contains("maker_cell_edges["));
        assert!(source.contains("vec4 maker_cell_rotate("));
        assert!(!source.contains("vec4 maker_cell_vertex(int index)"));
        assert!(!source.contains("#else") && !source.contains("#endif") && !source.contains("maker_cell_min["));
        assert!(source.len() < 64*1024);
    }
}


#[cfg(test)]
mod resolution_first_tests {
    use super::*;
    fn adaptive(native:bool,allow_recovery:bool)->Adaptive {
        Adaptive::for_view(serde_json::Value::Null,(800,450),(800,450),
            100,if native{u64::MAX}else{INITIAL_WORK},false,allow_recovery)
    }
    #[test]
    fn all_live_paths_start_at_hardware_resolution_without_estimate_downscale(){
        for (limit,dense) in [(u64::MAX,false),(INITIAL_WORK,false),(INITIAL_WORK,true)]{
            for authorized in [false,true]{
                let target=(1280,720);
                let hardware=(1024,576);
                let a=Adaptive::for_view(serde_json::Value::Null,target,hardware,17_000,limit,dense,authorized);
                assert_eq!(a.size,hardware);
                assert!(!a.reduced);
                assert_eq!(a.low,0);
                // Even an expensive resource graph is assessed at full size,
                // with the actual admission ceiling retained for bounded paths.
                assert_eq!(a.limit,limit);
            }
        }
    }
    #[test]
    fn ordinary_review_keeps_full_resolution_and_hard_guard_in_every_scope(){
        for (native,dense) in [(true,false),(false,false),(false,true)]{
            let mut a=adaptive(native,false);a.dense_hilbert=dense;
            for _ in 0..240{
                for ms in [5.0,8.1,12.0,16.0,18.0,30.0,33.333]{
                    a.observe(ms).unwrap();assert_eq!(a.size,a.hardware);
                    assert!(!a.reduced);assert_eq!(a.low,0);
                }
            }
            assert!(a.observe(33.334).is_err());assert_eq!(a.size,a.hardware);
        }
        assert_eq!(paced_live_interval(12.0),Duration::from_millis(48));
        assert_eq!(paced_live_interval(30.0),Duration::from_millis(120));
    }
    #[test]
    fn explicitly_authorized_native_recovery_only_after_measured_need(){
        let mut a=adaptive(true,true);
        for _ in 0..120{
            for ms in [5.0,8.1,12.0,16.0]{
                a.observe(ms).unwrap();assert_eq!(a.size,a.target);
                assert!(!a.reduced);assert_eq!(a.low,0);
            }
        }
        a.observe(18.0).unwrap();
        assert!(a.reduced&&a.size.0<800&&a.size.0>600);
        let smaller=a.size;
        for _ in 0..NATIVE_PREVIEW_RECOVER_FRAMES-1{a.observe(10.0).unwrap();}
        assert_eq!(a.size,smaller);
        a.observe(10.0).unwrap();assert!(a.size.0>smaller.0);
        for _ in 0..NATIVE_PREVIEW_RECOVER_FRAMES*5{a.observe(7.0).unwrap();}
        assert_eq!(a.size,a.target);assert!(!a.reduced);
        assert!(a.observe(33.334).is_err());assert_eq!(a.size,a.target);
    }
    #[test]
    fn authorized_bounded_paths_retain_their_limits(){
        let mut legacy=adaptive(false,true);
        legacy.observe(9.0).unwrap();assert_eq!(legacy.size,(600,337));
        let mut hilbert=adaptive(false,true);hilbert.dense_hilbert=true;
        hilbert.observe(9.0).unwrap();assert_eq!(hilbert.size,(600,337));
        assert!(hilbert.observe(40.0).is_err());
    }
    #[test]
    fn native_recovery_respects_hardware_and_debounce(){
        let mut a=adaptive(true,true);a.hardware=(720,405);a.size=(640,360);a.reduced=true;
        for _ in 0..NATIVE_PREVIEW_RECOVER_FRAMES-1{a.observe(10.0).unwrap();}
        a.observe(12.0).unwrap();a.observe(10.0).unwrap();assert_eq!(a.size,(640,360));
        for _ in 0..NATIVE_PREVIEW_RECOVER_FRAMES*3{a.observe(10.0).unwrap();}
        assert_eq!(a.size,a.hardware);assert!(!a.reduced);
    }
    #[test]
    fn new_identity_resize_or_changed_authorization_restarts_at_full_size(){
        let mut a=adaptive(true,true);
        a.observe(24.0).unwrap();
        assert!(a.size.0<a.hardware.0);
        let key=serde_json::Value::Null;
        assert!(a.matches_view(&key,a.target,true));
        assert!(!a.matches_view(&key,a.target,false));
        assert!(!a.matches_view(&key,(900,500),true));
        assert!(!a.matches_view(&serde_json::json!("new candidate"),a.target,true));
        let reset=Adaptive::for_view(key,(900,500),(900,500),100,u64::MAX,false,false);
        assert_eq!(reset.size,(900,500));assert!(!reset.reduced);assert!(!reset.allow_recovery);
    }
}

#[cfg(test)]
mod live_performance_tests {
    use super::*;
    #[test]
    fn only_fresh_completed_frames_have_valid_timings() {
        let now=Instant::now();
        let frame=LiveGpuFrame{ms:7.25,size:(960,540),completed_at:now};
        assert!(frame.is_current(now));
        assert!(frame.is_current(now+Duration::from_millis(1000)));
        assert!(!frame.is_current(now+Duration::from_millis(1001)));
        for ms in [f64::NAN,f64::INFINITY,-1.0]{
            assert!(!LiveGpuFrame{ms,..frame}.is_current(now));
        }
        assert!(!LiveGpuFrame{size:(0,540),..frame}.is_current(now));
    }
    #[test]
    fn timing_does_not_follow_a_different_shader_but_ignores_layout_edits() {
        let _=crate::maker_library::initialize();
        let mut graph=Graph::demo();
        let key=render_identity(&graph,None);
        let timing=LivePreviewTiming{
            sample:LiveGpuFrame{ms:6.25,size:(960,540),completed_at:Instant::now()},
            render_key:&key,
        };
        assert_eq!(timing.for_graph(&graph,None).unwrap().size,(960,540));
        graph.nodes[0].pos=[123.0,456.0];
        assert!(timing.for_graph(&graph,None).is_some());
        assert!(timing.for_graph(&Graph::blank(),None).is_none());
        graph.connections.clear();
        assert!(timing.for_graph(&graph,None).is_none());
    }
    #[test]
    #[ignore="requires an OpenGL 3.3 context"]
    fn completed_gl_frame_supplies_live_gpu_timing() {
        let _=crate::maker_library::initialize();
        let sdl=sdl2::init().unwrap();
        let video=sdl.video().unwrap();
        {let attr=video.gl_attr();attr.set_context_profile(sdl2::video::GLProfile::Core);attr.set_context_version(3,3);}
        let window=video.window("Maker live GPU meter validation",96,64).hidden().opengl().build().unwrap();
        let _context=window.gl_create_context().unwrap();
        gl::load_with(|name|video.gl_get_proc_address(name) as *const _);
        let mut preview=Preview::new().unwrap();
        let graph=Graph::demo();
        let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(96.0,64.0));
        assert!(preview.live_timing().is_none());
        // Software GL may defer its shader JIT to the first draw, which can
        // exceed the real live safety budget. Warm the same program through
        // the existing offscreen path, never relax the production safeguards.
        preview.update(&graph,96,64,0.0,"live",None);
        assert!(preview.admitted,"{:?}",preview.error);
        let program=preview.program;
        let source=preview.source.clone();
        let mut feedback=None;
        preview.candidate_frame_with_program(&graph,0.0,false,96,64,&source,
            program,&mut feedback,0,Instant::now(),false).unwrap();
        assert!(preview.live_timing().is_none());
        preview.render(96,64,1.0,rect,0.0,&graph);
        let start=Instant::now();
        while preview.live_timing().is_none()&&!preview.is_suspended()&&start.elapsed()<Duration::from_millis(500){
            preview.poll_completion();
            std::thread::sleep(Duration::from_millis(1));
        }
        let timing=preview.live_timing().unwrap_or_else(||panic!("No completed frame: {:?}",preview.error));
        let sample=timing.for_graph(&graph,None).unwrap();
        assert!(sample.ms.is_finite()&&sample.ms>=0.0);
        assert_eq!(sample.size,(96,64));
        assert!(timing.for_graph(&Graph::blank(),None).is_none());
        eprintln!("Measured GPU duration: {:.3} ms at {}x{}",sample.ms,sample.size.0,sample.size.1);
        preview.destroy();
    }
}
