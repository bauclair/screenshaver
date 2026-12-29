//! Batch 5: transient review, persisted plan, and cached revalidation.
use crate::maker::optimizer::{self,AcceptedPlan,BenchmarkSettings,ValidatedAlternative};
use crate::maker_graph::Graph;
use std::time::Instant;
use super::{maker_text,EditHistory,commit_optimization};

pub(crate) struct OptimizationJob {
    pub id:u64,
    pub epoch:u64,
    pub graph:Graph,
    pub settings:BenchmarkSettings,
}
struct Target {
    id:u64,
    epoch:u64,
    identity:serde_json::Value,
}
struct Pending {
    graph:Graph,
    settings:BenchmarkSettings,
    dispatched:bool,
}
struct Review {
    alternative:ValidatedAlternative,
    textures:[Vec<egui::TextureHandle>;2],
    times:[f32;5],
    started:Instant,
    show_b:bool,
    timing:String,
    visual_notice:Option<String>,
}
#[derive(Default)]
pub(crate) struct OptimizationUi {
    next_id:u64,
    target:Option<Target>,
    pending:Option<Pending>,
    review:Option<Review>,
    accepted:Option<ValidatedAlternative>,
    // Session-only permission; never restored from a saved optimization plan.
    recovery_authorized:bool,
    // Cache includes the exact render identity and plan; no recompile or
    // GPU work per UI frame. Keep negative results cached as well.
    checked:Option<(AcceptedPlan,serde_json::Value)>,
    inactive_reason:bool,
    notice:Option<String>,
    dialog_open:bool,
    dialog_name:Option<String>,
}

impl OptimizationUi {
    pub fn begin(&mut self,epoch:u64,graph:&Graph,name:String,time:f32){
        self.clear();
        self.dialog_open=true;
        self.dialog_name=Some(name.clone());
        crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] requested epoch={epoch} shader={name}"));
        // Normalize once using the same catalog and worker wire representation.
        // Refuse silent changes, such as a legacy parameter migration.
        let normalized=crate::maker::graph_from_wire(&crate::maker::graph_to_wire(graph));
        let normalized=match normalized {
            Ok(g) if crate::maker_preview::identity(&g)==crate::maker_preview::identity(graph)=>g,
            Ok(_)=>{
                self.notice=Some(maker_text("maker.optimize.invalid","Optimization identity or validation failed; original retained."));
                crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] rejected: graph changed during worker normalization"));
                return
            },
            Err(reason)=>{
                self.notice=Some(maker_text("maker.optimize.invalid","Optimization identity or validation failed; original retained."));
                crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] graph normalization failed: {reason}"));
                return
            },
        };
        if crate::maker_preview::uses_native_raster(&normalized){
            self.notice=Some(maker_text("maker.optimize.raster","Native raster preview is not covered by this comparison; original retained."));
            crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] rejected: native raster path"));
            return
        }
        self.next_id=self.next_id.wrapping_add(1);
        self.target=Some(Target{id:self.next_id,epoch,identity:optimizer::authored_identity(graph)});
        self.pending=Some(Pending{graph:normalized,settings:BenchmarkSettings{
            width:optimizer::REVIEW_WIDTH,height:optimizer::REVIEW_HEIGHT,time:time.clamp(0.0,100000.0)
        },dispatched:false});
        crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] queued epoch={epoch} id={}",self.next_id));
    }
    pub fn start_failed(&mut self,name:String,reason:&str){
        self.clear();
        self.dialog_open=true;self.dialog_name=Some(name);
        self.notice=Some(maker_text("maker.optimize.invalid","Optimization identity or validation failed; original retained."));
        crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] candidate reconstruction failed: {reason}"));
    }
    pub fn dialog_open(&self)->bool{self.dialog_open}
    pub fn progress_text(&self)->Option<String>{
        if let Some(p)=self.pending.as_ref(){
            return Some(if p.dispatched{
                maker_text("maker.optimize.running","Optimizing shader (bounded GPU benchmark)...")
            }else{maker_text("maker.optimize.queued","Waiting for current GPU work to finish...")})
        }
        if self.review.is_some(){return Some(maker_text("maker.optimize.compare","Optimization A/B comparison"))}
        self.notice.clone()
    }
    pub fn discard(&mut self){self.clear();}
    fn clear(&mut self){
        self.target=None;self.pending=None;self.review=None;self.accepted=None;self.recovery_authorized=false;self.checked=None;self.inactive_reason=false;self.notice=None;self.dialog_open=false;self.dialog_name=None;
    }
    pub fn invalidate(&mut self,epoch:u64,graph:&Graph,active:bool){
        if !active {self.revoke_recovery();}
        if self.target.as_ref().is_some_and(|t|!active || t.epoch!=epoch || t.identity!=optimizer::authored_identity(graph)){
            let was_open=self.dialog_open;let name=self.dialog_name.clone();
            crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] invalidated epoch={epoch} active={active}"));
            self.clear();
            self.dialog_open=was_open;self.dialog_name=name;
            self.notice=Some(maker_text("maker.optimize.stale","Shader or project changed; optimization discarded."));
        }
    }
    pub fn waiting(&self)->bool{self.pending.is_some()}
    pub fn reviewing(&self)->bool{self.review.is_some()}
    pub fn accepted(&self)->Option<&ValidatedAlternative>{self.accepted.as_ref()}
    pub fn recovery_allowed(&self)->bool{self.recovery_authorized && self.accepted.is_some()}
    pub fn revoke_recovery(&mut self){self.recovery_authorized=false;}
    fn accept_validated(&mut self,graph:&Graph,alternative:ValidatedAlternative){
        self.checked=Some((alternative.plan.clone(),optimizer::authored_identity(graph)));
        self.accepted=Some(alternative);
        self.recovery_authorized=true;
        self.inactive_reason=false;
    }
    pub fn sync_plan(&mut self,graph:&Graph){
        let Some(plan)=graph.optimization_plan.as_ref() else {
            self.accepted=None;self.revoke_recovery();self.checked=None;self.inactive_reason=false;return
        };
        let identity=optimizer::authored_identity(graph);
        if self.checked.as_ref().is_some_and(|(p,key)|p==plan && *key==identity){return}
        self.revoke_recovery();
        self.checked=Some((plan.clone(),identity));
        self.accepted=None;
        self.inactive_reason=false;
        match optimizer::live_plan(graph){
            Ok(variant)=>self.accepted=variant,
            Err(reason)=>{
                self.inactive_reason=true;
                crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] Stored plan inactive: {reason}"));
            }
        }
    }

    pub fn pending_id(&self)->Option<(u64,u64)>{
        self.pending.as_ref()?;
        self.target.as_ref().map(|t|(t.epoch,t.id))
    }
    pub fn take_job(&mut self)->Option<OptimizationJob>{
        let t=self.target.as_ref()?;
        let p=self.pending.as_mut()?;
        if p.dispatched{return None}
        p.dispatched=true;
        crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] dispatch epoch={} id={}",t.epoch,t.id));
        Some(OptimizationJob{id:t.id,epoch:t.epoch,graph:p.graph.clone(),settings:p.settings})
    }
    pub fn receive(&mut self,epoch:u64,id:u64,result:Result<serde_json::Value,String>,ctx:&egui::Context){
        if self.pending_id()!=Some((epoch,id)){return}
        let Some(p)=self.pending.take() else{return};
        crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] reply epoch={epoch} id={id}"));
        let report=match result {
            Ok(report)=>report,
            Err(reason)=>{
                crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] {reason}"));
                self.target=None;
                self.notice=Some(maker_text("maker.optimize.failed","Optimization failed or timed out; original retained."));
                return
            }
        };
        if report["status"]!="improvement_available"{
            let notice=match report["status"].as_str(){
                Some("no_applicable_rule")=>maker_text("maker.optimize.no_rule","No applicable optimization found; original retained."),
                Some("no_meaningful_improvement")=>maker_text("maker.optimize.no_gain","No repeat-confirmed GPU improvement; original retained."),
                Some("visual_mismatch")=>maker_text("maker.optimize.mismatch","Sampled differences exceed review limits or repeated frames differ; original retained."),
                Some("deferred")=>maker_text("maker.optimize.deferred","Optimization deferred by compatibility or safety checks; original retained."),
                _=>maker_text("maker.optimize.invalid","Optimization identity or validation failed; original retained."),
            };
            crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] {}: {}",report["status"],report["reason"]));
            self.target=None;
            self.notice=Some(notice);
            return
        }
        match build_review(&p.graph,p.settings,&report,ctx,id){
            Ok(review)=>{
                self.review=Some(review);
                crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] A/B review ready epoch={epoch} id={id}"));
            },
            Err(reason)=>{
                crate::maker::operational_log(format_args!("[MAKER OPTIMIZE] review rejected: {reason}"));
                self.target=None;
                self.notice=Some(maker_text("maker.optimize.invalid","Optimization identity or validation failed; original retained."));
            }
        }
    }
    pub fn fallback(&mut self,graph:&mut Graph,history:&mut EditHistory){
        self.revoke_recovery();
        if self.accepted.take().is_some(){
            // Do not repeatedly retry a failed live implementation. The
            // normal undo stack makes the removal visible and reversible.
            commit_optimization(graph,history,None);
            self.target=None;self.checked=None;self.inactive_reason=false;
            self.notice=Some(maker_text("maker.optimize.live_failed","Optimized live preview could not render safely; original restored."));
        }
    }
    // A request always owns a foreground dialog, including immediate
    // eligibility/reconstruction failures. It cannot be hidden by the
    // preview panel's resize constraints or adaptive-resolution status.
    pub fn show_dialog(&mut self,ctx:&egui::Context,graph:&mut Graph,history:&mut EditHistory){
        if !self.dialog_open{return}
        let name=self.dialog_name.clone();
        let dialog=egui::Modal::new(egui::Id::new("maker_shader_optimization_dialog")).show(ctx,|ui|{
            let available=ctx.content_rect().size();
            let width=(available.x-48.0).clamp(1.0,680.0);
            ui.set_width(width);
            ui.heading(maker_text("maker.optimize.compare","Optimization A/B comparison"));
            if let Some(name)=name.as_ref(){ui.label(name);}
            let max_height=(available.y-110.0).max(1.0);
            egui::ScrollArea::vertical().max_height(max_height).show(ui,|ui|{
                if let Some(notice)=self.notice.as_ref(){ui.label(notice);}
                if self.pending.is_some() || self.review.is_some(){
                    self.draw_workflow(ui,graph,history);
                }else if ui.button(maker_text("maker.ui.7d9eb7acb13e","Close")).clicked(){
                    self.dialog_open=false;
                }
            });
        });
        // Escape/backdrop are safe cancellation, not an implicit Keep
        // Original. A previously accepted plan must remain intact.
        if self.dialog_open && dialog.should_close(){
            if self.waiting()||self.reviewing(){
                self.clear();
                self.notice=Some(maker_text("maker.optimize.cancelled","Optimization cancelled; original retained."));
            }else{self.dialog_open=false;}
        }
    }

    fn draw_workflow(&mut self,ui:&mut egui::Ui,graph:&mut Graph,history:&mut EditHistory){
        if self.pending.is_some(){
            ui.horizontal(|ui|{
                ui.spinner();
                ui.label(if self.pending.as_ref().is_some_and(|p|p.dispatched){
                    maker_text("maker.optimize.running","Optimizing shader (bounded GPU benchmark)...")
                }else{maker_text("maker.optimize.queued","Waiting for current GPU work to finish...")});
                if ui.button(maker_text("maker.optimize.cancel","Cancel")).clicked(){
                    self.clear();
                    self.notice=Some(maker_text("maker.optimize.cancelled","Optimization cancelled; original retained."));
                }
            });
            return
        }
        if let Some(review)=self.review.as_mut(){
            let mut accept=false;
            let mut keep=false;
            ui.horizontal_wrapped(|ui|{
                ui.selectable_value(&mut review.show_b,false,maker_text("maker.optimize.a","A · Original"));
                ui.selectable_value(&mut review.show_b,true,maker_text("maker.optimize.b","B · Optimized"));
                accept=ui.button(maker_text("maker.optimize.accept","Accept Optimized")).clicked();
                keep=ui.button(maker_text("maker.optimize.keep","Keep Original")).clicked();
            });
            ui.small(&review.timing);
            // Both sides replay the exact same five sampled times, including
            // the last time for two seconds. Switching never resets the clock.
            let elapsed=review.started.elapsed().as_secs_f32()%12.0;
            let idx=review.times.iter().rposition(|&t|t-review.times[0]<=elapsed).unwrap_or(0);
            let sample=if review.alternative.plan.visual_review==optimizer::VisualReview::Bounded{
                maker_text("maker.optimize.sample_bounded","Matched samples · 192×108 · Time {0} s · small visual differences")
            }else{
                maker_text("maker.optimize.sample","Matched samples · 192×108 · Time {0} s · exact RGBA at five tested times")
            };
            ui.small(sample.replace("{0}",&format!("{:.2}",review.times[idx])));
            if let Some(notice)=&review.visual_notice{ui.label(notice);}
            let width=ui.available_width().min((ui.ctx().content_rect().height()*0.50)*16.0/9.0);
            if width>1.0 {
                let space=egui::vec2(ui.available_width(),width*9.0/16.0);
                let height=width*9.0/16.0;
                let (rect,_)=ui.allocate_exact_size(egui::vec2(space.x,height),egui::Sense::hover());
                let image=egui::Rect::from_center_size(rect.center(),egui::vec2(width,height));
                ui.painter().image(review.textures[usize::from(review.show_b)][idx].id(),image,
                    egui::Rect::from_min_max(egui::Pos2::ZERO,egui::pos2(1.0,1.0)),egui::Color32::WHITE);
            }
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
            if accept {
                if let Some(review)=self.review.take(){
                    // Exact graph and live renderer must still match at the
                    // point of explicit acceptance, not merely at reply time.
                    let plan=review.alternative.plan.clone();
                    if plan.matches_graph(graph) && optimizer::live_plan_for_accept(graph,&plan).is_ok(){
                        commit_optimization(graph,history,Some(plan.clone()));
                        self.accept_validated(graph,review.alternative);
                        self.notice=Some(maker_text("maker.optimize.persisted","Optimization accepted. Save the project to retain it."));
                        self.dialog_open=false;
                    }else{
                        self.notice=Some(maker_text("maker.optimize.invalid","Optimization identity or validation failed; original retained."));
                    }
                }
                self.target=None;
            } else if keep{
                commit_optimization(graph,history,None);
                self.clear();
                self.notice=Some(maker_text("maker.optimize.kept","Original retained."));
            }
        }
    }
    // Persisted controls remain in the ordinary preview; transient progress
    // and decisions belong exclusively to the foreground dialog.
    pub fn draw_inline(&mut self,ui:&mut egui::Ui,graph:&mut Graph,history:&mut EditHistory){
        if self.dialog_open{return}
        if let Some(notice)=self.notice.as_ref(){ui.small(notice);}
        if graph.optimization_plan.is_some(){
            if self.inactive_reason{
                ui.small(maker_text("maker.optimize.inactive","Stored optimization is no longer applicable; rendering the original."));
            }else if self.accepted.is_some(){
                ui.small(maker_text("maker.optimize.active","Accepted optimization active."));
            }
            if ui.small_button(maker_text("maker.optimize.keep","Keep Original")).clicked(){
                commit_optimization(graph,history,None);
                self.clear();
                self.notice=Some(maker_text("maker.optimize.kept","Original retained."));
            }
        }
    }
}

fn build_review(graph:&Graph,settings:BenchmarkSettings,report:&serde_json::Value,ctx:&egui::Context,id:u64)->Result<Review,String>{
    let alternative=optimizer::validated_alternative(graph,settings,report)?;
    optimizer::live_plan_for_accept(graph,&alternative.plan)?;
    let mut textures:[Vec<egui::TextureHandle>;2]=[Vec::new(),Vec::new()];
    let mut original_pixels=Vec::new();
    let width=optimizer::REVIEW_WIDTH as usize;
    let height=optimizer::REVIEW_HEIGHT as usize;
    for (side,key) in ["a","b"].into_iter().enumerate(){
        let frames=report["review_frames"][key].as_array().ok_or("Missing comparison frames")?;
        if frames.len()!=5{return Err("Incomplete comparison frames".into())}
        for (idx,frame) in frames.iter().enumerate(){
            let bytes=optimizer::decode_review_pixels(frame.as_str().ok_or("Invalid comparison frame")?)?;
            if side==0{original_pixels.push(bytes.clone());}
            else{optimizer::verify_review_frame(report,idx,&original_pixels[idx],&bytes)?;}
            // The worker already converted GL readback to top-down RGBA.
            let rgba=bytes;
            textures[side].push(ctx.load_texture(format!("maker_optimization_{id}_{side}_{idx}"),
                egui::ColorImage::from_rgba_unmultiplied([width,height],&rgba),egui::TextureOptions::LINEAR));
        }
    }
    let median=|record:&serde_json::Value|record["gpu"]["median_ns"].as_u64().filter(|&v|v>0).ok_or("Missing GPU median");
    let a=median(&report["a"])?;
    let b=median(&report["b"])?;
    let ar=median(&report["confirmation"]["a"])?;
    let br=median(&report["confirmation"]["b"])?;
    if b>=a || br>=ar{return Err("Invalid improvement timing".into())}
    let timing=maker_text("maker.optimize.timing","GPU median A: {0} ms · B: {1} ms ({2}% less GPU time; {5}× speedup) · Repeat B/A: {3} / {4} ms")
        .replace("{0}",&format!("{:.3}",a as f64/1e6)).replace("{1}",&format!("{:.3}",b as f64/1e6))
        .replace("{2}",&format!("{:.1}",100.0*(a-b) as f64/a as f64))
        .replace("{3}",&format!("{:.3}",br as f64/1e6)).replace("{4}",&format!("{:.3}",ar as f64/1e6))
        .replace("{5}",&format!("{:.2}",a as f64/b as f64));
    let visual_notice=if alternative.plan.visual_review==optimizer::VisualReview::Bounded{
        let (changed,peak)=optimizer::review_difference_summary(report)?;
        Some(maker_text("maker.optimize.bounded_notice","Small reproducible differences: up to {0}% of pixels changed; peak channel difference {1}/255. Inspect A and B before accepting.")
            .replace("{0}",&format!("{changed:.3}")).replace("{1}",&peak.to_string()))
    }else{None};
    Ok(Review{alternative,textures,times:settings.sample_times(),started:Instant::now(),show_b:false,timing,visual_notice})
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn maker_optimization_batch4_stale_or_cancelled_targets_cannot_receive(){
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let noise=graph.add("screenshaver.noise.fbm_2d",[0.0;2]).unwrap();
        let mut state=OptimizationUi::default();
        state.begin(16,&graph,"candidate".into(),1.0);
        let job=state.take_job().unwrap();
        assert!(state.take_job().is_none());
        graph.node_mut(noise).unwrap().pos=[123.0,456.0];
        state.invalidate(16,&graph,true);
        assert_eq!(state.pending_id(),Some((16,job.id)));
        state.invalidate(17,&graph,true);
        assert_eq!(state.pending_id(),None);
        state.receive(job.epoch,job.id,Err("late".into()),&egui::Context::default());
        assert!(state.accepted().is_none() && !state.reviewing());
        state.begin(17,&graph,"other".into(),1.0);
        let new_job=state.take_job().unwrap();
        assert_ne!(job.id,new_job.id);
        state.receive(job.epoch,job.id,Err("late".into()),&egui::Context::default());
        assert_eq!(state.pending_id(),Some((17,new_job.id)));
        graph.node_mut(noise).unwrap().parameters.insert("octaves".into(),serde_json::json!(1));
        state.invalidate(17,&graph,true);
        assert_eq!(state.pending_id(),None);
        state.clear();
        assert_eq!(state.pending_id(),None);
    }
    #[test]
    fn maker_optimization_batch4_frame_size_and_encoding_fail_closed(){
        assert!(optimizer::decode_review_pixels("00").is_err());
        let valid="ab".repeat((optimizer::REVIEW_WIDTH*optimizer::REVIEW_HEIGHT*4) as usize);
        assert!(optimizer::decode_review_pixels(&valid).unwrap().iter().all(|&x|x==0xab));
        assert!(optimizer::decode_review_pixels(&valid.replacen("ab","zz",1)).is_err());
    }
    #[test]
    fn optimization_dialog_shows_queued_running_and_every_terminal_outcome(){
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let noise=graph.add("screenshaver.noise.fbm_2d",[0.0;2]).unwrap();
        let palette=graph.add("screenshaver.color.linear_rgb_gradient",[0.0;2]).unwrap();
        let out=graph.nodes[0].id;
        graph.connect(noise,0,palette,0).unwrap();graph.connect(palette,0,out,0).unwrap();
        let mut history=EditHistory::default();
        let mut state=OptimizationUi::default();
        let ctx=egui::Context::default();
        fn contains_text(shape:&egui::Shape,text:&str)->bool{
            match shape{
                egui::Shape::Text(s)=>s.galley.job.text.contains(text),
                egui::Shape::Vec(s)=>s.iter().any(|s|contains_text(s,text)),
                _=>false
            }
        }
        let mut seconds=0.0;
        let mut show=|state:&mut OptimizationUi,graph:&mut Graph,expected:&[String]|{
            let mut visible=vec![false;expected.len()];
            // Area sizing/fade can require several UI passes. Test actual
            // foreground paint output, not just state field values.
            for _ in 0..3 {
                seconds+=0.1;
                let output=ctx.run(egui::RawInput{
                    screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1024.,768.))),
                    time:Some(seconds),..Default::default()
                },|ctx|{state.show_dialog(ctx,graph,&mut history);});
                for (i,text) in expected.iter().enumerate(){
                    visible[i]|=output.shapes.iter().any(|s|contains_text(&s.shape,text));
                }
            }
            assert!(visible.iter().all(|&v|v),"expected {:?}, found {:?}",expected,visible);
        };
        state.begin(1,&graph,"test candidate".into(),0.0);
        assert!(state.dialog_open());
        assert!(!state.recovery_allowed());
        show(&mut state,&mut graph,&[maker_text("maker.optimize.queued","Waiting for current GPU work to finish...")]);
        let job=state.take_job().unwrap();
        show(&mut state,&mut graph,&[maker_text("maker.optimize.running","Optimizing shader (bounded GPU benchmark)...")]);
        state.receive(job.epoch,job.id,Err("transport failed".into()),&ctx);
        show(&mut state,&mut graph,&[maker_text("maker.optimize.failed","Optimization failed or timed out; original retained.")]);
        for (status,key,fallback) in [
            ("no_applicable_rule","maker.optimize.no_rule","No applicable optimization found; original retained."),
            ("no_meaningful_improvement","maker.optimize.no_gain","No repeat-confirmed GPU improvement; original retained."),
            ("visual_mismatch","maker.optimize.mismatch","Sampled differences exceed review limits or repeated frames differ; original retained."),
            ("deferred","maker.optimize.deferred","Optimization deferred by compatibility or safety checks; original retained."),
        ]{
            state.begin(1,&graph,"test candidate".into(),0.0);
            let job=state.take_job().unwrap();
            state.receive(job.epoch,job.id,Ok(serde_json::json!({"status":status})),&ctx);
            assert!(state.dialog_open()&&!state.waiting());
            assert!(!state.recovery_allowed());
            show(&mut state,&mut graph,&[maker_text(key,fallback)]);
        }
        // Immediate graph reconstruction failure never dispatches a worker.
        state.start_failed("test candidate".into(),"missing graph");
        assert!(state.dialog_open()&&state.take_job().is_none());
        show(&mut state,&mut graph,&[maker_text("maker.optimize.invalid","Optimization identity or validation failed; original retained.")]);
        // Synthetic already-validated alternative exercises the actual A/B
        // controls without claiming GPU timing or measured equivalence.
        let plan=optimizer::test_plan(&graph);
        let alternative=optimizer::restore_plan(&graph,&plan,None).unwrap();
        state.begin(1,&graph,"test candidate".into(),0.0);state.pending=None;
        let texture=ctx.load_texture("synthetic review sample",egui::ColorImage::filled([2,2],egui::Color32::BLACK),egui::TextureOptions::LINEAR);
        state.review=Some(Review{alternative,textures:[vec![texture.clone();5],vec![texture;5]],times:[0.,2.,4.,6.,8.],started:Instant::now(),show_b:false,timing:"Synthetic timing".into(),visual_notice:None});
        show(&mut state,&mut graph,&[
            maker_text("maker.optimize.a","A · Original"),maker_text("maker.optimize.b","B · Optimized"),
            maker_text("maker.optimize.accept","Accept Optimized"),maker_text("maker.optimize.keep","Keep Original")
        ]);
        let notice=maker_text("maker.optimize.bounded_notice","Small reproducible differences: up to {0}% of pixels changed; peak channel difference {1}/255. Inspect A and B before accepting.")
            .replace("{0}","0.150").replace("{1}","85");
        let review=state.review.as_mut().unwrap();
        review.alternative.plan.visual_review=optimizer::VisualReview::Bounded;
        review.visual_notice=Some(notice.clone());
        show(&mut state,&mut graph,&[
            maker_text("maker.optimize.sample_bounded","Matched samples · 192×108 · Time {0} s · small visual differences")
                .replace("{0}","0.00"),
            notice,
            maker_text("maker.optimize.accept","Accept Optimized"),
            maker_text("maker.optimize.keep","Keep Original")
        ]);
        state.discard();
        assert!(!state.dialog_open()&&state.pending_id().is_none());
        assert!(graph.optimization_plan.is_none());
    }

    #[test]
    fn recovery_permission_is_session_only_and_requires_explicit_acceptance(){
        let _=crate::maker_library::initialize();
        let mut graph=Graph::blank();
        let noise=graph.add("screenshaver.noise.fbm_2d",[0.0;2]).unwrap();
        let palette=graph.add("screenshaver.color.linear_rgb_gradient",[0.0;2]).unwrap();
        let out=graph.nodes[0].id;
        graph.connect(noise,0,palette,0).unwrap();graph.connect(palette,0,out,0).unwrap();
        let plan=optimizer::test_plan(&graph);
        let mut state=OptimizationUi::default();
        assert!(!state.recovery_allowed());
        state.begin(1,&graph,"candidate".into(),0.0);
        assert!(!state.recovery_allowed());
        // Use the same state transition as a successful explicit Accept
        // Optimized click. The synthetic fixture is not a live GPU proof.
        graph.optimization_plan=Some(plan.clone());
        state.accept_validated(&graph,optimizer::restore_plan(&graph,&plan,None).unwrap());
        assert!(state.recovery_allowed());
        state.sync_plan(&graph);
        assert!(state.recovery_allowed());
        state.invalidate(1,&graph,false);
        assert!(!state.recovery_allowed());
        state.accept_validated(&graph,optimizer::restore_plan(&graph,&plan,None).unwrap());
        state.revoke_recovery();
        assert!(state.accepted().is_some() && !state.recovery_allowed());
        state.sync_plan(&graph);
        assert!(!state.recovery_allowed());
        state.accept_validated(&graph,optimizer::restore_plan(&graph,&plan,None).unwrap());
        graph.optimization_plan=None;
        state.sync_plan(&graph);
        assert!(!state.recovery_allowed());
        graph.optimization_plan=Some(plan.clone());
        state.accept_validated(&graph,optimizer::restore_plan(&graph,&plan,None).unwrap());
        state.discard();
        assert!(!state.recovery_allowed());
        state.sync_plan(&graph);
        assert!(!state.recovery_allowed());
        state.accept_validated(&graph,optimizer::restore_plan(&graph,&plan,None).unwrap());
        state.begin(2,&graph,"next request".into(),0.0);
        assert!(!state.recovery_allowed());
    }

}
