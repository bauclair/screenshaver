//! Single-file native shader manifests and their OpenGL feedback buffers.
use serde::Deserialize;
use std::ffi::CString;

const PREFIX: &str = "// Screenshaver-Multipass-";
const MARKER: &str = "// Screenshaver-Multipass-v1: ";
const MAX_BUFFERS: usize = 4;
const BUFFER_BUDGET: u64 = 256 * 1024 * 1024;

fn playback_size(size: (i32, i32), passes: usize) -> Result<(i32, i32), String> {
    let (w, h) = size;
    if w <= 0 || h <= 0 {
        return Err("Invalid Screenshaver multipass scene dimensions".into());
    }
    let pixels = w as u64 * h as u64;
    let pixel_budget = BUFFER_BUDGET / (32 * passes as u64);
    if pixels <= pixel_budget { return Ok(size); }
    // Reserve an additional RGBA8 surface for the final, scaled Image pass.
    let pixel_budget = BUFFER_BUDGET / (32 * passes as u64 + 4);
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

type Channels = [Option<Channel>; 4];

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Buffer {
    source: String,
    #[serde(default)]
    channels: Channels,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    buffers: Vec<Buffer>,
    #[serde(default)]
    image: Channels,
}

pub(crate) fn has_marker(source: &str) -> bool {
    source.lines().any(|line| line.trim_start().starts_with(PREFIX))
}

fn parse(source: &str) -> Result<Option<Manifest>, String> {
    let mut markers = source.lines().map(str::trim_start).filter(|line| line.starts_with(PREFIX));
    let Some(header) = markers.next() else { return Ok(None) };
    let json = header.strip_prefix(MARKER).ok_or("Unsupported Screenshaver multipass manifest version")?;
    if markers.next().is_some() || json.len() > 512 * 1024 {
        return Err("Invalid Screenshaver multipass manifest size or duplicate header".into());
    }
    let manifest: Manifest = serde_json::from_str(json)
        .map_err(|error| format!("Invalid Screenshaver multipass manifest: {error}"))?;
    let count = manifest.buffers.len();
    if !(1..=MAX_BUFFERS).contains(&count) {
        return Err("A Screenshaver multipass shader requires one to four buffers".into());
    }
    for (target, channels) in manifest.buffers.iter().map(|pass| &pass.channels)
        .chain(std::iter::once(&manifest.image)).enumerate()
    {
        for channel in channels.iter().flatten() {
            if channel.buffer >= count || (!channel.previous && channel.buffer >= target) {
                return Err("A current-frame channel must reference an earlier buffer; use previous-frame feedback for self references".into());
            }
        }
    }
    Ok(Some(manifest))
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

pub(crate) struct Runtime {
    vertex: String,
    manifest: Manifest,
    scaled_image: Option<ScaledImage>,
    passes: Vec<Pass>,
    image: Channels,
    size: (i32, i32),
    frame: i32,
    last_time: Option<f32>,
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
        };
        for (index, buffer) in manifest.buffers.iter().enumerate() {
            let program = super::build_program(vertex, &buffer.source)
                .map_err(|error| format!("Multipass buffer {index}: {error}"))?;
            runtime.passes.push(Pass { program, channels: buffer.channels.clone(), textures: [0; 2], fbos: [0; 2] });
        }
        Ok(runtime)
    }

    pub(crate) fn fork(&self) -> Result<Self, String> {
        Self::new(&self.vertex, &self.manifest)
    }

    fn reset(&mut self, size: (i32, i32)) -> Result<(), String> {
        let bytes = i64::from(size.0) * i64::from(size.1) * 32 * self.passes.len() as i64;
        if size.0 <= 0 || size.1 <= 0 || bytes > 256 * 1024 * 1024 {
            return Err("Screenshaver multipass buffers exceed the 256 MiB allocation budget".into());
        }
        // A failed reallocation leaves no valid complete set of render targets.
        self.size = (0, 0);
        for pass in &mut self.passes {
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
                    gl::TexImage2D(gl::TEXTURE_2D, 0, gl::RGBA32F as i32, size.0, size.1, 0,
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
        Ok(())
    }

    fn bind(&self, program: u32, channels: &Channels, external: &[u32; 4], time: f32) {
        unsafe {
            gl::UseProgram(program);
            gl::Uniform3f(location(program, "iResolution"), self.size.0 as f32, self.size.1 as f32, 1.0);
            gl::Uniform1f(location(program, "iTime"), time);
            gl::Uniform1f(location(program, "iTimeDelta"), self.last_time.map_or(0.0, |last| (time-last).max(0.0)));
            gl::Uniform1i(location(program, "iFrame"), self.frame);
            let parity = self.frame as usize % 2;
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
        let size = playback_size(target_size, self.passes.len())?;
        let state = DrawState::capture();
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
            if self.size != size || self.frame == i32::MAX || self.last_time.is_some_and(|last| time < last) {
                self.reset(size)?;
            }
            for pass in &self.passes {
                unsafe { gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER, pass.fbos[self.frame as usize % 2]); }
                self.bind(pass.program, &pass.channels, &external, time);
                unsafe { gl::DrawArrays(gl::TRIANGLES, 0, 3); }
            }
            if size == target_size {
                self.scaled_image = None;
                state.restore_target();
                self.bind(image, &self.image, &external, time);
                unsafe { gl::DrawArrays(gl::TRIANGLES, 0, 3); }
            } else {
                if self.scaled_image.is_none() {
                    self.scaled_image = Some(ScaledImage::new(&self.vertex)?);
                }
                let scaled = self.scaled_image.as_mut().expect("allocated scaled image");
                scaled.resize(size)?;
                let (fbo, program, texture) = (scaled.fbo, scaled.program, scaled.texture);
                unsafe {
                    gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER, fbo);
                    gl::ClearBufferfv(gl::COLOR, 0, state.clear_color.as_ptr());
                }
                self.bind(image, &self.image, &external, time);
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
            self.frame = self.frame.saturating_add(1);
            self.last_time = Some(time);
            Ok(())
        })();
        state.restore_target();
        unsafe {
            for (i, texture) in external.into_iter().enumerate() {
                gl::ActiveTexture(gl::TEXTURE0 + i as u32);
                gl::BindTexture(gl::TEXTURE_2D, texture);
            }
            gl::ActiveTexture(state.active);
            gl::UseProgram(image);
        }
        result
    }
}
