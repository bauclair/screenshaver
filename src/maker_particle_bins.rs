//! Batch 3: bounded, conservative visibility masks over current-frame particle
//! records. No readback, approximation, new graph ports or persistent state.
//! A 16x8 tile grid covers [-2,2) x [-1,1). Four RGBA32F pixels per tile
//! hold all 256 IDs as exact 16-bit integers; no per-tile occupancy cap.
use serde_json::{json, Value};
use crate::maker_graph::Node;

// Account for the full fixed target initialization plus the actual bounded
// number of ID/tile tests in each active lane (128 tiles per lane).
pub(super) fn fixed_work(count:u64,lanes:u64)->u64{
    64*16*32+128*count.min(256)*lanes.min(2)*128
}
pub(super) const UNIFORMS: &str = r#"
#ifdef MAKER_IFP_USE_CACHE
uniform sampler2D iChannel1;
uniform bool screenshaverParticleBinsReady;
bool maker_bins_usable(vec2 p){
 return screenshaverParticleBinsReady && abs(iTime)<=1e10 && all(greaterThanEqual(p,vec2(-2.,-1.)))
  && all(lessThan(p,vec2(2.,1.))) && all(equal(textureSize(iChannel1,0),ivec2(64,16)));
}
ivec2 maker_bins_tile(vec2 p){return clamp(ivec2(floor((p+vec2(2.,1.))*4.)),ivec2(0),ivec2(15,7));}
#endif
"#;
// GLSL 330 lacks findLSB; the bounded binary search visits the lowest
// remaining set bit. Exact ascending original ID order preserves ties/sums.
const BIT_HELPER: &str = r#"
#ifdef MAKER_IFP_USE_CACHE
int maker_bins_lowest(uint w){
 int n=0;
 if((w&255u)==0u){n+=8;w>>=8u;}
 if((w&15u)==0u){n+=4;w>>=4u;}
 if((w&3u)==0u){n+=2;w>>=2u;}
 if((w&1u)==0u)n+=1;
 return n;
}
#endif
"#;
pub(super) const PREP_HEADER: &str = r#"#version 330 core
uniform sampler2D iChannel0;
out vec4 fragColor;
void maker_bins_address(out int first,out int lane,out vec2 center){
 int x=int(gl_FragCoord.x),y=int(gl_FragCoord.y);
 first=(x/16)*64;lane=y/8;
 center=vec2(-2.,-1.)+0.25*(vec2(float(x%16),float(y%8))+0.5);
}
bool maker_bins_overlap(vec2 delta,vec2 extent){
 // 0.001 slack beyond the finite-support and exact tile half-width.
 // Nonfinite coordinates conservatively keep the ID.
 return !any(greaterThan(abs(delta),extent+vec2(0.126)));
}
"#;
pub(super) fn number(node: &Node, key: &str) -> Option<f32> {
    let n=node.parameters.get(key)?.as_f64()? as f32;
    let def=node.resolved_definition()?.parameters.iter().find(|p|p.id==key)?.clone();
    (n.is_finite() && n>=def.min && n<=def.max).then_some(n)
}
pub(super) fn literal(node: &Node,key:&str)->Option<String>{
    number(node,key)?;
    super::export_float(node.parameters.get(key)).ok()
}

/// Replace one known cached loop, preserving its exact body and original
/// exhaustive fallback. The outer iteration scans banks in ascending order.
pub(super) fn indexed_loop(source:&str,header:&str,position:&str,lane:u32,banks:usize,guard:&str)->Option<String>{
    if source.matches(header).count()!=1{return None}
    let start=source.find(header)?;
    let body_start=start+header.len();
    let mut depth=1;
    let mut end=None;
    for (i,ch) in source[body_start..].char_indices(){
        match ch {'{'=>depth+=1,'}'=>{depth-=1;if depth==0{end=Some(body_start+i);break}},_=>()}
    }
    let end=end?;
    let body=&source[body_start..end];
    // The original count guard is a break. It is still correct in each
    // bank because the bitset is restricted to IDs in that count.
    let indexed=format!(r#"if(({guard})&&maker_bins_usable({position})){{
 ivec2 tile=maker_bins_tile({position});
 for(int bank=0;bank<{banks};++bank){{
  uvec4 words=uvec4(texelFetch(iChannel1,ivec2(tile.x+bank*16,tile.y+{lane}*8),0));
  for(int group=0;group<4;++group){{
   uint word=words[group];
   for(int bit=0;bit<16;++bit){{
    if(word==0u)break;
    int i=bank*64+group*16+maker_bins_lowest(word);
    word&=word-1u;
    {body}
   }}
  }}
 }}
}}else{{{original}}}"#,original=&source[start..=end]);
    Some(source.replacen(&source[start..=end],&indexed,1))
}

pub(super) fn augment(image:String,anchor:&str,prep:String,manifest:&mut Value)->Option<String>{
    if image.matches(anchor).count()!=1{return None}
    let image=image.replacen(anchor,&format!("{anchor}{UNIFORMS}{BIT_HELPER}"),1);
    let mut expanded=manifest.clone();
    expanded["buffers"].as_array_mut()?.push(json!({
        "source":prep,"size":[64,16],"channels":[{"buffer":0,"previous":false},null,null,null]
    }));
    expanded["image"][1]=json!({"buffer":1,"previous":false});
    // Existing structural acceptance limits remain in force. Caller may
    // retain the original Batch 2 image/manifest rather than abandon cache.
    if image.len()+expanded.to_string().len()+128>64*1024||image.matches("for(int ").count()>24{return None}
    let probe=format!("{}\n{}{}\n",crate::compile_shader::multipass::PARTICLE_CACHE_MARKER,crate::compile_shader::multipass::MARKER,expanded);
    if crate::compile_shader::multipass::validate_manifest_header(&probe).is_err(){return None}
    *manifest=expanded;
    Some(image)
}

#[cfg(test)]
mod tests{
    #[test]
    fn tile_mask_capacity_order_and_periodic_capsules(){
        // Every ID can occupy one tile simultaneously; neither overflow nor
        // an arbitrary nearest-N cutoff changes the population or ordering.
        let mut masks=[[0u16;4];4];
        for i in 0..256{masks[i/64][(i%64)/16]|=1<<(i%16);}
        let mut ids=Vec::new();
        for (b,words) in masks.iter().enumerate(){
            for (g,&word) in words.iter().enumerate(){
                let mut word=word;
                while word!=0{
                    ids.push(b*64+g*16+word.trailing_zeros() as usize);
                    word&=word-1;
                }
            }
        }
        assert_eq!(ids,(0..256).collect::<Vec<_>>());
        // Exhaustive segment/image samples at seams, boundaries, degenerate
        // segments, long segments and broad support. The bound is a superset.
        let wrap=|v:f64,span:f64|(v+span*0.5).rem_euclid(span)-span*0.5;
        for span in [0.2,0.6,1.0,1.7,6.0]{
            for center in [-2.0,-1.0,-0.125,0.0,0.125,1.0,2.0]{
                for seg in [-0.45*span,0.0,0.45*span]{
                    for r in [0.001,0.025,0.13,0.49*span]{
                        for k in 0..=16{
                            for offset in [-r,0.0,r]{
                                for image in -3..=3{
                                    let p=center+seg*f64::from(k)/16.0+offset+f64::from(image)*span;
                                    if !(-2.0..2.0).contains(&p){continue}
                                    let tile=-2.0+0.25*((p+2.0)*4.0).floor()+0.125;
                                    let d=wrap(tile-center-0.5*seg,span).abs();
                                    assert!(d<=0.5*seg.abs()+r+0.126);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
/// Compare the actual generated Batch 2 (no second pass) and Batch 3
/// programs; include total preparation and Image costs in each timing.
#[cfg(test)]
pub(super) fn render_probes(cases:Vec<(String,String,String)>){
    use crate::compile_shader::multipass as mp;
    let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
    {let a=video.gl_attr();a.set_context_profile(sdl2::video::GLProfile::Core);a.set_context_version(3,3);}
    let window=video.window("Maker particle bins comparison",16,16).hidden().opengl().build().unwrap();
    let _ctx=window.gl_create_context().unwrap();
    gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
    let vertex="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
    unsafe{
        let(mut vao,mut fbo,mut tex)=(0,0,0);
        gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
        gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut tex);
        gl::Disable(gl::BLEND);gl::Disable(gl::SCISSOR_TEST);gl::Disable(gl::DEPTH_TEST);gl::Disable(gl::DITHER);
        let setup=|w,h|{
            gl::ActiveTexture(gl::TEXTURE0);gl::BindTexture(gl::TEXTURE_2D,tex);
            gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA8 as i32,w,h,0,gl::RGBA,gl::UNSIGNED_BYTE,std::ptr::null());
            gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);
            gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,tex,0);
            assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
            gl::Viewport(0,0,w,h);gl::BindTexture(gl::TEXTURE_2D,0);
        };
        let frame=|program:u32,rt:&mut mp::Runtime,w:i32,h:i32,t:f32|{
            gl::Finish();let start=std::time::Instant::now();
            rt.draw(program,(w,h),t).unwrap();gl::Finish();
            let ms=start.elapsed().as_secs_f64()*1000.;
            let mut pixels=vec![0u8;(w*h*4)as usize];
            gl::ReadPixels(0,0,w,h,gl::RGBA,gl::UNSIGNED_BYTE,pixels.as_mut_ptr().cast());
            assert_eq!(gl::GetError(),gl::NO_ERROR);
            (ms,pixels)
        };
        let manifest=|src:&str|->serde_json::Value{
            serde_json::from_str(src.lines().find_map(|l|l.strip_prefix(mp::MARKER)).unwrap()).unwrap()
        };
        for (label,old,new) in cases{
            assert_eq!(manifest(&old)["buffers"].as_array().unwrap().len(),1);
            assert_eq!(manifest(&new)["buffers"].as_array().unwrap().len(),2,"{label}");
            let(pa,mut ra)=mp::build(vertex,&old).unwrap();
            let(pb,mut rb)=mp::build(vertex,&new).unwrap();
            let ra=ra.as_mut().unwrap();let rb=rb.as_mut().unwrap();
            assert!(ra.particle_cache_enabled()&&rb.particle_cache_enabled(),"{label}");
            let uniform=gl::GetUniformLocation(pb,c"screenshaverParticleBinsReady".as_ptr());
            assert!(uniform>=0);
            for (w,h) in [(192,108),(640,360),(96,72),(960,96)]{
                setup(w,h);
                let(mut before,mut after)=(Vec::new(),Vec::new());
                let mut max_delta=0;let mut max_diff=0;
                for(i,t)in[0.0,0.5,2.0,-1.25,250000.5,0.0].into_iter().enumerate(){
                    let(ma,a)=frame(pa,ra,w,h,t);let(mb,b)=frame(pb,rb,w,h,t);
                    let diff=a.iter().zip(&b).filter(|(a,b)|a!=b).count();
                    let delta=a.iter().zip(&b).map(|(a,b)|a.abs_diff(*b)).max().unwrap();
                    assert!(delta<=1&&diff<=a.len()/1000,"{label} {w}x{h} {t}: {diff}, {delta}");
                    assert!(rb.particle_cache_enabled());
                    let mut ready=0;gl::GetUniformiv(pb,uniform,&mut ready);
                    assert_eq!(ready,i32::from(w*h>=16384&&h>=32&&w<=4*h&&h<=4*w));
                    max_delta=max_delta.max(delta);max_diff=max_diff.max(diff);
                    if i>0{before.push(ma);after.push(mb);}
                }
                before.sort_by(f64::total_cmp);after.sort_by(f64::total_cmp);
                eprintln!("BATCH3 {label} {w}x{h}: batch2={:.3}ms batch3={:.3}ms max_delta={max_delta} differing_bytes={max_diff}",before[2],after[2]);
            }
            // Both cache implementations must still render the analytic
            // fallback after forced failure or a failed auxiliary compile.
            ra.particle_cache_test_bad_allocation();rb.particle_bins_test_bad_allocation();
            setup(192,108);
            let (_,a)=frame(pa,ra,192,108,0.8);let (_,b)=frame(pb,rb,192,108,0.8);
            assert_eq!(a,b);assert!(!ra.particle_cache_enabled()&&!rb.particle_cache_enabled());
            let line=new.lines().find(|l|l.starts_with(mp::MARKER)).unwrap();
            let mut bad_manifest=manifest(&new);
            bad_manifest["buffers"][1]["source"]=json!("#version 330 core\ninvalid glsl;");
            let failed=new.replacen(line,&format!("{}{bad_manifest}",mp::MARKER),1);
            let (p,mut rt)=mp::build(vertex,&failed).unwrap();
            let rt=rt.as_mut().unwrap();assert!(!rt.particle_cache_enabled());
            let (_,b)=frame(p,rt,192,108,0.8);assert_eq!(a,b);
            gl::DeleteProgram(p);gl::DeleteProgram(pa);gl::DeleteProgram(pb);
        }
        gl::DeleteTextures(1,&tex);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
    }
}
