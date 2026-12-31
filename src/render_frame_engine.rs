use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::fps_monitor::{
    FpsWarningState,
    FrameTimeWindow,
    FPS_CRITICAL_BLINK_INTERVAL,
};

struct ActiveShader {
    program: u32,
    multipass: Option<crate::compile_shader::multipass::Runtime>,
    multipass_error: Option<String>,
    policy_id: i64,
    policy_name: String,
    shader_name: String,
    source_path: Option<PathBuf>,
    channel_usage: crate::preprocess_shader::ShaderChannelUsage,
    shader_inputs: Vec<crate::isf_types::ShaderInput>,
    built_in_default: bool,
}



#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FrameOutputPolicy {
    PreserveAlpha,
    ForceOpaque,
}


#[derive(Clone)]
enum RenderFpsPolicy {
    Screensaver {
        global_rendered_fps: u32,
        fps_policy_entries: Vec<crate::load_config::FpsPolicyEntry>,
    },
    Wallpaper(
        crate::load_config::FpsPolicy,
    ),
}

impl RenderFpsPolicy {
    fn rendered_fps_for_policy(
        &self,
        policy_id: i64,
        shader_name: &str,
        source_path: Option<&Path>,
    ) -> u32 {
        match self {
            Self::Screensaver {
                global_rendered_fps,
                fps_policy_entries,
            } => {
                resolve_shader_fps(
                    (*global_rendered_fps).max(1),
                    fps_policy_entries,
                    policy_id,
                    shader_name,
                    source_path,
                )
            }
            Self::Wallpaper(policy) => {
                policy.rendered_fps_for_policy(
                    policy_id,
                    shader_name,
                    source_path,
                    None,
                )
            }
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct FrameRenderMetadata {
    pub policy_id: i64,
    pub policy_name: String,
    pub shader_name: String,
    pub shader_path: Option<PathBuf>,
    pub animation_speed: f32,
    pub texture: Option<String>,
    pub palette: Option<String>,
    pub configured_fps: u32,
    pub warning_state: FpsWarningState,
}


#[derive(Clone, Debug)]
pub(crate) enum FrameRenderEvent {
    ShaderChanged(FrameRenderMetadata),
    PerformanceChanged(FrameRenderMetadata),
}


#[derive(Clone, Debug, Default)]
pub(crate) struct FrameRenderEvents {
    pub events: Vec<FrameRenderEvent>,
}



pub(crate) struct FrameRenderEngine {
    postprocess: crate::postprocess_shader::PostprocessPipeline,
    active_shader: ActiveShader,
    vao: u32,
    start_time: Instant,
    animation_speed: f32,
    animation_speed_policy:
        crate::load_config::AnimationSpeedPolicy,
    last_shader_switch: Instant,
    shader_interval: u64,
    shader_manager: crate::manage_shader::ShaderManager,
    shader_directory: Option<PathBuf>,
    texture_manager: crate::manage_textures::TextureManager,
    subtitles: bool,
    render_fps_warning_overlay: bool,
    subtitle_placement:
        crate::parse_subtitle_placement::SubtitlePlacement,
    subtitle_overlay:
        Option<crate::display_overlay::OpenGlOverlay>,
    overlay_output_size: (u32, u32),
    lyrics_state:
        Option<crate::manage_lyrics::SharedLyricsState>,
    lyrics_overlay:
        Option<crate::display_overlay::OpenGlOverlay>,
    lyrics_overlay_state:
        crate::manage_lyrics::LyricsState,
    lyrics_overlay_output_size:
        (u32, u32),
    lyrics_panel_height: u32,
    lyrics_navigation_width: u32,
    fps_policy: RenderFpsPolicy,
    postprocess_policy:
        crate::load_config::PostprocessPolicy,
    audio_bands:
        Option<crate::audio_backend::SharedAudioBands>,
    audio_required: bool,
    audio_demand: crate::audio_backend::AudioDemandHandle,
    audio_motion_effect: crate::render_audio_motion::AudioMotionEffect,
    audio_motion_state: crate::render_audio_motion::AudioMotionState,
    audio_motion_lyrics_manager: Option<crate::manage_lyrics::LyricsManager>,
    output_policy: FrameOutputPolicy,
    configured_fps: u32,
    fps_warning_state: FpsWarningState,
    policy_fps_monitor: crate::fps_warnings::Monitor,
    fps_blink_visible: bool,
    last_fps_blink: Instant,
    frame_times: FrameTimeWindow,
    gpu_timer_queries: [u32; 2],
    target_frame_time: Duration,
    last_frame: Instant,
    audio_motion_previous_frame: Instant,
    /// Optional sampling hook; never enabled by default.
    ambient_frame_hook: Option<Box<dyn FnMut(u32, u32, u32)>>,
}




impl FrameRenderEngine {
    pub(crate) fn new(
        shader_manager: crate::manage_shader::ShaderManager,
        shader_interval: u64,
        animation_speed_policy:
            crate::load_config::AnimationSpeedPolicy,
        global_rendered_fps: u32,
        fps_policy_entries:
            Vec<
                crate::load_config::FpsPolicyEntry
            >,
        texture_policy:
            crate::load_config::TexturePolicy,
        postprocess_policy:
            crate::load_config::PostprocessPolicy,
        audio_bands:
            Option<crate::audio_backend::SharedAudioBands>,
        subtitles: bool,
        subtitle_placement:
            crate::parse_subtitle_placement::SubtitlePlacement,
        output_width: u32,
        output_height: u32,
    ) -> Result<Self, String> {
        Self::new_with_fps_policy(
            shader_manager,
            shader_interval,
            animation_speed_policy,
            None,
            RenderFpsPolicy::Screensaver {
                global_rendered_fps,
                fps_policy_entries,
            },
            FrameOutputPolicy::PreserveAlpha,
            texture_policy,
            postprocess_policy,
            audio_bands,
            subtitles,
            true,
            subtitle_placement,
            None,
            output_width,
            output_height,
        )
    }


    pub(crate) fn new_for_wallpaper(
        shader_manager: crate::manage_shader::ShaderManager,
        wallpaper_directory: &Path,
        shader_interval: u64,
        animation_speed_policy:
            crate::load_config::AnimationSpeedPolicy,
        fps_policy:
            crate::load_config::FpsPolicy,
        texture_policy:
            crate::load_config::TexturePolicy,
        postprocess_policy:
            crate::load_config::PostprocessPolicy,
        audio_bands:
            Option<crate::audio_backend::SharedAudioBands>,
        subtitles: bool,
        subtitle_placement:
            crate::parse_subtitle_placement::SubtitlePlacement,
        lyrics_state:
            Option<crate::manage_lyrics::SharedLyricsState>,
        output_width: u32,
        output_height: u32,
    ) -> Result<Self, String> {
        Self::new_with_fps_policy(
            shader_manager,
            shader_interval,
            animation_speed_policy,
            Some(wallpaper_directory.to_path_buf()),
            RenderFpsPolicy::Wallpaper(
                fps_policy
            ),
            FrameOutputPolicy::ForceOpaque,
            texture_policy,
            postprocess_policy,
            audio_bands,
            subtitles,
            false,
            subtitle_placement,
            lyrics_state,
            output_width,
            output_height,
        )
    }


    fn new_with_fps_policy(
        mut shader_manager: crate::manage_shader::ShaderManager,
        shader_interval: u64,
        animation_speed_policy:
            crate::load_config::AnimationSpeedPolicy,
        shader_directory: Option<PathBuf>,
        fps_policy: RenderFpsPolicy,
        output_policy: FrameOutputPolicy,
        texture_policy:
            crate::load_config::TexturePolicy,
        postprocess_policy:
            crate::load_config::PostprocessPolicy,
        audio_bands:
            Option<crate::audio_backend::SharedAudioBands>,
        subtitles: bool,
        render_fps_warning_overlay: bool,
        subtitle_placement:
            crate::parse_subtitle_placement::SubtitlePlacement,
        lyrics_state:
            Option<crate::manage_lyrics::SharedLyricsState>,
        output_width: u32,
        output_height: u32,
    ) -> Result<Self, String> {
        log_information(
            "[RENDER] Initializing shared frame render engine"
        );

        eprintln!("[KDE INIT DIAG] engine 1: selecting/compiling initial shader");
        let active_shader =
            select_safe_shader_program(
                &mut shader_manager,
                shader_directory.as_deref(),
            )?;

        eprintln!("[KDE INIT DIAG] engine 2: shader selected/compiled");
        let animation_speed =
            animation_speed_policy.animation_speed_for_policy(
                active_shader.policy_id,
                &active_shader.shader_name,
                active_shader.source_path.as_deref(),
                None,
            );

        log_information(
            &format!(
                "[RENDER] Animation speed: {:.3}x",
                animation_speed,
            )
        );

        log_active_shader(
            &active_shader
        );

        eprintln!("[KDE INIT DIAG] engine 3: preparing texture manager");
        let mut texture_manager =
            crate::manage_textures::TextureManager::new(
                texture_policy
            );

        texture_manager.prepare_for_policy_with_path(
            active_shader.policy_id,
            &active_shader.shader_name,
            active_shader.source_path.as_deref(),
            active_shader.channel_usage,
        )?;

        eprintln!("[KDE INIT DIAG] engine 4: textures prepared");
        texture_manager.configure_program(
            active_shader.program,
        );

        let configured_fps =
            fps_policy.rendered_fps_for_policy(
                active_shader.policy_id,
                &active_shader.shader_name,
                active_shader.source_path.as_deref(),
            );

        let subtitle_overlay =
            if subtitles {

                Some(
                    build_subtitle_overlay(
                        &active_shader,
                        &texture_manager,
                        true,
                        subtitle_placement,
                        animation_speed,
                        configured_fps,
                        FpsWarningState::Normal,
                        output_width,
                        output_height,
                    )?
                )

            } else {

                None
            };

        let postprocess_profile =
            postprocess_policy.profile_for_policy(
                active_shader.policy_id,
                &active_shader.shader_name,
                active_shader.source_path.as_deref(),
            );

        let audio_required =
            matches!(
                postprocess_profile.bloom.name(),
                "audio" | "spectral" | "loudness"
            ) || postprocess_profile.audio_motion.is_enabled();

        let audio_motion_lyrics_manager =
            if matches!(
                postprocess_profile.audio_motion,
                crate::render_audio_motion::AudioMotionEffect::WooferFromHell
            ) {
                match crate::manage_lyrics::LyricsManager::start() {
                    Ok(manager) => Some(manager),
                    Err(error) => {
                        crate::logger::warning(
                            &crate::locate_paths::runtime_log_path(),
                            &format!("[AUDIO_MOTION] Lyrics timing unavailable; using ungated spectrum: {}", error),
                        );
                        None
                    }
                }
            } else {
                None
            };

        eprintln!("[KDE INIT DIAG] engine 5: creating postprocess pipeline");
        let postprocess =
            crate::postprocess_shader::PostprocessPipeline::new(
                output_width,
                output_height,
                postprocess_profile,
            )?;

        eprintln!("[KDE INIT DIAG] engine 6: postprocess ready; allocating VAO");
        let mut vao =
            0_u32;

        unsafe {
            gl::GenVertexArrays(
                1,
                &mut vao,
            );

            gl::BindVertexArray(
                vao
            );
        }

        eprintln!("[KDE INIT DIAG] engine 7: VAO allocated; allocating GPU queries");
                let mut gpu_timer_queries =
            [0_u32; 2];

        unsafe {
            gl::GenQueries(
                2,
                gpu_timer_queries.as_mut_ptr(),
            );
        }

        if gpu_timer_queries[0] == 0
            || gpu_timer_queries[1] == 0
        {
            return Err(
                "Unable to allocate OpenGL GPU timer queries for FPS monitoring"
                    .to_string()
            );
        }


// Selection alone must not advance persistent Ordered state. At this
        // point loading, compilation, texture preparation, overlay creation,
        // and post-processing setup have all succeeded, so this policy is the
        // renderer's accepted active shader.
        eprintln!("[KDE INIT DIAG] engine 8: GPU queries allocated; recording policy");
        shader_manager.record_rendered_policy(
            active_shader.policy_id
        );

        Ok(
            Self {
                postprocess,
                active_shader,
                vao,
                start_time:
                    Instant::now(),
                animation_speed,
                animation_speed_policy,
                last_shader_switch:
                    Instant::now(),
                shader_interval,
                shader_manager,
                shader_directory,
                texture_manager,
                subtitles,
                render_fps_warning_overlay,
                subtitle_placement,
                subtitle_overlay,
                overlay_output_size:
                    (
                        output_width,
                        output_height,
                    ),
                lyrics_state,
                lyrics_overlay:
                    None,
                lyrics_overlay_state:
                    crate::manage_lyrics::LyricsState::default(),
                lyrics_overlay_output_size:
                    (0, 0),
                lyrics_panel_height: 0,
                lyrics_navigation_width: 0,
                fps_policy,
                postprocess_policy,
                audio_bands,
                audio_required,
                audio_demand: crate::audio_backend::register_audio_demand(),
                audio_motion_effect: postprocess_profile.audio_motion,
                audio_motion_state: crate::render_audio_motion::AudioMotionState::default(),
                audio_motion_lyrics_manager,
                output_policy,
                configured_fps,
                policy_fps_monitor: Default::default(),
                fps_warning_state:
                    FpsWarningState::Normal,
                fps_blink_visible:
                    true,
                last_fps_blink:
                    Instant::now(),
                frame_times:
                    FrameTimeWindow::new(),
                gpu_timer_queries,
                target_frame_time:
                    Duration::from_secs_f64(
                        1.0
                            / configured_fps.max(1) as f64
                    ),
                last_frame:
                    Instant::now(),
                audio_motion_previous_frame:
                    Instant::now(),
                ambient_frame_hook: None,
            }
        )
    }


    #[cfg(not(feature = "kde-host"))]
    pub(crate) fn reconfigure_active_wallpaper(
        &mut self,
        reload: crate::manage_wallpaper_runtime::WallpaperPolicyReload,
        width: u32,
        height: u32,
    ) -> Result<(), String> {
        let shader_name =
            self.active_shader.shader_name.clone();

        let mut replacement_texture_manager =
            crate::manage_textures::TextureManager::new(
                reload.texture_policy.clone()
            );

        replacement_texture_manager.prepare_for_policy_with_path(
            self.active_shader.policy_id,
            &shader_name,
            self.active_shader.source_path.as_deref(),
            self.active_shader.channel_usage,
        )?;

        let replacement_animation_speed =
            reload.animation_speed_policy
                .animation_speed_for_policy(
                    self.active_shader.policy_id,
                    &shader_name,
                    self.active_shader.source_path.as_deref(),
                    None,
                );

        let replacement_configured_fps =
            reload.fps_policy
                .rendered_fps_for_policy(
                    self.active_shader.policy_id,
                    &shader_name,
                    self.active_shader.source_path.as_deref(),
                    None,
                );

        let replacement_postprocess_profile =
            reload.postprocess_policy
                .profile_for_policy(
                    self.active_shader.policy_id,
                    &shader_name,
                    self.active_shader.source_path.as_deref(),
                );

        self.postprocess.resize(
            width,
            height,
        )?;

        self.postprocess.set_profile(
            replacement_postprocess_profile
        )?;

        self.audio_required =
            matches!(
                replacement_postprocess_profile.bloom.name(),
                "audio" | "spectral" | "loudness"
            ) || replacement_postprocess_profile.audio_motion.is_enabled();

        self.audio_motion_effect = replacement_postprocess_profile.audio_motion;
        if matches!(
            self.audio_motion_effect,
            crate::render_audio_motion::AudioMotionEffect::WooferFromHell
        ) && self.audio_motion_lyrics_manager.is_none() {
            self.audio_motion_lyrics_manager = crate::manage_lyrics::LyricsManager::start().ok();
        }
        if !matches!(
            self.audio_motion_effect,
            crate::render_audio_motion::AudioMotionEffect::WooferFromHell
        ) {
            self.audio_motion_lyrics_manager = None;
            self.audio_motion_state.reset();
            self.postprocess.set_audio_motion_scale(1.0);
        }

        replacement_texture_manager.configure_program(
            self.active_shader.program
        );

        self.texture_manager.delete_all();
        self.texture_manager =
            replacement_texture_manager;

        self.animation_speed_policy =
            reload.animation_speed_policy;
        self.animation_speed =
            replacement_animation_speed;

        self.fps_policy =
            RenderFpsPolicy::Wallpaper(
                reload.fps_policy
            );
        self.configured_fps =
            replacement_configured_fps.max(1);
        self.target_frame_time =
            Duration::from_secs_f64(
                1.0 / self.configured_fps as f64
            );
        self.last_frame =
            Instant::now();

        self.audio_motion_previous_frame =
            Instant::now();

        self.postprocess_policy =
            reload.postprocess_policy;

        self.subtitle_overlay =
            None;
        self.overlay_output_size =
            (width, height);
        self.fps_warning_state =
            FpsWarningState::Normal;
        self.fps_blink_visible =
            true;
        self.last_fps_blink =
            Instant::now();
        self.frame_times.clear();
        self.policy_fps_monitor = Default::default();

        log_information(
            &format!(
                "[RENDER] Reconfigured active wallpaper '{}' (speed {:.3}x, {} FPS)",
                shader_name,
                self.animation_speed,
                self.configured_fps,
            )
        );

        Ok(())
    }


    #[cfg(not(feature = "kde-host"))]
    pub(crate) fn reset_after_pause(
        &mut self,
    ) {
        self.fps_warning_state =
            FpsWarningState::Normal;

        self.fps_blink_visible =
            true;

        self.last_fps_blink =
            Instant::now();

        self.frame_times.clear();
        self.policy_fps_monitor = Default::default();

        self.last_frame =
            Instant::now();

        self.audio_motion_previous_frame =
            Instant::now();
    }


    /// Installs a caller-owned frame observer. It receives the final output
    /// framebuffer ID and drawable dimensions after postprocessing, before
    /// overlays. The callback runs on the GL context thread and must not
    /// perform network I/O or retain GL resources past context destruction.
    /// No callback is installed unless explicitly requested by the host.
    pub(crate) fn set_ambient_frame_hook(
        &mut self,
        hook: Option<Box<dyn FnMut(u32, u32, u32)>>,
    ) {
        self.ambient_frame_hook = hook;
    }

    pub(crate) fn limit_fps(
        &mut self,
    ) {
        let elapsed =
            self.last_frame.elapsed();

        if elapsed
            < self.target_frame_time
        {
            std::thread::sleep(
                self.target_frame_time
                    - elapsed
            );
        }

        self.last_frame =
            Instant::now();
    }


    fn render_scene(
        &mut self,
        width: u32,
        height: u32,
        output_framebuffer: u32,
    ) -> FpsWarningState {
        let program =
            self.active_shader.program;

        if let Err(error) =
            self.postprocess.resize(
                width,
                height,
            )
        {
            log_warning(
                &format!(
                    "[POSTPROCESS] Unable to resize scene target to {}x{}: {}",
                    width,
                    height,
                    error,
                )
            );
        }

        unsafe {
            gl::QueryCounter(
                self.gpu_timer_queries[0],
                gl::TIMESTAMP,
            );
        }

        self.postprocess
            .bind_scene_target();

        let (
            scene_width,
            scene_height,
        ) =
            self.postprocess
                .scene_dimensions();

        if let Err(error) =
            self.texture_manager
                .update_animations()
        {
            log_warning(
                &format!(
                    "[TEXTURE] Unable to update animated texture: {error}"
                )
            );
        }

        let time =
            self.start_time
                .elapsed()
                .as_secs_f32()
                * self.animation_speed;


        unsafe {
            if self.output_policy
                == FrameOutputPolicy::ForceOpaque
            {
                gl::Disable(
                    gl::BLEND
                );
            }

            gl::ColorMask(
                gl::TRUE,
                gl::TRUE,
                gl::TRUE,
                gl::TRUE,
            );

            gl::ClearColor(
                0.0,
                0.0,
                0.0,
                1.0,
            );

            gl::Clear(
                gl::COLOR_BUFFER_BIT
            );

            if self.output_policy
                == FrameOutputPolicy::ForceOpaque
            {
                gl::ColorMask(
                    gl::TRUE,
                    gl::TRUE,
                    gl::TRUE,
                    gl::FALSE,
                );
            }

            gl::UseProgram(
                program
            );

            self.texture_manager
                .bind_channels();

            crate::apply_shader_inputs::apply(
                program,
                &self.active_shader.shader_inputs,
            );

            gl::BindVertexArray(
                self.vao
            );

            let time_location =
                gl::GetUniformLocation(
                    program,
                    b"iTime\0"
                        .as_ptr()
                        as *const _,
                );

            if time_location
                != -1
            {
                gl::Uniform1f(
                    time_location,
                    time,
                );
            }

            let resolution_location =
                gl::GetUniformLocation(
                    program,
                    b"iResolution\0"
                        .as_ptr()
                        as *const _,
                );

            if resolution_location
                != -1
            {
                gl::Uniform3f(
                    resolution_location,
                    scene_width as f32,
                    scene_height as f32,
                    1.0,
                );
            }

            if let Some(runtime) = self.active_shader.multipass.as_mut() {
                let result = runtime.draw_with_speed(program, (scene_width as i32, scene_height as i32), time, self.animation_speed);
                if let Err(error) = result {
                    if self.active_shader.multipass_error.as_ref() != Some(&error) {
                        log_warning(&format!("[RENDER] Multipass draw failed: {error}"));
                        self.active_shader.multipass_error = Some(error);
                    }
                } else {
                    self.active_shader.multipass_error = None;
                }
            } else {
                gl::DrawArrays(gl::TRIANGLES, 0, 3);
            }

            if self.output_policy
                == FrameOutputPolicy::ForceOpaque
            {
                gl::ColorMask(
                    gl::TRUE,
                    gl::TRUE,
                    gl::TRUE,
                    gl::TRUE,
                );
            }
        }

        self.postprocess
            .present_scene_to_framebuffer(
                output_framebuffer
            );

        let mut gpu_start_ns =
            0_u64;
        let mut gpu_end_ns =
            0_u64;

        unsafe {
            gl::QueryCounter(
                self.gpu_timer_queries[1],
                gl::TIMESTAMP,
            );

            // The production renderer already synchronizes here. Because both
            // timestamps are complete after glFinish(), retrieving the query
            // results does not add another frame synchronization point.
            gl::Finish();

            gl::GetQueryObjectui64v(
                self.gpu_timer_queries[0],
                gl::QUERY_RESULT,
                &mut gpu_start_ns,
            );

            gl::GetQueryObjectui64v(
                self.gpu_timer_queries[1],
                gl::QUERY_RESULT,
                &mut gpu_end_ns,
            );
        }

        // The scene has been postprocessed and the GPU timing query is
        // complete. Observe before text/FPS/lyrics overlays are drawn.
        // Host owns enabling, throttling, and any readback implementation.
        if let Some(hook) = self.ambient_frame_hook.as_mut() {
            hook(output_framebuffer, width, height);
        }

        let gpu_elapsed_ns =
            gpu_end_ns.saturating_sub(
                gpu_start_ns
            );

        let gpu_elapsed =
            Duration::from_secs_f64(
                gpu_elapsed_ns as f64
                    / 1_000_000_000.0
            );

        self.frame_times.record(
            gpu_elapsed,
            self.configured_fps,
        ).warning_state
    }


    pub(crate) fn render_frame(
        &mut self,
        width: u32,
        height: u32,
    ) -> FrameRenderEvents {
        self.render_frame_to_framebuffer(
            width,
            height,
            0,
        )
    }


    /// Render one frame into a framebuffer owned by the active presentation
    /// host. The normal SDL path continues to call `render_frame()` and uses
    /// framebuffer zero. Embedded hosts such as KDE/Qt Quick pass the
    /// scene-graph framebuffer that was active when the render node began.
    pub(crate) fn render_frame_to_framebuffer(
        &mut self,
        width: u32,
        height: u32,
        output_framebuffer: u32,
    ) -> FrameRenderEvents {
        // Audio capture follows the renderer that currently owns presentation.
        // Reasserting once per frame is cheap (unchanged values are a no-op)
        // and lets a paused wallpaper restart Audio Bloom immediately when it
        // resumes after a screensaver or editor temporarily owned presentation.
        self.audio_demand.set_required(
            self.audio_required
        );

        let current_audio_bands =
            self.audio_bands
                .as_ref()
                .and_then(
                    |shared| {
                        shared
                            .read()
                            .ok()
                            .map(
                                |bands| *bands
                            )
                    }
                )
                .unwrap_or_default();

        self.postprocess.set_audio_bands(
            current_audio_bands
        );

        let audio_motion_frame_seconds =
            self.audio_motion_previous_frame
                .elapsed()
                .as_secs_f32();

        self.audio_motion_previous_frame =
            Instant::now();

        match self.audio_motion_effect {
            crate::render_audio_motion::AudioMotionEffect::WooferFromHell => {
                let spectrum = crate::analyze_audio::shared_audio_motion_spectrum()
                    .read().ok().map(|value| *value).unwrap_or_default();
                let vocal_timing = self.audio_motion_lyrics_manager.as_ref()
                    .map(|manager| manager.current_vocal_timing_state()).unwrap_or_default();
                let scale = self.audio_motion_state.update(
                    spectrum, audio_motion_frame_seconds, &vocal_timing);
                self.postprocess.set_audio_motion_scale(scale);
                self.postprocess.set_audio_motion_fft_trace(
                    [0.0; crate::analyze_audio::AUDIO_MOTION_TRACE_CHANNELS]);
                self.postprocess.set_audio_motion_rotation_turns(0.0);
            }
            crate::render_audio_motion::AudioMotionEffect::FftMirrorWarp => {
                let spectrum = crate::analyze_audio::shared_audio_motion_fft_trace()
                    .read().ok().map(|value| *value).unwrap_or_default();
                let trace = self.audio_motion_state.update_fft_mirror_warp(
                    spectrum, audio_motion_frame_seconds);
                self.postprocess.set_audio_motion_scale(1.0);
                self.postprocess.set_audio_motion_fft_trace(trace);
                self.postprocess.set_audio_motion_rotation_turns(0.0);
            }
            crate::render_audio_motion::AudioMotionEffect::PolarPropeller => {
                let spectrum = crate::analyze_audio::shared_audio_motion_fft_trace()
                    .read().ok().map(|value| *value).unwrap_or_default();
                let trace = self.audio_motion_state.update_polar_propeller(
                    spectrum, audio_motion_frame_seconds);
                self.postprocess.set_audio_motion_scale(1.0);
                self.postprocess.set_audio_motion_fft_trace(trace);
                self.postprocess.set_audio_motion_rotation_turns(
                    self.audio_motion_state.polar_rotation_turns());
            }
            crate::render_audio_motion::AudioMotionEffect::Off => {
                self.audio_motion_state.reset();
                self.postprocess.set_audio_motion_scale(1.0);
                self.postprocess.set_audio_motion_fft_trace(
                    [0.0; crate::analyze_audio::AUDIO_MOTION_TRACE_CHANNELS]);
                self.postprocess.set_audio_motion_rotation_turns(0.0);
            }
        }

        let shader_changed =
            self.maybe_switch_shader(
                width,
                height,
            );

        let warning_state =
            self.render_scene(
                width,
                height,
                output_framebuffer,
            );

        if !self.active_shader.built_in_default && self.active_shader.multipass_error.is_none() {
            self.policy_fps_monitor.frame(
                self.active_shader.policy_id, width, height, self.configured_fps,
            );
        }

        let warning_changed =
            warning_state
                != self.fps_warning_state;

        if warning_changed {
            self.fps_warning_state =
                warning_state;
            self.fps_blink_visible =
                true;
            self.last_fps_blink =
                Instant::now();
        }

        let mut blink_changed =
            false;

        if self.fps_warning_state
            == FpsWarningState::Critical
            && self.last_fps_blink.elapsed()
                >= FPS_CRITICAL_BLINK_INTERVAL
        {
            self.fps_blink_visible =
                !self.fps_blink_visible;
            self.last_fps_blink =
                Instant::now();
            blink_changed =
                true;
        }

        let overlay_warning_state =
            if self.fps_warning_state
                == FpsWarningState::Critical
                && !self.fps_blink_visible
            {
                FpsWarningState::CriticalHidden
            } else {
                self.fps_warning_state
            };

        let warning_overlay_active =
            self.render_fps_warning_overlay
                && self.fps_warning_state
                    != FpsWarningState::Normal;

        let overlay_should_display =
            self.subtitles
                || warning_overlay_active;

        if overlay_should_display {

            let current_size =
                (
                    width,
                    height,
                );

            if current_size
                != self.overlay_output_size
                || warning_changed
                || blink_changed
                || self.subtitle_overlay.is_none()
            {
                match build_subtitle_overlay(
                    &self.active_shader,
                    &self.texture_manager,
                    self.subtitles,
                    self.subtitle_placement,
                    self.animation_speed,
                    self.configured_fps,
                    overlay_warning_state,
                    width,
                    height,
                ) {

                    Ok(overlay) => {
                        self.subtitle_overlay =
                            Some(
                                overlay
                            );

                        self.overlay_output_size =
                            current_size;
                    }

                    Err(error) => {
                        log_warning(
                            &format!(
                                "[SUBTITLE] Unable to rebuild overlay after resize: {}",
                                error,
                            )
                        );

                        self.subtitle_overlay =
                            None;
                    }
                }
            }

            if let Some(overlay) =
                self.subtitle_overlay
                    .as_ref()
            {
                overlay.display(
                    width,
                    height,
                );
            }

        } else {

            self.subtitle_overlay =
                None;
        }

        self.display_lyrics_overlay(
            width,
            height,
        );


        let mut events =
            FrameRenderEvents::default();

        if shader_changed {
            events.events.push(
                FrameRenderEvent::ShaderChanged(
                    self.current_metadata()
                )
            );
        }

        if warning_changed {
            events.events.push(
                FrameRenderEvent::PerformanceChanged(
                    self.current_metadata()
                )
            );
        }

        events
    }


    fn display_lyrics_overlay(
        &mut self,
        width: u32,
        height: u32,
    ) {
        let Some(shared_state) =
            self.lyrics_state.as_ref()
        else {
            self.lyrics_overlay = None;
            self.lyrics_panel_height = 0;
            self.lyrics_overlay_output_size=(0,0);
            return;
        };

        let state =
            shared_state
                .lock()
                .map(
                    |state| state.clone()
                )
                .unwrap_or_default().for_presentation();

        if state.current.is_none() && state.progress.is_none() {
            self.lyrics_overlay = None;
            self.lyrics_panel_height = 0;
            self.lyrics_overlay_state = state;
            self.lyrics_overlay_output_size=(0,0);
            return;
        }

        let current_size =
            (width, height);

        if !self.lyrics_overlay_state.same_text(&state)
            || self.lyrics_overlay_state.can_go_previous != state.can_go_previous
            || self.lyrics_overlay_state.can_go_next != state.can_go_next
            || self.lyrics_overlay_output_size != current_size
        {
            match crate::construct_text_overlay::construct_lyrics_panel_for_state(&state,width,height)
            .and_then(
                |constructed| {
                    let panel_height = constructed.height;
                    let navigation_width = constructed.lyrics_navigation_width;
                    crate::display_overlay::OpenGlOverlay::refresh_lyrics(
                        self.lyrics_overlay.take(),constructed,
                        crate::parse_subtitle_placement::parse(None).placement,
                    ).map(|overlay| (overlay, panel_height, navigation_width))
                }
            ) {
                Ok((overlay, panel_height, navigation_width)) => {
                    self.lyrics_navigation_width = navigation_width;
                    self.lyrics_panel_height = panel_height;
                    self.lyrics_overlay = Some(overlay);
                    self.lyrics_overlay_state = state.clone();
                    self.lyrics_overlay_output_size = current_size;
                }

                Err(error) => {
                    log_warning(
                        &format!(
                            "[LYRICS] Unable to build synchronized lyrics overlay: {}",
                            error,
                        )
                    );
                    self.lyrics_overlay = None;
                    self.lyrics_panel_height = 0;
                    self.lyrics_navigation_width = 0;
                    self.lyrics_overlay_state=state.clone();
                    self.lyrics_overlay_output_size=current_size;
                }
            }
        }

        if let Some(overlay) =
            self.lyrics_overlay.as_ref()
        {
            overlay.display_bottom_edge(width, height);
            if let Some(progress) = state.progress.as_ref() {
                overlay.display_progress_bottom_edge(width, progress.fraction());
            }
        }
    }


    /// Bounds of the last successfully rendered lyrics panel, in window-local
    /// coordinates with the origin at the upper-left. None when no panel exists.
    pub(crate) fn lyrics_navigation_width(&self) -> u32 { self.lyrics_navigation_width }
    pub(crate) fn lyrics_interaction_bounds(&self)->Option<crate::manage_lyrics::presentation::PanelBounds>{
        let (w,h)=self.lyrics_overlay_output_size;
        self.lyrics_panel_bounds()?;
        Some(self.lyrics_overlay.as_ref()?.lyrics_bounds(w,h))
    }

    /// Provider selected for the last rendered lyrics panel, not for Audio Motion.
    pub(crate) fn lyrics_presented_source(&self) -> Option<&str> {
        self.lyrics_overlay.as_ref()?;
        self.lyrics_overlay_state.panel_details.as_ref().map(|details| details.source.as_str())
    }

    pub(crate) fn lyrics_panel_bounds(&self) -> Option<(u32, u32, u32, u32)> {
        let (width, height) = self.lyrics_overlay_output_size;
        if self.lyrics_overlay.is_none() || self.lyrics_panel_height == 0
            || width == 0 || height == 0
        {
            return None;
        }
        let panel_height = self.lyrics_panel_height.min(height);
        Some((0, height - panel_height, width, panel_height))
    }

    pub(crate) fn current_metadata(
        &self,
    ) -> FrameRenderMetadata {
        let selection =
            self.texture_manager
                .active_specification_selection();

        FrameRenderMetadata {
            policy_id:
                self.active_shader.policy_id,
            policy_name:
                self.active_shader.policy_name.clone(),
            shader_name:
                self.active_shader.shader_name.clone(),
            shader_path:
                self.active_shader.source_path.clone(),
            animation_speed:
                self.animation_speed,
            texture:
                selection.map(
                    |(specification, _)| {
                        localized_texture_display_name(&specification)
                    }
                ),
            palette:
                selection.map(
                    |(_, palette)| {
                        palette.name().to_string()
                    }
                ),
            configured_fps:
                self.configured_fps.max(1),
            warning_state:
                self.fps_warning_state,
        }
    }


    fn maybe_switch_shader(
        &mut self,
        width: u32,
        height: u32,
    ) -> bool {
        if self.shader_interval == 0
            || self.last_shader_switch
                .elapsed()
                .as_secs()
                < self.shader_interval
        {
            return false;
        }

        match select_safe_shader_program(
            &mut self.shader_manager,
            self.shader_directory.as_deref(),
        ) {
            Ok(new_shader) => {
                if let Err(error) =
                    self.texture_manager.prepare_for_policy_with_path(
                        new_shader.policy_id,
                        &new_shader.shader_name,
                        new_shader.source_path.as_deref(),
                        new_shader.channel_usage,
                    )
                {
                    unsafe {
                        if new_shader.program
                            != 0
                        {
                            gl::DeleteProgram(
                                new_shader.program
                            );
                        }
                    }

                    log_warning(
                        &format!(
                            "[RENDER] Replacement shader texture preparation failed: {error}"
                        )
                    );

                    self.last_shader_switch =
                        Instant::now();

                    return false;
                }

                self.texture_manager.configure_program(
                    new_shader.program,
                );

                let new_animation_speed =
                    self.animation_speed_policy
                        .animation_speed_for_policy(
                            new_shader.policy_id,
                            &new_shader.shader_name,
                            new_shader.source_path.as_deref(),
                            None,
                        );


                let new_configured_fps =
                    self.fps_policy
                        .rendered_fps_for_policy(
                            new_shader.policy_id,
                            &new_shader.shader_name,
                            new_shader.source_path.as_deref(),
                        );

                let new_postprocess_profile =
                    self.postprocess_policy
                        .profile_for_policy(
                            new_shader.policy_id,
                            &new_shader.shader_name,
                            new_shader.source_path.as_deref(),
                        );

                let new_overlay =
                    if self.subtitles {

                        match build_subtitle_overlay(
                            &new_shader,
                            &self.texture_manager,
                            true,
                            self.subtitle_placement,
                            new_animation_speed,
                            new_configured_fps,
                            FpsWarningState::Normal,
                            width,
                            height,
                        ) {

                            Ok(overlay) => {
                                Some(
                                    overlay
                                )
                            }

                            Err(error) => {
                                log_warning(
                                    &format!(
                                        "[SUBTITLE] Unable to construct replacement shader overlay: {}",
                                        error,
                                    )
                                );

                                None
                            }
                        }

                    } else {

                        None
                    };

                let old_program =
                    self.active_shader.program;

                if let Err(error) =
                    self.postprocess.set_profile(
                        new_postprocess_profile
                    )
                {
                    unsafe {
                        if new_shader.program
                            != 0
                        {
                            gl::DeleteProgram(
                                new_shader.program
                            );
                        }
                    }

                    log_warning(
                        &format!(
                            "[POSTPROCESS] Unable to apply replacement shader profile: {}",
                            error,
                        )
                    );

                    self.last_shader_switch =
                        Instant::now();

                    return false;
                }

                self.audio_required =
                    matches!(
                        new_postprocess_profile.bloom.name(),
                        "audio" | "spectral" | "loudness"
                    ) || new_postprocess_profile.audio_motion.is_enabled();
                self.audio_motion_effect = new_postprocess_profile.audio_motion;
                if matches!(
            self.audio_motion_effect,
            crate::render_audio_motion::AudioMotionEffect::WooferFromHell
        ) && self.audio_motion_lyrics_manager.is_none() {
                    self.audio_motion_lyrics_manager = crate::manage_lyrics::LyricsManager::start().ok();
                }
                if !matches!(
                    self.audio_motion_effect,
                    crate::render_audio_motion::AudioMotionEffect::WooferFromHell
                ) {
                    self.audio_motion_lyrics_manager = None;
                    self.audio_motion_state.reset();
                }

                self.active_shader =
                    new_shader;

                self.start_time =
                    Instant::now();

                self.animation_speed =
                    new_animation_speed;

                log_information(
                    &format!(
                        "[RENDER] Animation speed: {:.3}x",
                        self.animation_speed,
                    )
                );

                self.configured_fps =
                    new_configured_fps;

                self.target_frame_time =
                    Duration::from_secs_f64(
                        1.0
                            / new_configured_fps.max(1) as f64
                    );

                self.subtitle_overlay =
                    new_overlay;

                self.overlay_output_size =
                    (
                        width,
                        height,
                    );

                self.fps_warning_state =
                    FpsWarningState::Normal;

                self.frame_times.clear();
                self.policy_fps_monitor = Default::default();

                unsafe {
                    if old_program
                        != 0
                    {
                        gl::DeleteProgram(
                            old_program
                        );
                    }
                }

                self.last_shader_switch =
                    Instant::now();

                log_active_shader(
                    &self.active_shader
                );

                self.shader_manager.record_rendered_policy(
                    self.active_shader.policy_id
                );

                log_information(
                    "[RENDER] Shader switch complete"
                );

                true
            }

            Err(error) => {
                log_warning(
                    &format!(
                        "[RENDER] No replacement shader available: {error}"
                    )
                );

                self.last_shader_switch =
                    Instant::now();

                false
            }
        }
    }
}


impl Drop for FrameRenderEngine {
    fn drop(
        &mut self,
    ) {
        self.subtitle_overlay =
            None;

        self.texture_manager
            .delete_all();

        unsafe {
            if self.active_shader.program
                != 0
            {
                gl::DeleteProgram(
                    self.active_shader.program
                );
            }

            if self.vao
                != 0
            {
                gl::DeleteVertexArrays(
                    1,
                    &self.vao,
                );
            }

            if self.gpu_timer_queries[0] != 0
                || self.gpu_timer_queries[1] != 0
            {
                gl::DeleteQueries(
                    2,
                    self.gpu_timer_queries.as_ptr(),
                );
            }
        }

        log_debug(
            "[RENDER] Frame render engine dropped"
        );
    }
}


fn paths_refer_to_same_file(
    left: &Path,
    right: &Path,
) -> bool {

    match (
        std::fs::canonicalize(left),
        std::fs::canonicalize(right),
    ) {
        (
            Ok(left),
            Ok(right),
        ) => {
            left == right
        }

        _ => {
            left == right
        }
    }
}


fn resolve_shader_fps(
    global_rendered_fps: u32,
    fps_policy_entries:
        &[
            crate::load_config::FpsPolicyEntry
        ],
    policy_id: i64,
    shader_name: &str,
    source_path: Option<&Path>,
) -> u32 {

    if policy_id > 0 {
        if let Some(entry) =
            fps_policy_entries
                .iter()
                .find(
                    |entry| {
                        entry.policy_id
                            == policy_id
                    }
                )
        {
            return entry.rendered_fps.max(
                1
            );
        }
    }


    if let Some(source_path) =
        source_path
    {
        if let Some(entry) =
            fps_policy_entries
                .iter()
                .find(
                    |entry| {
                        entry.source_path
                            .as_deref()
                            .is_some_and(
                                |policy_path| {
                                    paths_refer_to_same_file(
                                        policy_path,
                                        source_path,
                                    )
                                }
                            )
                    }
                )
        {
            return entry.rendered_fps.max(
                1
            );
        }
    }


    fps_policy_entries
        .iter()
        .find(
            |fps_policy_entry| {
                fps_policy_entry.source_path.is_none()
                    && fps_policy_entry
                        .shader
                        .eq_ignore_ascii_case(
                            shader_name
                        )
            }
        )
        .map(
            |fps_policy_entry| {
                fps_policy_entry.rendered_fps
            }
        )
        .unwrap_or(
            global_rendered_fps
        )
        .max(
            1
        )
}


fn render_runtime_text(
    key: &str,
) -> String {

    #[cfg(not(feature = "kde-host"))]
    {
        return crate::manage_localization::runtime_text(
            key
        );
    }

    #[cfg(feature = "kde-host")]
    {
        match key {
            "texture.family.marble" => "Marble",
            "texture.family.clouds" => "Clouds",
            "texture.family.cells" => "Cells",
            "texture.family.mesh" => "Mesh",
            "texture.family.radial" => "Radial",
            "texture.family.noise" => "Noise",
            "texture.family.bricks" => "Bricks",
            "texture.family.hexagons" => "Hexagons",
            "texture.family.facets" => "Facets",
            "texture.family.skulls" => "Skulls",
            "texture.family.scales" => "Scales",
            "texture.family.eyes" => "Eyes",
            "overlay.collect_more_shaders" => {
                "Collect more shaders at https://editor.isf.video/shaders and https://shadertoy.com/browse"
            }
            _ => key,
        }
        .to_string()
    }
}


fn localized_texture_display_name(
    specification: &crate::parse_texture_specification::TextureSpecification,
) -> String {

    let key =
        match specification.family.name() {
            "marble" => "texture.family.marble",
            "clouds" => "texture.family.clouds",
            "cells" => "texture.family.cells",
            "mesh" => "texture.family.mesh",
            "radial" => "texture.family.radial",
            "noise" => "texture.family.noise",
            "bricks" => "texture.family.bricks",
            "hexagons" => "texture.family.hexagons",
            "facets" => "texture.family.facets",
            "skulls" => "texture.family.skulls",
            "scales" => "texture.family.scales",
            "eyes" => "texture.family.eyes",
            _ => return specification.display_name(),
        };

    let family_name =
        render_runtime_text(
            key
        );

    if specification.count_was_explicit {
        format!(
            "{} ({})",
            family_name,
            specification.requested_primitive_count,
        )
    } else {
        family_name
    }
}


fn format_animation_speed(
    speed: f32,
) -> String {

    if speed.fract() == 0.0 {
        format!(
            "×{speed:.1}"
        )
    } else {
        format!(
            "×{speed}"
        )
    }
}


fn build_subtitle_overlay(
    shader: &ActiveShader,
    texture_manager:
        &crate::manage_textures::TextureManager,
    include_descriptor:
        bool,
    placement:
        crate::parse_subtitle_placement::SubtitlePlacement,
    animation_speed: f32,
    configured_fps: u32,
    warning_state:
        FpsWarningState,
    output_width: u32,
    output_height: u32,
) -> Result<
    crate::display_overlay::OpenGlOverlay,
    String,
> {

    let (
        texture,
        palette,
    ) =
        texture_manager
            .active_specification_selection()
            .map(
                |(
                    specification,
                    palette,
                )| {
                    (
                        Some(
                            if specification.count_was_explicit {
                                localized_texture_display_name(&specification)
                            } else {
                                format!(
                                    "{} ({})",
                                    localized_texture_display_name(&specification),
                                    specification.requested_primitive_count,
                                )
                            }
                        ),
                        Some(
                            palette.to_string()
                        ),
                    )
                }
            )
            .unwrap_or(
                (
                    None,
                    None,
                )
            );

    let descriptor =
        if include_descriptor {

            let shader_file_name =
                Path::new(
                    &shader.shader_name
                )
                .file_name()
                .and_then(
                    |name| name.to_str()
                );

            let shader_label =
                if shader.built_in_default
                    || shader_file_name
                        .is_some_and(
                            |name| {
                                name.eq_ignore_ascii_case(
                                    "default.glsl"
                                )
                            }
                        )
                {
                    render_runtime_text(
                        "overlay.collect_more_shaders"
                    )
                } else {
                    shader.policy_name
                        .clone()
                };

            let shader_label =
                format!(
                    "{} | {}",
                    shader_label,
                    format_animation_speed(
                        animation_speed
                    ),
                );

            crate::construct_text_overlay::OverlayDescriptor {
                shader:
                    Some(
                        shader_label
                    ),
                texture,
                palette,
            }

        } else {

            crate::construct_text_overlay::OverlayDescriptor::default()
        };

    crate::display_overlay::OpenGlOverlay::new_with_fps_warning(
        &descriptor,
        configured_fps,
        warning_state,
        placement,
        output_width,
        output_height,
    )
}


fn select_safe_shader_program(
    shader_manager: &mut crate::manage_shader::ShaderManager,
    shader_directory: Option<&Path>,
) -> Result<ActiveShader, String> {
    let maximum_attempts =
        shader_manager.shader_count();

    for _ in
        0..maximum_attempts
    {
        let Some(requested_shader) =
            shader_manager.next_entry()
        else {
            break;
        };

        let requested_shader_name =
            requested_shader.name.clone();

        let resolved_source_path =
            requested_shader.source_path.clone()
                .or_else(
                    || {
                        shader_directory.map(
                            |directory| {
                                directory.join(
                                    &requested_shader_name
                                )
                            }
                        )
                    }
                );

        log_debug(
            &format!(
                "[RENDER] Evaluating shader: {requested_shader_name}"
            )
        );

        let managed_source_path =
            crate::locate_paths::shader_dir()
                .join(
                    &requested_shader_name
                );


        let is_managed_shader =
            resolved_source_path
                .as_ref()
                .is_none_or(
                    |path| {
                        paths_refer_to_same_file(
                            path,
                            &managed_source_path,
                        )
                    }
                );


        let loaded_shader =
            if is_managed_shader
            {
                crate::load_shader::load_shader(
                    &requested_shader_name
                )
            } else if let Some(source_path) =
                resolved_source_path.as_ref()
            {
                // Explicit-source and genuinely external shaders are loaded
                // directly from their physical source location.
                crate::load_shader::load_shader_for_preview(
                    source_path
                )
            } else {
                crate::load_shader::load_shader(
                    &requested_shader_name
                )
            };

        match loaded_shader {
            crate::load_shader::ShaderLoadResult::Ready {
                source,
                shader_name,
                built_in_default,
                channel_usage,
                shader_inputs,
            } => {
                match crate::compile_shader::multipass::build(
                    crate::define_constants::VERTEX_SHADER,
                    &source,
                ) {

                    Ok((program, multipass)) => {

                        return Ok(
                            ActiveShader {
                                program,
                                multipass,
                                multipass_error: None,
                                policy_id:
                                    requested_shader.policy_id,
                                policy_name:
                                    requested_shader.policy_name.clone(),
                                shader_name,
                                source_path:
                                    if built_in_default {
                                        None
                                    } else {
                                        resolved_source_path.clone()
                                            .or_else(
                                                || {
                                                    Some(
                                                        crate::locate_paths::shader_dir()
                                                            .join(
                                                                &requested_shader_name
                                                            )
                                                    )
                                                }
                                            )
                                    },
                                channel_usage,
                                shader_inputs,
                                built_in_default,
                            }
                        );
                    }

                    Err(error) => {

                        log_warning(
                            &format!(
                                "[RENDER] Shader compilation failed: {} ({})",
                                requested_shader_name,
                                error,
                            )
                        );


                        if is_managed_shader {
                            if let Err(status_error) =
                                crate::manage_shader::record_compile_error(
                                    &requested_shader_name,
                                    &error,
                                )
                            {
                                log_warning(
                                    &format!(
                                        "[RENDER] Unable to persist Compile Error status for '{}': {}",
                                        requested_shader_name,
                                        status_error,
                                    )
                                );
                            }
                        }


                        shader_manager.remove_entry(
                            &requested_shader
                        );
                    }
                }
            }

            crate::load_shader::ShaderLoadResult::Rejected {
                reasons,
                ..
            } => {
                log_warning(
                    &format!(
                        "[RENDER] Shader rejected: {} ({})",
                        requested_shader_name,
                        reasons.join(
                            "; "
                        ),
                    )
                );

                shader_manager.remove_entry(
                    &requested_shader
                );
            }

            crate::load_shader::ShaderLoadResult::Unavailable {
                error,
                ..
            } => {
                log_warning(
                    &format!(
                        "[RENDER] Shader unavailable: {} ({})",
                        requested_shader_name,
                        error,
                    )
                );

                shader_manager.remove_entry(
                    &requested_shader
                );
            }
        }
    }

    log_warning(
        "[RENDER] No usable user shaders remain; loading built-in default"
    );

    match crate::load_shader::load_builtin_default_shader() {
        crate::load_shader::ShaderLoadResult::Ready {
            source,
            shader_name,
            built_in_default,
            channel_usage,
            shader_inputs,
        } => {
            let program =
                crate::compile_shader::build_program(
                    crate::define_constants::VERTEX_SHADER,
                    &source,
                )
                .map_err(
                    |error| {
                        format!(
                            "Built-in default shader compilation failed: {}",
                            error,
                        )
                    }
                )?;

            Ok(
                ActiveShader {
                    program,
                    multipass: None,
                    multipass_error: None,
                    policy_id:
                        0,
                    policy_name:
                        shader_name.clone(),
                    shader_name,
                    source_path: None,
                    channel_usage,
                    shader_inputs,
                    built_in_default,
                }
            )
        }

        crate::load_shader::ShaderLoadResult::Rejected {
            reasons,
            ..
        } => {
            Err(
                format!(
                    "Built-in default shader was rejected: {}",
                    reasons.join(
                        "; "
                    ),
                )
            )
        }

        crate::load_shader::ShaderLoadResult::Unavailable {
            error,
            ..
        } => {
            Err(
                format!(
                    "Built-in default shader is unavailable: {error}"
                )
            )
        }
    }
}


fn log_active_shader(
    shader: &ActiveShader,
) {
    let used_channels =
        shader
            .channel_usage
            .channels
            .iter()
            .enumerate()
            .filter_map(
                |(index, used)| {
                    if *used {
                        Some(
                            format!(
                                "iChannel{index}"
                            )
                        )
                    } else {
                        None
                    }
                }
            )
            .collect::<Vec<_>>();

    let channel_description =
        if used_channels.is_empty() {
            "none".to_string()
        } else {
            used_channels.join(
                ", "
            )
        };

    log_information(
        &format!(
            "[RENDER] Active shader: {} (policy_id: {}, policy: '{}', built-in: {}, channels: {}, mipmaps: {})",
            shader.shader_name,
            shader.policy_id,
            shader.policy_name,
            shader.built_in_default,
            channel_description,
            shader.channel_usage.requires_mipmaps,
        )
    );
}


fn log_debug(
    message: &str,
) {
    let logfile: PathBuf =
        crate::locate_paths::runtime_log_path();

    crate::logger::debug(
        &logfile,
        message,
    );
}


fn log_information(
    message: &str,
) {
    let logfile: PathBuf =
        crate::locate_paths::runtime_log_path();

    crate::logger::information(
        &logfile,
        message,
    );
}


fn log_warning(
    message: &str,
) {
    let logfile: PathBuf =
        crate::locate_paths::runtime_log_path();

    crate::logger::warning(
        &logfile,
        message,
    );
}

