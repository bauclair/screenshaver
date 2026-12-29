//! On-demand optimization: bounded A/A and A/B comparisons.
//! Batch 5 stores only reproducible plans, and revalidates before use.
//! Ordinary graph compilation and discovery remain baseline-only.
use crate::{maker_graph::Graph, maker_preview::Preview};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::time::Instant;

const SAMPLE_OFFSETS: [f32; 5] = [0.0, 2.0, 5.0, 8.0, 10.0];

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BenchmarkSettings {
    pub width: i32,
    pub height: i32,
    pub time: f32,
}
impl BenchmarkSettings {
    pub(crate) fn validate(self) -> Result<(), String> {
        if !(1..=640).contains(&self.width) || !(1..=360).contains(&self.height) {
            return Err("Benchmark requires an explicit size within the existing 640x360 worker limit".into());
        }
        if !self.time.is_finite() || !(0.0..=100_000.0).contains(&self.time) {
            return Err("Benchmark time must be finite and within 0..100000 seconds".into());
        }
        Ok(())
    }
    pub(crate) fn sample_times(self) -> [f32; 5] {
        // Preserve even the exact initial float representation.
        SAMPLE_OFFSETS.map(|offset| if offset==0.0{self.time}else{self.time+offset})
    }
}

#[derive(Debug)]
pub(crate) struct FrameSample {
    pub time: f32,
    pub gpu_ns: u64,
    pub wall_ns: u64,
    pub pixels: Vec<u8>,
}

#[derive(Debug)]
pub(crate) struct VariantRun {
    pub compile_ns: u64,
    pub warmup: FrameSample,
    pub samples: Vec<FrameSample>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct PixelComparison {
    changed_pixels: u64,
    total_pixels: u64,
    max_channel_delta: u8,
    rgb_absolute_delta: u64,
    pixels_over_two: u64,
    pixels_over_sixteen: u64,
    alpha_changed_pixels: u64,
}
impl PixelComparison {
    fn consistent(&self,total:u64)->bool {
        self.total_pixels==total && self.changed_pixels<=total
            && self.alpha_changed_pixels<=self.changed_pixels
            && self.pixels_over_sixteen<=self.pixels_over_two
            && self.pixels_over_two<=self.changed_pixels
            && (self.changed_pixels==0)==(self.max_channel_delta==0)
            && self.rgb_absolute_delta<=self.changed_pixels*3*255
            && self.rgb_absolute_delta>=self.changed_pixels-self.alpha_changed_pixels
            && self.rgb_absolute_delta>=3*self.pixels_over_two+14*self.pixels_over_sixteen
            && (self.alpha_changed_pixels!=0 || (u64::from(self.max_channel_delta)<=self.rgb_absolute_delta
                && (self.max_channel_delta>2)==(self.pixels_over_two>0)
                && (self.max_channel_delta>16)==(self.pixels_over_sixteen>0)))
    }
    fn exact(&self)->bool{self.changed_pixels==0 && self.max_channel_delta==0}
    // Conservative per-frame review limits, in quantized RGB8 units. These
    // admit tiny rounding/boundary changes but never alpha changes, widespread
    // differences or significant geometric loss. This is a review gate, not
    // a claim of equivalence at other resolutions/times.
    fn bounded(&self)->bool{
        self.alpha_changed_pixels==0
            && self.rgb_absolute_delta*4<=self.total_pixels*3 // Mean RGB absolute delta <= 0.25 / 255.
            && self.pixels_over_two*200<=self.total_pixels // <= 0.5% exceed 2 / 255.
            && self.pixels_over_sixteen*1000<=self.total_pixels // <= 0.1% exceed 16 / 255.
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub(crate) enum VisualReview {
    #[default]
    Exact,
    Bounded,
}
fn permits_bounded_review(strategy:&str)->bool{
    // Audited numeric and curve paths can show bounded changes for review.
    // Resource fusion, sharing and pre-existing optional caches remain exact.
    matches!(strategy,"numeric_parameter_snapshot_v2"|"neutral_value_snapshot_v1"|
        "control_parameter_snapshot_v1"|"callable_control_snapshot_v1"|"procedural_curve_cache_v1"|"curve_sampling_v1")
}
fn classify_comparison<'a>(strategy:&str, comparisons:impl Iterator<Item=&'a PixelComparison>, total:u64)->Option<VisualReview>{
    let mut mode=VisualReview::Exact;
    for p in comparisons{
        if !p.consistent(total){return None}
        if !p.exact(){
            if !permits_bounded_review(strategy){return None}
            // Intentional sample reduction has a distinct, bounded review
            // limit; exact-cache and numeric paths keep their tighter gate.
            let allowed=if strategy=="curve_sampling_v1"{
                p.alpha_changed_pixels==0
                    && p.rgb_absolute_delta<=p.total_pixels*6
                    && p.pixels_over_two*10<=p.total_pixels*3
                    && p.pixels_over_sixteen*20<=p.total_pixels
            }else{p.bounded()};
            if !allowed{return None}
            mode=VisualReview::Bounded;
        }
    }
    Some(mode)
}
fn compare_pixels(a: &[u8], b: &[u8]) -> Result<PixelComparison, String> {
    if a.len() != b.len() || a.is_empty() || a.len() % 4 != 0 {
        return Err("Benchmark pixel buffers have inconsistent RGBA dimensions".into());
    }
    let mut result=PixelComparison{changed_pixels:0,total_pixels:(a.len()/4) as u64,max_channel_delta:0,
        rgb_absolute_delta:0,pixels_over_two:0,pixels_over_sixteen:0,alpha_changed_pixels:0};
    for (x,y) in a.chunks_exact(4).zip(b.chunks_exact(4)){
        if x!=y{result.changed_pixels+=1;}
        let mut rgb_max=0;
        for i in 0..3{
            let delta=x[i].abs_diff(y[i]);
            rgb_max=rgb_max.max(delta);
            result.rgb_absolute_delta+=u64::from(delta);
        }
        let alpha=x[3].abs_diff(y[3]);
        result.max_channel_delta=result.max_channel_delta.max(rgb_max).max(alpha);
        if rgb_max>2{result.pixels_over_two+=1}
        if rgb_max>16{result.pixels_over_sixteen+=1}
        if alpha!=0{result.alpha_changed_pixels+=1}
    }
    Ok(result)
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct TimingSummary {
    median_ns: u64,
    max_ns: u64,
    min_ns: u64,
    /// Median absolute deviation; a useful dispersion statistic, not a
    /// confidence guarantee or an automatic optimization acceptance threshold.
    mad_ns: u64,
}
fn median(values: &mut [u64]) -> u64 {
    values.sort_unstable();
    let mid = values.len()/2;
    if values.len()%2 == 0 {
        let lo = values[mid-1];
        lo + (values[mid]-lo)/2
    } else { values[mid] }
}
fn summarize(values: impl Iterator<Item=u64>) -> Result<TimingSummary,String> {
    let mut values: Vec<u64> = values.collect();
    if values.is_empty() || values.contains(&0) { return Err("Missing or zero benchmark timing".into()); }
    let median_ns = median(&mut values);
    let mut deltas = values.iter().map(|v| v.abs_diff(median_ns)).collect::<Vec<_>>();
    Ok(TimingSummary {
        median_ns, min_ns:values[0], max_ns:*values.last().unwrap(), mad_ns:median(&mut deltas)
    })
}
#[derive(Serialize)]
struct VariantSummary {
    compile_ns: u64,
    warmup_gpu_ns: u64,
    warmup_wall_ns: u64,
    gpu: TimingSummary,
    wall: TimingSummary,
    samples: Vec<SampleSummary>,
}
#[derive(Serialize)]
struct SampleSummary {
    time: f32,
    gpu_ns: u64,
    wall_ns: u64,
}
fn variant_summary(run: &VariantRun, settings: BenchmarkSettings) -> Result<VariantSummary,String> {
    let times = settings.sample_times();
    let pixels = settings.width as usize * settings.height as usize * 4;
    if run.samples.len()!=times.len()
        || run.warmup.time.to_bits()!=times[0].to_bits()
        || run.warmup.pixels.len()!=pixels
        || run.warmup.gpu_ns==0 || run.warmup.wall_ns==0
        || run.samples.iter().zip(times).any(|(s,t)| s.time.to_bits()!=t.to_bits() || s.pixels.len()!=pixels) {
        return Err("Incomplete or mismatched benchmark samples".into());
    }
    Ok(VariantSummary {
        compile_ns:run.compile_ns,
        warmup_gpu_ns:run.warmup.gpu_ns, warmup_wall_ns:run.warmup.wall_ns,
        gpu:summarize(run.samples.iter().map(|s|s.gpu_ns))?,
        wall:summarize(run.samples.iter().map(|s|s.wall_ns))?,
        samples:run.samples.iter().map(|s|SampleSummary{time:s.time,gpu_ns:s.gpu_ns,wall_ns:s.wall_ns}).collect(),
    })
}
fn compare_runs(a:&VariantRun,b:&VariantRun,settings:BenchmarkSettings) -> Result<Vec<PixelComparison>,String> {
    // Require the full fixed sample schedule and dimensions for each side.
    variant_summary(a,settings)?;
    variant_summary(b,settings)?;
    std::iter::once((&a.warmup,&b.warmup)).chain(a.samples.iter().zip(&b.samples))
        .map(|(a,b)|compare_pixels(&a.pixels,&b.pixels)).collect()
}
fn fingerprint(bytes:&[u8])->String {
    format!("{:x}",Sha256::digest(bytes))
}
pub(crate) fn elapsed_ns(start:Instant)->u64 {
    u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

/// Identity control: the same generated source is compiled independently for
/// A and B. No speed difference is called an optimization, regardless of noise.
/// All errors are returned to the caller as non-destructive diagnostic results.
pub(crate) fn benchmark_identity(preview:&mut Preview, graph:&Graph, settings:BenchmarkSettings) -> Result<serde_json::Value,String> {
    settings.validate()?;
    // Respect the same hard discovery admission and chosen-size worker
    // rendering limits. A budget denial is a deferral, never an attempt to draw.
    if let Err(reason)=crate::maker_ui::candidate_admission(graph)
        .and_then(|_|crate::maker_ui::rendering_admission(graph,settings.width,settings.height)) {
        return Ok(serde_json::json!({"status":"deferred","reason":reason,"graph_revision":graph.revision}));
    }
    let reachable=graph.output_reachable_ids();
    if crate::maker_compiler::resources::temporal_active(graph)
        || graph.nodes.iter().any(|n| reachable.contains(&n.id) && crate::maker_compiler::is_live_flock(&n.module_id)) {
        return Ok(serde_json::json!({"status":"deferred","reason":"History-dependent benchmark requires a dedicated reset/replay plan","graph_revision":graph.revision}));
    }
    let before=serde_json::to_vec(&crate::maker::graph_to_wire(graph)).map_err(|e|e.to_string())?;
    let generation=Instant::now();
    let source=crate::maker_compiler::fragment_source(graph)?;
    let generation_ns=elapsed_ns(generation);
    if let Err(reason)=crate::maker::candidate_complexity_gate(&source) {
        return Ok(serde_json::json!({"status":"deferred","reason":reason,"graph_revision":graph.revision}));
    }
    // Current-frame resources and the audited optional current-frame caches
    // are eligible. Legacy feedback bundles have history-dependent samples.
    // Validate the existing manifest contract before GL in either case.
    use crate::compile_shader::multipass;
    if multipass::has_marker(&source) {
        multipass::validate_manifest_header(&source)?;
        let optional_cache=source.lines().any(|line| matches!(line.trim(),
            multipass::PARTICLE_CACHE_MARKER | multipass::GEOMETRY_CACHE_MARKER));
        if !crate::maker_compiler::resources::active(graph) && !optional_cache {
            return Ok(serde_json::json!({"status":"deferred","reason":"Legacy multipass history requires a dedicated reset/replay plan","graph_revision":graph.revision}));
        }
    }
    // Preserve exactly the source that is about to reach GL for reproducibility.
    crate::maker::preserve_candidate_source(graph,&source)?;
    let (units_per_pixel, contributors)=crate::maker_ui::safety_work(graph)?;
    let a=preview.benchmark_variant(graph,&source,settings)?;
    let b=preview.benchmark_variant(graph,&source,settings)?;
    let after=serde_json::to_vec(&crate::maker::graph_to_wire(graph)).map_err(|e|e.to_string())?;
    if before!=after{return Err("Benchmark unexpectedly changed the original graph".into())}
    let comparisons=compare_runs(&a,&b,settings)?;
    let identical=comparisons.iter().all(|c|c.max_channel_delta==0);
    Ok(serde_json::json!({
        "status": if identical {"identity_control_passed"} else {"identity_control_mismatch"},
        "baseline_only":true,
        "optimized":false,
        "graph_revision":graph.revision,
        "graph_sha256":fingerprint(&before),
        "source_sha256":fingerprint(source.as_bytes()),
        "source_bytes":source.len(),
        "generation_ns":generation_ns,
        "width":settings.width,"height":settings.height,"times":settings.sample_times(),
        "path":"offscreen_candidate (not live preview)",
        "estimated_work":{
            "units_per_pixel":units_per_pixel,
            "source_cost":crate::maker_ui::graph_source_cost(graph),
            "compile_cost":crate::maker_ui::graph_compile_cost(graph),
            "contributors":contributors.iter().map(|(id,count,work)|serde_json::json!({
                "node":id,"invocations":count,"work":work
            })).collect::<Vec<_>>()
        },
        "a":variant_summary(&a,settings)?,
        "b":variant_summary(&b,settings)?,
        "comparisons":comparisons,
        "identical_sampled_rgba":identical
    }))
}

// This conservative limit bounds speculative compiler work, not discovery.
// Existing safety/admission limits still apply to the original graph and both
// generated programs. No rating alone excludes an ordinary candidate.
const MAX_SNAPSHOT_PARAMETERS: usize=128;
const MAX_FUSION_EDGES:usize=8;
const MIN_GPU_GAIN_NS: u64=100_000;

fn snapshot_scope(graph:&Graph)->Result<(),String>{snapshot_scope_impl(graph,false)}
fn snapshot_scope_impl(graph:&Graph,allow_callable:bool)->Result<(),String>{
    use crate::maker_module::Trust;
    let reachable=graph.output_reachable_ids();
    for node in graph.nodes.iter().filter(|n|reachable.contains(&n.id)){
        let module=node.resolved_definition().ok_or("Unresolved module on output path")?;
        if module.trust!=Trust::Official
            || crate::maker_compiler::is_live_flock(&node.module_id)
            || crate::maker_compiler::is_multipass_module(&node.module_id)
            || module.parameters.iter().any(|p|p.ty=="text"){
            return Err("Snapshot requires trusted numeric, non-history-dependent modules".into())
        }
    }
    for c in graph.connections.iter().filter(|c|reachable.contains(&c.to)){
        let from=graph.node(c.from).and_then(|n|n.output_port(c.from_port)).ok_or("Unresolved source port")?;
        let to=graph.node(c.to).and_then(|n|n.input_port(c.to_port)).ok_or("Unresolved target port")?;
        let ordinary=matches!(from.ty.as_str(),"float"|"vec2"|"vec3");
        let callable=allow_callable && matches!(from.ty.as_str(),"field2d"|"field3d");
        if !(ordinary||callable||inline_resource_connection(graph,*c)) || from.ty!=to.ty{
            return Err("Snapshot requires ordinary values, admitted callable fields or inline structured records".into())
        }
    }
    if crate::maker_compiler::resources::active(graph) || crate::maker_compiler::resources::temporal_active(graph){
        return Err("Native resources and temporal history cannot use this snapshot strategy".into())
    }
    Ok(())
}

// Material, curve and particle records are inline GLSL values, not
// captured textures. Validate the exact registered contract at both ends;
// do not treat arbitrary future resource types as ordinary values.
fn inline_resource_connection(graph:&Graph,c:crate::maker_graph::Connection)->bool{
    use crate::maker_compiler::resources as r;
    let Some(a)=graph.node(c.from).and_then(|n|n.resolved_definition()).and_then(|m|r::port_at(m,r::Direction::Output,c.from_port)) else{return false};
    let Some(b)=graph.node(c.to).and_then(|n|n.resolved_definition()).and_then(|m|r::port_at(m,r::Direction::Input,c.to_port)) else{return false};
    a.declaration.contract==b.declaration.contract &&
        matches!(a.declaration.contract,r::ResourceContract::Material3D|r::ResourceContract::CurveStream2D|
            r::ResourceContract::CurveStream3D|r::ResourceContract::ParticleStream2D|r::ResourceContract::ParticleStream3D)
}

/// The graph identity changes when any of these parameters changes. Snapshot
/// the exact f32 uploaded by the live/offscreen renderer; refuse malformed,
/// nonfinite and subnormal values. Never snapshot time, resolution, samplers
/// or arbitrary source. Constants may allow the driver's normal optimizer
/// to fold connected parameter-only calculations and specialize loops.
fn numeric_literal(v:&serde_json::Value)->Option<String>{
    let n=v.as_f64()? as f32;
    if !n.is_finite() || n.is_subnormal(){return None}
    let literal=format!("{n:.9e}");
    (literal.parse::<f32>().ok()?.to_bits()==n.to_bits()).then_some(literal)
}

fn full_snapshot_declaration(n:&crate::maker_graph::Node,p:&crate::maker_module::Parameter)->Option<(String,String)>{
    let v=n.parameters.get(&p.id)?;
    let (ty,literal)=match p.ty.as_str(){
        "choice"=>return crate::maker_compiler::snapshot_parameter_declaration(n,p).ok()
            .map(|new|(format!("uniform float u_n{}_{};\n",n.id,p.id),new)),
        "float"=>("float",numeric_literal(v)?),
        "color3"=>{
            let a=v.as_array().filter(|a|a.len()==3)?;
            ("vec3",format!("vec3({},{},{})",numeric_literal(&a[0])?,numeric_literal(&a[1])?,numeric_literal(&a[2])?))
        },
        _=>return None
    };
    Some((format!("uniform {ty} u_n{}_{};\n",n.id,p.id),
          format!("const {ty} u_n{}_{} = {literal};\n",n.id,p.id)))
}

/// Only replace the compiler's exact, single generated uniform declaration
/// per eligible control. Unrecognized or malformed parameters stay uniforms.
/// Count declarations, not text matches in helper bodies; an omitted or
/// duplicated declaration fails closed. Keep the speculative cap.
fn full_snapshot_source(graph:&Graph,source:&str)->Result<Option<(String,usize)>,String>{
    numeric_snapshot_source(graph,source,false)
}
fn numeric_snapshot_source(graph:&Graph,source:&str,neutral_only:bool)->Result<Option<(String,usize)>,String>{
    let projected=crate::maker_compiler::output_aware_graph(graph);
    let reachable=projected.output_reachable_ids();
    let mut declarations=std::collections::BTreeMap::new();
    for n in projected.nodes.iter().filter(|n|reachable.contains(&n.id)){
        for p in &n.definition().parameters{
            if neutral_only && !(p.ty=="float" && n.parameters.get(&p.id).and_then(|v|v.as_f64())
                .is_some_and(|v|v==0.0||v==1.0||v== -1.0)){continue}
            if let Some((old,new))=full_snapshot_declaration(n,p){
                if declarations.insert(old,new).is_some(){return Err("Duplicate full snapshot declaration".into())}
            }
        }
    }
    if declarations.is_empty()||declarations.len()>MAX_SNAPSHOT_PARAMETERS{return Ok(None)}
    let count=declarations.len();
    let mut b=String::with_capacity(source.len()+count*32);
    let mut seen=std::collections::BTreeSet::new();
    for line in source.split_inclusive('\n'){
        if let Some(new)=declarations.get(line){
            if !seen.insert(line){return Err("Duplicate source uniform declaration".into())}
            b.push_str(new)
        }else{b.push_str(line)}
    }
    if seen.len()!=count{return Err("Expected full snapshot uniform declaration was not generated".into())}
    // The only changed lines are the exact declarations, preserving all
    // callable and helper code. Tiny constant-folding differences can be
    // offered for explicit A/B review after bounded, repeatable validation.
    Ok(Some((b,count)))
}

/// Confirm that B differs from A ONLY at the compiler's exact numeric
/// declarations in the same output-aware rendering projection. This is a
/// verification, not a source rewrite. Any alternate dispatch, changed helper,
/// additional pass or future unanticipated generator behavior fails closed.
fn verify_snapshot_source(graph:&Graph,a:&str,b:&str)->Result<usize,String>{
    let projected=crate::maker_compiler::output_aware_graph(graph);
    let reachable=projected.output_reachable_ids();
    let mut declarations=std::collections::HashMap::new();
    for n in projected.nodes.iter().filter(|n|reachable.contains(&n.id)){
        for p in &n.definition().parameters{
            if !crate::maker_compiler::snapshot_parameter_eligible(n,p){continue}
            let old=format!("uniform float u_n{}_{};\n",n.id,p.id);
            let new=crate::maker_compiler::snapshot_parameter_declaration(n,p)?;
            if declarations.insert(old,new).is_some(){
                return Err("Duplicate snapshot declaration".into())
            }
        }
    }
    if declarations.len()>MAX_SNAPSHOT_PARAMETERS{
        return Err("Parameter snapshot exceeds Batch 2 speculative compiler limit".into())
    }
    let mut count=0;
    let mut a_lines=a.split_inclusive('\n');
    let mut b_lines=b.split_inclusive('\n');
    loop {
        match (a_lines.next(),b_lines.next()){
            (None,None)=>break,
            (Some(x),Some(y))=>{
                if let Some(expected)=declarations.remove(x){
                    if y!=expected.as_str(){return Err("Snapshot declaration did not match compiler contract".into())}
                    count+=1;
                }else if x!=y{
                    return Err("Alternative differs outside snapshot parameter declarations".into())
                }
            },
            _=>return Err("Alternative changed shader line structure".into())
        }
    }
    if !declarations.is_empty(){return Err("Expected snapshot declaration was not generated".into())}
    Ok(count)
}

fn snapshot_parameter_count(graph:&Graph)->usize{
    let projected=crate::maker_compiler::output_aware_graph(graph);
    let reachable=projected.output_reachable_ids();
    projected.nodes.iter().filter(|n|reachable.contains(&n.id))
        .map(|n|n.definition().parameters.iter().filter(|p|crate::maker_compiler::snapshot_parameter_eligible(n,p)).count()).sum()
}

/// Provisional diagnostic gate: an actual observed GPU median reduction of
/// at least 10%, >=100 us and outside twice the paired MAD sum. The slowest
/// sampled B frame must not regress by more than the same noise margin.
/// This is not a statistical guarantee; repeat favorable results in the
/// opposite run order and calibrate these margins on real hardware.
fn measured_gpu_gain(a:&TimingSummary,b:&TimingSummary)->bool{
    let margin=MIN_GPU_GAIN_NS.max(a.mad_ns.saturating_add(b.mad_ns).saturating_mul(2));
    let gain=a.median_ns.saturating_sub(b.median_ns);
    b.median_ns<a.median_ns && gain>=margin
        && u128::from(gain)*10>=u128::from(a.median_ns)
        && b.max_ns<=a.max_ns.saturating_add(margin)
}

// Current-frame capture consolidation (not graph editing). The resource
// planner already de-duplicates reads of ONE producer. This strategy lets
// it recognize two independent instances of the SAME audited pure capture.
//
// Registry-audited scene-space captures with exactly identical module,
// parameters and input wires. No arbitrary GLSL hashing, coordinate changes
// or mixing of callable and texture contracts.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CaptureShare {
    removed:crate::maker_graph::NodeId,
    retained:crate::maker_graph::NodeId,
    port:usize,
}
const MAX_CAPTURE_SHARES: usize=3;

fn capture_scope(graph:&Graph)->Result<(),String>{
    use crate::maker_compiler::resources as r;
    use crate::maker_module::Trust;
    if !r::active(graph) || r::temporal_active(graph){
        return Err("Capture sharing requires a spatial current-frame resource graph".into())
    }
    let reachable=graph.output_reachable_ids();
    for n in graph.nodes.iter().filter(|n|reachable.contains(&n.id)){
        let m=n.resolved_definition().ok_or("Unresolved resource path")?;
        if m.trust!=Trust::Official || crate::maker_compiler::is_multipass_module(&m.id)
            || crate::maker_compiler::is_live_flock(&m.id) || m.parameters.iter().any(|p|p.ty=="text"){
            return Err("Capture sharing excludes history, external/custom modules and text".into())
        }
    }
    for c in graph.connections.iter().filter(|c|reachable.contains(&c.to)){
        let n=graph.node(c.from).ok_or("Missing resource source")?;
        let from=n.output_port(c.from_port).ok_or("Missing resource output")?;
        let to=graph.node(c.to).and_then(|n|n.input_port(c.to_port)).ok_or("Missing resource input")?;
        if from.ty!=to.ty{return Err("Incompatible resource edge".into())}
        if r::is_resource_edge(graph,c){
            let read=r::connection_read(graph,*c).map_err(|_|"Invalid buffer contract")?;
            if read.key.timing!=r::FrameRead::Current || read.key.producer.context!=0{
                return Err("Capture optimization requires current buffers in the same context".into())
            }
        }else if !matches!(from.ty.as_str(),"float"|"vec2"|"vec3"|"field2d"|"field3d") && !inline_resource_connection(graph,*c){
            return Err("Unsupported resource edge for capture optimization".into())
        }
    }
    Ok(())
}

/// Strict literal identity, not approximate equality. Signed zero must not
/// accidentally compare as positive zero. Malformed/missing values are not
/// eligible, even when two malformed nodes happen to be identical.
fn exact_capture_parameters(a:&crate::maker_graph::Node,b:&crate::maker_graph::Node)->bool{
    if a.parameters.len()!=b.parameters.len(){return false}
    let m=a.definition();
    let valid_number=|v:&serde_json::Value|v.as_f64().is_some_and(|v|(v as f32).is_finite());
    for p in &m.parameters{
        let Some(x)=a.parameters.get(&p.id) else{return false};
        let Some(y)=b.parameters.get(&p.id) else{return false};
        let supported=match p.ty.as_str(){
            "float"|"choice"=>valid_number(x)&&valid_number(y),
            "color3"=>[x,y].into_iter().all(|v|v.as_array().is_some_and(|a|a.len()==3&&a.iter().all(valid_number))),
            _=>false
        };
        if !supported || x.to_string()!=y.to_string(){return false}
    }
    // Current definitions must own all rendering parameters.
    a.parameters.len()==m.parameters.len()
}

fn capture_input_identity(graph:&Graph,id:crate::maker_graph::NodeId)->Vec<(usize,crate::maker_graph::NodeId,usize)>{
    let mut inputs:Vec<_>=graph.connections.iter().filter(|c|c.to==id)
        .map(|c|(c.to_port,c.from,c.from_port)).collect();
    inputs.sort_unstable();inputs
}

/// Exactly one scene capture is consumed, including any outgoing orphan
/// wires. Restrict to audited ordinary Capture bindings (never warped image,
/// packed hit/depth, fixed-size caches, or inline structured outputs).
fn pure_capture_slot(graph:&Graph,id:crate::maker_graph::NodeId)->Option<usize>{
    use crate::maker_compiler::resources as r;
    let n=graph.node(id)?;
    let m=n.resolved_definition()?;
    if m.trust!=crate::maker_module::Trust::Official || m.category=="Test" || !n.extra.is_empty(){
        return None
    }
    let mut outgoing=graph.connections.iter().filter(|c|c.from==id);
    let first=outgoing.next()?;
    let slot=first.from_port;
    if !outgoing.all(|c|c.from_port==slot){return None}
    let p=r::port_at(m,r::Direction::Output,slot)?;
    let r::ResourceContract::RenderBuffer2D(contract)=p.declaration.contract else{return None};
    if !matches!(p.declaration.binding,r::Binding::Capture{..}) || contract.size!=r::BufferSize::Scene
        || contract.domain!=r::BufferDomain::MakerUv{
        return None
    }
    // Confirm every reader really uses this capture key and current lifetime.
    for c in graph.connections.iter().filter(|c|c.from==id){
        let read=r::connection_read(graph,*c).ok()?;
        if read.key.producer.node!=id || read.key.producer.port!=p.declaration.id
            || read.key.producer.context!=0 || read.key.timing!=r::FrameRead::Current
            || read.expected!=contract{return None}
    }
    Some(slot)
}

fn share_equivalent_captures(graph:&Graph)->Result<(Graph,Vec<CaptureShare>),String>{
    graph.validate_renderable()?;
    capture_scope(graph)?;
    let mut projected=graph.clone();
    let mut shares=Vec::new();
    for _ in 0..MAX_CAPTURE_SHARES{
        let reachable=projected.output_reachable_ids();
        let mut candidates:Vec<_>=projected.nodes.iter().filter(|n|reachable.contains(&n.id))
            .filter_map(|n|pure_capture_slot(&projected,n.id).map(|port|(n.id,port))).collect();
        candidates.sort_unstable();
        let mut found=None;
        'pairs: for (i,&(retained,port)) in candidates.iter().enumerate(){
            let a=projected.node(retained).ok_or("Missing capture")?;
            for &(removed,other_port) in &candidates[i+1..]{
                let b=projected.node(removed).ok_or("Missing capture")?;
                if port==other_port && a.module_id==b.module_id && exact_capture_parameters(a,b)
                    && capture_input_identity(&projected,retained)==capture_input_identity(&projected,removed){
                    found=Some(CaptureShare{removed,retained,port});break 'pairs
                }
            }
        }
        let Some(share)=found else{break};
        // This is a private render projection: original graph/revision never
        // mutated, and ties use stable IDs rather than hash iteration order.
        projected.connections.retain(|c|c.to!=share.removed);
        for c in &mut projected.connections{
            if c.from==share.removed{c.from=share.retained;}
        }
        projected.nodes.retain(|n|n.id!=share.removed);
        projected.validate_renderable()?;
        shares.push(share);
    }
    Ok((projected,shares))
}

#[derive(Debug,Serialize)]
struct BenchmarkPlan {
    kind:&'static str,
    captures:usize,
    estimated_auxiliary_bytes:u64,
    fixed_capture_pixels:u64,
    captures_info:Vec<serde_json::Value>,
    image_channels:serde_json::Value,
}
/// Inspect the ACTUAL compiled plan, not merely the number of resource wires.
/// Validate using the existing manifest parser. All variants are bounded by
/// the same graph admission, including native allocation, fixed work and size.
fn benchmark_plan(graph:&Graph,source:&str,settings:BenchmarkSettings)->Result<BenchmarkPlan,String>{
    use crate::compile_shader::multipass as mp;
    if !mp::has_marker(source){
        if crate::maker_compiler::resources::active(graph){return Err("Resource graph did not generate its manifest".into())}
        return Ok(BenchmarkPlan{kind:"single_pass",captures:0,estimated_auxiliary_bytes:0,
            fixed_capture_pixels:0,captures_info:Vec::new(),image_channels:serde_json::Value::Null})
    }
    mp::validate_manifest_header(source)?;
    let header=source.lines().find_map(|l|l.trim_start().strip_prefix(mp::MARKER)).ok_or("Missing manifest")?;
    let manifest:serde_json::Value=serde_json::from_str(header).map_err(|e|e.to_string())?;
    if manifest["spatial"].as_bool()!=Some(true) || manifest["temporal"].as_bool()==Some(true){
        return Err("Only validated current-frame spatial manifests can be compared".into())
    }
    let buffers=manifest["buffers"].as_array().ok_or("Missing buffers")?;
    let mut estimated_auxiliary_bytes=0u64;
    let mut fixed_capture_pixels=0u64;
    let mut info=Vec::new();
    for (index,p) in buffers.iter().enumerate(){
        let fixed=p["size"].as_array();
        let (w,h)=if let Some(size)=fixed{
            (size.first().and_then(|v|v.as_u64()).ok_or("Invalid fixed width")?,
             size.get(1).and_then(|v|v.as_u64()).ok_or("Invalid fixed height")?)
        }else{(settings.width as u64,settings.height as u64)};
        let pixels=w.saturating_mul(h);
        // Existing native RGBA32F, double copies. This is a plan estimate,
        // not a driver-side memory measurement.
        estimated_auxiliary_bytes=estimated_auxiliary_bytes.saturating_add(pixels.saturating_mul(mp::BYTES_PER_PASS_PIXEL));
        if fixed.is_some(){fixed_capture_pixels=fixed_capture_pixels.saturating_add(pixels)}
        let content=p["source"].as_str().ok_or("Invalid pass source")?;
        info.push(serde_json::json!({"index":index,"width":w,"height":h,"fixed":fixed.is_some(),
            "source_sha256":fingerprint(content.as_bytes()),"channels":p["channels"]}));
    }
    let kind=if source.lines().any(|l|l.trim()==mp::PARTICLE_CACHE_MARKER){"particle_cache"}
        else if source.lines().any(|l|l.trim()==mp::GEOMETRY_CACHE_MARKER){"geometry_cache"}
        else if crate::maker_compiler::resources::active(graph){"current_frame_resources"}
        else{return Err("Unrecognized private spatial manifest".into())};
    if kind=="current_frame_resources"{
        let projected=crate::maker_compiler::output_aware_graph(graph);
        let (n,bytes)=crate::maker_compiler::resources::discovery_plan_info(projected.as_ref(),settings.width as u32,settings.height as u32)?;
        if n!=buffers.len() || bytes!=estimated_auxiliary_bytes{
            return Err("Compiled resource manifest does not match the current-size planner".into())
        }
    }
    Ok(BenchmarkPlan{kind,captures:buffers.len(),estimated_auxiliary_bytes,fixed_capture_pixels,
        captures_info:info,image_channels:manifest["image"].clone()})
}

fn estimated_work_report(graph:&Graph)->Result<serde_json::Value,String>{
    let (units,contributors)=crate::maker_ui::safety_work(graph)?;
    Ok(serde_json::json!({"units_per_pixel":units,
        "source_cost":crate::maker_ui::graph_source_cost(graph),
        "compile_cost":crate::maker_ui::graph_compile_cost(graph),
        "contributors":contributors.iter().map(|(id,calls,work)|serde_json::json!({
            "node":id,"invocations":calls,"work":work
        })).collect::<Vec<_>>() }))
}

// Pointwise readers in the compiler sample at maker_uv (scene pixel).
// Exclude spatial filters, grids, warped UV, normal renormalization, depth,
// volumes, mesh atlases, scene pairs, and previous-frame reads. The exact
// unchanged retained-pass check additionally prevents changing an upstream
// sampling context. Only the final image-stage read can be fused in this
// initial cohort. Finite-precision texture interpolation can differ; verify
// exact sampled RGBA and repeat-confirmed gain before presenting A/B.
fn pointwise_consumer(id:&str)->bool{
    matches!(id,"screenshaver.output.color"|"screenshaver.color.cosine_palette"|
        "screenshaver.compositing.scalar_field_compositor"|
        "screenshaver.artistic_rendition.tonal_crosshatching_stippling_2d"|
        "screenshaver.compositing.masked_color_blend"|
        "screenshaver.lighting.luminous_edge_extraction"|
        "screenshaver.coordinates.rgb_to_vector_transformation_2d"|
        "screenshaver.lighting.directional_light"|"screenshaver.lighting.fresnel_rim"|
        "screenshaver.lighting.thin_film_interference_rgb_response")
}

fn pointwise_projection(graph:&Graph,c:crate::maker_graph::Connection)->Option<Graph>{
    use crate::maker_compiler::resources as r;
    let producer=graph.node(c.from)?;
    let consumer=graph.node(c.to)?;
    if !pointwise_consumer(&consumer.module_id)||pure_capture_slot(graph,c.from)!=Some(c.from_port)
        || graph.connections.iter().filter(|e|e.from==c.from).count()!=1{return None}
    let output=r::port_at(producer.definition(),r::Direction::Output,c.from_port)?;
    let input=r::port_at(consumer.definition(),r::Direction::Input,c.to_port)?;
    let r::ResourceContract::RenderBuffer2D(contract)=output.declaration.contract else{return None};
    if !matches!(contract.payload,r::BufferPayload::LinearRgb|r::BufferPayload::Scalar|r::BufferPayload::Mask)
        || input.declaration.contract!=output.declaration.contract{return None}
    let r::Binding::Capture{value_output}=output.declaration.binding else{return None};
    let r::Binding::Sample{legacy_input,timing:r::FrameRead::Current}=input.declaration.binding else{return None};
    let a=producer.definition().outputs.iter().position(|p|p.id==value_output)?;
    let b=consumer.definition().inputs.iter().position(|p|p.id==legacy_input)?;
    let mut projected=graph.clone();
    projected.optimization_plan=None;
    projected.connections.retain(|e|*e!=c);
    projected.connect(c.from,a,c.to,b).ok()?;
    projected.validate_renderable().ok()?;
    if crate::maker_preview::uses_native_raster(&projected){return None}
    Some(projected)
}

fn pointwise_plan_reduced(a:&BenchmarkPlan,b:&BenchmarkPlan)->bool{
    // Only remove the last scene-sized capture, which must have been read
    // exclusively by the image. All retained pass sources and channels must
    // be byte-identical. For a zero-buffer projection B must be single-pass.
    if a.kind!="current_frame_resources" || a.captures==0
        || a.captures.checked_sub(1)!=Some(b.captures)
        || b.estimated_auxiliary_bytes>=a.estimated_auxiliary_bytes
        || b.fixed_capture_pixels!=a.fixed_capture_pixels
        || (b.captures==0 && b.kind!="single_pass")
        || (b.captures!=0 && b.kind!=a.kind){return false}
    let last=a.captures-1;
    a.captures_info.get(last).is_some_and(|p|p["fixed"]==false)
        && a.image_channels.as_array().is_some_and(|list|list.iter().any(|v|v["buffer"].as_u64()==Some(last as u64)))
        && a.captures_info.get(..last)==Some(b.captures_info.as_slice())
}

fn prepare_pointwise_fusion(graph:&Graph,plan_a:&BenchmarkPlan,settings:BenchmarkSettings)->Result<Option<(Graph,String)>,String>{
    let mut edges:Vec<_>=graph.connections.iter().copied().filter(|c|
        graph.node(c.to).is_some_and(|n|pointwise_consumer(&n.module_id))).collect();
    edges.sort_by_key(|c|(c.to,c.to_port,c.from,c.from_port));
    for c in edges.into_iter().filter(|c|crate::maker_compiler::resources::is_resource_edge(graph,c)).take(MAX_FUSION_EDGES){
        let Some(projected)=pointwise_projection(graph,c) else{continue};
        if crate::maker_ui::candidate_admission(&projected)
            .and_then(|_|crate::maker_ui::rendering_admission(&projected,settings.width,settings.height)).is_err(){continue}
        // A's spatial stages already have numeric literals. Use the native
        // production dialect for the fused projection also, even when all
        // captures disappear. Do not modify regular compilation or exporters.
        let Ok(source)=crate::maker_compiler::fragment_source_for_export(&projected,"",crate::maker_compiler::ExportFormat::Native) else{continue};
        let Ok(plan_b)=benchmark_plan(&projected,&source,settings) else{continue};
        if pointwise_plan_reduced(plan_a,&plan_b){return Ok(Some((projected,source)))}
    }
    Ok(None)
}

type AlternativeParts = (Graph,String,&'static str,usize,Vec<CaptureShare>);
fn reviewed_curve_source(graph:&Graph,source_a:&str,cache:bool)->Result<Option<String>,String>{
    if cache{return crate::maker_compiler::explicit_curve_alternative(graph,source_a,true)}
    // Preserve the actual preview dialect with its live time/resolution,
    // but give the driver the known, immutable reviewed geometry controls.
    let base=full_snapshot_source(graph,source_a)?.map(|(s,_)|s);
    crate::maker_compiler::explicit_curve_alternative(graph,base.as_deref().unwrap_or(source_a),false)
}

fn prepare_alternative(graph:&Graph,source_a:&str,plan_a:&BenchmarkPlan,settings:BenchmarkSettings)
    ->Result<AlternativeParts,(&'static str,String)> {
    let result=match plan_a.kind{
        "current_frame_resources"=>{
            let (projected,shares)=match share_equivalent_captures(graph){
                Ok(result)=>result,Err(reason)=>return Err(("deferred",reason))
            };
            if shares.is_empty(){
                return match prepare_pointwise_fusion(graph,plan_a,settings){
                    Ok(Some((projected,source)))=>Ok((projected,source,"pointwise_capture_fusion_v1",0,Vec::new())),
                    Ok(None)=>Err(("no_applicable_rule","No equivalent current-frame captures or safely fusible image-stage reads".into())),
                    Err(reason)=>Err(("validation_failed",reason))
                }
            }
            // Never use an optimizer projection to circumvent either the
            // original or projected graph/size admission. Both must pass.
            if let Err(reason)=crate::maker_ui::candidate_admission(&projected)
                .and_then(|_|crate::maker_ui::rendering_admission(&projected,settings.width,settings.height)){
                return Err(("deferred",reason))
            }
            let source=match crate::maker_compiler::fragment_source(&projected){
                Ok(source)=>source,Err(reason)=>return Err(("validation_failed",reason))
            };
            (projected,source,"equivalent_capture_sharing_v1",0,shares)
        },
        "particle_cache"|"geometry_cache"=>{
            // Only the existing NONRESOURCE optional caches qualify here.
            // rendering_admission on this path already charges the analytic
            // fallback as its safety floor plus the existing fixed work.
            // Do not disable the native curve cache with discounted estimates.
            let source=match crate::maker_compiler::optional_cache_analytic_alternative(graph,source_a){
                Ok(Some(source))=>source,
                Ok(None)=>return Err(("no_applicable_rule","Cannot reproduce the audited cache's analytic implementation".into())),
                Err(reason)=>return Err(("validation_failed",reason))
            };
            (graph.clone(),source,"optional_cache_analytic_v1",0,Vec::new())
        },
        "single_pass"=>{
            // Legacy deferred ordinary-value ports can also produce nested
            // callable functions. Inspect generated source, not just port labels.
            let callable=source_a.contains("maker_callable_")||source_a.contains("maker_field2d_");
            let scope=if callable{snapshot_scope_impl(graph,true)}else{snapshot_scope(graph)};
            if let Err(reason)=scope{return Err(("deferred",reason))}
            if !callable{
                for cache in [true,false]{
                    if let Some(source)=reviewed_curve_source(graph,source_a,cache)
                        .map_err(|e|("validation_failed",e))?{
                        return Ok((graph.clone(),source,if cache{"procedural_curve_cache_v1"}else{"curve_sampling_v1"},0,Vec::new()))
                    }
                }
            }
            match full_snapshot_source(graph,source_a){
                Ok(Some((source,n)))=>return Ok((graph.clone(),source,"numeric_parameter_snapshot_v2",n,Vec::new())),
                Ok(None)=>{}, // Retain original audited narrow specialization as a bounded fallback.
                Err(reason)=>return Err(("validation_failed",reason)),
            }
            prepare_narrow_snapshot(graph,source_a,callable)?
        },
        _=>return Err(("deferred","Unsupported plan kind".into()))
    };
    Ok(result)
}

fn prepare_narrow_snapshot(graph:&Graph,source_a:&str,callable:bool)->Result<AlternativeParts,(&'static str,String)>{
    let count=snapshot_parameter_count(graph);
    if count==0{return Err(("no_applicable_rule","No eligible numeric parameter specialization or audited integer loop counts".into()))}
    if count>MAX_SNAPSHOT_PARAMETERS{return Err(("deferred","Parameter snapshot exceeds speculative compiler limit".into()))}
    let source=crate::maker_compiler::fragment_source_parameter_snapshot(graph).map_err(|reason|("validation_failed",reason))?;
    let n=match verify_snapshot_source(graph,source_a,&source){
        Ok(n) if n==count=>n,
        Ok(_)=>return Err(("validation_failed","Unexpected snapshot parameter count".into())),
        Err(reason)=>return Err(("validation_failed",reason))
    };
    Ok((graph.clone(),source,if callable{"callable_control_snapshot_v1"}else{"control_parameter_snapshot_v1"},n,Vec::new()))
}

// A saved/reviewed plan must reconstruct the specific audited strategy that
// actually won, not whichever alternative is now the default. The internal
// fallback selector is never accepted as a persisted strategy identifier.
fn prepare_selected_alternative(graph:&Graph,source_a:&str,plan_a:&BenchmarkPlan,settings:BenchmarkSettings,requested:&str)
    ->Result<AlternativeParts,(&'static str,String)>{
    if matches!(requested,"procedural_curve_cache_v1"|"curve_sampling_v1"|"numeric_parameter_snapshot_v2"){
        if plan_a.kind!="single_pass"{return Err(("deferred","Selected strategy requires a single-pass shader".into()))}
        let callable=source_a.contains("maker_callable_")||source_a.contains("maker_field2d_");
        snapshot_scope_impl(graph,callable).map_err(|e|("deferred",e))?;
        if requested=="numeric_parameter_snapshot_v2"{
            let (source,n)=full_snapshot_source(graph,source_a).map_err(|e|("validation_failed",e))?
                .ok_or(("no_applicable_rule","No eligible numeric specialization".into()))?;
            return Ok((graph.clone(),source,"numeric_parameter_snapshot_v2",n,Vec::new()))
        }
        if callable{return Err(("deferred","Curve variants require a conventional color path".into()))}
        let cache=requested=="procedural_curve_cache_v1";
        let source=reviewed_curve_source(graph,source_a,cache)
            .map_err(|e|("validation_failed",e))?
            .ok_or(("no_applicable_rule","No eligible reviewed curve variant".into()))?;
        return Ok((graph.clone(),source,if cache{"procedural_curve_cache_v1"}else{"curve_sampling_v1"},0,Vec::new()))
    }
    let subset=matches!(requested,"conservative_numeric_fallback"|"control_parameter_snapshot_v1"|
        "callable_control_snapshot_v1"|"neutral_value_snapshot_v1");
    if !subset{
        let parts=prepare_alternative(graph,source_a,plan_a,settings)?;
        if parts.2!=requested{return Err(("validation_failed","Requested strategy no longer matches render plan".into()))}
        return Ok(parts)
    }
    if plan_a.kind!="single_pass"{return Err(("deferred","Numeric fallback requires an eligible single-pass shader".into()))}
    let callable=source_a.contains("maker_callable_")||source_a.contains("maker_field2d_");
    snapshot_scope_impl(graph,callable).map_err(|reason|("deferred",reason))?;
    let use_narrow=matches!(requested,"control_parameter_snapshot_v1"|"callable_control_snapshot_v1")
        || (requested=="conservative_numeric_fallback" && snapshot_parameter_count(graph)>0);
    let parts=if use_narrow{prepare_narrow_snapshot(graph,source_a,callable)?}
    else{
        let Some((source,n))=numeric_snapshot_source(graph,source_a,true).map_err(|reason|("validation_failed",reason))? else{
            return Err(("no_applicable_rule","No eligible neutral numeric controls".into()))
        };
        (graph.clone(),source,"neutral_value_snapshot_v1",n,Vec::new())
    };
    if requested=="conservative_numeric_fallback"{
        if full_snapshot_source(graph,source_a).ok().flatten().is_some_and(|(full,_)|full==parts.1){
            return Err(("no_applicable_rule","Conservative alternative is identical to the full snapshot".into()))
        }
    }else if parts.2!=requested{return Err(("validation_failed","Selected snapshot strategy changed".into()))}
    Ok(parts)
}

pub(crate) fn benchmark_optimized(preview:&mut Preview,graph:&Graph,settings:BenchmarkSettings)->Result<serde_json::Value,String>{
    benchmark_optimized_with_samples(preview,graph,settings,false)
}
pub(crate) const REVIEW_WIDTH:i32=192;
pub(crate) const REVIEW_HEIGHT:i32=108;
pub(crate) fn benchmark_optimized_with_samples(preview:&mut Preview,graph:&Graph,settings:BenchmarkSettings,include_samples:bool)->Result<serde_json::Value,String>{
    // One fallback at most, and only following a quickly completed broad
    // attempt. Retain the existing 15-second external worker watchdog and
    // all admission checks. Never retry an interrupted/unsafe GPU operation.
    let start=Instant::now();
    let mut first=benchmark_optimized_attempt(preview,graph,settings,include_samples,None)?;
    let fallback=match first["strategy"].as_str(){
        Some("numeric_parameter_snapshot_v2")=>"conservative_numeric_fallback",
        Some("procedural_curve_cache_v1")=>"curve_sampling_v1",
        Some("curve_sampling_v1")=>"numeric_parameter_snapshot_v2",
        _=>return Ok(first)
    };
    if !matches!(first["status"].as_str(),Some("visual_mismatch"|"no_meaningful_improvement"))
        || start.elapsed()>=std::time::Duration::from_secs(4){return Ok(first)}
    let first_attempt=serde_json::json!({"strategy":first["strategy"],"status":first["status"]});
    crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] first attempt {}: {}; checking conservative fallback",first["strategy"],first["status"]));
    match benchmark_optimized_attempt(preview,graph,settings,include_samples,Some(fallback)){
        Ok(mut second)=>{
            let attempted=serde_json::json!({"strategy":second["strategy"],"status":second["status"],"reason":second["reason"]});
            crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] fallback outcome {}: {}: {}",second["strategy"],second["status"],second["reason"]));
            let preferred=second["status"]=="improvement_available" ||
                (first["status"]=="visual_mismatch" && second["status"]=="no_meaningful_improvement");
            let attempts=serde_json::json!([first_attempt,attempted]);
            if preferred{second["attempts"]=attempts;Ok(second)}
            else{first["attempts"]=attempts;Ok(first)}
        },
        Err(reason)=>{
            crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] fallback failed: {reason}"));
            first["attempts"]=serde_json::json!([first_attempt,{"status":"validation_failed","reason":reason}]);
            Ok(first)
        }
    }
}

fn benchmark_optimized_attempt(preview:&mut Preview,graph:&Graph,settings:BenchmarkSettings,include_samples:bool,requested:Option<&str>)->Result<serde_json::Value,String>{
    settings.validate()?;
    if include_samples && (settings.width,settings.height)!=(REVIEW_WIDTH,REVIEW_HEIGHT){
        return Err("Invalid comparison frame dimensions".into())
    }
    let before=serde_json::to_vec(&crate::maker::graph_to_wire(graph)).map_err(|e|e.to_string())?;
    let unavailable=|status:&str,reason:String|serde_json::json!({
        "status":status,"reason":reason,"baseline_only":false,"accepted":false,
        "optimized":false,"graph_revision":graph.revision,"graph_sha256":fingerprint(&before)
    });
    // Never use optimization to bypass the existing admission gates.
    if let Err(reason)=crate::maker_ui::candidate_admission(graph)
        .and_then(|_|crate::maker_ui::rendering_admission(graph,settings.width,settings.height)){
        return Ok(unavailable("deferred",reason))
    }
    graph.validate_renderable()?;
    let reachable=graph.output_reachable_ids();
    if crate::maker_compiler::resources::temporal_active(graph) || graph.nodes.iter().any(|n|
        reachable.contains(&n.id) && (crate::maker_compiler::is_live_flock(&n.module_id)
            || crate::maker_compiler::is_multipass_module(&n.module_id))){
        return Ok(unavailable("deferred","History or private multipass layout needs dedicated reset/replay validation".into()))
    }
    let start=Instant::now();
    let source_a=crate::maker_compiler::fragment_source(graph)?;
    let generation_a_ns=elapsed_ns(start);
    if let Err(reason)=crate::maker::candidate_complexity_gate(&source_a){
        return Ok(unavailable("deferred",reason))
    }
    let plan_a=match benchmark_plan(graph,&source_a,settings){
        Ok(plan)=>plan, Err(reason)=>return Ok(unavailable("deferred",reason))
    };
    let work_a=estimated_work_report(graph)?;
    let no_alternative=|status:&str,reason:String| {
        let mut reply=unavailable(status,reason);
        reply["plan_a"]=serde_json::json!(&plan_a);
        reply["estimated_work_a"]=work_a.clone();
        reply["source_a_sha256"]=serde_json::json!(fingerprint(source_a.as_bytes()));
        reply
    };

    let start=Instant::now();
    // One bounded alternative per request. Resource sharing then image-stage
    // pointwise fusion; optional automatic cache comparison; otherwise
    // specialize exact numeric controls in ordinary, callable or inline source.
    let prepared=match requested{
        Some(rule)=>prepare_selected_alternative(graph,&source_a,&plan_a,settings,rule),
        None=>prepare_alternative(graph,&source_a,&plan_a,settings)
    };
    let (graph_b,source_b,strategy,specialized,shares)=match prepared{
        Ok(parts)=>parts,Err((status,reason))=>return Ok(no_alternative(status,reason))
    };
    let generation_b_ns=elapsed_ns(start);
    crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] alternative strategy={strategy} specialized={specialized} shares={} size={}x{}",shares.len(),settings.width,settings.height));
    if source_a==source_b{return Ok(no_alternative("no_applicable_rule","Ordinary source is unchanged".into()))}
    if let Err(reason)=crate::maker::candidate_complexity_gate(&source_b){
        return Ok(no_alternative("deferred",reason))
    }
    let plan_b=match benchmark_plan(&graph_b,&source_b,settings){
        Ok(plan)=>plan,Err(reason)=>return Ok(no_alternative("validation_failed",reason))
    };
    // Sharing is only an optimization when the existing compiler/planner
    // actually eliminated the expected number of captures at the same size.
    if strategy=="equivalent_capture_sharing_v1" &&
        (plan_b.kind!=plan_a.kind || plan_a.captures.checked_sub(shares.len())!=Some(plan_b.captures)
         || plan_b.estimated_auxiliary_bytes>=plan_a.estimated_auxiliary_bytes
         || plan_b.fixed_capture_pixels!=plan_a.fixed_capture_pixels){
        return Ok(no_alternative("validation_failed","Capture sharing did not produce the expected equivalent reduced plan".into()))
    }
    if strategy=="pointwise_capture_fusion_v1" && !pointwise_plan_reduced(&plan_a,&plan_b){
        return Ok(no_alternative("validation_failed","Pointwise fusion did not eliminate exactly one eligible image-stage capture".into()))
    }
    if strategy=="optional_cache_analytic_v1" && (plan_a.captures==0 || plan_b.kind!="single_pass"){
        return Ok(no_alternative("validation_failed","Analytic fallback did not remove the optional cache".into()))
    }
    if strategy=="procedural_curve_cache_v1"&&(plan_b.kind!="geometry_cache"||plan_b.captures!=1
        ||!matches!(plan_b.fixed_capture_pixels,516|772)){
        return Ok(no_alternative("validation_failed","Unexpected independent curve cache layout".into()))
    }
    if strategy=="curve_sampling_v1"&&plan_b.kind!="single_pass"{
        return Ok(no_alternative("validation_failed","Curve sampling changed the render plan".into()))
    }
    let work_b=estimated_work_report(&graph_b)?;
    let projection_before=serde_json::to_vec(&crate::maker::graph_to_wire(&graph_b)).map_err(|e|e.to_string())?;
    // Record sources and their actual render graphs separately. The projected
    // graph is diagnostic only, never a replacement for the authored project.
    crate::maker::preserve_candidate_source(graph,&source_a)?;
    crate::maker::preserve_candidate_source(&graph_b,&source_b)?;
    let a=preview.benchmark_variant(graph,&source_a,settings)?;
    let b=match preview.benchmark_variant(&graph_b,&source_b,settings){
        Ok(run)=>run,
        Err(reason)=>{
            let mut report=no_alternative("validation_failed",reason);
            report["strategy"]=serde_json::json!(strategy);
            return Ok(report)
        }
    };
    let comparisons=compare_runs(&a,&b,settings)?;
    let total=settings.width as u64*settings.height as u64;
    let mut visual=classify_comparison(strategy,comparisons.iter(),total);
    let summary_a=variant_summary(&a,settings)?;
    let summary_b=variant_summary(&b,settings)?;
    let favorable=visual.is_some() && measured_gpu_gain(&summary_a.gpu,&summary_b.gpu);
    let mut confirmation=serde_json::Value::Null;
    let mut confirmed=false;
    let mut stable=true;
    if favorable{
        // No additional repeat for an unfavorable result. A second, reversed
        // B/A pass reduces run-order bias; still under the existing watchdog.
        let b2=preview.benchmark_variant(&graph_b,&source_b,settings)?;
        let a2=preview.benchmark_variant(graph,&source_a,settings)?;
        let comparisons2=compare_runs(&a2,&b2,settings)?;
        let aa=compare_runs(&a,&a2,settings)?;
        let bb=compare_runs(&b,&b2,settings)?;
        // Never tolerate instability between two executions of the SAME
        // implementation. The independent A/B metrics must also match;
        // with exact same-side repeats this follows from the readback.
        stable=aa.iter().chain(&bb).all(PixelComparison::exact) && comparisons==comparisons2;
        visual=classify_comparison(strategy,comparisons.iter().chain(&comparisons2),total);
        let sa=variant_summary(&a2,settings)?;
        let sb=variant_summary(&b2,settings)?;
        confirmed=stable && visual.is_some() && measured_gpu_gain(&sa.gpu,&sb.gpu);
        confirmation=serde_json::json!({
            "run_order":"B,A","a":sa,"b":sb,"comparisons":comparisons2,
            "a_repeat_comparisons":aa,"b_repeat_comparisons":bb,"meaningful_gain":confirmed
        });
    }
    let after=serde_json::to_vec(&crate::maker::graph_to_wire(graph)).map_err(|e|e.to_string())?;
    let projection_after=serde_json::to_vec(&crate::maker::graph_to_wire(&graph_b)).map_err(|e|e.to_string())?;
    if before!=after || projection_before!=projection_after{
        return Err("Optimization unexpectedly changed the authored or projected graph".into())
    }
    let status=if visual.is_none() || !stable{"visual_mismatch"}
        else if confirmed{"improvement_available"}else{"no_meaningful_improvement"};
    let reason=match status{
        "visual_mismatch" if !stable=>"Same-side repeated render differed; retain original",
        "visual_mismatch"=>"Sampled differences exceeded conservative review limits; retain original",
        "improvement_available" if visual==Some(VisualReview::Bounded)=>
            "Both GPU timings qualified; small reproducible visual differences require explicit A/B review",
        "improvement_available"=>"Both independently timed run orders met the provisional GPU gain gate; not accepted or persisted",
        _=>"No repeat-confirmed gain above diagnostic threshold; retain original"
    };
    let mut report=serde_json::json!({
        "status":status,"reason":reason,"baseline_only":false,
        "accepted":false,"optimized":false,"alternative_generated":true,
        "strategy":strategy,"specialized_parameters":specialized,"capture_shares":shares,
        "graph_revision":graph.revision,"graph_sha256":fingerprint(&before),
        "projection_graph_sha256":fingerprint(&projection_before),
        "source_a_sha256":fingerprint(source_a.as_bytes()),"source_b_sha256":fingerprint(source_b.as_bytes()),
        "source_a_bytes":source_a.len(),"source_b_bytes":source_b.len(),
        "generation_a_ns":generation_a_ns,"generation_b_ns":generation_b_ns,
        "width":settings.width,"height":settings.height,"times":settings.sample_times(),
        "path":"offscreen_candidate (not live preview)","run_order":"A,B",
        "min_gpu_gain_ns":MIN_GPU_GAIN_NS,"min_gpu_gain_percent":10,
        "a":summary_a,"b":summary_b,"comparisons":comparisons,
        "identical_sampled_rgba":visual==Some(VisualReview::Exact) && stable,
        "visual_review":if stable{visual}else{None},
        "confirmation":confirmation
    });
    report["plan_a"]=serde_json::json!(plan_a);
    report["plan_b"]=serde_json::json!(plan_b);
    report["estimated_work_a"]=work_a;
    report["estimated_work_b"]=work_b;
    report["work_estimate_note"]=serde_json::json!("Graph-based safety estimates, not GPU measurements. Optional-cache fallback retains the same conservative graph estimate.");
    if include_samples && status=="improvement_available" {
        // Keep the actual independently captured A and B frames for review,
        // including any validated small differences. Hex avoids new dependencies;
        // 10*192*108*4*2 = 1,658,880 bytes, below the IPC line limit.
        report["renderer_sha256"]=serde_json::json!(renderer_fingerprint().ok_or("Missing benchmark renderer identity")?);
        report["review_frames"]=serde_json::json!({
            "a":a.samples.iter().map(|f|encode_review_pixels(&f.pixels)).collect::<Vec<_>>(),
            "b":b.samples.iter().map(|f|encode_review_pixels(&f.pixels)).collect::<Vec<_>>()
        });
    }
    Ok(report)
}

fn encode_review_pixels(pixels:&[u8])->String {
    const HEX:&[u8;16]=b"0123456789abcdef";
    let mut out=String::with_capacity(pixels.len()*2);
    for &byte in pixels {out.push(HEX[(byte>>4) as usize] as char);out.push(HEX[(byte&15) as usize] as char);}
    out
}
pub(crate) fn decode_review_pixels(encoded:&str)->Result<Vec<u8>,String>{
    let bytes=encoded.as_bytes();
    if bytes.len()!=(REVIEW_WIDTH*REVIEW_HEIGHT*4*2) as usize{return Err("Incorrect comparison frame size".into())}
    fn nibble(b:u8)->Result<u8,String>{
        match b {b'0'..=b'9'=>Ok(b-b'0'),b'a'..=b'f'=>Ok(b-b'a'+10),_=>Err("Invalid comparison frame data".into())}
    }
    bytes.chunks_exact(2).map(|p|Ok((nibble(p[0])?<<4)|nibble(p[1])?)).collect()
}

/// Recalculate the initial run's sample proof from the actual transmitted
/// A/B bytes, not just its summary. The UI must display those real frames.
pub(crate) fn verify_review_frame(report:&serde_json::Value,index:usize,a:&[u8],b:&[u8])->Result<(),String>{
    if index>=5{return Err("Invalid comparison frame index".into())}
    let actual=compare_pixels(a,b)?;
    let expected:PixelComparison=serde_json::from_value(report["comparisons"][index+1].clone()).map_err(|e|e.to_string())?;
    if actual!=expected || !actual.consistent((REVIEW_WIDTH*REVIEW_HEIGHT) as u64){
        return Err("Comparison frame pixels do not match the validated proof".into())
    }
    Ok(())
}
pub(crate) fn review_difference_summary(report:&serde_json::Value)->Result<(f64,u8),String>{
    let pixels:Vec<PixelComparison>=serde_json::from_value(report["comparisons"].clone()).map_err(|e|e.to_string())?;
    if pixels.len()!=6 || pixels.iter().any(|p|!p.consistent((REVIEW_WIDTH*REVIEW_HEIGHT) as u64)){
        return Err("Invalid comparison summary".into())
    }
    let changed=pixels.iter().map(|p|p.changed_pixels).max().unwrap_or(0);
    let peak=pixels.iter().map(|p|p.max_channel_delta).max().unwrap_or(0);
    Ok((changed as f64*100.0/(REVIEW_WIDTH*REVIEW_HEIGHT) as f64,peak))
}

/// No source text, executable code, textures or driver handles are persisted.
/// Different implementations must regenerate the exact audited alternative.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AcceptedPlan{
    schema:u32,
    pub strategy:String,
    #[serde(default)]
    pub visual_review:VisualReview,
    graph_sha256:String,
    source_a_sha256:String,
    source_b_sha256:String,
    projection_sha256:String,
    plan_a_sha256:String,
    plan_b_sha256:String,
    compiler_sha256:String,
    renderer_sha256:String,
    width:i32,
    height:i32,
    gpu_a_ns:u64,
    gpu_b_ns:u64,
    repeat_a_ns:u64,
    repeat_b_ns:u64,
}
const PLAN_SCHEMA:u32=1;
fn is_sha(s:&str)->bool{s.len()==64 && s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn value_sha(v:&serde_json::Value)->String{fingerprint(serde_json::to_vec(v).expect("JSON value serialization").as_slice())}
pub(crate) fn authored_identity(graph:&Graph)->serde_json::Value{
    serde_json::json!([crate::maker_preview::identity(graph),graph.unresolved_connections])
}
pub(crate) fn authored_sha(graph:&Graph)->String{value_sha(&authored_identity(graph))}
fn compiler_identity()->String{
    let mut sha=Sha256::new();
    sha.update(b"maker-optimization-plan-v1");
    sha.update(include_bytes!("maker_compiler.rs"));
    sha.update(include_bytes!("maker_geometry_cache.rs"));
    sha.update(include_bytes!("maker_optimizer.rs"));
    sha.update(include_bytes!("maker_preview.rs"));
    sha.update(include_bytes!("maker_resources.rs"));
    sha.update(include_bytes!("maker_graph.rs"));
    sha.update(include_bytes!("shader_multipass.rs"));
    format!("{:x}",sha.finalize())
}
/// A context may be absent (e.g. a CPU-only export diagnostic). Live
/// activation and MP4 always require the same actual renderer identity.
pub(crate) fn renderer_fingerprint()->Option<String>{
    if !gl::GetString::is_loaded(){return None}
    let mut sha=Sha256::new();
    for name in [gl::VENDOR,gl::RENDERER,gl::VERSION]{
        let raw=unsafe{gl::GetString(name)};
        if raw.is_null(){return None}
        let bytes=unsafe{std::ffi::CStr::from_ptr(raw.cast()).to_bytes()};
        sha.update((bytes.len() as u64).to_le_bytes());sha.update(bytes);
    }
    sha.update([u8::from(std::env::var("SCREENSHAVER_MAKER_NATIVE_PREVIEW").as_deref()!=Ok("0"))]);
    Some(format!("{:x}",sha.finalize()))
}
pub(crate) fn decode_plan(value:&serde_json::Value)->Result<AcceptedPlan,String>{
    let plan:AcceptedPlan=serde_json::from_value(value.clone()).map_err(|e|e.to_string())?;
    plan.validate_fields()?;
    Ok(plan)
}
impl AcceptedPlan{
    fn validate_fields(&self)->Result<(),String>{
        if self.schema!=PLAN_SCHEMA || !matches!(self.strategy.as_str(),
            "control_parameter_snapshot_v1"|"callable_control_snapshot_v1"|
            "equivalent_capture_sharing_v1"|"optional_cache_analytic_v1"|"numeric_parameter_snapshot_v2"|"pointwise_capture_fusion_v1"|"neutral_value_snapshot_v1"|"procedural_curve_cache_v1"|"curve_sampling_v1")
            || (self.visual_review==VisualReview::Bounded && !permits_bounded_review(&self.strategy))
            || (self.width,self.height)!=(REVIEW_WIDTH,REVIEW_HEIGHT)
            || [&self.graph_sha256,&self.source_a_sha256,&self.source_b_sha256,&self.projection_sha256,
                &self.plan_a_sha256,&self.plan_b_sha256,&self.compiler_sha256,&self.renderer_sha256]
                .iter().any(|hash|!is_sha(hash))
            || self.source_a_sha256==self.source_b_sha256 || self.gpu_b_ns==0 || self.repeat_b_ns==0
            || self.gpu_b_ns>=self.gpu_a_ns || self.repeat_b_ns>=self.repeat_a_ns {
            return Err("Unrecognized or invalid persisted optimization plan".into())
        }
        Ok(())
    }
    pub(crate) fn matches_graph(&self,graph:&Graph)->bool{self.graph_sha256==authored_sha(graph)}
    fn settings(&self)->BenchmarkSettings{BenchmarkSettings{width:self.width,height:self.height,time:0.0}}
}
#[derive(Clone)]
pub(crate) struct ValidatedAlternative {
    pub graph:Graph,
    pub source:String,
    pub source_sha256:String,
    pub plan:AcceptedPlan,
}
/// Reconstruct, rather than trust or retrieve diagnostic source files. All
/// identities must match the graph and exact sources actually benchmarked.
pub(crate) fn validated_alternative(graph:&Graph,settings:BenchmarkSettings,report:&serde_json::Value)
    ->Result<ValidatedAlternative,String>{
    settings.validate()?;
    if report["status"]!="improvement_available"
        || report["confirmation"]["meaningful_gain"]!=true || report["accepted"]!=false
        || report["width"]!=settings.width || report["height"]!=settings.height
        || report["times"]!=serde_json::json!(settings.sample_times())
        || report["graph_sha256"]!=fingerprint(&serde_json::to_vec(&crate::maker::graph_to_wire(graph)).map_err(|e|e.to_string())?) {
        return Err("Comparison identity or validation mismatch".into())
    }
    // Do not accept an incomplete or contradictory positive result. Require
    // both measured run orders and all warm-up, sample and repeat checks.
    let confirmation=&report["confirmation"];
    for (a,b) in [(&report["a"],&report["b"]),(&confirmation["a"],&confirmation["b"])] {
        let a:TimingSummary=serde_json::from_value(a["gpu"].clone()).map_err(|e|e.to_string())?;
        let b:TimingSummary=serde_json::from_value(b["gpu"].clone()).map_err(|e|e.to_string())?;
        if a.min_ns==0 || b.min_ns==0 || a.min_ns>a.median_ns || b.min_ns>b.median_ns
            || a.max_ns<a.median_ns || b.max_ns<b.median_ns || !measured_gpu_gain(&a,&b) {
            return Err("Comparison GPU gain proof mismatch".into())
        }
    }
    let total=settings.width as u64*settings.height as u64;
    let strategy=report["strategy"].as_str().ok_or("Missing comparison strategy")?;
    let read_proof=|values:&serde_json::Value|->Result<Vec<PixelComparison>,String>{
        let pixels:Vec<PixelComparison>=serde_json::from_value(values.clone()).map_err(|e|e.to_string())?;
        if pixels.len()!=6 || pixels.iter().any(|p|!p.consistent(total)){
            return Err("Comparison pixel proof mismatch".into())
        }
        Ok(pixels)
    };
    let first=read_proof(&report["comparisons"])?;
    let second=read_proof(&confirmation["comparisons"])?;
    let aa=read_proof(&confirmation["a_repeat_comparisons"])?;
    let bb=read_proof(&confirmation["b_repeat_comparisons"])?;
    if first!=second || !aa.iter().chain(&bb).all(PixelComparison::exact){
        return Err("Comparison repeat proof mismatch".into())
    }
    let visual_review=classify_comparison(strategy,first.iter().chain(&second),total)
        .ok_or("Comparison visual differences exceed review limits")?;
    if report["visual_review"]!=serde_json::json!(visual_review)
        || report["identical_sampled_rgba"]!=serde_json::json!(visual_review==VisualReview::Exact){
        return Err("Comparison visual classification mismatch".into())
    }
    crate::maker_ui::candidate_admission(graph)?;
    crate::maker_ui::rendering_admission(graph,settings.width,settings.height)?;
    graph.validate_renderable()?;
    let source_a=crate::maker_compiler::fragment_source(graph)?;
    crate::maker::candidate_complexity_gate(&source_a)?;
    if report["source_a_sha256"]!=fingerprint(source_a.as_bytes()){
        return Err("Original shader identity mismatch".into())
    }
    let plan_a=benchmark_plan(graph,&source_a,settings)?;
    let requested=report["strategy"].as_str().filter(|s|*s!="conservative_numeric_fallback").ok_or("Missing or invalid comparison strategy")?;
    let (projected,source,strategy,_,_)=prepare_selected_alternative(graph,&source_a,&plan_a,settings,requested).map_err(|(_,e)|e)?;
    let source_sha256=fingerprint(source.as_bytes());
    if report["strategy"]!=strategy || report["source_b_sha256"]!=source_sha256
        || report["projection_graph_sha256"]!=fingerprint(&serde_json::to_vec(&crate::maker::graph_to_wire(&projected)).map_err(|e|e.to_string())?) {
        return Err("Optimized shader identity mismatch".into())
    }
    crate::maker_ui::candidate_admission(&projected)?;
    crate::maker_ui::rendering_admission(&projected,settings.width,settings.height)?;
    crate::maker::candidate_complexity_gate(&source)?;
    let plan_b=benchmark_plan(&projected,&source,settings)?;
    if report["plan_a"]!=serde_json::json!(plan_a) || report["plan_b"]!=serde_json::json!(plan_b) {
        return Err("Comparison render plan mismatch".into())
    }
    let plan=AcceptedPlan{
        schema:PLAN_SCHEMA,strategy:strategy.into(),visual_review,graph_sha256:authored_sha(graph),
        source_a_sha256:fingerprint(source_a.as_bytes()),source_b_sha256:source_sha256.clone(),
        projection_sha256:authored_sha(&projected),plan_a_sha256:value_sha(&report["plan_a"]),
        plan_b_sha256:value_sha(&report["plan_b"]),compiler_sha256:compiler_identity(),
        renderer_sha256:report["renderer_sha256"].as_str().ok_or("Missing renderer identity")?.into(),
        width:settings.width,height:settings.height,
        gpu_a_ns:report["a"]["gpu"]["median_ns"].as_u64().ok_or("Missing original median")?,
        gpu_b_ns:report["b"]["gpu"]["median_ns"].as_u64().ok_or("Missing optimized median")?,
        repeat_a_ns:confirmation["a"]["gpu"]["median_ns"].as_u64().ok_or("Missing repeat original median")?,
        repeat_b_ns:confirmation["b"]["gpu"]["median_ns"].as_u64().ok_or("Missing repeat optimized median")?,
    };
    plan.validate_fields()?;
    Ok(ValidatedAlternative{graph:projected,source,source_sha256,plan})
}

/// Recreate a versioned plan without relying on diagnostics or cached code.
/// With a renderer key, reject any changed GPU/driver/native setting. With
/// None, only the deterministic compiler/format proof is used (CPU exports).
pub(crate) fn restore_plan(graph:&Graph,plan:&AcceptedPlan,renderer:Option<&str>)->Result<ValidatedAlternative,String>{
    plan.validate_fields()?;
    if !plan.matches_graph(graph) || plan.compiler_sha256!=compiler_identity()
        || renderer.is_some_and(|key|key!=plan.renderer_sha256)
        || crate::maker_preview::uses_native_raster(graph){
        return Err("Optimization no longer matches the shader/compiler/renderer".into())
    }
    let settings=plan.settings();
    crate::maker_ui::candidate_admission(graph)?;
    crate::maker_ui::rendering_admission(graph,settings.width,settings.height)?;
    graph.validate_renderable()?;
    let mut baseline=graph.clone();baseline.optimization_plan=None;
    let a=crate::maker_compiler::fragment_source(&baseline)?;
    crate::maker::candidate_complexity_gate(&a)?;
    let pa=benchmark_plan(&baseline,&a,settings)?;
    if fingerprint(a.as_bytes())!=plan.source_a_sha256 || value_sha(&serde_json::json!(pa))!=plan.plan_a_sha256{
        return Err("Persisted original shader or plan changed".into())
    }
    let (mut projected,source,strategy,_,_)=prepare_selected_alternative(&baseline,&a,&pa,settings,&plan.strategy).map_err(|(_,reason)|reason)?;
    projected.optimization_plan=None;
    let source_sha256=fingerprint(source.as_bytes());
    if strategy!=plan.strategy || source_sha256!=plan.source_b_sha256 || authored_sha(&projected)!=plan.projection_sha256{
        return Err("Persisted optimization source or projection changed".into())
    }
    crate::maker_ui::candidate_admission(&projected)?;
    crate::maker_ui::rendering_admission(&projected,settings.width,settings.height)?;
    crate::maker::candidate_complexity_gate(&source)?;
    let pb=benchmark_plan(&projected,&source,settings)?;
    if value_sha(&serde_json::json!(pb))!=plan.plan_b_sha256{
        return Err("Persisted optimized render plan changed".into())
    }
    Ok(ValidatedAlternative{graph:projected,source,source_sha256,plan:plan.clone()})
}
pub(crate) fn live_plan_for_accept(graph:&Graph,plan:&AcceptedPlan)->Result<ValidatedAlternative,String>{
    let renderer=renderer_fingerprint().ok_or("Missing renderer identity")?;
    restore_plan(graph,plan,Some(&renderer))
}
pub(crate) fn live_plan(graph:&Graph)->Result<Option<ValidatedAlternative>,String>{
    let Some(plan)=graph.optimization_plan.as_ref() else{return Ok(None)};
    live_plan_for_accept(graph,plan).map(Some)
}
pub(crate) fn export_plan(graph:&Graph)->Option<ValidatedAlternative>{
    let plan=graph.optimization_plan.as_ref()?;
    // CPU callers may lack a GL context. The plan remains a deterministic
    // compiler transformation; its measured speedup is not a portability claim.
    let renderer=renderer_fingerprint();
    match restore_plan(graph,plan,renderer.as_deref()){
        Ok(variant)=>Some(variant),
        Err(reason)=>{crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] Export uses original: {reason}"));None}
    }
}

// CPU-only regression fixture: reconstruct a real strategy using synthetic
// timing values. This is not evidence of measured GPU performance.
#[cfg(test)]
pub(crate) fn test_plan(graph:&Graph)->AcceptedPlan{
    let settings=BenchmarkSettings{width:REVIEW_WIDTH,height:REVIEW_HEIGHT,time:0.0};
    let a=crate::maker_compiler::fragment_source(graph).unwrap();
    let pa=benchmark_plan(graph,&a,settings).unwrap();
    let (projection,b,strategy,_,_)=prepare_alternative(graph,&a,&pa,settings).unwrap();
    let pb=benchmark_plan(&projection,&b,settings).unwrap();
    AcceptedPlan{schema:PLAN_SCHEMA,strategy:strategy.into(),visual_review:VisualReview::Exact,graph_sha256:authored_sha(graph),
        source_a_sha256:fingerprint(a.as_bytes()),source_b_sha256:fingerprint(b.as_bytes()),
        projection_sha256:authored_sha(&projection),plan_a_sha256:value_sha(&serde_json::json!(pa)),
        plan_b_sha256:value_sha(&serde_json::json!(pb)),compiler_sha256:compiler_identity(),
        renderer_sha256:"a".repeat(64),width:settings.width,height:settings.height,
        gpu_a_ns:2_000_000,gpu_b_ns:1_600_000,repeat_a_ns:2_000_000,repeat_b_ns:1_600_000}
}

#[cfg(test)]
mod tests {
    use super::*;
    fn settings()->BenchmarkSettings {BenchmarkSettings{width:2,height:1,time:0.0}}
    fn run(s:BenchmarkSettings)->VariantRun {
        let sample=|time|FrameSample{time,gpu_ns:200,wall_ns:400,pixels:vec![7;8]};
        VariantRun{compile_ns:23,warmup:sample(s.time),samples:s.sample_times().into_iter().map(sample).collect()}
    }
    #[test]
    fn maker_optimizer_median_and_mad_resist_outlier() {
        assert_eq!(summarize([2,99,4,3,1].into_iter()).unwrap(),TimingSummary{median_ns:3,max_ns:99,min_ns:1,mad_ns:1});
        assert!(summarize([0,9].into_iter()).is_err());
        assert!(summarize(std::iter::empty()).is_err());
        assert_eq!(median(&mut [u64::MAX-1,u64::MAX]),u64::MAX-1);
    }
    #[test]
    fn maker_optimizer_comparison_detects_alpha_and_bad_dimensions() {
        assert_eq!(compare_pixels(&[1,2,3,4],&[1,2,3,5]).unwrap(),PixelComparison{changed_pixels:1,total_pixels:1,max_channel_delta:1,rgb_absolute_delta:0,pixels_over_two:0,pixels_over_sixteen:0,alpha_changed_pixels:1});
        assert!(compare_pixels(&[1,2,3,4],&[1,2,3]).is_err());
        assert!(compare_pixels(&[],&[]).is_err());
    }
    #[test]
    fn small_numeric_differences_are_reviewable_but_not_alpha_or_material_changes(){
        let total=(REVIEW_WIDTH*REVIEW_HEIGHT) as usize;
        let a=vec![0u8;total*4];
        let mut b=a.clone();
        // Spiro Mosaic-like sparse boundary changes: 35 changed pixels,
        // nine strong outliers. The remainder is exact.
        for i in 0..35{b[4*i]=if i<9{85}else{1}}
        let p=compare_pixels(&a,&b).unwrap();
        assert_eq!(classify_comparison("numeric_parameter_snapshot_v2",[&p].into_iter(),total as u64),Some(VisualReview::Bounded));
        assert_eq!(classify_comparison("equivalent_capture_sharing_v1",[&p].into_iter(),total as u64),None);
        b[3]=1;
        let p=compare_pixels(&a,&b).unwrap();
        assert_eq!(classify_comparison("numeric_parameter_snapshot_v2",[&p].into_iter(),total as u64),None);
        b[3]=0;
        for i in 0..200{b[4*i]=85;}
        let p=compare_pixels(&a,&b).unwrap();
        assert_eq!(classify_comparison("numeric_parameter_snapshot_v2",[&p].into_iter(),total as u64),None);
        // Dense darkening by even one quantized level is also outside
        // the conservative mean absolute channel budget.
        for px in b.chunks_exact_mut(4){px[..3].fill(1);}
        let p=compare_pixels(&a,&b).unwrap();
        assert_eq!(classify_comparison("numeric_parameter_snapshot_v2",[&p].into_iter(),total as u64),None);
        let p=compare_pixels(&a,&a).unwrap();
        assert_eq!(classify_comparison("equivalent_capture_sharing_v1",[&p].into_iter(),total as u64),Some(VisualReview::Exact));
    }
    #[test]
    fn maker_optimizer_identity_checks_entire_schedule_and_warmup() {
        let s=settings();
        let a=run(s);
        let mut b=run(s);
        assert!(compare_runs(&a,&b,s).unwrap().iter().all(|p|p.changed_pixels==0));
        b.warmup.pixels[0]=8;
        assert_eq!(compare_runs(&a,&b,s).unwrap()[0].max_channel_delta,1);
        b.samples[0].time=1.0;
        assert!(compare_runs(&a,&b,s).is_err());
        b.samples.pop();
        assert!(compare_runs(&a,&b,s).is_err());
    }
    #[test]
    fn maker_optimizer_settings_never_exceed_worker_limit() {
        assert!(BenchmarkSettings{width:640,height:360,time:2.0}.validate().is_ok());
        assert!(BenchmarkSettings{width:641,..settings()}.validate().is_err());
        assert!(BenchmarkSettings{height:0,..settings()}.validate().is_err());
        assert!(BenchmarkSettings{time:f32::NAN,..settings()}.validate().is_err());
        assert!(BenchmarkSettings{time:-1.0,..settings()}.validate().is_err());
    }
    fn snapshot_fixture()->(Graph,crate::maker_graph::NodeId){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();
        let out=g.nodes[0].id;
        let noise=g.add("screenshaver.noise.fbm_2d",[0.0;2]).unwrap();
        let palette=g.add("screenshaver.color.linear_rgb_gradient",[0.0;2]).unwrap();
        g.connect(noise,0,palette,0).unwrap();
        g.connect(palette,0,out,0).unwrap();
        (g,noise)
    }
    #[test]
    fn maker_optimizer_batch2_snapshot_changes_only_exact_declarations(){
        let (mut g,noise)=snapshot_fixture();
        let before=crate::maker::graph_to_wire(&g);
        assert!(snapshot_scope(&g).is_ok());
        let a=crate::maker_compiler::fragment_source(&g).unwrap();
        let b=crate::maker_compiler::fragment_source_parameter_snapshot(&g).unwrap();
        let count=verify_snapshot_source(&g,&a,&b).unwrap();
        assert_eq!(count,4);
        assert_ne!(a,b);
        assert!(a.contains(&format!("uniform float u_n{noise}_octaves;")));
        assert!(b.contains(&format!("const float u_n{noise}_octaves = ")));
        assert!(b.contains("uniform float u_time;"));
        assert!(b.contains(&format!("uniform float u_n{noise}_scale;")));
        assert!(b.contains("uniform vec3 u_n3_start_color;"));
        assert_eq!(crate::maker::graph_to_wire(&g),before);
        assert_eq!(crate::maker_compiler::fragment_source(&g).unwrap(),a);
        // An unrelated source alteration is never eligible.
        assert!(verify_snapshot_source(&g,&a,&(b.clone()+"// altered\n")).is_err());
        // A changed parameter must generate a different B, not reuse it.
        g.node_mut(noise).unwrap().parameters.insert("octaves".into(),serde_json::json!(6));
        let b2=crate::maker_compiler::fragment_source_parameter_snapshot(&g).unwrap();
        assert_ne!(b,b2);
        assert!(verify_snapshot_source(&g,&a,&b).is_err());
        assert_eq!(verify_snapshot_source(&g,&a,&b2).unwrap(),count);
        assert_eq!(crate::maker_compiler::fragment_source(&g).unwrap(),a);
        for format in crate::maker_compiler::ExportFormat::ALL{
            let export=crate::maker_compiler::fragment_source_for_export(&g,"",format).unwrap();
            assert!(export.contains(&crate::deconstruct_shader::export_comment(&g).unwrap()));
        }
    }
    #[test]
    fn maker_optimizer_batch2_rejects_invalid_snapshot_values(){
        let (mut g,noise)=snapshot_fixture();
        g.node_mut(noise).unwrap().parameters.insert("octaves".into(),serde_json::json!(4.5));
        let a=crate::maker_compiler::fragment_source(&g).unwrap();
        let b=crate::maker_compiler::fragment_source_parameter_snapshot(&g).unwrap();
        assert_eq!(verify_snapshot_source(&g,&a,&b).unwrap(),3);
        assert!(b.contains(&format!("uniform float u_n{noise}_octaves;")));
        for bad in [serde_json::json!(null),serde_json::json!("4"),serde_json::json!(1.0e100),serde_json::json!(1.0e-40)]{
            g.node_mut(noise).unwrap().parameters.insert("octave_response".into(),bad);
            assert!(crate::maker_compiler::fragment_source_parameter_snapshot(&g).is_err());
        }
    }
    #[test]
    fn maker_optimizer_batch2_defers_callable_connections(){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();
        let out=g.nodes[0].id;
        let noise=g.add("screenshaver.noise.fbm_2d",[0.0;2]).unwrap();
        let normal=g.add("screenshaver.geometry.height_field_normal_2d",[0.0;2]).unwrap();
        g.connect(noise,1,normal,0).unwrap();
        g.connect(normal,0,out,0).unwrap();
        assert!(snapshot_scope(&g).is_err());
    }
    #[test]
    fn maker_optimizer_batch2_gpu_gate_rejects_noise_and_slow_frames(){
        let a=TimingSummary{median_ns:2_000_000,max_ns:2_100_000,min_ns:1_950_000,mad_ns:25_000};
        let good=TimingSummary{median_ns:1_600_000,max_ns:1_700_000,min_ns:1_500_000,mad_ns:25_000};
        assert!(measured_gpu_gain(&a,&good));
        let too_small=TimingSummary{median_ns:1_950_000,..good};
        assert!(!measured_gpu_gain(&a,&too_small));
        let noisy=TimingSummary{median_ns:1_600_000,max_ns:1_800_000,min_ns:1_000_000,mad_ns:300_000};
        assert!(!measured_gpu_gain(&a,&noisy));
        let slow=TimingSummary{median_ns:1_600_000,max_ns:2_500_000,min_ns:1_500_000,mad_ns:25_000};
        assert!(!measured_gpu_gain(&a,&slow));
    }

    fn b3_buffer_wire(g:&mut Graph,a:crate::maker_graph::NodeId,output:&str,b:crate::maker_graph::NodeId,input:&str){
        use crate::maker_compiler::resources::{port_id,Direction};
        let from=port_id(g.node(a).unwrap().definition(),Direction::Output,output).unwrap().slot;
        let to=port_id(g.node(b).unwrap().definition(),Direction::Input,input).unwrap().slot;
        g.connect(a,from,b,to).unwrap();
    }
    fn b3_capture_fixture()->(Graph,crate::maker_graph::NodeId,crate::maker_graph::NodeId){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();
        let out=g.nodes[0].id;
        let a=g.add(crate::maker_compiler::resources::FBM_ID,[0.0;2]).unwrap();
        let b=g.add(crate::maker_compiler::resources::FBM_ID,[0.0;2]).unwrap();
        let f=g.add(crate::maker_compiler::resources::FILTER_ID,[0.0;2]).unwrap();
        let p=g.add("screenshaver.color.linear_rgb_gradient",[0.0;2]).unwrap();
        g.node_mut(f).unwrap().parameters.insert("radius".into(),serde_json::json!(1));
        b3_buffer_wire(&mut g,a,"scalar_buffer",f,"source_buffer");
        b3_buffer_wire(&mut g,b,"scalar_buffer",f,"guide_buffer");
        g.connect(f,0,p,0).unwrap();
        g.connect(p,0,out,0).unwrap();
        (g,a,b)
    }
    #[test]
    fn maker_optimizer_batch4_rehydrates_only_matching_validated_source_and_plan(){
        let (mut g,noise)=snapshot_fixture();
        let settings=BenchmarkSettings{width:REVIEW_WIDTH,height:REVIEW_HEIGHT,time:1.0};
        let a=crate::maker_compiler::fragment_source(&g).unwrap();
        let pa=benchmark_plan(&g,&a,settings).unwrap();
        let (projection,b,strategy,_,_)=prepare_alternative(&g,&a,&pa,settings).unwrap();
        let pb=benchmark_plan(&projection,&b,settings).unwrap();
        let original=crate::maker::graph_to_wire(&g);
        // Synthetic timing/pixel proof: tests binding and fail-closed logic, not GPU performance.
        let empty=vec![0u8;(REVIEW_WIDTH*REVIEW_HEIGHT*4) as usize];
        let pixels=vec![compare_pixels(&empty,&empty).unwrap();6];
        let ma=serde_json::json!({"gpu":{"median_ns":2_000_000,"max_ns":2_100_000,"min_ns":1_950_000,"mad_ns":25_000}});
        let mb=serde_json::json!({"gpu":{"median_ns":1_600_000,"max_ns":1_700_000,"min_ns":1_500_000,"mad_ns":25_000}});
        let proof=serde_json::json!({
            "status":"improvement_available","accepted":false,"identical_sampled_rgba":true,"visual_review":"exact",
            "renderer_sha256":"a".repeat(64),"width":settings.width,"height":settings.height,"times":settings.sample_times(),
            "graph_sha256":fingerprint(&serde_json::to_vec(&original).unwrap()),
            "projection_graph_sha256":fingerprint(&serde_json::to_vec(&crate::maker::graph_to_wire(&projection)).unwrap()),
            "source_a_sha256":fingerprint(a.as_bytes()),"source_b_sha256":fingerprint(b.as_bytes()),
            "strategy":strategy,"plan_a":pa,"plan_b":pb,
            "a":ma,"b":mb,"comparisons":pixels,
            "confirmation":{"meaningful_gain":true,"a":ma,"b":mb,"comparisons":pixels,
                "a_repeat_comparisons":pixels,"b_repeat_comparisons":pixels}
        });
        let accepted=validated_alternative(&g,settings,&proof).unwrap();
        assert_eq!(accepted.source,b);
        assert_eq!(crate::maker::graph_to_wire(&g),original);
        let mut wrong=proof.clone();
        wrong["source_b_sha256"]=serde_json::json!("stale");
        assert!(validated_alternative(&g,settings,&wrong).is_err());
        let mut wrong=proof.clone();
        wrong["confirmation"]["b"]["gpu"]["median_ns"]=serde_json::json!(2_000_000);
        assert!(validated_alternative(&g,settings,&wrong).is_err());
        let mut wrong=proof.clone();
        wrong["comparisons"][0]["max_channel_delta"]=serde_json::json!(1);
        assert!(validated_alternative(&g,settings,&wrong).is_err());
        // A real byte difference in one sample pixel can be reviewed if
        // it is bounded, exactly repeatable per-side, and the gain is real.
        let mut small=empty.clone();small[0]=80;
        let diff=compare_pixels(&empty,&small).unwrap();
        let mut near=proof.clone();
        near["visual_review"]=serde_json::json!("bounded");
        near["identical_sampled_rgba"]=serde_json::json!(false);
        near["comparisons"][1]=serde_json::json!(diff);
        near["confirmation"]["comparisons"][1]=serde_json::json!(diff);
        let accepted=validated_alternative(&g,settings,&near).unwrap();
        assert_eq!(accepted.plan.visual_review,VisualReview::Bounded);
        assert_eq!(restore_plan(&g,&accepted.plan,None).unwrap().source,b);
        assert!(verify_review_frame(&near,0,&empty,&small).is_ok());
        assert!(verify_review_frame(&near,0,&empty,&empty).is_err());
        let mut unstable=near.clone();
        unstable["confirmation"]["b_repeat_comparisons"][1]=serde_json::json!(diff);
        assert!(validated_alternative(&g,settings,&unstable).is_err());
        let mut inconsistent=near.clone();
        inconsistent["confirmation"]["comparisons"][1]=serde_json::json!(pixels[0]);
        assert!(validated_alternative(&g,settings,&inconsistent).is_err());
        let mut wrong_label=near.clone();wrong_label["visual_review"]=serde_json::json!("exact");
        assert!(validated_alternative(&g,settings,&wrong_label).is_err());
        g.node_mut(noise).unwrap().parameters.insert("octaves".into(),serde_json::json!(1));
        assert!(validated_alternative(&g,settings,&proof).is_err());
    }
    #[test]
    fn maker_optimizer_batch3_equivalent_captures_reduce_actual_plan(){
        let (g,a,b)=b3_capture_fixture();
        let original=crate::maker::graph_to_wire(&g);
        let source_a=crate::maker_compiler::fragment_source(&g).unwrap();
        let (projected,shares)=share_equivalent_captures(&g).unwrap();
        assert_eq!(shares.len(),1);
        assert_eq!((shares[0].retained,shares[0].removed),(a,b));
        assert!(projected.node(b).is_none());
        let source_b=crate::maker_compiler::fragment_source(&projected).unwrap();
        let size=BenchmarkSettings{width:192,height:108,time:0.0};
        let pa=benchmark_plan(&g,&source_a,size).unwrap();
        let pb=benchmark_plan(&projected,&source_b,size).unwrap();
        assert_eq!((pa.captures,pb.captures),(2,1));
        assert_eq!(pa.estimated_auxiliary_bytes-pb.estimated_auxiliary_bytes,192*108*32);
        assert_eq!(pa.fixed_capture_pixels,pb.fixed_capture_pixels);
        assert_eq!(crate::maker::graph_to_wire(&g),original);
        assert_eq!(crate::maker_compiler::fragment_source(&g).unwrap(),source_a);
        assert!(crate::maker_compiler::fragment_source_for_export(&g,"",crate::maker_compiler::ExportFormat::Shadertoy).is_err());
    }
    #[test]
    fn maker_optimizer_batch3_capture_identity_preserves_values_and_wiring(){
        let (mut g,a,b)=b3_capture_fixture();
        g.node_mut(b).unwrap().parameters.insert("scale".into(),serde_json::json!(1.25));
        assert!(share_equivalent_captures(&g).unwrap().1.is_empty());
        let original_value=g.node(a).unwrap().parameters["scale"].clone();
        g.node_mut(b).unwrap().parameters.insert("scale".into(),original_value);
        let uv=g.add("screenshaver.coordinates.uv",[0.0;2]).unwrap();
        g.connect(uv,0,b,0).unwrap();
        assert!(share_equivalent_captures(&g).unwrap().1.is_empty());
        g.connect(uv,0,a,0).unwrap();
        assert_eq!(share_equivalent_captures(&g).unwrap().1.len(),1);
        // Distinct previous-frame lifetime is never consolidated.
        let f=g.nodes.iter().find(|n|n.module_id==crate::maker_compiler::resources::FILTER_ID).unwrap().id;
        let slot=crate::maker_compiler::resources::port_id(g.node(f).unwrap().definition(),
            crate::maker_compiler::resources::Direction::Input,"guide_buffer").unwrap().slot;
        g.connections.retain(|c|!(c.to==f&&c.to_port==slot));
        b3_buffer_wire(&mut g,b,"scalar_buffer",f,"previous_guide_buffer");
        assert!(share_equivalent_captures(&g).is_err());
    }
    #[test]
    fn maker_optimizer_batch3_nested_callable_specialization_has_exact_source_contract(){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let uv=g.add("screenshaver.coordinates.uv",[0.0;2]).unwrap();
        let noise=g.add("screenshaver.noise.fbm_2d",[0.0;2]).unwrap();
        let normal=g.add("screenshaver.geometry.height_field_normal_2d",[0.0;2]).unwrap();
        g.connect(uv,0,noise,0).unwrap();
        g.connect(noise,1,normal,0).unwrap();
        g.connect(normal,0,out,0).unwrap();
        assert!(snapshot_scope(&g).is_err());
        assert!(snapshot_scope_impl(&g,true).is_ok());
        let a=crate::maker_compiler::fragment_source(&g).unwrap();
        let b=crate::maker_compiler::fragment_source_parameter_snapshot(&g).unwrap();
        assert!(a.contains("maker_callable_")&&b.contains("maker_callable_"));
        assert_eq!(verify_snapshot_source(&g,&a,&b).unwrap(),3);
        assert_eq!(crate::maker_compiler::fragment_source(&g).unwrap(),a);
    }
    #[test]
    fn maker_optimizer_batch3_cache_comparison_uses_exact_existing_fallback(){
        use crate::compile_shader::multipass as mp;
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let n=g.add("screenshaver.geometry.modular_cardioid_web_2d",[0.0;2]).unwrap();
        let params=&mut g.node_mut(n).unwrap().parameters;
        params.insert("count".into(),serde_json::json!(256.0));
        params.insert("mapping".into(),serde_json::json!(1.0));
        g.connect(n,0,out,0).unwrap();
        let a=crate::maker_compiler::fragment_source(&g).unwrap();
        assert!(a.contains(mp::GEOMETRY_CACHE_MARKER));
        let b=crate::maker_compiler::optional_cache_analytic_alternative(&g,&a).unwrap().unwrap();
        assert!(!mp::has_marker(&b));
        let settings=BenchmarkSettings{width:192,height:108,time:0.0};
        let pa=benchmark_plan(&g,&a,settings).unwrap();
        let pb=benchmark_plan(&g,&b,settings).unwrap();
        assert_eq!((pa.kind,pb.kind),("geometry_cache","single_pass"));
        assert_eq!((pa.captures,pb.captures),(1,0));
        assert!(pa.fixed_capture_pixels>0);
        assert!(crate::maker_compiler::optional_cache_analytic_alternative(&g,&(a.clone()+"// altered\n")).unwrap().is_none());
        assert_eq!(crate::maker_compiler::fragment_source(&g).unwrap(),a);
    }

    #[test]
    fn maker_optimizer_batch5_saved_plan_regenerates_and_stale_falls_back(){
        use crate::maker_compiler::{self as compiler,ExportFormat};
        let (mut g,noise)=snapshot_fixture();
        let original=crate::maker::graph_to_wire(&g);
        let a=compiler::fragment_source(&g).unwrap();
        let plan=test_plan(&g);
        let b=restore_plan(&g,&plan,Some(&"a".repeat(64))).unwrap().source;
        g.optimization_plan=Some(plan.clone());
        assert_eq!(crate::maker::graph_to_wire(&g),original);
        assert_eq!(compiler::fragment_source(&g).unwrap(),a);
        let saved=crate::maker::project_graph_to_wire(&g);
        let mut reopened=crate::maker::project_graph_from_wire(&saved).unwrap();
        assert_eq!(reopened.optimization_plan,Some(plan.clone()));
        assert_eq!(restore_plan(&reopened,&plan,Some(&"a".repeat(64))).unwrap().source,b);
        assert!(restore_plan(&reopened,&plan,Some(&"b".repeat(64))).is_err());
        reopened.node_mut(noise).unwrap().pos=[30.0,42.0];reopened.revision+=1;
        assert_eq!(restore_plan(&reopened,&plan,None).unwrap().source,b);
        for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Isf,ExportFormat::Sandbox]{
            let mut original=reopened.clone();original.optimization_plan=None;
            assert_eq!(compiler::fragment_source_for_export(&reopened,"Test",format),
                       compiler::fragment_source_for_export(&original,"Test",format));
        }
        reopened.node_mut(noise).unwrap().parameters.insert("octaves".into(),serde_json::json!(1));
        assert!(restore_plan(&reopened,&plan,None).is_err());
        let mut wrong=saved.clone();wrong["accepted_optimization"]["schema"]=serde_json::json!(999);
        let old=crate::maker::project_graph_from_wire(&wrong).unwrap();
        assert!(old.optimization_plan.is_none());
        assert_eq!(compiler::fragment_source(&old).unwrap(),a);
        let mut tampered=plan.clone();tampered.source_b_sha256="b".repeat(64);
        assert!(restore_plan(&g,&tampered,None).is_err());
        let mut tampered=plan.clone();tampered.compiler_sha256="b".repeat(64);
        assert!(restore_plan(&g,&tampered,None).is_err());
    }

    #[test]
    fn maker_optimizer_batch5_native_export_preserves_authored_record_and_scope(){
        use crate::maker_compiler::{self as compiler,ExportFormat};
        use crate::compile_shader::multipass as mp;
        let (mut g,_,_)=b3_capture_fixture();
        let source=compiler::fragment_source_for_export(&g,"",ExportFormat::Native).unwrap();
        let settings=BenchmarkSettings{width:REVIEW_WIDTH,height:REVIEW_HEIGHT,time:0.0};
        assert_eq!(benchmark_plan(&g,&source,settings).unwrap().captures,2);
        let plan=test_plan(&g);assert_eq!(plan.strategy,"equivalent_capture_sharing_v1");
        let b=restore_plan(&g,&plan,None).unwrap();
        g.optimization_plan=Some(plan.clone());
        for output in [compiler::fragment_source_for_export(&g,"Test",ExportFormat::Native).unwrap(),
            compiler::fragment_source_for_file_export(&g,"Test",ExportFormat::Native).unwrap()]{
            mp::validate_manifest_header(&output).unwrap();
            assert_eq!(benchmark_plan(&b.graph,&output,settings).unwrap().captures,1);
            assert!(output.contains(&crate::deconstruct_shader::export_comment(&g).unwrap()));
        }
        for format in [ExportFormat::Shadertoy,ExportFormat::Isf,ExportFormat::Sandbox]{
            assert!(compiler::fragment_source_for_export(&g,"",format).is_err());
        }
        let mut bad=plan;bad.source_b_sha256="b".repeat(64);
        g.optimization_plan=Some(bad);
        assert_eq!(compiler::fragment_source_for_export(&g,"",ExportFormat::Native).unwrap(),source);
    }

    #[test]
    fn maker_optimizer_batch5_native_cache_alternative_is_exported_without_cache(){
        use crate::maker_compiler::{self as compiler,ExportFormat};
        use crate::compile_shader::multipass as mp;
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let n=g.add("screenshaver.geometry.modular_cardioid_web_2d",[0.0;2]).unwrap();
        let params=&mut g.node_mut(n).unwrap().parameters;
        params.insert("count".into(),serde_json::json!(256.0));
        params.insert("mapping".into(),serde_json::json!(1.0));
        g.connect(n,0,out,0).unwrap();
        let baseline=compiler::fragment_source_for_export(&g,"",ExportFormat::Native).unwrap();
        assert!(mp::has_marker(&baseline));
        let plan=test_plan(&g);assert_eq!(plan.strategy,"optional_cache_analytic_v1");
        let original=g.clone();
        g.optimization_plan=Some(plan);
        let native=compiler::fragment_source_for_file_export(&g,"Test",ExportFormat::Native).unwrap();
        assert!(!mp::has_marker(&native));
        assert!(native.contains(&crate::deconstruct_shader::export_comment(&g).unwrap()));
        for format in [ExportFormat::Shadertoy,ExportFormat::Isf,ExportFormat::Sandbox]{
            assert_eq!(compiler::fragment_source_for_export(&g,"Test",format),
                compiler::fragment_source_for_export(&original,"Test",format));
        }
    }

    fn coverage_settings()->BenchmarkSettings{
        BenchmarkSettings{width:REVIEW_WIDTH,height:REVIEW_HEIGHT,time:0.0}
    }
    fn coverage_pointwise_fixture()->Graph{
        use crate::maker_compiler::resources as r;
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let a=g.add("screenshaver.noise.simplex_gradient_noise_2d",[0.;2]).unwrap();
        let f=g.add(r::FILTER_ID,[0.;2]).unwrap();
        let p=g.add("screenshaver.color.cosine_palette",[0.;2]).unwrap();
        g.node_mut(f).unwrap().parameters.insert("radius".into(),serde_json::json!(1.0));
        b3_buffer_wire(&mut g,a,"scalar_buffer",f,"source_buffer");
        b3_buffer_wire(&mut g,f,"filtered_buffer",p,"scalar_buffer");
        g.connect(p,0,out,0).unwrap();
        g
    }
    #[test]
    fn coverage_catalog_default_parameters_and_registered_capture_cohorts(){
        use crate::maker_compiler::resources as r;
        let _=crate::maker_library::initialize();
        let mut totals=[0usize;6];
        let mut categories=std::collections::BTreeMap::<String,[usize;4]>::new();
        for m in crate::maker_library::get().modules.values().filter(|m|
            m.trust==crate::maker_module::Trust::Official&&!m.terminal&&m.category!="Test"){
            let mut g=Graph::blank();let id=g.add(&m.id,[0.;2]).unwrap();
            let n=g.node(id).unwrap();
            let safe=!crate::maker_compiler::is_live_flock(&m.id)&&!crate::maker_compiler::is_multipass_module(&m.id)
                && !m.parameters.iter().any(|p|p.ty=="text");
            let old=safe && m.parameters.iter().any(|p|crate::maker_compiler::snapshot_parameter_eligible(n,p));
            let new=safe && m.parameters.iter().any(|p|full_snapshot_declaration(n,p).is_some());
            let capture=safe && (n.legacy_output_count()..n.output_count()).any(|i|
                r::port_at(m,r::Direction::Output,i).is_some_and(|p|
                    matches!(p.declaration.binding,r::Binding::Capture{..}) &&
                    matches!(p.declaration.contract,r::ResourceContract::RenderBuffer2D(c)
                        if c.size==r::BufferSize::Scene&&c.domain==r::BufferDomain::MakerUv)));
            let old_capture=safe && matches!(m.id.as_str(),r::FBM_ID|r::FLOW_ID|r::FILTER_ID|
                "screenshaver.compositing.scalar_field_compositor"|"screenshaver.color.cosine_palette");
            let row=categories.entry(m.category.clone()).or_default();
            row[0]+=1;row[1]+=usize::from(old);row[2]+=usize::from(new);row[3]+=usize::from(capture);
            totals[0]+=1;totals[1]+=usize::from(old);totals[2]+=usize::from(new);
            totals[3]+=usize::from(old_capture);totals[4]+=usize::from(capture);
            totals[5]+=usize::from(safe&&pointwise_consumer(&m.id));
        }
        println!("Coverage catalog: total, previous snapshot, expanded snapshot, previous capture, registered scene capture, pointwise nonterminal readers = {totals:?}");
        for (name,row) in categories{println!("COVERAGE_CATEGORY {name}: {} {} {} {}",row[0],row[1],row[2],row[3]);}
        assert!(totals[0]>=760 && totals[2]>totals[1]+300 && totals[4]>totals[3]*4);
    }
    #[test]
    fn coverage_numeric_snapshot_reaches_choice_free_shader_and_preserves_exact_values(){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let p=g.add("screenshaver.color.cosine_palette",[0.;2]).unwrap();
        g.connect(p,0,out,0).unwrap();
        g.node_mut(p).unwrap().parameters.insert("animation_speed".into(),serde_json::json!(-0.0));
        let before=crate::maker::graph_to_wire(&g);
        assert_eq!(snapshot_parameter_count(&g),0);
        let a=crate::maker_compiler::fragment_source(&g).unwrap();
        let settings=coverage_settings();
        let pa=benchmark_plan(&g,&a,settings).unwrap();
        let (projected,b,strategy,count,_)=prepare_alternative(&g,&a,&pa,settings).unwrap();
        assert_eq!(strategy,"numeric_parameter_snapshot_v2");
        assert_eq!(count,7);
        assert!(b.contains(&format!("const float u_n{p}_animation_speed = -0.000000000e0;")));
        assert!(b.contains(&format!("const vec3 u_n{p}_color = vec3(")));
        assert!(b.contains("uniform float u_time;")&&b.contains("uniform vec2 u_resolution;"));
        assert_eq!(crate::maker::graph_to_wire(&projected),before);
        assert_eq!(crate::maker::graph_to_wire(&g),before);
        assert_eq!(crate::maker_compiler::fragment_source(&g).unwrap(),a);
        assert!(full_snapshot_source(&g,&(a.clone()+&format!("uniform float u_n{p}_frequency;\n"))).is_err());
        assert!(full_snapshot_source(&g,&a.replace(&format!("uniform float u_n{p}_frequency;\n"),"")).is_err());
        let plan=test_plan(&g);assert_eq!(restore_plan(&g,&plan,None).unwrap().source,b);
        g.node_mut(p).unwrap().parameters.insert("frequency".into(),serde_json::json!(2.0));
        assert!(restore_plan(&g,&plan,None).is_err());
        for v in [serde_json::json!(null),serde_json::json!("3"),serde_json::json!(1e100),serde_json::json!(1e-40)]{
            assert!(numeric_literal(&v).is_none());
        }
    }
    #[test]
    fn coverage_conservative_fallback_is_distinct_and_reconstructible(){
        let (g,_)=snapshot_fixture();
        let settings=coverage_settings();
        let a=crate::maker_compiler::fragment_source(&g).unwrap();
        let pa=benchmark_plan(&g,&a,settings).unwrap();
        let (_,full,_,_,_)=prepare_alternative(&g,&a,&pa,settings).unwrap();
        let (projection,subset,strategy,count,_)=prepare_selected_alternative(&g,&a,&pa,settings,"conservative_numeric_fallback").unwrap();
        assert_eq!(strategy,"control_parameter_snapshot_v1");assert_eq!(count,4);assert_ne!(full,subset);
        let mut plan=test_plan(&g);
        plan.strategy=strategy.into();plan.source_b_sha256=fingerprint(subset.as_bytes());
        plan.projection_sha256=authored_sha(&projection);
        plan.plan_b_sha256=value_sha(&serde_json::json!(benchmark_plan(&projection,&subset,settings).unwrap()));
        assert_eq!(restore_plan(&g,&plan,None).unwrap().source,subset);
        let _=crate::maker_library::initialize();
        let mut p=Graph::blank();let out=p.nodes[0].id;
        let n=p.add("screenshaver.color.cosine_palette",[0.;2]).unwrap();p.connect(n,0,out,0).unwrap();
        let a=crate::maker_compiler::fragment_source(&p).unwrap();
        let pa=benchmark_plan(&p,&a,settings).unwrap();
        let (projection,subset,strategy,count,_)=prepare_selected_alternative(&p,&a,&pa,settings,"conservative_numeric_fallback").unwrap();
        assert_eq!(strategy,"neutral_value_snapshot_v1");assert!(count>0);
        assert!(subset.contains(&format!("uniform vec3 u_n{n}_color;")));
        let mut plan=test_plan(&p);
        plan.strategy=strategy.into();plan.source_b_sha256=fingerprint(subset.as_bytes());
        plan.projection_sha256=authored_sha(&projection);
        plan.plan_b_sha256=value_sha(&serde_json::json!(benchmark_plan(&projection,&subset,settings).unwrap()));
        assert_eq!(restore_plan(&p,&plan,None).unwrap().source,subset);
    }

    fn coverage_shared_capture_fixture()->(Graph,crate::maker_graph::NodeId){
        use crate::maker_compiler::resources as r;
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let a=g.add("screenshaver.noise.rotating_gradient_noise_2d",[0.;2]).unwrap();
        let b=g.add("screenshaver.noise.rotating_gradient_noise_2d",[0.;2]).unwrap();
        let f=g.add(r::FILTER_ID,[0.;2]).unwrap();
        let p=g.add("screenshaver.color.cosine_palette",[0.;2]).unwrap();
        g.node_mut(f).unwrap().parameters.insert("radius".into(),serde_json::json!(1.0));
        b3_buffer_wire(&mut g,a,"scalar_buffer",f,"source_buffer");
        b3_buffer_wire(&mut g,b,"scalar_buffer",f,"guide_buffer");
        g.connect(f,0,p,0).unwrap();g.connect(p,0,out,0).unwrap();
        (g,b)
    }
    #[test]
    fn coverage_new_registered_capture_producer_shares_identical_scene_passes(){
        let (g,b)=coverage_shared_capture_fixture();
        let original=crate::maker::graph_to_wire(&g);
        let (projected,shares)=share_equivalent_captures(&g).unwrap();
        assert_eq!(shares.len(),1);assert_eq!(shares[0].removed,b);
        let settings=coverage_settings();
        let sa=crate::maker_compiler::fragment_source(&g).unwrap();
        let sb=crate::maker_compiler::fragment_source(&projected).unwrap();
        assert_eq!((benchmark_plan(&g,&sa,settings).unwrap().captures,benchmark_plan(&projected,&sb,settings).unwrap().captures),(2,1));
        assert_eq!(crate::maker::graph_to_wire(&g),original);
    }
    #[test]
    fn coverage_pointwise_fusion_reuses_unchanged_upstream_spatial_pass(){
        let mut g=coverage_pointwise_fixture();
        let before=crate::maker::graph_to_wire(&g);
        let settings=coverage_settings();
        crate::maker_ui::candidate_admission(&g).unwrap();
        let a=crate::maker_compiler::fragment_source(&g).unwrap();
        let pa=benchmark_plan(&g,&a,settings).unwrap();
        let (projected,b,strategy,_,_)=prepare_alternative(&g,&a,&pa,settings).unwrap();
        assert_eq!(strategy,"pointwise_capture_fusion_v1");
        let pb=benchmark_plan(&projected,&b,settings).unwrap();
        assert_eq!((pa.captures,pb.captures),(2,1));
        assert!(pointwise_plan_reduced(&pa,&pb));
        assert_eq!(pa.estimated_auxiliary_bytes-pb.estimated_auxiliary_bytes,192*108*32);
        assert_eq!(crate::maker::graph_to_wire(&g),before);
        // The filter's spatial source sampling is never replaced.
        let source_edge=g.connections.iter().copied().find(|c|g.node(c.to).unwrap().module_id==crate::maker_compiler::resources::FILTER_ID).unwrap();
        assert!(pointwise_projection(&g,source_edge).is_none());
        let plan=test_plan(&g);assert_eq!(plan.strategy,"pointwise_capture_fusion_v1");
        assert_eq!(restore_plan(&g,&plan,None).unwrap().source,b);
        g.optimization_plan=Some(plan);
        let export=crate::maker_compiler::fragment_source_for_export(&g,"",crate::maker_compiler::ExportFormat::Native).unwrap();
        assert!(export.contains(&crate::deconstruct_shader::export_comment(&g).unwrap()));
        assert_eq!(benchmark_plan(&projected,&export,settings).unwrap().captures,1);
        assert!(crate::maker_compiler::fragment_source_for_export(&g,"",crate::maker_compiler::ExportFormat::Shadertoy).is_err());
    }
    #[test]
    fn coverage_inline_material_graph_can_specialize_without_texture_substitution(){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let a=g.add("screenshaver.materials.surface_weathering_patina_field_3d",[0.;2]).unwrap();
        let b=g.add("screenshaver.lighting.ggx_microfacet_lighting",[0.;2]).unwrap();
        b3_buffer_wire(&mut g,a,"material3d",b,"material3d");
        let port=g.node(b).unwrap().definition().outputs.iter().position(|p|p.id=="combined_lighting").unwrap();
        g.connect(b,port,out,0).unwrap();
        assert!(snapshot_scope_impl(&g,true).is_ok());
        let a=crate::maker_compiler::fragment_source(&g).unwrap();
        let settings=coverage_settings();
        let pa=benchmark_plan(&g,&a,settings).unwrap();
        let (_,b,strategy,count,_)=prepare_alternative(&g,&a,&pa,settings).unwrap();
        assert_eq!(strategy,"numeric_parameter_snapshot_v2");assert!(count>0);assert_ne!(a,b);
    }
    #[test]
    #[ignore="requires actual OpenGL 3.3 context"]
    fn coverage_offscreen_runs_new_alternatives_through_real_benchmark(){
        let _=crate::maker_library::initialize();
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let window=video.window("Maker optimizer coverage",320,200).hidden().opengl().build().unwrap();
        let _context=window.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let mut preview=Preview::new().unwrap();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let p=g.add("screenshaver.color.cosine_palette",[0.;2]).unwrap();
        let noise=g.add("screenshaver.noise.simplex_gradient_noise_2d",[0.;2]).unwrap();
        g.connect(noise,0,p,0).unwrap();g.connect(p,0,out,0).unwrap();
        for (graph,strategy) in [(g,"numeric_parameter_snapshot_v2"),(coverage_pointwise_fixture(),"pointwise_capture_fusion_v1"),(coverage_shared_capture_fixture().0,"equivalent_capture_sharing_v1")]{
            let report=benchmark_optimized(&mut preview,&graph,coverage_settings()).unwrap();
            println!("COVERAGE_GPU {strategy}: selected={} status={} identical={} A={} B={} attempts={}",report["strategy"],report["status"],report["identical_sampled_rgba"],report["a"]["gpu"]["median_ns"],report["b"]["gpu"]["median_ns"],report["attempts"]);
            assert!(report["strategy"]==strategy|| (strategy=="numeric_parameter_snapshot_v2"&&report["strategy"]=="neutral_value_snapshot_v1"),"{report}");
            assert!(matches!(report["status"].as_str(),Some("improvement_available"|"no_meaningful_improvement"|"visual_mismatch")),"{report}");
            if strategy=="equivalent_capture_sharing_v1"{assert_eq!(report["identical_sampled_rgba"],true,"{report}")}
        }
        preview.destroy();
    }


    fn spiro_mosaic_fixture()->Graph{
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();
        let out=g.nodes[0].id;
        let spiro=g.add("screenshaver.geometry.spirographic_gear_curve_field_3d",[0.;2]).unwrap();
        let fold=g.add("screenshaver.patterns.poincare_disk_tiling_2d",[0.;2]).unwrap();
        g.connect(fold,3,spiro,3).unwrap();g.connect(spiro,1,out,0).unwrap();
        let mut wire=crate::maker::graph_to_wire(&g);
        for n in wire["nodes"].as_array_mut().unwrap(){
            if n["id"]==spiro{
                n["id"]=serde_json::json!(74);
                n["parameters"]=serde_json::json!({"family":0.0,"fixed_teeth":60.0,"rolling_teeth":24.0,"radius":0.43,"pen_count":2.0,"offset":1.12,"offset_step":-0.24,"pen_step":22.0,"pen_rpm":0.0,"offset_mod":0.0,"tilt":50.0,"tilt_mod":18.0,"tilt_lobes":1.0,"lift":0.14,"lift_lobes":2.0,"shape_speed":0.08,"pulse":0.0,"pulse_rate":0.2,"trace_mode":0.0,"trace_speed":0.15,"trail_length":0.5,"segments":32.0,"tube":0.0055,"tube_scale":0.78,"tube_pulse":0.0,"angle_x":24.0,"angle_y":-18.0,"angle_z":0.0,"rpm_x":1.0,"rpm_y":-1.5,"rpm_z":2.0,"palette_cycles":2.0,"palette_speed":0.035,"c0":[0.10786161,0.08329439,0.6335934],"c1":[0.034670115,0.6878389,0.02535975],"c2":[0.5792087,0.06665985,0.027060509],"c3":[0.050685167,0.6450984,0.7567909],"glow":0.43166667,"glow_width":0.01508631});
            }else if n["id"]==fold{
                n["id"]=serde_json::json!(83);
                n["parameters"]=serde_json::json!({"radius":1.2,"preset":0.0,"p_order":7.0,"q_order":3.0,"display":0.0,"iterations":22.0,"spin":0.035713196,"stroke":4.0,"interior":[0.3670523,0.09917993,0.7283606],"accent":[0.38034195,0.24860229,0.10968578],"ink":[0.17133829,0.12989265,0.55675125],"background":[0.36831343,0.20316923,0.744165]});
            }
        }
        for c in wire["connections"].as_array_mut().unwrap(){
            for key in ["from","to"]{
                if c[key]==spiro{c[key]=serde_json::json!(74);}
                else if c[key]==fold{c[key]=serde_json::json!(83);}
            }
        }
        crate::maker::graph_from_wire(&wire).unwrap()
    }
    #[test]
    fn explicit_curve_variants_preserve_graph_and_portable_exports(){
        let g=spiro_mosaic_fixture();
        let a=crate::maker_compiler::fragment_source(&g).unwrap();
        let settings=BenchmarkSettings{width:REVIEW_WIDTH,height:REVIEW_HEIGHT,time:0.0};
        let pa=benchmark_plan(&g,&a,settings).unwrap();
        assert_eq!(pa.kind,"single_pass");
        let before=crate::maker::graph_to_wire(&g);
        let (projection,b,strategy,_,_)=prepare_alternative(&g,&a,&pa,settings).unwrap();
        assert_eq!(strategy,"procedural_curve_cache_v1");
        assert_eq!(crate::maker::graph_to_wire(&projection),before);
        assert_eq!(benchmark_plan(&g,&b,settings).unwrap().fixed_capture_pixels,516);
        assert!(b.contains("texelFetch(iChannel0,ivec2(s+1,pen),0).xyz"));
        assert!(b.contains("maker_sg3_z(maker_sg3_point(c,u1,b),spin)"));
        let (_,errors)=crate::preprocess_shader::analyze_native_shader(&b);
        assert!(errors.is_empty(),"{errors:?}");
        let mut accepted=g.clone();accepted.optimization_plan=Some(test_plan(&g));
        for format in [crate::maker_compiler::ExportFormat::Shadertoy,crate::maker_compiler::ExportFormat::Isf,
            crate::maker_compiler::ExportFormat::Sandbox]{
            assert_eq!(crate::maker_compiler::fragment_source_for_file_export(&g,"",format).unwrap(),
                crate::maker_compiler::fragment_source_for_file_export(&accepted,"",format).unwrap());
        }
        assert!(crate::maker_compiler::fragment_source_for_file_export(&accepted,"",crate::maker_compiler::ExportFormat::Native)
            .unwrap().contains("maker_geom_ready(ivec2(129,4))"));
        let (_,sample,kind,_,_)=prepare_selected_alternative(&g,&a,&pa,settings,"curve_sampling_v1").unwrap();
        assert_eq!(kind,"curve_sampling_v1");assert!(sample.contains("c.steps=max(24,c.steps-c.steps/8)"));
        assert!(!sample.contains("maker_geom_ready"));assert_eq!(crate::maker::graph_to_wire(&g),before);
        let mut plan=test_plan(&g);
        plan.strategy=kind.into();plan.source_b_sha256=fingerprint(sample.as_bytes());
        plan.plan_b_sha256=value_sha(&serde_json::json!(benchmark_plan(&g,&sample,settings).unwrap()));
        accepted.optimization_plan=Some(plan.clone());
        assert_eq!(restore_plan(&accepted,&plan,None).unwrap().source,sample);
        let native=crate::maker_compiler::fragment_source_for_file_export(&accepted,"",crate::maker_compiler::ExportFormat::Native).unwrap();
        assert!(native.contains("c.steps=max(24,c.steps-c.steps/8)"));
        let changed=crate::maker_compiler::fragment_source(&accepted).unwrap();
        assert_eq!(changed,a,"ordinary preview must ignore saved optimization without the explicit variant");
    }
    #[test]
    fn explicit_spiro_2d_cache_and_sampling_and_eligibility(){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let out=g.nodes[0].id;
        let n=g.add("screenshaver.geometry.spirographic_gear_curve_field_2d",[0.;2]).unwrap();
        g.connect(n,0,out,0).unwrap();
        g.node_mut(n).unwrap().parameters.insert("samples".into(),serde_json::json!(96.0));
        let a=crate::maker_compiler::fragment_source(&g).unwrap();
        let b=crate::maker_compiler::explicit_curve_alternative(&g,&a,true).unwrap().unwrap();
        assert!(b.contains("maker_geom_ready(ivec2(193,4))"));
        assert!(b.contains("texelFetch(iChannel0,ivec2(s+1,pen),0).xy"));
        let sample=crate::maker_compiler::explicit_curve_alternative(&g,&a,false).unwrap().unwrap();
        assert!(sample.contains("steps=max(24,steps-steps/8)"));
        let (_,errors)=crate::preprocess_shader::analyze_native_shader(&b);
        assert!(errors.is_empty(),"{errors:?}");
        let time=g.add("screenshaver.animation.looping_time_controller",[0.;2]).unwrap();
        g.connect(time,0,n,2).unwrap();
        let wired=crate::maker_compiler::fragment_source(&g).unwrap();
        assert!(crate::maker_compiler::explicit_curve_alternative(&g,&wired,true).unwrap().is_none());
        assert!(crate::maker_compiler::explicit_curve_alternative(&g,&wired,false).unwrap().is_none());
    }
    #[test]
    #[ignore="requires actual OpenGL 3.3 context"]
    fn explicit_curve_variants_offscreen(){
        let g=spiro_mosaic_fixture();
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let window=video.window("Maker curve variants",320,200).hidden().opengl().build().unwrap();
        let _context=window.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let mut preview=Preview::new().unwrap();
        let settings=BenchmarkSettings{width:REVIEW_WIDTH,height:REVIEW_HEIGHT,time:0.0};
        let mut planar=Graph::blank();let out=planar.nodes[0].id;
        let n=planar.add("screenshaver.geometry.spirographic_gear_curve_field_2d",[0.;2]).unwrap();
        planar.connect(n,0,out,0).unwrap();
        planar.node_mut(n).unwrap().parameters.insert("samples".into(),serde_json::json!(96.0));
        for (label,graph) in [("mosaic",g),("planar",planar)]{
            for rule in ["procedural_curve_cache_v1","curve_sampling_v1"]{
                let report=benchmark_optimized_attempt(&mut preview,&graph,settings,true,Some(rule)).unwrap();
                println!("CURVE {label} {rule}: status={} reason={} visual={} A={} B={} comparisons={} confirmed={}",
                    report["status"],report["reason"],report["visual_review"],report["a"]["gpu"]["median_ns"],
                    report["b"]["gpu"]["median_ns"],report["comparisons"],report["confirmation"]["meaningful_gain"]);
                assert_eq!(report["strategy"],rule,"{report}");
                assert!(matches!(report["status"].as_str(),Some("improvement_available"|"no_meaningful_improvement"|"visual_mismatch")),"{report}");
                if report["status"]=="improvement_available"{
                    let alternative=validated_alternative(&graph,settings,&report).unwrap();
                    assert_eq!(restore_plan(&graph,&alternative.plan,renderer_fingerprint().as_deref()).unwrap().source,alternative.source);
                }
            }
        }
        preview.destroy();
    }
    #[test]
    #[ignore="requires actual OpenGL 3.3 context"]
    fn spiro_mosaic_offscreen_reports_reviewable_numeric_differences(){
        let graph=spiro_mosaic_fixture();
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
        let window=video.window("Maker Spiro Mosaic comparison",320,200).hidden().opengl().build().unwrap();
        let _context=window.gl_create_context().unwrap();
        gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let mut preview=Preview::new().unwrap();
        let settings=BenchmarkSettings{width:REVIEW_WIDTH,height:REVIEW_HEIGHT,time:0.0};
        let before=crate::maker::graph_to_wire(&graph);
        // Exercise the real worker's primary strategy and validation path.
        // Performance and exact pixel counts are driver dependent.
        let report=benchmark_optimized_attempt(&mut preview,&graph,settings,true,Some("numeric_parameter_snapshot_v2")).unwrap();
        println!("SPIRO_MOSAIC status={} strategy={} visual={} A={} B={} comparisons={} confirmation={}",
            report["status"],report["strategy"],report["visual_review"],report["a"]["gpu"]["median_ns"],
            report["b"]["gpu"]["median_ns"],report["comparisons"],report["confirmation"]["meaningful_gain"]);
        assert_eq!(report["strategy"],"numeric_parameter_snapshot_v2","{report}");
        let pixels:Vec<PixelComparison>=serde_json::from_value(report["comparisons"].clone()).unwrap();
        let classification=classify_comparison("numeric_parameter_snapshot_v2",pixels.iter(),(REVIEW_WIDTH*REVIEW_HEIGHT) as u64);
        if classification.is_some() && report["visual_review"]!=serde_json::Value::Null{
            assert_ne!(report["status"],"visual_mismatch");
            assert_eq!(report["visual_review"],serde_json::json!(classification));
        }
        if report["status"]=="improvement_available"{
            let variant=validated_alternative(&graph,settings,&report).unwrap();
            assert_eq!(restore_plan(&graph,&variant.plan,renderer_fingerprint().as_deref()).unwrap().source,variant.source);
            for i in 0..5{
                let a=decode_review_pixels(report["review_frames"]["a"][i].as_str().unwrap()).unwrap();
                let b=decode_review_pixels(report["review_frames"]["b"][i].as_str().unwrap()).unwrap();
                verify_review_frame(&report,i,&a,&b).unwrap();
            }
        }else{
            assert!(matches!(report["status"].as_str(),Some("no_meaningful_improvement"|"visual_mismatch")),"{report}");
        }
        assert_eq!(crate::maker::graph_to_wire(&graph),before);
        preview.destroy();
    }
}
