// SPDX-License-Identifier: GPL-3.0-or-later
//! Graphical lyric diagnostic using the production manager and renderer.
use std::{ffi::CString,ptr,thread,time::{Duration,Instant}};
use sdl2::{event::Event,keyboard::Keycode,mouse::MouseButton,video::GLProfile};

pub fn run()->Result<(),String>{
    println!("Screenshaver Lyrics Test — production lyrics panel");
    println!("Follows the active MPRIS player. Esc or close to exit.");
    let manager=crate::manage_lyrics::LyricsManager::start()?;
    let seek=manager.seek_handle();let navigation=manager.navigation_handle();
    let sdl=sdl2::init().map_err(|e|e.to_string())?;
    let video=sdl.video().map_err(|e|e.to_string())?;
    let attr=video.gl_attr();attr.set_context_profile(GLProfile::Core);
    attr.set_context_version(crate::define_constants::GL_MAJOR,crate::define_constants::GL_MINOR);
    let window=video.window("Screenshaver Lyrics Panel Test",1280,720).position_centered().resizable().opengl().build().map_err(|e|e.to_string())?;
    let _context=window.gl_create_context().map_err(|e|e.to_string())?;
    gl::load_with(|symbol|video.gl_get_proc_address(symbol) as *const _);
    let _=video.gl_set_swap_interval(1);
    let program=build_program(TEST_VERTEX_SHADER,TEST_FRAGMENT_SHADER)?;
    let scene_time=uniform_location(program,"iTime")?;let scene_resolution=uniform_location(program,"iResolution")?;
    let mut vao=0;unsafe{gl::GenVertexArrays(1,&mut vao);}
    let mut events=sdl.event_pump().map_err(|e|e.to_string())?;
    let mut panel:Option<crate::display_overlay::OpenGlOverlay>=None;
    let mut cached:Option<(crate::manage_lyrics::LyricsState,u32,u32)>=None;
    let start=Instant::now();
    let mut provider_hover=crate::windowshader_album_art::WindowAlbumArt::default();
    let mut pointer:Option<(i32,i32)>=None;
    crate::windowshader_album_art::set_pointer(None);
    'render: loop {
        for event in events.poll_iter(){
            match event {
                Event::Quit{..}|Event::KeyDown{keycode:Some(Keycode::Escape),..}=>break 'render,
                Event::MouseMotion{x,y,..}=>{pointer=Some((x,y));}
                Event::Window{win_event:sdl2::event::WindowEvent::Leave,..}=>{pointer=None;}
                Event::MouseButtonDown{x,y,mouse_btn,..}=>{
                    pointer=Some((x,y));
                    if let (Some(overlay),Some((old,w,h)))=(panel.as_ref(),cached.as_ref()){
                        let (lw,lh)=window.size();
                        let (dw,dh)=window.drawable_size();
                        // Never reuse a stale pre-resize clickable rectangle.
                        if lw==0||lh==0||dw!=*w||dh!=*h{continue}
                        let (x,y)=(f64::from(x)*f64::from(dw)/f64::from(lw),f64::from(y)*f64::from(dh)/f64::from(lh));
                        let bounds=overlay.lyrics_bounds(dw,dh);
                        if mouse_btn==MouseButton::Left{
                            if let Some(url)=bounds.credit_url_at(x,y){crate::manage_lyrics::presentation::open_credit_url(url)}
                            else if let Some(previous)=bounds.navigation_at(x,y){if previous{let _=navigation.previous();}else{let _=navigation.next();}}
                            else if old.seekable{if let Some(f)=bounds.fraction_at(x,y){let _=seek.request_fraction(f);}}
                        }else if mouse_btn==MouseButton::Right&&bounds.contains(x,y)&&bounds.credit_url_at(x,y).is_none(){let _=navigation.toggle_playback();}
                    }
                }
                _=>{}
            }
        }
        let (w,h)=window.drawable_size();if w==0||h==0{thread::sleep(Duration::from_millis(10));continue}
        let state=manager.current_state().for_presentation();
        if state.current.is_none()&&state.progress.is_none(){panel=None;cached=None}
        else if cached.as_ref().is_none_or(|(old,ow,oh)|!old.same_text(&state)||old.can_go_previous!=state.can_go_previous||old.can_go_next!=state.can_go_next||*ow!=w||*oh!=h){
            match crate::construct_text_overlay::construct_lyrics_panel_for_state(&state,w,h)
                .and_then(|constructed|crate::display_overlay::OpenGlOverlay::refresh_lyrics(panel.take(),constructed,crate::parse_subtitle_placement::parse(None).placement)){
                Ok(overlay)=>{panel=Some(overlay);cached=Some((state.clone(),w,h))}
                Err(error)=>{panel=None;cached=Some((state.clone(),w,h));eprintln!("[LYRICS TEST] Overlay unavailable: {error}")}
            }
        }
        unsafe{
            gl::Viewport(0,0,w as i32,h as i32);gl::Disable(gl::BLEND);gl::ClearColor(0.,0.,0.,1.);gl::Clear(gl::COLOR_BUFFER_BIT);
            gl::UseProgram(program);
            if scene_time>=0{gl::Uniform1f(scene_time,start.elapsed().as_secs_f32());}
            if scene_resolution>=0{gl::Uniform2f(scene_resolution,w as f32,h as f32);}
            gl::BindVertexArray(vao);gl::DrawArrays(gl::TRIANGLES,0,3);
        }
        if let Some(panel)=panel.as_ref(){
            panel.display_bottom_edge(w,h);
            if let Some(p)=state.progress.as_ref(){panel.display_progress_bottom_edge(w,p.fraction());}
            let (lw,lh)=window.size();
            crate::windowshader_album_art::set_pointer(pointer.filter(|_|lw>0&&lh>0).map(|(x,y)|(
                f64::from(x)*f64::from(w)/f64::from(lw), f64::from(y)*f64::from(h)/f64::from(lh)
            )));
            provider_hover.draw_lyrics_provider(state.panel_details.as_ref().map(|d|d.source.as_str()),
                &panel.lyrics_bounds(w,h),w,h);
        }
        window.gl_swap_window();
    }
    crate::windowshader_album_art::set_pointer(None);
    drop(provider_hover);
    drop(panel);unsafe{gl::UseProgram(0);gl::BindVertexArray(0);gl::DeleteVertexArrays(1,&vao);gl::DeleteProgram(program);}
    Ok(())
}

fn build_program(vertex_source: &str, fragment_source: &str) -> Result<u32, String> {
    let vertex = compile_gl_shader(gl::VERTEX_SHADER, vertex_source)?;
    let fragment = compile_gl_shader(gl::FRAGMENT_SHADER, fragment_source)?;
    let program = unsafe { gl::CreateProgram() };

    unsafe {
        gl::AttachShader(program, vertex);
        gl::AttachShader(program, fragment);
        gl::LinkProgram(program);
    }

    let mut linked = 0_i32;
    unsafe { gl::GetProgramiv(program, gl::LINK_STATUS, &mut linked) };

    unsafe {
        gl::DeleteShader(vertex);
        gl::DeleteShader(fragment);
    }

    if linked == 0 {
        let error = program_log(program);
        unsafe { gl::DeleteProgram(program) };
        return Err(format!("Lyrics test OpenGL program link failed: {}", error));
    }

    Ok(program)
}

fn compile_gl_shader(kind: u32, source: &str) -> Result<u32, String> {
    let shader = unsafe { gl::CreateShader(kind) };
    let source = CString::new(source).map_err(|_| "Shader source contains an interior NUL byte".to_string())?;
    unsafe {
        let pointer = source.as_ptr();
        gl::ShaderSource(shader, 1, &pointer, ptr::null());
        gl::CompileShader(shader);
    }

    let mut compiled = 0_i32;
    unsafe { gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut compiled) };
    if compiled == 0 {
        let error = shader_log(shader);
        unsafe { gl::DeleteShader(shader) };
        return Err(format!("Lyrics test OpenGL shader compilation failed: {}", error));
    }
    Ok(shader)
}

fn shader_log(shader: u32) -> String {
    let mut length = 0_i32;
    unsafe { gl::GetShaderiv(shader, gl::INFO_LOG_LENGTH, &mut length) };
    if length <= 1 { return "unknown shader error".to_string(); }
    let mut bytes = vec![0_u8; length as usize];
    unsafe { gl::GetShaderInfoLog(shader, length, ptr::null_mut(), bytes.as_mut_ptr() as *mut i8) };
    String::from_utf8_lossy(&bytes).trim_matches(char::from(0)).to_string()
}

fn program_log(program: u32) -> String {
    let mut length = 0_i32;
    unsafe { gl::GetProgramiv(program, gl::INFO_LOG_LENGTH, &mut length) };
    if length <= 1 { return "unknown program link error".to_string(); }
    let mut bytes = vec![0_u8; length as usize];
    unsafe { gl::GetProgramInfoLog(program, length, ptr::null_mut(), bytes.as_mut_ptr() as *mut i8) };
    String::from_utf8_lossy(&bytes).trim_matches(char::from(0)).to_string()
}

fn uniform_location(program: u32, name: &str) -> Result<i32, String> {
    let name = CString::new(name).map_err(|_| format!("Uniform name contains an interior NUL byte: {}", name))?;
    Ok(unsafe { gl::GetUniformLocation(program, name.as_ptr()) })
}

const TEST_VERTEX_SHADER: &str = r#"#version 330 core
out vec2 uv;
void main() {
    vec2 p;
    if (gl_VertexID == 0) p = vec2(-1.0, -1.0);
    else if (gl_VertexID == 1) p = vec2(3.0, -1.0);
    else p = vec2(-1.0, 3.0);
    uv = p * 0.5 + 0.5;
    gl_Position = vec4(p, 0.0, 1.0);
}
"#;

const TEST_FRAGMENT_SHADER: &str = r#"#version 330 core
in vec2 uv;
out vec4 fragColor;
uniform float iTime;
uniform vec2 iResolution;

void main() {
    vec2 fragCoord = gl_FragCoord.xy;
    vec2 coord = fragCoord / max(iResolution, vec2(1.0));
    vec2 p = (2.0 * fragCoord - iResolution) / max(iResolution.y, 1.0);

    float t = iTime * 0.35;

    float wave1 = 0.5 + 0.5 * sin(
        p.x * 4.0 +
        p.y * 2.5 +
        t * 2.0
    );

    float wave2 = 0.5 + 0.5 * cos(
        p.x * 2.0 -
        p.y * 5.0 -
        t * 1.4
    );

    float bands = 0.5 + 0.5 * sin(
        (coord.x + coord.y) * 18.0 -
        t * 3.0
    );

    float detail =
        0.5 +
        0.5 * sin(
            coord.x * 80.0 +
            sin(coord.y * 20.0 + t) * 4.0
        );

    vec3 base = vec3(
        0.82 + 0.18 * wave1,
        0.84 + 0.16 * wave2,
        0.80 + 0.20 * bands
    );

    vec3 tint = vec3(
        0.08 * wave2,
        0.07 * bands,
        0.08 * wave1
    );

    vec3 color = base + tint;

    float radius = length(
        p - vec2(
            0.35 * sin(t),
            0.18 * cos(t * 1.3)
        )
    );

    float glow = exp(-radius * radius * 2.5);

    color += vec3(0.20, 0.18, 0.12) * glow;
    color += vec3(0.045 * detail);

    // Deliberately keep every part of the image bright so the lyrics
    // background is tested under hostile, high-luminance conditions.
    color = max(color, vec3(0.80));

    fragColor = vec4(clamp(color, 0.0, 1.0), 1.0);
}
"#;

