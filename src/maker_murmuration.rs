//! OpenGL state and render passes for Maker's live flock.
use super::{link, location, uniform_1f, uniform_2f, uniform_3f, VERT};
use crate::maker_graph::{Graph, NodeId};
use crate::maker_compiler::{GravitySettings, LIVE_FISH_SCHOOL_ID, LIVE_GRAVITY_ID, flock_stamp_source, is_live_flock, murmuration_sampler};
use crate::manage_localization::runtime_text_or_factory_english as text;
use std::collections::HashMap;

#[path = "maker_flock_acceleration.rs"]
mod acceleration;
use acceleration::{Accelerator, FlockAcceleration, Prepared};

const UPDATE: &str = concat!(
    include_str!("../assets/maker/runtime/murmuration/update.frag"),
    include_str!("../assets/maker/runtime/murmuration/steering.glsl"),
);
const DRAW_VERT: &str = include_str!("../assets/maker/runtime/murmuration/draw.vert");
const DRAW_FRAG: &str = concat!(
    include_str!("../assets/maker/runtime/murmuration/draw.frag"),
    include_str!("../assets/maker/runtime/murmuration/fish_sprite.glsl"),
);
const SIDE: i32 = 64;
const DT: f32 = 1.0 / 60.0;
const MAX_FLOCKS: usize = 4;
const FIRST_UNIT: u32 = 2;

fn uniform_i(program: u32, name: &str, value: i32) {
    unsafe { gl::Uniform1i(location(program, name), value); }
}

fn integer(name: u32) -> i32 {
    let mut value = 0;
    unsafe { gl::GetIntegerv(name, &mut value); }
    value
}

struct SavedGl {
    active: u32,
    textures: Vec<u32>,
    read: u32,
    draw: u32,
    program: u32,
    vao: u32,
    viewport: [i32; 4],
    clear: [f32; 4],
    color_mask: [u8;4],
    equation: [u32; 2],
    enabled: [(u32, bool); 3],
}

impl SavedGl {
    fn new(units: usize) -> Self {
        unsafe {
            let active = integer(gl::ACTIVE_TEXTURE) as u32;
            let textures = (0..units as u32).map(|unit| {
                gl::ActiveTexture(gl::TEXTURE0 + unit);
                integer(gl::TEXTURE_BINDING_2D) as u32
            }).collect();
            gl::ActiveTexture(active);
            let mut viewport = [0; 4];
            let mut clear = [0.0; 4];
            let mut color_mask=[0;4];
            gl::GetBooleanv(gl::COLOR_WRITEMASK,color_mask.as_mut_ptr());
            gl::GetIntegerv(gl::VIEWPORT, viewport.as_mut_ptr());
            gl::GetFloatv(gl::COLOR_CLEAR_VALUE, clear.as_mut_ptr());
            Self {
                active, textures, viewport, clear, color_mask,
                read: integer(gl::READ_FRAMEBUFFER_BINDING) as u32,
                draw: integer(gl::DRAW_FRAMEBUFFER_BINDING) as u32,
                program: integer(gl::CURRENT_PROGRAM) as u32,
                vao: integer(gl::VERTEX_ARRAY_BINDING) as u32,
                equation: [integer(gl::BLEND_EQUATION_RGB) as u32, integer(gl::BLEND_EQUATION_ALPHA) as u32],
                enabled: [gl::SCISSOR_TEST, gl::DEPTH_TEST, gl::BLEND].map(|cap| (cap, gl::IsEnabled(cap) == gl::TRUE)),
            }
        }
    }
}

impl Drop for SavedGl {
    fn drop(&mut self) {
        unsafe {
            for (i, texture) in self.textures.iter().enumerate() {
                gl::ActiveTexture(gl::TEXTURE0 + i as u32);
                gl::BindTexture(gl::TEXTURE_2D, *texture);
            }
            gl::ActiveTexture(self.active);
            gl::BindFramebuffer(gl::READ_FRAMEBUFFER, self.read);
            gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER, self.draw);
            gl::UseProgram(self.program);
            gl::BindVertexArray(self.vao);
            let [x, y, w, h] = self.viewport;
            gl::Viewport(x, y, w, h);
            let [r, g, b, a] = self.clear;
            gl::ClearColor(r, g, b, a);
            let [r,g,b,a]=self.color_mask;gl::ColorMask(r,g,b,a);
            gl::BlendEquationSeparate(self.equation[0], self.equation[1]);
            for (cap, enabled) in self.enabled {
                if enabled { gl::Enable(cap); } else { gl::Disable(cap); }
            }
        }
    }
}

struct Stamp {
    source: String,
    program: u32,
    texture: u32,
    fbo: u32,
}

impl Drop for Stamp {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteProgram(self.program);
            gl::DeleteTextures(1, &self.texture);
            gl::DeleteFramebuffers(1, &self.fbo);
        }
    }
}

impl Stamp {
    const SIZE: i32 = 128;

    fn new(source: String) -> Result<Self, String> {
        let program = link(VERT, &source)?;
        let mut stamp = Self { source, program, texture: 0, fbo: 0 };
        unsafe {
            gl::GenTextures(1, &mut stamp.texture);
            gl::GenFramebuffers(1, &mut stamp.fbo);
            texture(stamp.texture, gl::RGBA8, Self::SIZE, Self::SIZE, gl::LINEAR);
            gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER, stamp.fbo);
            gl::FramebufferTexture2D(gl::DRAW_FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, stamp.texture, 0);
        }
        framebuffer_ready()?;
        Ok(stamp)
    }

    fn render(&self, graph: &Graph, vao: u32, time: f32) {
        unsafe {
            gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER, self.fbo);
            gl::Viewport(0, 0, Self::SIZE, Self::SIZE);
            gl::UseProgram(self.program);
            gl::BindVertexArray(vao);
            uniform_2f(self.program, "u_resolution", Self::SIZE as f32, Self::SIZE as f32);
            uniform_2f(self.program, "u_viewport_origin", 0.0, 0.0);
            uniform_1f(self.program, "u_time", time);
            for node in &graph.nodes {
                for parameter in &node.definition().parameters {
                    let Some(value) = node.parameters.get(&parameter.id) else { continue };
                    let name = format!("u_n{}_{}", node.id, parameter.id);
                    if let Some(number) = value.as_f64() {
                        uniform_1f(self.program, &name, number as f32);
                    } else if let Some(rgb) = value.as_array().filter(|rgb| rgb.len() == 3) {
                        uniform_3f(self.program, &name, std::array::from_fn(|index| {
                            rgb[index].as_f64().unwrap_or(0.0) as f32
                        }));
                    }
                }
            }
            gl::DrawArrays(gl::TRIANGLES, 0, 3);
        }
    }
}

#[derive(Clone,Copy,PartialEq,Eq)]
struct MaskKey {tick:u32,size:(i32,i32),count:usize,appearance:i32,radius:u32,yaw:u32,gravity:bool}

#[derive(Default)]
struct Flock {
    state: [u32; 4],
    buffers: [u32; 2],
    mask: u32,
    mask_buffer: u32,
    mask_key: Option<MaskKey>,
    stamp: Option<Stamp>,
    size: (i32, i32),
    config: Option<(usize, u32, bool, bool)>,
    tick: u32,
    last_time: Option<f32>,
    next_row: i32,
    step_dt: f32,
    simulation_time: f32,
    acceleration: FlockAcceleration,
}

impl Drop for Flock {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteFramebuffers(2, self.buffers.as_ptr());
            gl::DeleteFramebuffers(1, &self.mask_buffer);
            gl::DeleteTextures(4, self.state.as_ptr());
            gl::DeleteTextures(1, &self.mask);
        }
    }
}

fn framebuffer_ready() -> Result<(), String> {
    if unsafe { gl::CheckFramebufferStatus(gl::DRAW_FRAMEBUFFER) } == gl::FRAMEBUFFER_COMPLETE {
        Ok(())
    } else {
        Err(text("maker.murmuration.framebuffer"))
    }
}

fn texture(name: u32, format: u32, w: i32, h: i32, filter: u32) {
    unsafe {
        gl::BindTexture(gl::TEXTURE_2D, name);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, filter as i32);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, filter as i32);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE as i32);
        gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as i32);
        gl::TexImage2D(gl::TEXTURE_2D, 0, format as i32, w, h, 0, gl::RGBA, gl::FLOAT, std::ptr::null());
    }
}

impl Flock {
    fn new() -> Result<Self, String> {
        let mut flock = Self::default();
        unsafe {
            gl::GenTextures(4, flock.state.as_mut_ptr());
            gl::GenFramebuffers(2, flock.buffers.as_mut_ptr());
            gl::GenTextures(1, &mut flock.mask);
            gl::GenFramebuffers(1, &mut flock.mask_buffer);
            for (i, &name) in flock.buffers.iter().enumerate() {
                gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER, name);
                for channel in 0..2 {
                    let tex = flock.state[2 * i + channel];
                    texture(tex, gl::RGBA32F, SIDE, SIDE, gl::NEAREST);
                    gl::FramebufferTexture2D(gl::DRAW_FRAMEBUFFER, gl::COLOR_ATTACHMENT0 + channel as u32,
                        gl::TEXTURE_2D, tex, 0);
                }
                gl::DrawBuffers(2, [gl::COLOR_ATTACHMENT0, gl::COLOR_ATTACHMENT1].as_ptr());
                framebuffer_ready()?;
            }
        }
        Ok(flock)
    }

    fn reset(&mut self, count: usize, seed: u32, fish: bool, gravity: bool) {
        let mut random = seed.wrapping_add(3256);
        let mut sample = || {
            random = random.wrapping_mul(1664525).wrapping_add(1013904223);
            (random >> 8) as f32 / 16_777_216.0
        };
        let mut positions = vec![[0.0f32; 4]; (SIDE * SIDE) as usize];
        let mut velocities = positions.clone();
        for (p, v) in positions.iter_mut().zip(&mut velocities).take(if gravity { 0 } else { count }) {
            let n = |random: &mut dyn FnMut() -> f32| (random() + random() + random() + random() - 2.0).clamp(-1.7, 1.7);
            *p = [0.92*n(&mut sample)-1.15, 0.38*n(&mut sample), 0.64*n(&mut sample), 1.0];
            *v = [0.92, 0.16*(sample()-0.5), 0.16*(sample()-0.5), 0.0];
        }
        for (name, data) in self.state[..2].iter().zip([positions, velocities]) {
            unsafe {
                gl::BindTexture(gl::TEXTURE_2D, *name);
                gl::TexSubImage2D(gl::TEXTURE_2D, 0, 0, 0, SIDE, SIDE, gl::RGBA, gl::FLOAT, data.as_ptr().cast());
            }
        }
        self.config = Some((count, seed, fish, gravity));
        self.tick = 0;
        self.last_time = None;
        self.next_row = 0;
        self.step_dt = 0.0;
        self.simulation_time = 0.0;
        self.acceleration.reset();
        self.mask_key=None;
    }

    fn bind_state(&self) {
        for unit in 0..2 {
            unsafe {
                gl::ActiveTexture(gl::TEXTURE0 + unit);
                gl::BindTexture(gl::TEXTURE_2D, self.state[(self.tick as usize % 2) * 2 + unit as usize]);
            }
        }
    }

    fn step(&mut self, program: u32, accel: Option<&Accelerator>, count: usize, vao: u32, row_budget: i32, dt: f32, school: Option<(f32, f32)>, gravity: Option<&GravitySettings>, seed: u32) {
        let total_rows = count.div_ceil(SIDE as usize) as i32;
        let rows = row_budget.min(total_rows - self.next_row);
        if self.next_row == 0 {
            self.step_dt = dt;
        }
        let prepared=accel.map(|accel|self.acceleration.prepare(accel,self.state[(self.tick as usize%2)*2],
            self.tick,count,school,gravity,seed,self.simulation_time,vao)).unwrap_or_default();
        let draw_update=|f:&Self,program:u32,prepared:Prepared| unsafe {
            gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER, f.buffers[(f.tick as usize + 1) % 2]);
            gl::Viewport(0, f.next_row, SIDE, rows);
            gl::UseProgram(program);
            gl::BindVertexArray(vao);
            f.bind_state();
            // The optional program is separate; initialize all its samplers
            // and selector uniforms, even if reused for a different flock.
            if prepared.active(){
                uniform_i(program,"positions",0);
                uniform_i(program,"velocities",1);
                uniform_i(program,"width",SIDE);
                prepared.bind(program);
            }
            uniform_i(program, "count", count as i32);
            uniform_1f(program, "time", f.simulation_time);
            uniform_1f(program, "dt", f.step_dt);
            uniform_i(program, "flock_fish_school", i32::from(school.is_some()));
            if let Some((perception, milling)) = school {
                uniform_1f(program, "flock_fish_perception", perception);
                uniform_1f(program, "flock_fish_milling", milling);
            }
            uniform_i(program, "flock_gravity", i32::from(gravity.is_some()));
            if let Some(gravity) = gravity {
                uniform_i(program, "flock_gravity_seed", seed as i32);
                uniform_3f(program, "flock_gravity_center", gravity.center);
                uniform_1f(program, "flock_gravity_strength", gravity.strength);
                uniform_1f(program, "flock_gravity_softening", gravity.softening);
                uniform_1f(program, "flock_gravity_loop", gravity.loop_seconds);
            }
            gl::DrawArrays(gl::TRIANGLES, 0, 3);
        };
        if prepared.active(){
            draw_update(self,accel.unwrap().update_program(),prepared);
            let error=unsafe{gl::GetError()};
            if error!=gl::NO_ERROR{
                // Destination rows have not yet been published. Retry the
                // exact original pass from the same complete source.
                unsafe{for _ in 0..16{if gl::GetError()==gl::NO_ERROR{break}}}
                self.acceleration.disable();
                eprintln!("Maker accelerated flock update failed; using original shader (0x{error:x})");
                draw_update(self,program,Prepared::default());
            }
        }else{draw_update(self,program,Prepared::default());}
        self.next_row += rows;
        // Readers keep using the previous complete state until every row is ready.
        if self.next_row == total_rows {
            self.next_row = 0;
            self.simulation_time += self.step_dt;
            self.tick = self.tick.wrapping_add(1);
        }
    }

    fn draw(&mut self, program: u32, vao: u32, size: (i32, i32), count: usize,
            appearance: i32, radius: f32, yaw: f32, gravity: bool) -> Result<(), String> {
        let (w, h) = size;
        // The completed state and all mask-shaping controls fully determine
        // the mask without a procedural stamp. A partial or paused update
        // never publishes new state. Stamp shaders may change every frame.
        let key=self.stamp.is_none().then_some(MaskKey{tick:self.tick,size,count,appearance,
            radius:radius.to_bits(),yaw:yaw.to_bits(),gravity});
        if key.is_some()&&self.mask_key==key{return Ok(())}
        self.mask_key=None;
        unsafe {
            gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER, self.mask_buffer);
            if self.size != size {
                texture(self.mask, gl::RGBA8, w, h, gl::LINEAR);
                gl::FramebufferTexture2D(gl::DRAW_FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, self.mask, 0);
                framebuffer_ready()?;
                self.size = size;
            }
            gl::Viewport(0, 0, w, h);
            gl::ClearColor(0.0, 0.0, 0.0, 0.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
            gl::Enable(gl::BLEND);
            gl::BlendEquation(gl::MAX);
            gl::UseProgram(program);
            gl::BindVertexArray(vao);
            self.bind_state();
            uniform_i(program, "appearance", appearance);
            uniform_i(program, "flock_gravity", i32::from(gravity));
            uniform_i(program, "custom_shape", i32::from(self.stamp.is_some()));
            if let Some(stamp) = &self.stamp {
                gl::ActiveTexture(gl::TEXTURE2);
                gl::BindTexture(gl::TEXTURE_2D, stamp.texture);
                uniform_i(program, "member_stamp", 2);
            }
            uniform_1f(program, "radius", radius);
            uniform_1f(program, "yaw", yaw.to_radians());
            uniform_1f(program, "aspect", w as f32 / h.max(1) as f32);
            gl::DrawArraysInstanced(gl::TRIANGLE_STRIP, 0, 4, count as i32);
            gl::Disable(gl::BLEND);
            if gl::GetError()==gl::NO_ERROR{self.mask_key=key;}
        }
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Runtime {
    update: u32,
    draw: u32,
    flocks: HashMap<NodeId, Flock>,
    live_row_limit: Option<i32>,
    acceleration: Option<Accelerator>,
    acceleration_attempted: bool,
}

impl Drop for Runtime {
    fn drop(&mut self) {
        unsafe {
            if self.update != 0 { gl::DeleteProgram(self.update); }
            if self.draw != 0 { gl::DeleteProgram(self.draw); }
        }
    }
}

impl Runtime {
    fn programs(&mut self) -> Result<(), String> {
        if self.update == 0 {
            self.update = link(VERT, UPDATE)?;
            self.draw = match link(DRAW_VERT, DRAW_FRAG) {
                Ok(program) => program,
                Err(error) => {
                    unsafe { gl::DeleteProgram(self.update); }
                    self.update = 0;
                    return Err(error);
                }
            };
            for program in [self.update, self.draw] {
                unsafe { gl::UseProgram(program); }
                uniform_i(program, "positions", 0);
                uniform_i(program, "velocities", 1);
                uniform_i(program, "width", SIDE);
            }
            unsafe { gl::UseProgram(self.update); }

        }
        if !self.acceleration_attempted {
            self.acceleration_attempted=true;
            match Accelerator::new(){
                Ok(accel)=>self.acceleration=Some(accel),
                Err(error)=>eprintln!("Maker live particle acceleration unavailable; using original update: {error}"),
            }
        }
        Ok(())
    }

    pub(super) fn reduce_live_work(&mut self, measured_rows: i32) -> bool {
        if measured_rows <= 1 {
            return false;
        }
        let limit = self.live_row_limit.unwrap_or(SIDE);
        let next = (measured_rows / 2).max(1);
        if next >= limit {
            return false;
        }
        self.live_row_limit = Some(next);
        crate::maker::operational_log(format_args!(
            "[MAKER MURMURATION] update rows per preview frame: {limit} -> {next}"
        ));
        true
    }

    pub(super) fn prepare(&mut self, graph: &Graph, vao: u32, size: (i32, i32), time: f32,
                          candidate: bool) -> Result<Masks, String> {
        if !graph.nodes.iter().any(|node| is_live_flock(&node.module_id)) {
            self.flocks.clear();
            return Ok(Masks(Vec::new(), 0));
        }
        let reachable = graph.output_reachable_ids();
        let nodes: Vec<_> = graph.nodes.iter().filter(|node| {
            is_live_flock(&node.module_id) && reachable.contains(&node.id)
        }).collect();
        self.flocks.retain(|id, _| nodes.iter().any(|node| node.id == *id));
        if nodes.is_empty() { return Ok(Masks(Vec::new(), 0)); }
        if nodes.len() > MAX_FLOCKS {
            return Err(text("maker.murmuration.flock_limit"));
        }
        let _saved = SavedGl::new(4);
        self.programs()?;
        unsafe {
            gl::ActiveTexture(gl::TEXTURE0);
            gl::Disable(gl::SCISSOR_TEST);
            gl::Disable(gl::DEPTH_TEST);
            gl::Disable(gl::BLEND);
            gl::ColorMask(gl::TRUE,gl::TRUE,gl::TRUE,gl::TRUE);
        }
        let mut masks = Vec::with_capacity(nodes.len());
        let mut measured_rows = 0;
        for node in nodes {
            if let std::collections::hash_map::Entry::Vacant(entry) = self.flocks.entry(node.id) {
                entry.insert(Flock::new()?);
            }
            let flock = self.flocks.get_mut(&node.id).unwrap();
            let number = |key: &str, fallback: f32, min: f32, max: f32| {
                node.parameters.get(key).and_then(|v| v.as_f64()).map(|v| v as f32)
                    .filter(|v| v.is_finite()).unwrap_or(fallback).clamp(min, max)
            };
            let fish = node.module_id == LIVE_FISH_SCHOOL_ID;
            let gravity = node.module_id == LIVE_GRAVITY_ID;
            let gravity_settings = gravity.then(|| GravitySettings::from_node(node));
            let school = fish.then(|| (
                number("perception", 0.8, 0.18, 2.5),
                number("milling", 0.55, -1.5, 1.5),
            ));
            let count = number("member_count", if fish || gravity { 256.0 } else { 512.0 }, 8.0, 1024.0).round() as usize;
            let seed = number("seed", 0.0, 0.0, 65535.0).round() as u32;
            let speed = number("speed", 1.0, 0.0, 2.0);
            if candidate || flock.config != Some((count, seed, fish, gravity)) || flock.last_time.is_some_and(|last| time < last) {
                flock.reset(count, seed, fish, gravity);
                if gravity {
                    flock.step(self.update, self.acceleration.as_ref(), count, vao, SIDE, 0.0, school, gravity_settings.as_ref(), seed);
                }
            }
            if candidate {
                // Bounded, reproducible snapshots independent of candidate order.
                let steps = (time.max(0.0) * speed * 3.0).round().clamp(0.0, 16.0) as u32;
                for _ in 0..steps {
                    flock.step(self.update, self.acceleration.as_ref(), count, vao, SIDE, DT, school, gravity_settings.as_ref(), seed);
                }
            } else {
                let elapsed = flock.last_time.map_or(0.0, |last| (time - last).clamp(0.0, 2.0 * DT));
                flock.last_time = Some(time);
                if speed > 0.0 && (elapsed > 0.0 || flock.next_row > 0) {
                    let remaining = count.div_ceil(SIDE as usize) as i32 - flock.next_row;
                    let rows = remaining.min(self.live_row_limit.unwrap_or(SIDE));
                    measured_rows = measured_rows.max(rows);
                    flock.step(self.update, self.acceleration.as_ref(), count, vao, rows, elapsed * speed, school, gravity_settings.as_ref(), seed);
                }
            }
            match flock_stamp_source(graph, node.id, None)? {
                Some(source) => {
                    if flock.stamp.as_ref().is_none_or(|stamp| stamp.source != source) {
                        flock.stamp = Some(Stamp::new(source)?);
                    }
                    if let Some(stamp) = &flock.stamp {
                        stamp.render(graph, vao, time);
                    }
                }
                None => flock.stamp = None,
            }
            let mut appearance = number("appearance", 1.0, 0.0, 1.0).round() as i32;
            if gravity { appearance = 0; }
            if fish && appearance != 0 { appearance = 2; }
            flock.draw(self.draw, vao, size, count, appearance,
                       number("radius", if fish { 0.048 } else { 0.024 }, 0.006, 0.1), number("yaw", 17.0, -180.0, 180.0), gravity)?;
            masks.push((node.id, flock.mask));
        }
        Ok(Masks(masks, measured_rows))
    }
}

pub(super) struct Masks(Vec<(NodeId, u32)>, pub(super) i32);

impl Masks {
    pub(super) fn render(&self, program: u32, draw: impl FnOnce()) {
        if self.0.is_empty() { draw(); return; }
        // Only texture bindings change here; the caller owns the draw target.
        let _saved = SavedGl::new(FIRST_UNIT as usize + self.0.len());
        unsafe {
            for (i, (node, texture)) in self.0.iter().enumerate() {
                let unit = FIRST_UNIT + i as u32;
                gl::ActiveTexture(gl::TEXTURE0 + unit);
                gl::BindTexture(gl::TEXTURE_2D, *texture);
                uniform_i(program, &murmuration_sampler(*node), unit as i32);
            }
        }
        draw();
    }
}

#[cfg(test)]
mod batch4_tests {
    use super::*;
    use std::time::Instant;

    // GPU tests deliberately compare the actual old and new GLSL programs,
    // on independent textures, including complete trajectories and mask draws.
    struct Harness {
        _sdl:sdl2::Sdl,
        _video:sdl2::VideoSubsystem,
        _window:sdl2::video::Window,
        _context:sdl2::video::GLContext,
        vao:u32,
    }
    impl Harness{
        fn new()->Self{
            let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
            let attr=video.gl_attr();attr.set_context_profile(sdl2::video::GLProfile::Core);attr.set_context_version(3,3);
            let window=video.window("Maker flock regression",64,64).hidden().opengl().build().unwrap();
            let context=window.gl_create_context().unwrap();
            gl::load_with(|s|video.gl_get_proc_address(s) as *const _);
            let mut vao=0;
            unsafe{
                gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
                gl::Disable(gl::BLEND);gl::Disable(gl::SCISSOR_TEST);gl::Disable(gl::DEPTH_TEST);gl::Disable(gl::DITHER);
                gl::ColorMask(gl::TRUE,gl::TRUE,gl::TRUE,gl::TRUE);
            }
            Self{_sdl:sdl,_video:video,_window:window,_context:context,vao}
        }
    }
    impl Drop for Harness{fn drop(&mut self){unsafe{gl::DeleteVertexArrays(1,&self.vao)}}}
    fn snapshot(f:&Flock,count:usize)->Vec<f32>{
        let mut out=Vec::with_capacity(count*8);
        for name in &f.state[(f.tick as usize%2)*2..(f.tick as usize%2)*2+2]{
            let mut data=vec![0.0f32;(SIDE*SIDE*4)as usize];
            unsafe{
                gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,*name);
                gl::GetTexImage(gl::TEXTURE_2D,0,gl::RGBA,gl::FLOAT,data.as_mut_ptr().cast());
                assert_eq!(gl::GetError(),gl::NO_ERROR);
            }
            out.extend_from_slice(&data[..count*4]);
        }
        out
    }
    fn compare(a:&Flock,b:&Flock,count:usize,label:&str)->(usize,f32){
        assert_eq!((a.tick,a.next_row,a.simulation_time.to_bits()),(b.tick,b.next_row,b.simulation_time.to_bits()),"{label}: tick/rows/time");
        let a=snapshot(a,count);let b=snapshot(b,count);
        let differing=a.iter().zip(&b).filter(|(x,y)|x.to_bits()!=y.to_bits()).count();
        let max=a.iter().zip(&b).map(|(x,y)|{
            assert!(x.is_finite()&&y.is_finite(),"{label}: nonfinite");
            (x-y).abs()
        }).fold(0.0,f32::max);
        assert!(max<=0.00001,"{label}: {differing} values differ, maximum {max}");
        (differing,max)
    }
    fn mask(f:&mut Flock,rt:&Runtime,vao:u32,count:usize,fish:bool,gravity:bool)->Vec<u8>{
        let (w,h)=(192,108);
        f.draw(rt.draw,vao,(w,h),count,if gravity{0}else if fish{2}else{1},if fish{0.048}else{0.024},17.0,gravity).unwrap();
        let mut data=vec![0u8;(w*h*4)as usize];
        unsafe{gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,f.mask);
            gl::GetTexImage(gl::TEXTURE_2D,0,gl::RGBA,gl::UNSIGNED_BYTE,data.as_mut_ptr().cast());
            assert_eq!(gl::GetError(),gl::NO_ERROR);
        }
        data
    }
    fn compare_mask(a:&mut Flock,b:&mut Flock,rt:&Runtime,vao:u32,count:usize,fish:bool,gravity:bool,label:&str)->(usize,u8){
        let a=mask(a,rt,vao,count,fish,gravity);let b=mask(b,rt,vao,count,fish,gravity);
        let diff=a.iter().zip(&b).filter(|(x,y)|x!=y).count();
        let delta=a.iter().zip(&b).map(|(x,y)|x.abs_diff(*y)).max().unwrap();
        assert!(delta<=1&&diff<=a.len()/1000,"{label}: {diff} differing mask bytes, max {delta}");
        (diff,delta)
    }
    fn measure(run:impl FnOnce())->f64{
        unsafe{gl::Finish()};let start=Instant::now();run();unsafe{gl::Finish()};start.elapsed().as_secs_f64()*1000.0
    }
    fn median(mut samples:Vec<f64>)->f64{samples.sort_by(f64::total_cmp);samples[samples.len()/2]}
    #[test]
    #[ignore="requires offscreen or desktop OpenGL 3.3"]
    fn particle_batch4_live_flock_trajectories_and_rendering(){
        let h=Harness::new();
        let mut rt=Runtime::default();rt.programs().unwrap();
        let accel=rt.acceleration.as_ref().expect("optional flock shaders must compile");
        for (count,seed,school,ticks) in [
            (32,1,None,12),(64,3,None,12),(128,0,None,12),(256,0,None,180),(512,37,None,40),(1024,65535,None,24),
            (256,27,Some((0.18,-1.5)),180),(512,19,Some((0.8,0.55)),40),
            (1024,65535,Some((0.8,0.55)),24),(512,7,Some((1.25,1.5)),24),
            (512,8,Some((2.5,0.55)),12),
        ]{
            let fish=school.is_some();
            let mut a=Flock::new().unwrap();let mut b=Flock::new().unwrap();
            a.reset(count,seed,fish,false);b.reset(count,seed,fish,false);
            let mut before=Vec::new();let mut after=Vec::new();
            let mut differing=0;let mut drift=0.0f32;let mut mask_diff=0;let mut mask_delta=0;
            let (mut draw_before,mut draw_after)=(Vec::new(),Vec::new());
            for tick in 0..ticks{
                let dt=if tick%11==7{DT*0.35}else{DT};
                before.push(measure(||a.step(rt.update,None,count,h.vao,SIDE,dt,school,None,seed)));
                after.push(measure(||b.step(rt.update,Some(accel),count,h.vao,SIDE,dt,school,None,seed)));
                if tick%12==0||tick+1==ticks{
                    let (diff,max)=compare(&a,&b,count,&format!("flock {fish} {count} {seed} tick {tick}"));
                    differing=differing.max(diff);drift=drift.max(max);
                    let (diff,max)=compare_mask(&mut a,&mut b,&rt,h.vao,count,fish,false,"flock mask");
                    mask_diff=mask_diff.max(diff);mask_delta=mask_delta.max(max);
                    a.mask_key=None;b.mask_key=None;
                    draw_before.push(measure(||a.draw(rt.draw,h.vao,(192,108),count,if fish{2}else{1},0.024,17.0,false).unwrap()));
                    draw_after.push(measure(||b.draw(rt.draw,h.vao,(192,108),count,if fish{2}else{1},0.024,17.0,false).unwrap()));
                }
            }
            assert_eq!(a.tick,ticks);assert_eq!(b.tick,ticks);
            eprintln!("BATCH4 flock count={count} seed={seed} school={school:?} ticks={ticks}: update_old={:.3}ms update_new={:.3}ms draw_old={:.3}ms draw_new={:.3}ms max_state_diff={differing} max_drift={drift} mask_diff={mask_diff} mask_delta={mask_delta}",median(before[1..].to_vec()),median(after[1..].to_vec()),median(draw_before),median(draw_after));
            // Partial row updates must keep the last complete source unchanged.
            a.reset(count,seed+1,fish,false);b.reset(count,seed+1,fish,false);
            let rows=count.div_ceil(SIDE as usize) as i32;
            for _ in 0..rows{
                a.step(rt.update,None,count,h.vao,1,DT,school,None,seed+1);
                b.step(rt.update,Some(accel),count,h.vao,1,DT,school,None,seed+1);
                compare(&a,&b,count,"row sliced");
            }
            assert_eq!(a.tick,1);assert_eq!(b.tick,1);
            // Pausing makes no state submissions; resizing the mask must not
            // mutate the state. Resetting seed rewinds both tick and cache.
            let old=snapshot(&b,count);
            b.draw(rt.draw,h.vao,(320,180),count,1,0.024,17.0,false).unwrap();
            assert_eq!(old,snapshot(&b,count));
            a.reset(count,seed,fish,false);b.reset(count,seed,fish,false);
            compare(&a,&b,count,"deterministic reset");
        }
        // Force crowded equal-distance ties and distant isolated particles:
        // the scalar nearest-seven path must preserve the original choices.
        let count=256;let seed=11;
        let mut a=Flock::new().unwrap();let mut b=Flock::new().unwrap();
        let mut positions=vec![[0.0f32;4];(SIDE*SIDE)as usize];
        let mut velocities=positions.clone();
        for i in 0..count{
            positions[i]=if i==0{[0.0,0.0,0.0,1.0]}else if i<20{[0.25,0.0,0.0,1.0]}
                else{[5.0+(i as f32)*1.5,0.25,5.0+(i as f32)*2.0,1.0]};
            velocities[i]=[0.92,0.01*(i%17)as f32,0.0,0.0];
        }
        for f in [&mut a,&mut b]{
            f.reset(count,seed,false,false);
            for (id,data) in f.state[..2].iter().zip([&positions,&velocities]){
                unsafe{gl::BindTexture(gl::TEXTURE_2D,*id);gl::TexSubImage2D(gl::TEXTURE_2D,0,0,0,SIDE,SIDE,gl::RGBA,gl::FLOAT,data.as_ptr().cast());}
            }
        }
        a.step(rt.update,None,count,h.vao,SIDE,DT,None,None,seed);
        b.step(rt.update,Some(accel),count,h.vao,SIDE,DT,None,None,seed);
        let (diff,drift)=compare(&a,&b,count,"ties and out-of-grid fallback");
        eprintln!("BATCH4 ties and sparse/out-of-grid: state_diff={diff} drift={drift}");
    }

    #[test]
    #[ignore="requires offscreen or desktop OpenGL 3.3"]
    fn particle_batch4_mask_cache_and_runtime_isolation(){
        let h=Harness::new();let mut rt=Runtime::default();rt.programs().unwrap();
        let mut f=Flock::new().unwrap();f.reset(256,7,true,false);
        let mut g=Flock::new().unwrap();g.reset(256,7,true,false);
        let school=Some((0.8,0.55));
        f.step(rt.update,rt.acceleration.as_ref(),256,h.vao,SIDE,DT,school,None,7);
        g.step(rt.update,None,256,h.vao,SIDE,DT,school,None,7);
        let a=mask(&mut f,&rt,h.vao,256,true,false);
        let b=mask(&mut g,&rt,h.vao,256,true,false);
        assert_eq!(a,b);
        assert!(f.mask_key.is_some());
        let cached=measure(||f.draw(rt.draw,h.vao,(192,108),256,2,0.048,17.0,false).unwrap());
        f.mask_key=None;
        let uncached=measure(||f.draw(rt.draw,h.vao,(192,108),256,2,0.048,17.0,false).unwrap());
        assert_eq!(mask(&mut f,&rt,h.vao,256,true,false),a);
        // Change appearance, radius, yaw and size independently; each
        // redraw is compared to a freshly invalidated reference.
        for (size,appearance,radius,yaw) in [((192,108),0,0.048,17.0),((192,108),0,0.06,17.0),((192,108),0,0.06,-33.0),((320,180),0,0.06,-33.0)]{
            f.draw(rt.draw,h.vao,size,256,appearance,radius,yaw,false).unwrap();
            let key=f.mask_key.unwrap();
            assert_eq!((key.size,key.appearance,key.radius,key.yaw),(size,appearance,radius.to_bits(),yaw.to_bits()));
            g.mask_key=None;g.draw(rt.draw,h.vao,size,256,appearance,radius,yaw,false).unwrap();
            let read=|flock:&Flock|{
                let mut data=vec![0u8;(size.0*size.1*4)as usize];
                unsafe{gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,flock.mask);gl::GetTexImage(gl::TEXTURE_2D,0,gl::RGBA,gl::UNSIGNED_BYTE,data.as_mut_ptr().cast());}
                data
            };
            assert_eq!(read(&f),read(&g));
        }
        // Different graph/node instance, seed or reset may never reuse
        // an earlier state or its mask.
        f.reset(256,8,true,false);assert!(f.mask_key.is_none());g.reset(256,8,true,false);
        compare(&f,&g,256,"new graph seed");
        let _=crate::maker_library::initialize();
        let graph=Graph::blank();
        let stamp="#version 330 core\nuniform float u_time;out vec4 fragColor;void main(){fragColor=vec4(u_time,0.2,0.3,1.0);}";
        f.stamp=Some(Stamp::new(stamp.to_owned()).unwrap());
        f.stamp.as_ref().unwrap().render(&graph,h.vao,0.2);
        let a=mask(&mut f,&rt,h.vao,256,true,false);
        assert!(f.mask_key.is_none());
        f.stamp.as_ref().unwrap().render(&graph,h.vao,0.8);
        let b=mask(&mut f,&rt,h.vao,256,true,false);
        assert_ne!(a,b);assert!(f.mask_key.is_none());
        f.stamp=None;let _=mask(&mut f,&rt,h.vao,256,true,false);assert!(f.mask_key.is_some());
        eprintln!("BATCH4 paused mask cached={cached:.3}ms uncached={uncached:.3}ms");
        // Candidate preparation resets state on each call, even when graph
        // identity is reused; verify deterministic fixed-time snapshots.
        let mut graph=Graph::blank();
        let node=graph.add(LIVE_FISH_SCHOOL_ID,[0.0,0.0]).unwrap();
        graph.connect(node,1,graph.nodes[0].id,0).unwrap();
        rt.prepare(&graph,h.vao,(192,108),2.0,true).unwrap();
        let first=snapshot(rt.flocks.get(&node).unwrap(),256);
        rt.prepare(&graph,h.vao,(192,108),4.0,true).unwrap();
        rt.prepare(&graph,h.vao,(192,108),2.0,true).unwrap();
        assert_eq!(first,snapshot(rt.flocks.get(&node).unwrap(),256));
        rt.prepare(&Graph::blank(),h.vao,(192,108),2.0,true).unwrap();
        assert!(rt.flocks.is_empty());
    }
    #[test]
    #[ignore="requires offscreen or desktop OpenGL 3.3"]
    fn particle_batch4_gravity_checkpoints_and_rendering(){
        let h=Harness::new();
        let mut rt=Runtime::default();rt.programs().unwrap();
        let accel=rt.acceleration.as_ref().expect("optional gravity shaders must compile");
        for (count,seed,mut settings) in [
            (256,0,GravitySettings{center:[0.0;3],strength:1.0,softening:0.16,loop_seconds:18.0}),
            (1024,65535,GravitySettings{center:[0.8,-0.8,0.6],strength:8.0,softening:0.12,loop_seconds:4.0}),
            (128,17,GravitySettings{center:[-0.2,0.4,0.0],strength:0.0,softening:0.6,loop_seconds:240.0}),
        ]{
            let mut a=Flock::new().unwrap();let mut b=Flock::new().unwrap();
            a.reset(count,seed,false,true);b.reset(count,seed,false,true);
            let mut before=Vec::new();let mut after=Vec::new();
            let mut diff=0;let mut drift=0.0f32;let mut md=0;let mut delta=0;
            // Includes startup, increasing and decreasing orbit time, large
            // jumps, loop closure, rewind and changes to live force settings.
            for i in 0..130{
                let phase=if i<100{(i as f32)/100.0}else if i<120{0.47+0.001*(i-100)as f32}else{[0.0,0.17,0.5,0.82,1.0,0.25,0.51,0.4999,0.5001,0.0][i-120]};
                if i==100{settings.center[0]+=0.013;settings.strength*=0.83;settings.softening=0.18;}
                let time=phase*settings.loop_seconds;
                a.simulation_time=time;b.simulation_time=time;
                let ma=measure(||a.step(rt.update,None,count,h.vao,SIDE,DT,None,Some(&settings),seed));
                let mb=measure(||b.step(rt.update,Some(accel),count,h.vao,SIDE,DT,None,Some(&settings),seed));
                // Compare EVERY sample; performance measurements on the
                // repeated near-turnaround samples exclude the first fill.
                let (d,m)=compare(&a,&b,count,&format!("gravity {count} {seed} phase {phase}"));
                diff=diff.max(d);drift=drift.max(m);
                if i%10==0{let(d,m)=compare_mask(&mut a,&mut b,&rt,h.vao,count,false,true,"gravity mask");md=md.max(d);delta=delta.max(m);}
                if i>103&&i<120{before.push(ma);after.push(mb);}
            }
            eprintln!("BATCH4 gravity count={count} seed={seed}: warm_update_old={:.3}ms warm_update_new={:.3}ms max_state_diff={diff} max_drift={drift} mask_diff={md} mask_delta={delta}",median(before),median(after));
            // Seed changes invalidate prefixes. Rewind/reset does not reuse
            // any previous checkpoint, even with identical graph identity.
            a.reset(count,seed.wrapping_add(1),false,true);b.reset(count,seed.wrapping_add(1),false,true);
            a.simulation_time=settings.loop_seconds*0.5;b.simulation_time=a.simulation_time;
            a.step(rt.update,None,count,h.vao,SIDE,DT,None,Some(&settings),seed.wrapping_add(1));
            b.step(rt.update,Some(accel),count,h.vao,SIDE,DT,None,Some(&settings),seed.wrapping_add(1));
            compare(&a,&b,count,"gravity new seed");
        }
    }
}
