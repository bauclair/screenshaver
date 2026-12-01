// Stage 2C: dedicated X11 Windowshader lifecycle.
// Retains the proven GLX presentation and frame-render behavior.
// x11_wallpaper.rs
//
// Native X11 wallpaper backend using a GLX-selected visual.
//
// Stage 4E:
//
// ✓ Selects a modern GLX framebuffer configuration.
// ✓ Creates the X11 window with the visual required by that configuration.
// ✓ Creates an explicit GLXWindow drawable for the X11 window.
// ✓ Applies EWMH desktop-window semantics.
// ✓ Creates and activates a GLX context.
// ✓ Loads OpenGL functions through GLX.
// ✓ Logs the OpenGL vendor, renderer, version, and GLSL version.
// ✓ Renders continuously through the shared FrameRenderEngine.
// ✓ Presents each frame with glXSwapBuffers().
// ✓ Honors wallpaper pause/resume and shutdown control.
// ✓ Releases GLX and X11 resources in dependency order.

use std::ffi::{
    CStr,
    CString,
};
use std::path::Path;
use std::sync::{
    atomic::{
        AtomicBool,
        Ordering,
    },
    Arc,
};
use std::thread;
use std::time::Instant;
use std::time::Duration;

use x11::{
    glx,
    xlib,
};

use crate::define_wallpaper::WallpaperRuntime;
use crate::glx_context::{
    GlxContext,
    GlxFramebufferConfig,
};
use crate::manage_shader::ShaderManager;
use crate::render_frame::{
    FrameRenderEngine,
    FrameRenderEvent,
    FrameRenderMetadata,
    FrameRenderEvents,
};
use crate::manage_wallpaper_runtime::WallpaperRuntimeControl;
use crate::wallpaper_backend::WallpaperBackend;
use crate::x11_connection::X11Connection;

pub struct X11WindowshaderBackend {
    connection: X11Connection,
}

// Clear only the Windowshader tray record when this backend exits, including
// early errors during GLX initialization. Wallpaper status is independent.
struct WindowshaderTrayLifetime(crate::tray_icon::TrayStatusControl);

impl Drop for WindowshaderTrayLifetime {
    fn drop(&mut self) {
        self.0.set_windowshader_disabled();
    }
}

fn diagnostic(message: &str) {
    println!("{message}");
}

fn diagnostic_value(label: &str, value: impl std::fmt::Display) {
    diagnostic(&format!("{label}{value}"));
}

impl X11WindowshaderBackend {
    pub fn new() -> Result<Self, String> {
        diagnostic("Probing native X11 wallpaper capabilities...");
        let connection = X11Connection::connect()?;
        Ok(Self { connection })
    }
}

struct X11WindowshaderWindow {
    window: xlib::Window,
    glx_window: glx::GLXWindow,
    colormap: xlib::Colormap,
    width: i32,
    height: i32,
    windowed: bool,
    wm_delete: xlib::Atom,
    normal_width: i32,
    normal_height: i32,
    maximized: bool,
    seek_cursor: xlib::Cursor,
    hand_cursor: xlib::Cursor,
    active_cursor: u8,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct WindowGeometry {
    #[serde(default)] x: Option<i32>,
    #[serde(default)] y: Option<i32>,
    width: i32,
    height: i32,
    #[serde(default)] maximized: bool,
}

fn load_geometry() -> WindowGeometry {
    let default = WindowGeometry { x: None, y: None, width: 960, height: 540, maximized: false };
    crate::manage_runtime_state::read_state().ok()
        .and_then(|root| root.get("windowshader").cloned())
        .and_then(|value| serde_json::from_value::<WindowGeometry>(value).ok())
        .filter(|geometry| (64..=16384).contains(&geometry.width)
            && (64..=16384).contains(&geometry.height))
        .unwrap_or(default)
}

fn save_geometry(geometry: WindowGeometry) -> Result<(), String> {
    let value = serde_json::to_value(geometry).map_err(|error| error.to_string())?;
    crate::manage_runtime_state::update_state(move |root| {
        root.as_object_mut().ok_or("Runtime state root is not an object")?
            .insert("windowshader".to_string(), value);
        Ok(())
    })
}

fn intern_atom(
    display: *mut xlib::Display,
    name: &str,
) -> Result<xlib::Atom, String> {
    let name = CString::new(name)
        .map_err(|_| format!("Invalid atom name: {name}"))?;

    let atom =
        unsafe { xlib::XInternAtom(display, name.as_ptr(), xlib::False) };

    if atom == 0 {
        Err(format!("Unable to resolve X11 atom '{:?}'", name))
    } else {
        Ok(atom)
    }
}

fn set_atom_property(
    display: *mut xlib::Display,
    window: xlib::Window,
    property: xlib::Atom,
    values: &[xlib::Atom],
) {
    unsafe {
        xlib::XChangeProperty(
            display,
            window,
            property,
            xlib::XA_ATOM,
            32,
            xlib::PropModeReplace,
            values.as_ptr() as *const u8,
            values.len() as i32,
        );
    }
}

// Set both the EWMH UTF-8 title and the legacy WM_NAME fallback.
// The latter is kept for older X11 window managers.
fn set_windowshader_title(display: *mut xlib::Display, window: xlib::Window, title: &str) {
    if window == 0 { return; }
    let Ok(utf8_atom) = intern_atom(display, "UTF8_STRING") else { return; };
    let Ok(name_atom) = intern_atom(display, "_NET_WM_NAME") else { return; };
    unsafe {
        xlib::XChangeProperty(display, window, name_atom, utf8_atom, 8,
            xlib::PropModeReplace, title.as_ptr(), title.len() as i32);
        // XStoreName uses the legacy encoding; ASCII fallback avoids mangling
        // the music-note character in older window managers.
        let fallback = title.replace('♫', "-");
        if let Ok(name) = CString::new(fallback) {
            xlib::XStoreName(display, window, name.as_ptr());
        }
        xlib::XFlush(display);
    }
}

fn windowshader_title(
    policy_name: &str,
    lyrics: Option<&crate::manage_lyrics::SharedLyricsState>,
    monitor: Option<&crate::manage_lyrics::WindowTitleMusicMonitor>,
) -> String {
    let mut title = crate::wayland_render_core::windowshader_policy_title(policy_name);
    let metadata = lyrics.and_then(|state| state.lock().ok())
        .and_then(|state| state.track_metadata.clone())
        .or_else(|| monitor.and_then(|monitor| monitor.current_metadata()));
    if let Some(track) = metadata {
        if !track.artist.trim().is_empty() && !track.title.trim().is_empty() {
            title.push_str("    ♫  ");
            title.push_str(&track.artist);
            title.push_str(" - ");
            title.push_str(&track.title);
        }
    }
    title
}

fn refresh_windowshader_title(
    display: *mut xlib::Display,
    window: xlib::Window,
    engine: &FrameRenderEngine,
    runtime: &WallpaperRuntime,
    monitor: Option<&crate::manage_lyrics::WindowTitleMusicMonitor>,
    last_title: &mut Option<String>,
) {
    let policy_name = engine.current_metadata().policy_name;
    let title = windowshader_title(&policy_name, runtime.lyrics_state.as_ref(), monitor);
    if last_title.as_ref() != Some(&title) {
        set_windowshader_title(display, window, &title);
        *last_title = Some(title);
    }
}

fn create_windowshader_window(
    connection: &X11Connection,
    glx_config: &GlxFramebufferConfig,
    windowed: bool,
) -> Result<X11WindowshaderWindow, String> {
    unsafe {
        let display = connection.display();

        if display.is_null() {
            return Err(
                "Cannot create an X11 wallpaper window with a null display."
                    .to_string(),
            );
        }

        let saved = load_geometry();
        let width = if windowed { saved.width as u32 } else { connection.width() };
        let height = if windowed { saved.height as u32 } else { connection.height() };
        let x = if windowed { saved.x.unwrap_or(80) } else { 0 };
        let y = if windowed { saved.y.unwrap_or(80) } else { 0 };
        let visual_info = glx_config.visual_info();

        diagnostic("Interning EWMH atoms...");

        let wm_type = intern_atom(display, "_NET_WM_WINDOW_TYPE")?;
        let wm_type_desktop =
            intern_atom(display, "_NET_WM_WINDOW_TYPE_DESKTOP")?;
        let wm_state = intern_atom(display, "_NET_WM_STATE")?;
        let wm_state_below =
            intern_atom(display, "_NET_WM_STATE_BELOW")?;
        let wm_state_skip_taskbar =
            intern_atom(display, "_NET_WM_STATE_SKIP_TASKBAR")?;
        let wm_state_skip_pager =
            intern_atom(display, "_NET_WM_STATE_SKIP_PAGER")?;

        diagnostic("Creating colormap for the GLX-compatible visual...");

        let colormap = xlib::XCreateColormap(
            display,
            connection.root_window(),
            visual_info.visual,
            xlib::AllocNone,
        );

        if colormap == 0 {
            return Err(
                "Unable to create an X11 colormap for the GLX visual."
                    .to_string(),
            );
        }

        let mut attributes: xlib::XSetWindowAttributes =
            std::mem::zeroed();

        attributes.background_pixel = 0x00000000;
        attributes.border_pixel = 0;
        attributes.colormap = colormap;
        attributes.event_mask =
            xlib::ExposureMask
                | xlib::StructureNotifyMask
                | xlib::KeyPressMask
                | xlib::PointerMotionMask
                | xlib::EnterWindowMask
                | xlib::LeaveWindowMask
                | xlib::ButtonPressMask;

        let attribute_mask =
            xlib::CWBackPixel
                | xlib::CWBorderPixel
                | xlib::CWColormap
                | xlib::CWEventMask;

        let window = xlib::XCreateWindow(
            display,
            connection.root_window(),
            x,
            y,
            width,
            height,
            0,
            visual_info.depth,
            xlib::InputOutput as u32,
            visual_info.visual,
            attribute_mask,
            &mut attributes,
        );

        if window == 0 {
            xlib::XFreeColormap(display, colormap);

            return Err(
                "Unable to create native X11 wallpaper window with the GLX visual."
                    .to_string(),
            );
        }

        diagnostic("Creating GLXWindow drawable...");

        let glx_window = glx::glXCreateWindow(
            display,
            glx_config.fb_config(),
            window,
            std::ptr::null(),
        );

        if glx_window == 0 {
            xlib::XDestroyWindow(display, window);
            xlib::XFreeColormap(display, colormap);

            return Err("glXCreateWindow() failed.".to_string());
        }

        let mut wm_delete = 0;
        if windowed {
            diagnostic("Applying normal Windowshader window properties...");
            let normal = intern_atom(display, "_NET_WM_WINDOW_TYPE_NORMAL")?;
            set_atom_property(display, window, wm_type, &[normal]);
            set_windowshader_title(display, window, &crate::manage_localization::runtime_text_or_factory_english("windowshader.title.x11_default"));

            // When a previous Windowshader position exists, tell the window
            // manager that the restored coordinates are intentional. Without
            // WM_NORMAL_HINTS/PPosition, a managed top-level window manager
            // such as Openbox may apply its own placement policy instead of
            // honoring the x/y supplied to XCreateWindow().
            if saved.x.is_some() && saved.y.is_some() {
                let mut size_hints: xlib::XSizeHints = std::mem::zeroed();
                size_hints.flags = xlib::PPosition;
                size_hints.x = x;
                size_hints.y = y;
                xlib::XSetWMNormalHints(display, window, &mut size_hints);
            }

            wm_delete = intern_atom(display, "WM_DELETE_WINDOW")?;
            xlib::XSetWMProtocols(display, window, &mut wm_delete, 1);
            if saved.maximized {
                let max_v = intern_atom(display, "_NET_WM_STATE_MAXIMIZED_VERT")?;
                let max_h = intern_atom(display, "_NET_WM_STATE_MAXIMIZED_HORZ")?;
                set_atom_property(
                    display,
                    window,
                    wm_state,
                    &[max_v, max_h],
                );
            } else {
                set_atom_property(display, window, wm_state, &[]);
            }
            xlib::XMapWindow(display, window);
        } else {
            diagnostic("Applying desktop window hints...");
            set_atom_property(display, window, wm_type, &[wm_type_desktop]);
            set_atom_property(display, window, wm_state,
                &[wm_state_below, wm_state_skip_taskbar, wm_state_skip_pager]);
            xlib::XMapRaised(display, window);
        }
        xlib::XSync(display, xlib::False);

        diagnostic(&format!(
            "Created native X11 wallpaper window {} and GLX drawable {} ({}x{})",
            window,
            glx_window,
            width,
            height,
        ));

        Ok(X11WindowshaderWindow {
            window,
            glx_window,
            colormap,
            width: width as i32,
            height: height as i32,
            windowed,
            wm_delete,
            normal_width: saved.width,
            normal_height: saved.height,
            maximized: saved.maximized,
            // X cursorfont glyph 108: sb_h_double_arrow.
            seek_cursor: xlib::XCreateFontCursor(display, 108),
            hand_cursor: xlib::XCreateFontCursor(display, 60),
            active_cursor: 0,
        })
    }
}

fn destroy_windowshader_window(
    connection: &X11Connection,
    wallpaper_window: X11WindowshaderWindow,
) {
    unsafe {
        let display = connection.display();

        if wallpaper_window.hand_cursor != 0 {
            xlib::XFreeCursor(display, wallpaper_window.hand_cursor);
        }
        if wallpaper_window.seek_cursor != 0 {
            xlib::XFreeCursor(display, wallpaper_window.seek_cursor);
        }

        if wallpaper_window.glx_window != 0 {
            glx::glXDestroyWindow(
                display,
                wallpaper_window.glx_window,
            );
        }

        if wallpaper_window.window != 0 {
            xlib::XDestroyWindow(
                display,
                wallpaper_window.window,
            );
        }

        if wallpaper_window.colormap != 0 {
            xlib::XFreeColormap(
                display,
                wallpaper_window.colormap,
            );
        }

        xlib::XSync(display, xlib::False);
    }

    diagnostic("Closed X11 wallpaper window.");
}

fn load_opengl_functions() -> Result<(), String> {
    diagnostic("Loading OpenGL functions through GLX...");

    gl::load_with(|symbol| {
        let symbol = match CString::new(symbol) {
            Ok(symbol) => symbol,
            Err(_) => return std::ptr::null(),
        };

        unsafe {
            glx::glXGetProcAddress(symbol.as_ptr() as *const u8)
                .map_or(std::ptr::null(), |function| {
                    function as *const () as *const std::ffi::c_void
                })
        }
    });

    if !gl::Viewport::is_loaded()
        || !gl::ClearColor::is_loaded()
        || !gl::Clear::is_loaded()
        || !gl::Finish::is_loaded()
        || !gl::GetString::is_loaded()
        || !gl::GetError::is_loaded()
        || !gl::GetIntegerv::is_loaded()
        || !gl::ReadBuffer::is_loaded()
        || !gl::ReadPixels::is_loaded()
    {
        return Err(
            "GLX context became current, but required OpenGL functions could not be loaded."
                .to_string(),
        );
    }

    diagnostic("Loaded required OpenGL functions.");
    Ok(())
}

fn opengl_string(name: u32) -> String {
    let value = unsafe { gl::GetString(name) };

    if value.is_null() {
        return "<unavailable>".to_string();
    }

    unsafe {
        CStr::from_ptr(value as *const i8)
            .to_string_lossy()
            .into_owned()
    }
}

fn report_opengl_information() {
    diagnostic("OpenGL context information:");
    diagnostic_value("    Vendor: ", opengl_string(gl::VENDOR));
    diagnostic_value("    Renderer: ", opengl_string(gl::RENDERER));
    diagnostic_value("    Version: ", opengl_string(gl::VERSION));
    diagnostic_value(
        "    GLSL version: ",
        opengl_string(gl::SHADING_LANGUAGE_VERSION),
    );
}

fn render_shared_engine_frame(
    display: *mut xlib::Display,
    wallpaper_window: &X11WindowshaderWindow,
    engine: &mut FrameRenderEngine,
    status_panel: &mut crate::display_overlay::RendererStatusPanel,
) -> FrameRenderEvents {
    let status =
        engine.render_frame(
            wallpaper_window.width as u32,
            wallpaper_window.height as u32,
        );

    let status_text = crate::renderer_status::enabled()
        .then(crate::renderer_status::panel_text);
    status_panel.draw(
        wallpaper_window.width.max(0) as u32,
        wallpaper_window.height.max(0) as u32,
        status_text.as_deref(),
    );

    unsafe {
        glx::glXSwapBuffers(
            display,
            wallpaper_window.glx_window,
        );
    }

    engine.limit_fps();

    status
}


fn wallpaper_metadata(
    metadata: &FrameRenderMetadata,
) -> crate::notify_wallpaper::WallpaperMetadata {

    crate::notify_wallpaper::WallpaperMetadata {
        policy_name:
            metadata.policy_name.clone(),
        animation_speed:
            metadata.animation_speed,
        texture:
            metadata.texture.clone(),
        palette:
            metadata.palette.clone(),
        fps:
            metadata.configured_fps.max(1),
        warning_state:
            metadata.warning_state,
    }
}


fn notify_wallpaper_events(
    enabled: bool,
    frame_events: FrameRenderEvents,
    tray_status: &crate::tray_icon::TrayStatusControl,
    notification_state:
        &mut crate::notify_wallpaper::WallpaperNotificationState,
) {
    for event in frame_events.events {
        match event {
            FrameRenderEvent::ShaderChanged(metadata) => {
                if let Some(shader_path) = metadata.shader_path.clone() {
                    tray_status.set_windowshader_active(
                        metadata.policy_id,
                        metadata.policy_name.clone(),
                        shader_path,
                    );
                }

                let wallpaper_metadata =
                    wallpaper_metadata(
                        &metadata
                    );

                notification_state
                    .show_shader_changed(
                        enabled,
                        &wallpaper_metadata,
                    );
            }

            FrameRenderEvent::PerformanceChanged(metadata) => {
                if metadata.warning_state
                    != crate::fps_monitor::FpsWarningState::Normal
                {
                    let wallpaper_metadata =
                        wallpaper_metadata(
                            &metadata
                        );

                    notification_state
                        .show_update(
                            enabled,
                            &wallpaper_metadata,
                        );
                }
            }
        }
    }
}

fn seek_enabled(runtime: &WallpaperRuntime) -> bool {
    if runtime.lyrics_seek_handle.is_none() { return false; }
    runtime.lyrics_state.as_ref()
        .and_then(|shared| shared.lock().ok())
        .map(|state| state.seekable && state.progress.as_ref()
            .is_some_and(|progress| !progress.duration.is_zero()))
        .unwrap_or(false)
}

fn lyrics_seek_fraction(
    engine: &FrameRenderEngine, x: i32, y: i32,
) -> Option<f64> {
    let (left, top, width, height) = engine.lyrics_panel_bounds()?;
    if width == 0 || height == 0 { return None; }
    let x = i64::from(x);
    let y = i64::from(y);
    if x < i64::from(left) || x >= i64::from(left) + i64::from(width)
        || y < i64::from(top) || y >= i64::from(top) + i64::from(height)
    { return None; }
    let inset = i64::from(engine.lyrics_navigation_width());
    let track = i64::from(width).saturating_sub(inset * 2);
    if track <= 0 || x < i64::from(left) + inset
        || x >= i64::from(left) + i64::from(width) - inset { return None; }
    Some(((x - i64::from(left) - inset) as f64 / track as f64).clamp(0.0, 1.0))
}

// 0 = default, 1 = horizontal seek, 2 = enabled navigation hand.
fn update_lyrics_cursor(display: *mut xlib::Display, window: &mut X11WindowshaderWindow, desired: u8) {
    let desired = match desired {
        1 if window.seek_cursor != 0 => 1,
        2 if window.hand_cursor != 0 => 2,
        _ => 0,
    };
    if window.active_cursor == desired || window.window == 0 { return; }
    unsafe {
        match desired {
            1 => xlib::XDefineCursor(display, window.window, window.seek_cursor),
            2 => xlib::XDefineCursor(display, window.window, window.hand_cursor),
            _ => xlib::XUndefineCursor(display, window.window),
        };
    }
    window.active_cursor = desired;
}

fn lyrics_cursor_at(engine: &FrameRenderEngine, runtime: &WallpaperRuntime, x: i32, y: i32) -> u8 {
    if let Some((left, top, width, height)) = engine.lyrics_panel_bounds() {
        let x = i64::from(x);
        let y = i64::from(y);
        let left = i64::from(left);
        let top = i64::from(top);
        let width = i64::from(width);
        let height = i64::from(height);
        if x >= left && x < left + width && y >= top && y < top + height {
            let inset = i64::from(engine.lyrics_navigation_width());
            if inset > 0 && (x < left + inset || x >= left + width - inset) {
                let previous = x < left + inset;
                let enabled = runtime.lyrics_navigation_handle.is_some()
                    && runtime.lyrics_state.as_ref().and_then(|state| state.lock().ok())
                        .is_some_and(|state| if previous { state.can_go_previous } else { state.can_go_next });
                return if enabled { 2 } else { 0 };
            }
        }
    }
    if seek_enabled(runtime) && lyrics_seek_fraction(engine, x, y).is_some() { 1 } else { 0 }
}

fn refresh_seek_cursor(
    display: *mut xlib::Display,
    window: &mut X11WindowshaderWindow,
    engine: &FrameRenderEngine,
    runtime: &WallpaperRuntime,
) {
    if window.window == 0 { return; }
    unsafe {
        let mut root = 0;
        let mut child = 0;
        let mut root_x = 0;
        let mut root_y = 0;
        let mut x = 0;
        let mut y = 0;
        let mut mask = 0;
        let inside = xlib::XQueryPointer(display, window.window, &mut root, &mut child,
            &mut root_x, &mut root_y, &mut x, &mut y, &mut mask) != 0;
        update_lyrics_cursor(display, window, if inside { lyrics_cursor_at(engine, runtime, x, y) } else { 0 });
    }
}

fn drain_x11_events(
    display: *mut xlib::Display,
    window: &mut X11WindowshaderWindow,
    running: &AtomicBool,
    engine: &FrameRenderEngine,
    runtime: &WallpaperRuntime,
) {
    unsafe {
        while xlib::XPending(display) > 0 {
            let mut event: xlib::XEvent = std::mem::zeroed();
            xlib::XNextEvent(display, &mut event);
            if !window.windowed { continue; }
            match event.get_type() {
                xlib::ConfigureNotify => {
                    let e = event.configure;
                    if e.window == window.window {
                        window.width = e.width.max(1);
                        window.height = e.height.max(1);
                        if !window.maximized {
                            window.normal_width = window.width;
                            window.normal_height = window.height;
                        }
                    }
                }
                xlib::MotionNotify => {
                    let e = event.motion;
                    if e.window == window.window {
                        update_lyrics_cursor(display, window, lyrics_cursor_at(engine, runtime, e.x, e.y));
                    }
                }
                xlib::EnterNotify => {
                    let e = event.crossing;
                    if e.window == window.window {
                        update_lyrics_cursor(display, window, lyrics_cursor_at(engine, runtime, e.x, e.y));
                    }
                }
                xlib::LeaveNotify => {
                    if event.crossing.window == window.window {
                        update_lyrics_cursor(display, window, 0);
                    }
                }
                xlib::ButtonPress => {
                    let e = event.button;
                    if e.window == window.window && e.button == 3 {
                        if let Some((left, top, width, height)) = engine.lyrics_panel_bounds() {
                            if i64::from(e.x) >= i64::from(left)
                                && i64::from(e.x) < i64::from(left) + i64::from(width)
                                && i64::from(e.y) >= i64::from(top)
                                && i64::from(e.y) < i64::from(top) + i64::from(height)
                            {
                                if let Some(handle) = runtime.lyrics_navigation_handle.as_ref() {
                                    let _ = handle.toggle_playback();
                                }
                            }
                        }
                    } else if e.window == window.window && e.button == 1 {
                        if let Some((left, top, width, height)) = engine.lyrics_panel_bounds() {
                            let inset = engine.lyrics_navigation_width();
                            let inside = e.x >= left as i32 && e.x < (left + width) as i32
                                && e.y >= top as i32 && e.y < (top + height) as i32;
                            if inside && inset > 0 && e.x < (left + inset) as i32 {
                                if let Some(handle) = runtime.lyrics_navigation_handle.as_ref() {
                                    let _ = handle.previous();
                                }
                            } else if inside && inset > 0 && e.x >= (left + width - inset) as i32 {
                                if let Some(handle) = runtime.lyrics_navigation_handle.as_ref() {
                                    let _ = handle.next();
                                }
                            } else if seek_enabled(runtime) {
                                if let (Some(handle), Some(fraction)) = (
                                    runtime.lyrics_seek_handle.as_ref(), lyrics_seek_fraction(engine, e.x, e.y)
                                ) { let _ = handle.request_fraction(fraction); }
                            }
                        }
                    }
                }
                xlib::ClientMessage => {
                    let e = event.client_message;
                    if e.window == window.window && e.data.get_long(0) as xlib::Atom == window.wm_delete {
                        running.store(false, Ordering::SeqCst);
                    }
                }
                xlib::DestroyNotify => {
                    if event.destroy_window.window == window.window {
                        window.window = 0;
                        running.store(false, Ordering::SeqCst);
                    }
                }
                _ => {}
            }
        }
    }
}

fn run_window_loop(
    display: *mut xlib::Display,
    wallpaper_window: &mut X11WindowshaderWindow,
    engine: &mut FrameRenderEngine,
    runtime: &WallpaperRuntime,
    running: &AtomicBool,
    control: &WallpaperRuntimeControl,
    notifications_enabled: bool,
    tray_status: &crate::tray_icon::TrayStatusControl,
    notification_state:
        &mut crate::notify_wallpaper::WallpaperNotificationState,
) {
    diagnostic("Entering continuous X11 wallpaper render loop...");

    let status_pipeline = if wallpaper_window.windowed {
        crate::renderer_status::Pipeline::Windowshader
    } else {
        crate::renderer_status::Pipeline::Wallpaper
    };
    let status_enabled = crate::renderer_status::enabled();
    if status_enabled {
        crate::renderer_status::publish(status_pipeline, crate::renderer_status::State::Starting);
    }
    let mut status_heartbeat = Instant::now() - Duration::from_secs(2);
    let mut status_panel = crate::display_overlay::RendererStatusPanel::new();


    let title_monitor = if runtime.lyrics_state.is_none() {
        match crate::manage_lyrics::WindowTitleMusicMonitor::start() {
            Ok(monitor) => Some(monitor),
            Err(error) => {
                crate::logger::warning(&crate::locate_paths::runtime_log_path(), &error);
                None
            }
        }
    } else { None };
    let mut last_title: Option<String> = None;
    let mut last_title_check = Instant::now() - Duration::from_secs(1);
    refresh_windowshader_title(display, wallpaper_window.window, engine, runtime,
        title_monitor.as_ref(), &mut last_title);

    let mut paused = false;
    let mut first_frame_presented = false;
    while running.load(Ordering::SeqCst) {
        drain_x11_events(display, wallpaper_window, running, engine, runtime);
        refresh_seek_cursor(display, wallpaper_window, engine, runtime);
        if !running.load(Ordering::SeqCst) { break; }
        if last_title_check.elapsed() >= Duration::from_millis(250) {
            refresh_windowshader_title(display, wallpaper_window.window, engine, runtime,
                title_monitor.as_ref(), &mut last_title);
            last_title_check = Instant::now();
        }

        if let Some(reload) =
            control.take_policy_reload()
        {
            match engine.reconfigure_active_wallpaper(
                reload,
                wallpaper_window.width as u32,
                wallpaper_window.height as u32,
            ) {
                Ok(()) => {
                    diagnostic(
                        "X11 active wallpaper policy reloaded."
                    );
                }
                Err(error) => {
                    diagnostic(
                        &format!(
                            "Unable to reload X11 active wallpaper policy; keeping the previous settings: {}",
                            error,
                        )
                    );
                }
            }
        }

        if control.pause_requested() {
            if !paused {
                control.acknowledge_pause_detected();
                paused = true;
                if wallpaper_window.windowed {
                    unsafe {
                        xlib::XUnmapWindow(display, wallpaper_window.window);
                        xlib::XSync(display, xlib::False);
                    }
                }
                control.acknowledge_paused();
                if status_enabled {
                    crate::renderer_status::publish(status_pipeline, crate::renderer_status::State::Paused);
                }
                diagnostic("X11 wallpaper rendering paused.");
            }

            thread::sleep(
                Duration::from_millis(10)
            );

            continue;
        }

        if paused {
            engine.reset_after_pause();
            if wallpaper_window.windowed {
                unsafe {
                    xlib::XMapWindow(display, wallpaper_window.window);
                    xlib::XSync(display, xlib::False);
                }
            }
        }

        let status =
            render_shared_engine_frame(
                display,
                wallpaper_window,
                engine,
                &mut status_panel,
            );

        if status_enabled && (paused || status_heartbeat.elapsed() >= Duration::from_secs(1)) {
            crate::renderer_status::publish(status_pipeline, crate::renderer_status::State::Rendering);
            status_heartbeat = Instant::now();
        }

        // The render call may have rotated to a different policy.
        refresh_windowshader_title(display, wallpaper_window.window, engine, runtime,
            title_monitor.as_ref(), &mut last_title);

        notify_wallpaper_events(
            notifications_enabled,
            status,
            tray_status,
            notification_state,
        );

        if paused {
            paused = false;
            control.acknowledge_resumed_frame();
            diagnostic("X11 wallpaper rendering resumed.");
        }

        if !first_frame_presented {
            first_frame_presented = true;
            diagnostic("Presented first continuous X11 wallpaper frame.");
        }
    }

    if status_enabled {
        crate::renderer_status::publish(status_pipeline, crate::renderer_status::State::Stopping);
        crate::renderer_status::clear(status_pipeline);
    }

    diagnostic("Leaving continuous X11 wallpaper render loop...");
}

impl WallpaperBackend for X11WindowshaderBackend {
    fn backend_name(&self) -> &'static str {
        "x11"
    }

    fn report_capabilities(&self) {
        println!("X11 wallpaper capabilities are available:");
        println!("    Display: {}", self.connection.display_name());
        println!("    Screen: {}", self.connection.screen());
        println!(
            "    Current geometry: {}x{}",
            self.connection.width(),
            self.connection.height(),
        );
        println!("    Default depth: {}", self.connection.depth());
        println!("    Root window: {}", self.connection.root_window());
        println!();
    }

    fn run(
        self: Box<Self>,
        shader_manager: ShaderManager,
        wallpaper_directory: &Path,
        shader_interval: Option<Duration>,
        runtime: &WallpaperRuntime,
        running: Arc<AtomicBool>,
        control: WallpaperRuntimeControl,
    ) -> Result<(), String> {
        if runtime.display_format != crate::manage_configuration::WallpaperDisplayFormat::Windowed {
            return Err("X11 Windowshader backend requires Windowed display format".to_string());
        }
        runtime.tray_status
            .set_windowshader_starting();
        let _tray_lifetime = WindowshaderTrayLifetime(runtime.tray_status.clone());


        let display = self.connection.display();

        let glx_config =
            GlxFramebufferConfig::choose(
                display,
                self.connection.screen(),
            )?;

        diagnostic("Creating native X11 wallpaper window...");

        let mut wallpaper_window =
            create_windowshader_window(
                &self.connection,
                &glx_config,
                true,
            )?;

        let glx_context =
            match GlxContext::create(
                display,
                &glx_config,
            ) {
                Ok(context) => context,

                Err(error) => {
                    destroy_windowshader_window(
                        &self.connection,
                        wallpaper_window,
                    );

                    return Err(error);
                }
            };

        if let Err(error) =
            glx_context.make_current(
                display,
                wallpaper_window.glx_window,
            )
        {
            glx_context.destroy(display);

            destroy_windowshader_window(
                &self.connection,
                wallpaper_window,
            );

            return Err(error);
        }

        let render_result = (|| -> Result<(), String> {
            load_opengl_functions()?;
            report_opengl_information();

            let parsed_subtitle_placement =
                crate::parse_subtitle_placement::parse(
                    None
                );

            let mut engine =
                FrameRenderEngine::new_for_wallpaper(
                    shader_manager,
                    wallpaper_directory,
                    shader_interval
                        .map(
                            |interval| {
                                interval.as_secs()
                            }
                        )
                        .unwrap_or(
                            0
                        ),
                    runtime.animation_speed_policy.clone(),
                    runtime.fps_policy.clone(),
                    runtime.texture_policy.clone(),
                    runtime.postprocess_policy.clone(),
                    runtime.audio_bands.clone(),
                    false,
                    parsed_subtitle_placement.placement,
                    runtime.lyrics_state.clone(),
                    wallpaper_window.width as u32,
                    wallpaper_window.height as u32,
                )?;

            let initial_metadata =
                engine.current_metadata();

            if let Some(shader_path) = initial_metadata.shader_path.clone() {
                runtime.tray_status.set_windowshader_active(
                    initial_metadata.policy_id,
                    initial_metadata.policy_name.clone(),
                    shader_path,
                );
            }

            let mut notification_state =
                crate::notify_wallpaper::WallpaperNotificationState::new();


            let initial_wallpaper_metadata =
                wallpaper_metadata(
                    &initial_metadata
                );


            notification_state
                .show_shader_changed(
                    runtime.notifications,
                    &initial_wallpaper_metadata,
                );


            run_window_loop(
                display,
                &mut wallpaper_window,
                &mut engine,
                runtime,
                running.as_ref(),
                &control,
                runtime.notifications,
                &runtime.tray_status,
                &mut notification_state,
            );

            // `engine` is dropped here while the GLX context is still current.
            Ok(())
        })();

        if wallpaper_window.windowed {
            unsafe {
                if wallpaper_window.window != 0 {
                    let mut child = 0;
                    let mut client_x = 0;
                    let mut client_y = 0;

                    if xlib::XTranslateCoordinates(
                        display,
                        wallpaper_window.window,
                        self.connection.root_window(),
                        0,
                        0,
                        &mut client_x,
                        &mut client_y,
                        &mut child,
                    ) != 0
                    {
                        // EWMH _NET_FRAME_EXTENTS contains:
                        // left, right, top, bottom. XTranslateCoordinates()
                        // gives the root-relative client origin, so subtract
                        // the left/top decoration extents before persisting.
                        // This stores the outer frame position and prevents
                        // decorations from accumulating across restarts.
                        let frame_extents =
                            intern_atom(display, "_NET_FRAME_EXTENTS").ok();

                        let mut left: i32 = 0;
                        let mut top: i32 = 0;

                        if let Some(frame_extents) = frame_extents {
                            let mut actual_type: xlib::Atom = 0;
                            let mut actual_format: i32 = 0;
                            let mut item_count: libc::c_ulong = 0;
                            let mut bytes_after: libc::c_ulong = 0;
                            let mut property: *mut u8 = std::ptr::null_mut();

                            let status = xlib::XGetWindowProperty(
                                display,
                                wallpaper_window.window,
                                frame_extents,
                                0,
                                4,
                                xlib::False,
                                xlib::XA_CARDINAL,
                                &mut actual_type,
                                &mut actual_format,
                                &mut item_count,
                                &mut bytes_after,
                                &mut property,
                            );

                            if status == xlib::Success as i32
                                && !property.is_null()
                                && actual_format == 32
                                && item_count >= 4
                            {
                                let values =
                                    std::slice::from_raw_parts(
                                        property as *const libc::c_ulong,
                                        item_count as usize,
                                    );

                                left = values[0] as i32;
                                top = values[2] as i32;
                            }

                            if !property.is_null() {
                                xlib::XFree(property as *mut libc::c_void);
                            }
                        }

                        if let Err(error) = save_geometry(WindowGeometry {
                            x: Some(client_x - left),
                            y: Some(client_y - top),
                            width: wallpaper_window.normal_width,
                            height: wallpaper_window.normal_height,
                            maximized: wallpaper_window.maximized,
                        }) {
                            eprintln!(
                                "[WINDOWSHADER] Unable to save X11 window geometry: {}",
                                error
                            );
                        }
                    } else {
                        eprintln!(
                            "[WINDOWSHADER] Unable to query X11 Windowshader position for persistence."
                        );
                    }
                }
            }
        }
        let release_result =
            GlxContext::release_current(display);

        glx_context.destroy(display);

        destroy_windowshader_window(
            &self.connection,
            wallpaper_window,
        );

        render_result?;
        release_result?;

        Ok(())
    }
}

