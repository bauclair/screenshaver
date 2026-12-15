//! OpenGL state and render passes for Maker's live flock.
use super::{link, location, uniform_1f, uniform_2f, uniform_3f, VERT};
use crate::maker_graph::{Graph, NodeId};
use crate::maker_compiler::{GravitySettings, LIVE_FISH_SCHOOL_ID, LIVE_GRAVITY_ID, flock_stamp_source, is_live_flock, murmuration_sampler};
use crate::manage_localization::runtime_text_or_factory_english as text;
use std::collections::HashMap;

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
            gl::GetIntegerv(gl::VIEWPORT, viewport.as_mut_ptr());
            gl::GetFloatv(gl::COLOR_CLEAR_VALUE, clear.as_mut_ptr());
            Self {
                active, textures, viewport, clear,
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

#[derive(Default)]
struct Flock {
    state: [u32; 4],
    buffers: [u32; 2],
    mask: u32,
    mask_buffer: u32,
    stamp: Option<Stamp>,
    size: (i32, i32),
    config: Option<(usize, u32, bool, bool)>,
    tick: u32,
    last_time: Option<f32>,
    next_row: i32,
    step_dt: f32,
    simulation_time: f32,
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
    }

    fn bind_state(&self) {
        for unit in 0..2 {
            unsafe {
                gl::ActiveTexture(gl::TEXTURE0 + unit);
                gl::BindTexture(gl::TEXTURE_2D, self.state[(self.tick as usize % 2) * 2 + unit as usize]);
            }
        }
    }

    fn step(&mut self, program: u32, count: usize, vao: u32, row_budget: i32, dt: f32, school: Option<(f32, f32)>, gravity: Option<&GravitySettings>, seed: u32) {
        let total_rows = count.div_ceil(SIDE as usize) as i32;
        let rows = row_budget.min(total_rows - self.next_row);
        if self.next_row == 0 {
            self.step_dt = dt;
        }
        unsafe {
            gl::BindFramebuffer(gl::DRAW_FRAMEBUFFER, self.buffers[(self.tick as usize + 1) % 2]);
            gl::Viewport(0, self.next_row, SIDE, rows);
            gl::UseProgram(program);
            gl::BindVertexArray(vao);
            self.bind_state();
            uniform_i(program, "count", count as i32);
            uniform_1f(program, "time", self.simulation_time);
            uniform_1f(program, "dt", self.step_dt);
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
        }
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
        let _saved = SavedGl::new(3);
        self.programs()?;
        unsafe {
            gl::ActiveTexture(gl::TEXTURE0);
            gl::Disable(gl::SCISSOR_TEST);
            gl::Disable(gl::DEPTH_TEST);
            gl::Disable(gl::BLEND);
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
                    flock.step(self.update, count, vao, SIDE, 0.0, school, gravity_settings.as_ref(), seed);
                }
            }
            if candidate {
                // Bounded, reproducible snapshots independent of candidate order.
                let steps = (time.max(0.0) * speed * 3.0).round().clamp(0.0, 16.0) as u32;
                for _ in 0..steps {
                    flock.step(self.update, count, vao, SIDE, DT, school, gravity_settings.as_ref(), seed);
                }
            } else {
                let elapsed = flock.last_time.map_or(0.0, |last| (time - last).clamp(0.0, 2.0 * DT));
                flock.last_time = Some(time);
                if speed > 0.0 && (elapsed > 0.0 || flock.next_row > 0) {
                    let remaining = count.div_ceil(SIDE as usize) as i32 - flock.next_row;
                    let rows = remaining.min(self.live_row_limit.unwrap_or(SIDE));
                    measured_rows = measured_rows.max(rows);
                    flock.step(self.update, count, vao, rows, elapsed * speed, school, gravity_settings.as_ref(), seed);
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
