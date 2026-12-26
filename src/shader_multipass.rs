//! Single-file native shader manifests and their OpenGL feedback buffers.
use serde::Deserialize;
use std::ffi::CString;

const PREFIX: &str = "// Screenshaver-Multipass-";
pub(crate) const MARKER: &str = "// Screenshaver-Multipass-v1: ";
// Shared by the Maker resource planner and the native manifest/runtime.
pub(crate) const MAX_BUFFERS: usize = 4;
pub(crate) const CHANNEL_COUNT: usize = 4;
pub(crate) const BUFFER_BUDGET: u64 = 256 * 1024 * 1024;
pub(crate) const MAX_FIXED_DIMENSION: i32 = 2048;
pub(crate) const MAX_MANIFEST_BYTES: usize = 512 * 1024;
// RGBA32F (16 bytes/texel), two textures per pass in the v1 runtime.
pub(crate) const BYTES_PER_PASS_PIXEL: u64 = 32;

pub(crate) fn playback_size(size: (i32, i32), passes: usize, fixed_bytes: u64) -> Result<(i32, i32), String> {
    let (w, h) = size;
    if w <= 0 || h <= 0 {
        return Err("Invalid Screenshaver multipass scene dimensions".into());
    }
    let pixels = w as u64 * h as u64;
    let available = BUFFER_BUDGET.checked_sub(fixed_bytes)
        .ok_or("Screenshaver multipass buffers exceed the 256 MiB allocation budget")?;
    if passes == 0 { return Ok(size); }
    if available < BYTES_PER_PASS_PIXEL * passes as u64 + 4 {
        return Err("Screenshaver multipass buffers exceed the 256 MiB allocation budget".into());
    }
    let pixel_budget = available / (BYTES_PER_PASS_PIXEL * passes as u64);
    if pixels <= pixel_budget { return Ok(size); }
    // Reserve an additional RGBA8 surface for the final, scaled Image pass.
    let pixel_budget = available / (BYTES_PER_PASS_PIXEL * passes as u64 + 4);
    let scale = (pixel_budget as f64 / pixels as f64).sqrt();
    Ok((((w as f64 * scale).floor() as i32).max(1),
        ((h as f64 * scale).floor() as i32).max(1)))
}

const UPSCALE: &str = "#version 330 core
uniform sampler2D scene;
uniform vec4 viewport;
out vec4 color;
void main() {
    color = texture(scene, (gl_FragCoord.xy - viewport.xy) / viewport.zw);
}";

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Channel {
    buffer: usize,
    #[serde(default)]
    previous: bool,
}

type Channels = [Option<Channel>; CHANNEL_COUNT];

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Buffer {
    source: String,
    #[serde(default)]
    size: Option<(i32, i32)>,
    #[serde(default)]
    channels: Channels,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    buffers: Vec<Buffer>,
    #[serde(default)]
    image: Channels,
    /// Opt-in current-frame-only Maker resources; legacy manifests keep
    /// their existing feedback clock and playback behavior.
    #[serde(default)]
    spatial: bool,
    /// Generalized Maker previous-tick graphs use a fixed simulation rate.
    /// Legacy feedback manifests omit this member and remain unchanged.
    #[serde(default)]
    temporal: bool,
}

pub(crate) fn has_marker(source: &str) -> bool {
    source.lines().any(|line| line.trim_start().starts_with(PREFIX))
}

fn parse(source: &str) -> Result<Option<Manifest>, String> {
    let mut markers = source.lines().map(str::trim_start).filter(|line| line.starts_with(PREFIX));
    let Some(header) = markers.next() else { return Ok(None) };
    let json = header.strip_prefix(MARKER).ok_or("Unsupported Screenshaver multipass manifest version")?;
    if markers.next().is_some() || json.len() > MAX_MANIFEST_BYTES {
        return Err("Invalid Screenshaver multipass manifest size or duplicate header".into());
    }
    let manifest: Manifest = serde_json::from_str(json)
        .map_err(|error| format!("Invalid Screenshaver multipass manifest: {error}"))?;
    if manifest.temporal && (manifest.spatial || !manifest.buffers.iter().flat_map(|b|b.channels.iter()).chain(manifest.image.iter()).flatten().any(|c|c.previous)) {
        return Err("Temporal multipass requires an explicit previous-frame buffer read".into());
    }
    let count = manifest.buffers.len();
    if manifest.buffers.iter().filter_map(|pass| pass.size)
        .any(|(width, height)| !(1..=MAX_FIXED_DIMENSION).contains(&width) || !(1..=MAX_FIXED_DIMENSION).contains(&height))
    {
        return Err("Invalid Screenshaver multipass buffer dimensions".into());
    }

    if !(1..=MAX_BUFFERS).contains(&count) {
        return Err("A Screenshaver multipass shader requires one to four buffers".into());
    }
    for (target, channels) in manifest.buffers.iter().map(|pass| &pass.channels)
        .chain(std::iter::once(&manifest.image)).enumerate()
    {
        for channel in channels.iter().flatten() {
            if manifest.spatial && channel.previous {
                return Err("Spatial multipass shaders cannot read previous-frame buffers".into());
            }
            if channel.buffer >= count || (!channel.previous && channel.buffer >= target) {
                return Err("A current-frame channel must reference an earlier buffer; use previous-frame feedback for self references".into());
            }
        }
    }
    Ok(Some(manifest))
}

/// Validate exactly the v1 manifest that the native renderer would parse.
/// The planner uses this before any GPU work; no GL context is needed.
pub(crate) fn validate_manifest_header(source: &str) -> Result<(), String> {
    parse(source)?.ok_or_else(|| "Missing Screenshaver multipass manifest".to_owned())?;
    Ok(())
}

pub(crate) fn build(vertex: &str, source: &str) -> Result<(u32, Option<Runtime>), String> {
    let Some(manifest) = parse(source)? else {
        return super::build_program(vertex, source).map(|program| (program, None));
    };
    let image_source = source.lines().filter(|line| !line.trim_start().starts_with(MARKER))
        .collect::<Vec<_>>().join("\n");
    let runtime = Runtime::new(vertex, &manifest)?;
    let image = super::build_program(vertex, &image_source)?;
    Ok((image, Some(runtime)))
}

struct Pass {
    program: u32,
    size: Option<(i32, i32)>,
    channels: Channels,
    textures: [u32; 2],
    fbos: [u32; 2],
}

impl Drop for Pass {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteProgram(self.program);
            gl::DeleteFramebuffers(2, self.fbos.as_ptr());
            gl::DeleteTextures(2, self.textures.as_ptr());
        }
    }
}

const MAX_PLAYBACK_STEPS: u32 = 10;

#[derive(Default)]
struct PlaybackClock {
    credit: f64,
}

impl PlaybackClock {
    fn steps(&mut self, speed: f32, initialize: bool) -> u32 {
        if initialize { return 1; }
        let speed = if speed.is_finite() { speed.abs() } else { 1.0 };
        self.credit += f64::from(speed.min(MAX_PLAYBACK_STEPS as f32));
        let count = (self.credit + 0.000001).floor() as u32;
        self.credit = (self.credit - f64::from(count)).max(0.0);
        count
    }
}

// A tick is 1/30 second of shader time, not one presentation. The first
// sample starts a zero-initialized epoch at the caller's requested time.
// Catch up at most ten ticks per submission; re-seed after a discontinuity
// beyond four seconds rather than replaying unlimited history.
const TEMPORAL_HZ: f64 = 30.0;
const TEMPORAL_BACKLOG: i64 = 120;
#[derive(Clone, Copy)]
struct TemporalClock {
    origin: f64,
    direction: f64,
}
impl TemporalClock {
    fn new(time: f32, speed: f32) -> Self {
        Self { origin: f64::from(time), direction: if speed < 0.0 {-1.0} else {1.0} }
    }
    fn target(self, time:f32)->i64 {
        (((f64::from(time)-self.origin)*self.direction*TEMPORAL_HZ)+0.0001).floor() as i64
    }
    fn time(self,tick:i32)->f32 {
        (self.origin+self.direction*f64::from(tick)/TEMPORAL_HZ) as f32
    }
    fn discontinuity(self,time:f32,speed:f32,completed:i32)->bool {
        if speed==0.0 {return false}
        let target=self.target(time);
        self.direction!=(if speed<0.0 {-1.0}else{1.0}) ||
            target<i64::from(completed) || target.saturating_sub(i64::from(completed))>TEMPORAL_BACKLOG
    }
    fn steps(self,time:f32,speed:f32,frame:i32)->u32 {
        if frame==0{return 1}
        if speed==0.0{return 0}
        (self.target(time).saturating_sub(i64::from(frame)-1)).clamp(0,i64::from(MAX_PLAYBACK_STEPS)) as u32
    }
}

pub(crate) struct Runtime {
    vertex: String,
    manifest: Manifest,
    scaled_image: Option<ScaledImage>,
    passes: Vec<Pass>,
    image: Channels,
    size: (i32, i32),
    frame: i32,
    last_time: Option<f32>,
    last_presentation: Option<f32>,
    playback: PlaybackClock,
    fractional_feedback: bool,
    feedback_ticks: f64,
    temporal_clock: Option<TemporalClock>,
}

struct ScaledImage {
    program: u32,
    texture: u32,
    fbo: u32,
    size: (i32, i32),
}

impl Drop for ScaledImage {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteProgram(self.program);
            gl::DeleteFramebuffers(1, &self.fbo);
            gl::DeleteTextures(1, &self.texture);
        }
    }
}

impl ScaledImage {
    fn new(vertex: &str) -> Result<Self, String> {
        let program = super::build_program(vertex, UPSCALE)?;
        let mut scaled = Self { program, texture: 0, fbo: 0, size: (0, 0) };
        unsafe {
            gl::GenFramebuffers(1, &mut scaled.fbo);
            gl::GenTextures(1, &mut scaled.texture);
        }
        Ok(scaled)
    }

    fn resize(&mut self, size: (i32, i32)) -> Result<(), String> {
        if self.size == size { return Ok(()); }
        self.size = (0, 0);
        unsafe {
            gl::BindTexture(gl::TEXTURE_2D, self.texture);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR as i32);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE as i32);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as i32);
            gl::TexImage2D(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, size.0, size.1, 0,
                           gl::RGBA, gl::UNSIGNED_BYTE, std::ptr::null());
            gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER, self.fbo);
            gl::FramebufferTexture2D(gl::DRAW_FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, self.texture, 0);
            if gl::CheckFramebufferStatus(gl::DRAW_FRAMEBUFFER) != gl::FRAMEBUFFER_COMPLETE {
                return Err("Unable to allocate the scaled multipass Image framebuffer".into());
            }
        }
        self.size = size;
        Ok(())
    }
}

fn integer(name: u32) -> i32 {
    let mut value = 0;
    unsafe { gl::GetIntegerv(name, &mut value); }
    value
}

fn location(program: u32, name: &str) -> i32 {
    unsafe { gl::GetUniformLocation(program, CString::new(name).unwrap().as_ptr()) }
}

struct DrawState {
    fbo: u32,
    viewport: [i32; 4],
    color_mask: [u8; 4],
    clear_color: [f32; 4],
    active: u32,
    scissor: bool,
    blend: bool,
    depth: bool,
}

impl DrawState {
    fn capture() -> Self {
        unsafe {
            let mut viewport = [0; 4];
            let mut color_mask = [0; 4];
            let mut clear_color = [0.0; 4];
            gl::GetIntegerv(gl::VIEWPORT, viewport.as_mut_ptr());
            gl::GetBooleanv(gl::COLOR_WRITEMASK, color_mask.as_mut_ptr());
            gl::GetFloatv(gl::COLOR_CLEAR_VALUE, clear_color.as_mut_ptr());
            Self {
                fbo: integer(gl::DRAW_FRAMEBUFFER_BINDING) as u32,
                viewport, color_mask, clear_color,
                active: integer(gl::ACTIVE_TEXTURE) as u32,
                scissor: gl::IsEnabled(gl::SCISSOR_TEST) == gl::TRUE,
                blend: gl::IsEnabled(gl::BLEND) == gl::TRUE,
                depth: gl::IsEnabled(gl::DEPTH_TEST) == gl::TRUE,
            }
        }
    }

    fn restore_target(&self) {
        unsafe {
            gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER, self.fbo);
            let [x, y, w, h] = self.viewport;
            gl::Viewport(x, y, w, h);
            let [r, g, b, a] = self.color_mask;
            gl::ColorMask(r, g, b, a);
            for (cap, enabled) in [(gl::SCISSOR_TEST, self.scissor), (gl::BLEND, self.blend), (gl::DEPTH_TEST, self.depth)] {
                if enabled { gl::Enable(cap); } else { gl::Disable(cap); }
            }
            gl::ActiveTexture(self.active);
        }
    }
}

impl Runtime {
    fn new(vertex: &str, manifest: &Manifest) -> Result<Self, String> {
        let mut runtime = Self {
            vertex: vertex.to_owned(),
            manifest: manifest.clone(),
            scaled_image: None,
            passes: Vec::with_capacity(manifest.buffers.len()),
            image: manifest.image.clone(),
            size: (0, 0),
            frame: 0,
            last_time: None,
            last_presentation: None,
            playback: PlaybackClock::default(),
            fractional_feedback: true,
            feedback_ticks: 0.0,
            temporal_clock: None,
        };
        let mut has_feedback = false;
        for (index, buffer) in manifest.buffers.iter().enumerate() {
            let program = super::build_program(vertex, &buffer.source)
                .map_err(|error| format!("Multipass buffer {index}: {error}"))?;
            // A pass reading prior state must support fractional steps.
            // Current-frame-only passes can rebuild from each updated state.
            if buffer.channels.iter().flatten().any(|channel| channel.previous) {
                has_feedback = true;
                runtime.fractional_feedback &= location(program, "screenshaverFeedbackStep") >= 0;
            }
            runtime.passes.push(Pass { program, size: buffer.size, channels: buffer.channels.clone(), textures: [0; 2], fbos: [0; 2] });
        }
        runtime.fractional_feedback &= has_feedback && !manifest.temporal;
        Ok(runtime)
    }

    pub(crate) fn fork(&self) -> Result<Self, String> {
        Self::new(&self.vertex, &self.manifest)
    }

    fn reset(&mut self, size: (i32, i32)) -> Result<(), String> {
        let bytes: i64 = self.passes.iter().map(|pass| {
            let (width, height) = pass.size.unwrap_or(size);
            i64::from(width) * i64::from(height) * BYTES_PER_PASS_PIXEL as i64
        }).sum();
        if size.0 <= 0 || size.1 <= 0 || bytes > BUFFER_BUDGET as i64 {
            return Err("Screenshaver multipass buffers exceed the 256 MiB allocation budget".into());
        }
        // A failed reallocation leaves no valid complete set of render targets.
        self.size = (0, 0);
        for pass in &mut self.passes {
            let (width, height) = pass.size.unwrap_or(size);
            unsafe {
                if pass.textures[0] == 0 {
                    gl::GenTextures(2, pass.textures.as_mut_ptr());
                    gl::GenFramebuffers(2, pass.fbos.as_mut_ptr());
                }
                for (texture, fbo) in pass.textures.into_iter().zip(pass.fbos) {
                    gl::BindTexture(gl::TEXTURE_2D, texture);
                    for (parameter, value) in [
                        (gl::TEXTURE_MIN_FILTER, gl::LINEAR),
                        (gl::TEXTURE_MAG_FILTER, gl::LINEAR),
                        (gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE),
                        (gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE),
                    ] {
                        gl::TexParameteri(gl::TEXTURE_2D, parameter, value as i32);
                    }
                    gl::TexImage2D(gl::TEXTURE_2D, 0, gl::RGBA32F as i32, width, height, 0,
                                   gl::RGBA, gl::FLOAT, std::ptr::null());
                    gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER, fbo);
                    gl::FramebufferTexture2D(gl::DRAW_FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, texture, 0);
                    if gl::CheckFramebufferStatus(gl::DRAW_FRAMEBUFFER) != gl::FRAMEBUFFER_COMPLETE {
                        return Err("Unable to allocate a Screenshaver multipass framebuffer".into());
                    }
                    gl::ClearBufferfv(gl::COLOR, 0, [0.0f32; 4].as_ptr());
                }
            }
        }
        self.size = size;
        self.frame = 0;
        self.last_time = None;
        self.last_presentation = None;
        self.playback = PlaybackClock::default();
        self.feedback_ticks = 0.0;
        self.temporal_clock = None;
        Ok(())
    }

    fn bind(&self, program: u32, channels: &Channels, external: &[u32; 4], time: f32, delta: f32, frame: i32) {
        unsafe {
            gl::UseProgram(program);
            gl::Uniform3f(location(program, "iResolution"), self.size.0 as f32, self.size.1 as f32, 1.0);
            gl::Uniform1f(location(program, "iTime"), time);
            gl::Uniform1f(location(program, "iTimeDelta"), delta);
            gl::Uniform1i(location(program, "iFrame"), frame);
            let parity = frame as usize % 2;
            for (index, channel) in channels.iter().enumerate() {
                gl::ActiveTexture(gl::TEXTURE0 + index as u32);
                let texture = channel.as_ref().map_or(external[index], |ch| {
                    self.passes[ch.buffer].textures[parity ^ usize::from(ch.previous)]
                });
                gl::BindTexture(gl::TEXTURE_2D, texture);
                gl::Uniform1i(location(program, &format!("iChannel{index}")), index as i32);
                let mut width = 0;
                let mut height = 0;
                if texture != 0 {
                    gl::GetTexLevelParameteriv(gl::TEXTURE_2D, 0, gl::TEXTURE_WIDTH, &mut width);
                    gl::GetTexLevelParameteriv(gl::TEXTURE_2D, 0, gl::TEXTURE_HEIGHT, &mut height);
                }
                gl::Uniform3f(location(program, &format!("iChannelResolution[{index}]")), width as f32, height as f32, 1.0);
                gl::Uniform1f(location(program, &format!("iChannelTime[{index}]")), time);
            }
        }
    }

    /// The caller binds its image framebuffer, VAO, and ordinary inputs first.
    pub(crate) fn draw(&mut self, image: u32, target_size: (i32, i32), time: f32) -> Result<(), String> {
        self.render(Some(image), target_size, time, 1.0, true)
    }

    /// Policy time is already scaled by the caller; pace discrete feedback separately.
    pub(crate) fn draw_with_speed(
        &mut self, image: u32, target_size: (i32, i32), time: f32, speed: f32,
    ) -> Result<(), String> {
        self.render(Some(image), target_size, time, speed, false)
    }

    /// Advance feedback without shading the full Image graph.
    pub(crate) fn advance_feedback(&mut self, target_size: (i32, i32), time: f32) -> Result<(), String> {
        self.render(None, target_size, time, 1.0, true)
    }

    fn render(&mut self, image: Option<u32>, target_size: (i32, i32), time: f32, speed: f32, reset_on_rewind: bool) -> Result<(), String> {
        let dynamic_passes = self.passes.iter().filter(|pass| pass.size.is_none()).count();
        let fixed_bytes = self.passes.iter().filter_map(|pass| pass.size)
            .map(|(width, height)| width as u64 * height as u64 * BYTES_PER_PASS_PIXEL).sum();
        let size = playback_size(target_size, dynamic_passes, fixed_bytes)?;
        if (self.manifest.spatial || self.manifest.temporal) && size!=target_size {
            return Err("Screenshaver spatial buffers exceed the 256 MiB allocation budget at this resolution".into());
        }
        if self.manifest.temporal && !time.is_finite() {
            return Err("Invalid Screenshaver temporal simulation time".into());
        }
        let speed=if self.manifest.temporal && !speed.is_finite(){1.0}else{speed};
        let state = DrawState::capture();
        let restore_program = image.unwrap_or_else(|| integer(gl::CURRENT_PROGRAM) as u32);
        let mut external = [0; 4];
        unsafe {
            for (i, texture) in external.iter_mut().enumerate() {
                gl::ActiveTexture(gl::TEXTURE0 + i as u32);
                *texture = integer(gl::TEXTURE_BINDING_2D) as u32;
            }
            gl::Disable(gl::BLEND);
            gl::Disable(gl::SCISSOR_TEST);
            gl::Disable(gl::DEPTH_TEST);
            gl::ColorMask(gl::TRUE, gl::TRUE, gl::TRUE, gl::TRUE);
            gl::Viewport(0, 0, size.0, size.1);
        }
        let result = (|| {
            if dynamic_passes == 0 && self.size != (0, 0) && !self.manifest.temporal {
                self.size = size;
            }
            if self.size != size || self.frame >= i32::MAX - MAX_PLAYBACK_STEPS as i32
                || (reset_on_rewind && self.last_presentation.is_some_and(|last| time < last))
                || self.temporal_clock.is_some_and(|clock|clock.discontinuity(time,speed,self.frame-1)) {
                self.reset(size)?;
            }
            if self.manifest.temporal && self.temporal_clock.is_none() {
                self.temporal_clock=Some(TemporalClock::new(time,speed));
            }
            let initialize = self.frame == 0;
            let speed_magnitude = if speed.is_finite() {
                speed.abs().min(MAX_PLAYBACK_STEPS as f32)
            } else { 1.0 };
            let steps = if let Some(clock)=self.temporal_clock {
                clock.steps(time,speed,self.frame)
            } else if self.manifest.spatial {
                // Pure spatial passes must correspond to this Image time,
                // even at zero, fractional, or negative policy speed.
                1
            } else if self.fractional_feedback && !initialize {
                speed_magnitude.ceil() as u32
            } else {
                self.playback.steps(speed, initialize)
            };
            let step_size = if self.fractional_feedback && !initialize && steps != 0 {
                speed_magnitude / steps as f32
            } else { 1.0 };
            let start = self.last_time.unwrap_or(time);
            for step in 0..steps {
                let fraction = (step + 1) as f32 / steps as f32;
                let step_time = if let Some(clock)=self.temporal_clock {
                    clock.time(self.frame)
                } else if step + 1 == steps { time } else { start + (time - start) * fraction };
                let delta = self.last_time.map_or(0.0, |previous| (step_time - previous).abs());
                let previous_tick = (self.feedback_ticks + 0.000001).floor() as i32;
                if self.fractional_feedback && !initialize {
                    self.feedback_ticks += f64::from(step_size);
                }
                let tick = (self.feedback_ticks + 0.000001).floor() as i32;
                for pass in &self.passes {
                    let (width, height) = pass.size.unwrap_or(size);
                    unsafe {
                        gl::Viewport(0, 0, width, height);
                        gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER, pass.fbos[self.frame as usize % 2]);
                    }
                    self.bind(pass.program, &pass.channels, &external, step_time, delta, self.frame);
                    if pass.size.is_some() {
                        unsafe { gl::Uniform3f(location(pass.program, "iResolution"), width as f32, height as f32, 1.0); }
                    }
                    if self.fractional_feedback {
                        unsafe {
                            gl::Uniform1f(location(pass.program, "screenshaverFeedbackStep"), step_size);
                            gl::Uniform1i(location(pass.program, "screenshaverFeedbackTick"), tick);
                            gl::Uniform1i(location(pass.program, "screenshaverFeedbackTickAdvanced"), i32::from(tick > previous_tick));
                        }
                    }
                    unsafe { gl::DrawArrays(gl::TRIANGLES, 0, 3); }
                }
                self.frame += 1;
                self.last_time = Some(step_time);
            }
            // On a skipped update, Image still reads the most recent completed buffers.
            let image_frame = self.frame - 1;
            // All resource stages and Image depict the same completed tick.
            let image_time=if self.manifest.temporal {self.last_time.unwrap_or(time)}else{time};
            // Opt-in Image shaders can blend previous and current continuous data.
            // Buffers still bind their exact, unblended feedback state.
            let feedback_blend = if !self.manifest.spatial && !self.manifest.temporal && !self.fractional_feedback && image_frame > 0 && speed.abs() < 1.0 {
                self.playback.credit.clamp(0.0, 1.0) as f32
            } else {
                1.0
            };
            let image_delta = self.last_presentation.map_or(0.0, |last| (time - last).abs());
            if let Some(image) = image {
                if size == target_size {
                    self.scaled_image = None;
                    state.restore_target();
                    self.bind(image, &self.image, &external, image_time, image_delta, image_frame);
                    unsafe {
                        gl::Uniform1f(location(image, "screenshaverFeedbackBlend"), feedback_blend);
                    }
                    unsafe { gl::DrawArrays(gl::TRIANGLES, 0, 3); }
                } else {
                    if self.scaled_image.is_none() {
                        self.scaled_image = Some(ScaledImage::new(&self.vertex)?);
                    }
                    let scaled = self.scaled_image.as_mut().expect("allocated scaled image");
                    scaled.resize(size)?;
                    let (fbo, program, texture) = (scaled.fbo, scaled.program, scaled.texture);
                    unsafe {
                        gl::Viewport(0, 0, size.0, size.1);
                        gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER, fbo);
                        gl::ClearBufferfv(gl::COLOR, 0, state.clear_color.as_ptr());
                    }
                    self.bind(image, &self.image, &external, image_time, image_delta, image_frame);
                    unsafe {
                        gl::Uniform1f(location(image, "screenshaverFeedbackBlend"), feedback_blend);
                    }
                    unsafe { gl::DrawArrays(gl::TRIANGLES, 0, 3); }
                    state.restore_target();
                    let [x, y, w, h] = state.viewport;
                    unsafe {
                        gl::UseProgram(program);
                        gl::Uniform4f(location(program, "viewport"), x as f32, y as f32, w as f32, h as f32);
                        gl::ActiveTexture(gl::TEXTURE0);
                        gl::BindTexture(gl::TEXTURE_2D, texture);
                        gl::Uniform1i(location(program, "scene"), 0);
                        gl::DrawArrays(gl::TRIANGLES, 0, 3);
                    }
                }
            }
            self.last_presentation = Some(time);
            Ok(())
        })();
        state.restore_target();
        unsafe {
            for (i, texture) in external.into_iter().enumerate() {
                gl::ActiveTexture(gl::TEXTURE0 + i as u32);
                gl::BindTexture(gl::TEXTURE_2D, texture);
            }
            gl::ActiveTexture(state.active);
            gl::UseProgram(restore_program);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::{PlaybackClock,TemporalClock,MAX_PLAYBACK_STEPS};
    #[test]
    fn temporal_clock_is_fixed_rate_bounded_and_causal(){
        let c=TemporalClock::new(0.0,1.0);
        assert_eq!(c.steps(0.0,1.0,0),1);
        assert_eq!(c.steps(1.0/60.0,1.0,1),0);
        assert_eq!(c.steps(1.0/30.0,1.0,1),1);
        assert_eq!(c.steps(1.0,1.0,1),MAX_PLAYBACK_STEPS);
        assert_eq!(c.steps(1.0,0.0,1),0);
        assert!(!c.discontinuity(1.0,1.0,0));
        assert!(c.discontinuity(4.1,1.0,0));
        assert!(c.discontinuity(0.0,1.0,1));
        assert!(c.discontinuity(0.0,-1.0,0));
        let reverse=TemporalClock::new(3.0,-1.0);
        assert_eq!(reverse.steps(3.0-1.0/30.0,-1.0,1),1);
        assert!((reverse.time(3)-2.9).abs()<1e-6);
    }

    #[test]
    fn feedback_uses_policy_speed_after_seeding() {
        for (speed, expected) in [
            (0.0, 0), (0.03, 3), (0.25, 25), (1.0, 100),
            (1.5, 150), (2.0, 200), (-0.5, 50), (10.0, 1000),
        ] {
            let mut clock = PlaybackClock::default();
            assert_eq!(clock.steps(speed, true), 1);
            let steps: u32 = (0..100).map(|_| clock.steps(speed, false)).sum();
            assert_eq!(steps, expected, "speed {speed}");
        }
    }

    #[test]
    fn fractional_progress_survives_a_pause() {
        let mut clock = PlaybackClock::default();
        assert_eq!(clock.steps(0.5, true), 1);
        assert_eq!(clock.steps(0.5, false), 0);
        assert_eq!(clock.steps(0.0, false), 0);
        assert_eq!(clock.steps(0.5, false), 1);
    }
}
