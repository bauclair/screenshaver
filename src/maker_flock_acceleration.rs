//! Optional GPU acceleration for the live Maker preview and fixed-time MP4
//! renderer. The shared portable/export steering shaders are not modified.
use super::{framebuffer_ready, link, texture, uniform_i, uniform_1f, uniform_3f, GravitySettings, SIDE, VERT};
const STEERING: &str = include_str!("../assets/maker/runtime/murmuration/steering.glsl");
const UPDATE_HEAD: &str = include_str!("../assets/maker/runtime/murmuration/update.frag");
const CENTER: &str = include_str!("../assets/maker/runtime/murmuration/batch4/center.frag");
const QUERY: &str = include_str!("../assets/maker/runtime/murmuration/batch4/query.glsl");
const CHECKPOINT: &str = include_str!("../assets/maker/runtime/murmuration/batch4/checkpoint.frag");
const CHECKPOINT_ROWS: i32 = 16;
const CHECKPOINT_INTERVAL: i32 = 30;
const CHECKPOINT_SLOTS: usize = 9;
const MIN_CENTER_COUNT: usize = 512;
const MIN_GRAVITY_COUNT: usize = 64;

// Retain the canonical steering formula in one place. Only replace audited
// scan and prefix-init anchors in a preview-specific copy; any unexpected
// source layout disables the optional optimization, not the original shader.
fn unique_replace(source: &str, old: &str, new: &str) -> Option<String> {
    (source.matches(old).count()==1).then(||source.replacen(old,new,1))
}
// Share the center only for large flocks. A local spatial center was
// evaluated, but measured slower for these moving dense neighborhoods;
// the exact exhaustive neighbor set is intentionally retained.
fn replace_scan(source: &str, neighbor: &str) -> Option<String>{
    let head=format!("    for (int i = 0; i < count; ++i) {{\n        vec3 {neighbor} = flockPosition(i);");
    if source.matches(&head).count()!=1{return None}
    let start=source.find(&head)?;
    let tail=&source[start..];
    let end=tail.find("\n    center /= float(count);")?;
    let original=&tail[..end];
    let shared=unique_replace(original,&format!("        center += {neighbor};\n"),"")?;
    let replacement=format!(r#"
    vec4 sharedCenter=vec4(0.0);
    if(flock_center_ready!=0)sharedCenter=texelFetch(flock_center,ivec2(0),0);
    if(sharedCenter.w>0.5){{
        center=sharedCenter.xyz;
        {shared}
    }}else{{
        {original}
    }}
"#);
    Some(format!("{}{replacement}{}",&source[..start],&tail[end..]))
}
// Replace dynamic indexed insertion and accumulation with seven scalar
// registers. Strict comparisons plus unconditional shifts preserve every
// tie and the exact order of additions in the canonical nearest-seven rule.
fn scalar_nearest(source:&str)->Option<String>{
    let old=r#"    float distances[7];
    int nearest[7];
    for (int k = 0; k < 7; ++k) {
        distances[k] = 1e20;
        nearest[k] = 0;
    }"#;
    let mut scalars=String::new();
    for k in 0..7{scalars.push_str(&format!("    float d{k}=1e20;int n{k}=0;\n"));}
    let source=unique_replace(source,old,&scalars)?;
    let old=r#"        if (d2 >= distances[6]) continue;
        for (int k = 0; k < 7; ++k) {
            if (d2 < distances[k]) {
                for (int j = 6; j > k; --j) {
                    distances[j] = distances[j-1];
                    nearest[j] = nearest[j-1];
                }
                distances[k] = d2;
                nearest[k] = i;
                break;
            }
        }"#;
    // Name the scalar distances nd# to avoid shadowing the original d2.
    let source=(0..7).fold(source,|s,k|s.replace(&format!("float d{k}=1e20"),&format!("float nd{k}=1e20")));
    let mut insertion=String::from("        if (d2 >= nd6) continue;\n");
    for k in 0..7{
        insertion.push_str(&format!("        {}if(d2<nd{k}){{\n",if k==0{""}else{"else "}));
        for j in ((k+1)..7).rev(){insertion.push_str(&format!("            nd{j}=nd{};n{j}=n{};\n",j-1,j-1));}
        insertion.push_str(&format!("            nd{k}=d2;n{k}=i;\n        }}\n"));
    }
    // Both exact scan branches contain the same old insertion.
    if source.matches(old).count()!=2{return None}
    let source=source.replace(old,&insertion);
    let old=r#"    for (int k = 0; k < 7; ++k) {
        alignment += flockVelocity(nearest[k]);
        cohesion += flockPosition(nearest[k]) - position;
    }"#;
    let mut accum=String::new();
    for k in 0..7{accum.push_str(&format!("    alignment += flockVelocity(n{k});\n    cohesion += flockPosition(n{k}) - position;\n"));}
    unique_replace(&source,old,&accum)
}
fn accelerated_update() -> Option<String>{
    let source=replace_scan(STEERING,"neighbor")?;
    let source=replace_scan(&source,"other")?;
    let source=scalar_nearest(&source)?;
    let old="    for (int i = 0; i < steps; ++i) {";
    let new=r#"    int firstStep=0;
    // The CPU selects a conservative earlier prefix; verify it against
    // the actual GPU phase and retain the original fractional final step.
    if(flock_checkpoint_steps>0 && flock_checkpoint_steps<=steps
        && trajectoryTime-float(flock_checkpoint_steps-1)*stepSize>stepSize+0.000001){
        position=texelFetch(flock_checkpoint_position,address(member),0).xyz;
        velocity=texelFetch(flock_checkpoint_velocity,address(member),0).xyz;
        firstStep=flock_checkpoint_steps;
    }
    for (int i = firstStep; i < steps; ++i) {"#;
    let source=unique_replace(&source,old,new)?;
    Some(format!("{UPDATE_HEAD}\n{QUERY}\n{source}"))
}
fn checkpoint_source()->Option<String>{
    let start=STEERING.find("float gravityRandom(")?;
    let end=STEERING.find("void gravitySteer(")?;
    // Use the same seeded initial state and full-step operation as the
    // original integrator. The full steps are separately verified at use.
    Some(format!("{CHECKPOINT}\n{}",&STEERING[start..end]))
}
fn optional_error()->Result<(),String>{
    let error=unsafe{gl::GetError()};
    if error==gl::NO_ERROR{return Ok(())}
    // Drain bounded errors only on a failed optional path before falling
    // back to the original state update.
    unsafe{for _ in 0..16{if gl::GetError()==gl::NO_ERROR{break}}}
    Err(format!("live particle acceleration GL error 0x{error:x}"))
}

#[derive(Default)]
pub(super) struct Accelerator{ update:u32,center:u32,checkpoint:u32 }
impl Drop for Accelerator{
    fn drop(&mut self){unsafe{for p in [self.update,self.center,self.checkpoint]{if p!=0{gl::DeleteProgram(p);}}}}
}
impl Accelerator{
    pub(super) fn new()->Result<Self,String>{
        let mut result=Self::default();
        result.update=link(VERT,&accelerated_update().ok_or("Live particle steering source changed")?)?;
        result.center=link(VERT,CENTER)?;
        result.checkpoint=link(VERT,&checkpoint_source().ok_or("Live gravity source changed")?)?;
        Ok(result)
    }
    pub(super) fn update_program(&self)->u32{self.update}
}
#[derive(Default)]
struct CenterTarget{ texture:u32,fbo:u32 }
impl Drop for CenterTarget{
    fn drop(&mut self){unsafe{gl::DeleteTextures(1,&self.texture);gl::DeleteFramebuffers(1,&self.fbo)}}
}
impl CenterTarget{
    fn new()->Result<Self,String>{
        let mut target=Self::default();
        unsafe{
            gl::GenTextures(1,&mut target.texture);
            gl::GenFramebuffers(1,&mut target.fbo);
            if target.texture==0||target.fbo==0{return Err("Unable to allocate live particle center".into())}
            gl::ActiveTexture(gl::TEXTURE2);
            texture(target.texture,gl::RGBA32F,1,1,gl::NEAREST);
            gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER,target.fbo);
            gl::FramebufferTexture2D(gl::DRAW_FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,target.texture,0);
            gl::DrawBuffers(1,[gl::COLOR_ATTACHMENT0].as_ptr());
        }
        framebuffer_ready()?;optional_error()?;Ok(target)
    }
    fn build(&self,accel:&Accelerator,positions:u32,count:usize,vao:u32)->Result<(),String>{
        unsafe{
            gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER,self.fbo);
            gl::Viewport(0,0,1,1);
            gl::UseProgram(accel.center);
            gl::BindVertexArray(vao);
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D,positions);
            uniform_i(accel.center,"positions",0);
            uniform_i(accel.center,"width",SIDE);
            uniform_i(accel.center,"count",count as i32);
            gl::DrawArrays(gl::TRIANGLES,0,3);
        }
        optional_error()
    }
}
#[derive(Default)]
struct CheckpointTarget{ textures:[u32;2],fbo:u32,valid:bool }
impl Drop for CheckpointTarget{
    fn drop(&mut self){unsafe{gl::DeleteTextures(2,self.textures.as_ptr());gl::DeleteFramebuffers(1,&self.fbo)}}
}
impl CheckpointTarget{
    fn new()->Result<Self,String>{
        let mut target=Self::default();
        unsafe{
            gl::GenTextures(2,target.textures.as_mut_ptr());
            gl::GenFramebuffers(1,&mut target.fbo);
            if target.textures.contains(&0)||target.fbo==0{return Err("Unable to allocate gravity checkpoint".into())}
            gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER,target.fbo);
            gl::ActiveTexture(gl::TEXTURE2);
            for (i,name) in target.textures.into_iter().enumerate(){
                texture(name,gl::RGBA32F,SIDE,CHECKPOINT_ROWS,gl::NEAREST);
                gl::FramebufferTexture2D(gl::DRAW_FRAMEBUFFER,gl::COLOR_ATTACHMENT0+i as u32,gl::TEXTURE_2D,name,0);
            }
            gl::DrawBuffers(2,[gl::COLOR_ATTACHMENT0,gl::COLOR_ATTACHMENT1].as_ptr());
        }
        framebuffer_ready()?;optional_error()?;Ok(target)
    }
    fn build(&mut self,accel:&Accelerator,previous:([u32;2],i32),to:i32,count:usize,seed:u32,settings:&GravitySettings,vao:u32)->Result<(),String>{
        self.valid=false;
        unsafe{
            gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER,self.fbo);
            gl::Viewport(0,0,SIDE,count.div_ceil(SIDE as usize) as i32);
            gl::UseProgram(accel.checkpoint);
            gl::BindVertexArray(vao);
            bind_pair(previous.0);
            uniform_i(accel.checkpoint,"checkpoint_position",2);
            uniform_i(accel.checkpoint,"checkpoint_velocity",3);
            uniform_i(accel.checkpoint,"checkpoint_from",previous.1);
            uniform_i(accel.checkpoint,"checkpoint_to",to);
            uniform_1f(accel.checkpoint,"checkpoint_trajectory",3.0);
            uniform_i(accel.checkpoint,"width",SIDE);
            uniform_i(accel.checkpoint,"count",count as i32);
            uniform_i(accel.checkpoint,"flock_gravity_seed",seed as i32);
            uniform_3f(accel.checkpoint,"flock_gravity_center",settings.center);
            uniform_1f(accel.checkpoint,"flock_gravity_strength",settings.strength);
            uniform_1f(accel.checkpoint,"flock_gravity_softening",settings.softening);
            gl::DrawArrays(gl::TRIANGLES,0,3);
        }
        optional_error()?;self.valid=true;Ok(())
    }
}
fn bind_pair(pair:[u32;2]){
    unsafe{for (i,texture) in pair.into_iter().enumerate(){
        gl::ActiveTexture(gl::TEXTURE2+i as u32);
        gl::BindTexture(gl::TEXTURE_2D,texture);
    }}
}
#[derive(Clone,Copy,PartialEq,Eq)]
struct GravityKey{count:usize,seed:u32,params:[u32;5]}
impl GravityKey{
    fn new(count:usize,seed:u32,settings:&GravitySettings)->Self{
        let [x,y,z]=settings.center;
        Self{count,seed,params:[x,y,z,settings.strength,settings.softening].map(f32::to_bits)}
    }
}
fn requested_checkpoint(time:f32,loop_seconds:f32)->usize{
    // Host selection is only a hint. The GPU verifies the full-step prefix.
    // Leave at least two whole steps before the true final fractional step.
    if !time.is_finite()||!loop_seconds.is_finite()||loop_seconds<=0.0{return 0}
    let cycle=time/loop_seconds;
    let phase=cycle-cycle.floor();
    let t=1.25*(1.0-(6.2831853*phase).cos());
    let steps=(t*120.0-2.0).floor().max(0.0) as i32;
    (steps/CHECKPOINT_INTERVAL).clamp(0,CHECKPOINT_SLOTS as i32) as usize
}
#[derive(Default,Clone,Copy)]
pub(super) struct Prepared{center:u32,checkpoint:[u32;2],steps:i32,scalar:bool}
impl Prepared{
    pub(super) fn active(self)->bool{self.center!=0||self.steps!=0||self.scalar}
    pub(super) fn bind(self,program:u32){
        // Samplers have distinct binding points even when a feature is
        // disabled. No sampled attachment ever aliases the write target.
        let pair=if self.center!=0{[self.center,0]}else{self.checkpoint};
        bind_pair(pair);
        uniform_i(program,"flock_center",2);
        uniform_i(program,"flock_center_ready",i32::from(self.center!=0));
        uniform_i(program,"flock_checkpoint_position",2);
        uniform_i(program,"flock_checkpoint_velocity",3);
        uniform_i(program,"flock_checkpoint_steps",self.steps);
    }
}
#[derive(Default)]
pub(super) struct FlockAcceleration{
    center:Option<CenterTarget>,
    center_tick:Option<u32>,
    center_disabled:bool,
    gravity_key:Option<GravityKey>,
    checkpoints:[Option<CheckpointTarget>;CHECKPOINT_SLOTS],
    gravity_disabled:bool,
    disabled:bool,
}
impl FlockAcceleration{
    pub(super) fn disable(&mut self){
        self.disabled=true;self.center=None;self.checkpoints=Default::default();self.reset();
    }
    pub(super) fn reset(&mut self){
        self.center_tick=None;
        self.gravity_key=None;
        for slot in self.checkpoints.iter_mut().flatten(){slot.valid=false;}
    }
    pub(super) fn prepare(&mut self,accel:&Accelerator,positions:u32,tick:u32,count:usize,school:Option<(f32,f32)>,
                         gravity:Option<&GravitySettings>,seed:u32,time:f32,vao:u32)->Prepared{
        if self.disabled{return Prepared::default()}
        if let Some(settings)=gravity{
            if self.gravity_disabled||count<MIN_GRAVITY_COUNT{return Prepared::default()}
            let key=GravityKey::new(count,seed,settings);
            if self.gravity_key!=Some(key){
                self.gravity_key=Some(key);
                for slot in self.checkpoints.iter_mut().flatten(){slot.valid=false;}
            }
            let wanted=requested_checkpoint(time,settings.loop_seconds);
            if wanted==0{return Prepared::default()}
            match self.gravity_checkpoint(accel,wanted,count,seed,settings,vao){
                Ok(p)=>return p,
                Err(error)=>{
                    self.gravity_disabled=true;
                    self.checkpoints=Default::default();
                    let _=optional_error();
                    eprintln!("Maker gravity checkpoint unavailable; using original integrator: {error}");
                    return Prepared::default()
                }
            }
        }
        // Scalar nearest-seven selection is safe even for sparse flocks.
        // Center preparation is only tried at large counts; fish still use
        // the original exhaustive finite-radius test because the additional reduction
        // pass was slower in profiling.
        if school.is_some()||count<64{return Prepared::default()}
        let scalar=true;
        if self.center_disabled||count<MIN_CENTER_COUNT{return Prepared{scalar,..Prepared::default()}}
        match self.shared_center(accel,positions,tick,count,vao){
            Ok(mut p)=>{p.scalar=scalar;p},
            Err(error)=>{
                self.center_disabled=true;self.center=None;self.center_tick=None;
                let _=optional_error();
                eprintln!("Maker flock center unavailable; using original steering: {error}");
                Prepared{scalar,..Prepared::default()}
            }
        }
    }
    fn shared_center(&mut self,accel:&Accelerator,positions:u32,tick:u32,count:usize,vao:u32)->Result<Prepared,String>{
        if self.center.is_none(){self.center=Some(CenterTarget::new()?);}
        let target=self.center.as_ref().unwrap();
        // A row-sliced update must reuse the exact same prior state. Never
        // rebuild from the partially written destination.
        if self.center_tick!=Some(tick){
            target.build(accel,positions,count,vao)?;
            self.center_tick=Some(tick);
        }
        Ok(Prepared{center:target.texture,..Prepared::default()})
    }
    fn gravity_checkpoint(&mut self,accel:&Accelerator,wanted:usize,count:usize,seed:u32,settings:&GravitySettings,vao:u32)->Result<Prepared,String>{
        let steps=wanted as i32*CHECKPOINT_INTERVAL;
        let slot=wanted-1;
        if !self.checkpoints[slot].as_ref().is_some_and(|p|p.valid){
            // Select only an earlier, compatible raw prefix. If seeking or
            // jumping without one, rebuild this checkpoint from the seed.
            let previous=(0..slot).rev().find_map(|i|self.checkpoints[i].as_ref()
                .filter(|p|p.valid).map(|p|(p.textures,(i as i32+1)*CHECKPOINT_INTERVAL))).unwrap_or(([0;2],0));
            if self.checkpoints[slot].is_none(){self.checkpoints[slot]=Some(CheckpointTarget::new()?);}
            self.checkpoints[slot].as_mut().unwrap().build(accel,previous,steps,count,seed,settings,vao)?;
        }
        Ok(Prepared{checkpoint:self.checkpoints[slot].as_ref().unwrap().textures,steps,..Prepared::default()})
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn preview_steering_only_changes_audited_scans_and_gravity_prefix(){
        let generated=accelerated_update().expect("all steering anchors must match");
        assert!(generated.contains("if (d2 >= nd6) continue;"));
        assert!(!generated.contains("distances[6]"));
        assert_eq!(generated.matches("center /= float(count);").count(),2);
        assert!(generated.contains("flock_checkpoint_steps<=steps"));
        assert_eq!(checkpoint_source().unwrap().matches("void gravityInitialState(").count(),2);
        assert_eq!(requested_checkpoint(0.0,18.0),0);
        assert_eq!(requested_checkpoint(9.0,18.0),9);
        assert_eq!(requested_checkpoint(18.0,18.0),0);
        assert_eq!(requested_checkpoint(f32::NAN,18.0),0);
        let mut g=GravitySettings{center:[0.0;3],strength:1.0,softening:0.16,loop_seconds:18.0};
        let key=GravityKey::new(256,1,&g);
        g.loop_seconds=4.0;assert!(GravityKey::new(256,1,&g)==key);
        g.softening=0.2;assert!(GravityKey::new(256,1,&g)!=key);
        assert!(GravityKey::new(1024,1,&g)!=key);
    }
}
