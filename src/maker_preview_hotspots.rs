//! Targeted post-Batch-6 hot paths. Keep public module definitions, graph
//! contracts, pass topology and canonical evaluation for other outputs.
//! These replacements apply only to audited official helper bytes.
use crate::maker_module::{Module,Trust};
use sha2::{Digest,Sha256};
use std::borrow::Cow;

const LATTICE:&str="screenshaver.geometry.axially_modulated_oblique_lattice_field_3d";
const TANGENT:&str="screenshaver.geometry.tangent_normal_envelope_accumulation_2d";
const FIBER:&str="screenshaver.fields.fiber_optic_splay_2d";
const TANGENT_EVAL:&str="maker_accum_tangent_normal_envelope_accumulation_2d_eval(";
const TANGENT_MASK:&str="maker_accum_tangent_normal_envelope_accumulation_2d_mask_only(";

fn audited(m:&Module)->bool{
    let hash=match m.id.as_str(){
        LATTICE=>"4c7323bf8634f0c331f615ebfc568b07391dbd7eb7367eb324aeb70fe29c503f",
        TANGENT=>"fa05c78e94d3e6ec96468962defd0c7c2854a6c8aaf216102b2719545a97f9e2",
        FIBER=>"0d4c879f6e2982acbba73191badd0338043d3f5aa2c6b86079f300a93789fec8",
        _=>return false,
    };
    m.trust==Trust::Official&&format!("{:x}",Sha256::digest(m.helpers.as_bytes()))==hash
}

pub(super) fn portable_helper(m:&Module)->Option<Cow<'_,str>>{
    if !audited(m){return None}
    match m.id.as_str(){
        LATTICE=>Some(Cow::Borrowed(LATTICE_HELPER)),
        TANGENT=>Some(Cow::Owned(format!("{}{TANGENT_MASK_HELPER}",m.helpers))),
        FIBER=>{
            // Strand offsets alternate +k/-k in nondecreasing magnitude.
            // Once beyond the window no subsequent strand can contribute.
            // Keep edge/wrap exclusions as continue (not break).
            let old="if (abs(offset) > window || (wrap > 0.5 && offset >= ceil(count * 0.5))) continue;";
            let new="if (abs(offset) > window) break;\n        if (wrap > 0.5 && offset >= ceil(count * 0.5)) continue;";
            (m.helpers.matches(old).count()==1).then(||Cow::Owned(m.helpers.replacen(old,new,1)))
        },
        _=>None,
    }
}

// Call only when the result of this context is the mask alone. The original
// nearest-point/accumulated/tie-order evaluation remains available unchanged.
pub(super) fn mask_expression(m:&Module,expression:&str)->Option<String>{
    if m.id!=TANGENT||!audited(m){return None}
    let args=expression.strip_prefix(TANGENT_EVAL)?.strip_suffix(").line_mask")?;
    Some(format!("{TANGENT_MASK}{args})"))
}

const LATTICE_HELPER:&str=r#"struct MakerAolConfig {
    float radius; float height; vec2 spacing; float tube; float shape;
    float ax; float by; float twist; float pulse; float frequency; float phase;
    float axis; vec3 angle; float bound; float slope; float glowWidth;
};
struct MakerAolSample {
    float distance; vec2 local; vec2 cell; float mask; float proximity;
    float axial; float phase;
};
vec2 maker_aol_rotate(vec2 p,float a) {
    float c=cos(a),s=sin(a);return vec2(c*p.x-s*p.y,s*p.x+c*p.y);
}
MakerAolConfig maker_aol_config(float time,float radius,float height,vec2 spacing,float tube,float shape,
    float axis,float shearX,float shearY,float twist,float pulse,float frequency,float phase,float speed,
    vec3 angle,vec3 rpm,float glowWidth) {
    vec2 grid=max(spacing,vec2(0.08));
    float a=clamp(shearX,-1.0,1.0),b=clamp(shearY,-1.0,1.0);
    float w=radians(clamp(twist,-90.0,90.0)),v=clamp(pulse,0.0,0.4);
    float f=clamp(frequency,0.0,2.0);
    float B=(1.0+abs(a))*(1.0+abs(b)),s=1.0-v;
    float slope=6.283185307*f*((abs(a)*(1.0+abs(b))+abs(b)*(1.0+abs(a))+B*abs(w))/s+B*v/(s*s));
    return MakerAolConfig(max(radius,0.1),max(height,0.1),grid,clamp(tube,0.02,0.42)*min(grid.x,grid.y),shape,
        a,b,w,v,f,radians(phase)-6.283185307*fract(f*speed*time),axis,
        radians(angle)+6.283185307*fract(time*rpm/60.0),B/s,slope,max(glowWidth,0.001));
}
vec3 maker_aol_object_space(vec3 p,MakerAolConfig c) {
    // Inverse of Rz * Ry * Rx, followed by a cyclic axis permutation.
    p.xy=maker_aol_rotate(p.xy,-c.angle.z);
    p.zx=maker_aol_rotate(p.zx,-c.angle.y);
    p.yz=maker_aol_rotate(p.yz,-c.angle.x);
    if(c.axis<0.5)p=p.yzx;else if(c.axis<1.5)p=p.zxy;
    return p;
}
MakerAolSample maker_aol_local_sample(vec3 p,MakerAolConfig c,float clip,float radial) {
    float t=6.283185307*fract(c.frequency*p.z)+c.phase;
    float a=c.ax*sin(t), b=c.by*cos(t);
    vec2 q=maker_aol_rotate(p.xy,-c.twist*sin(t+0.7));
    q.y-=b*q.x;q.x-=a*q.y;
    q/=vec2(1.0+c.pulse*sin(t),1.0+c.pulse*cos(t));
    vec2 cell=floor(q/c.spacing+0.5),local=q-cell*c.spacing;
    float crossRadius=length(local);
    if(c.shape>1.5)crossRadius=(abs(local.x)+abs(local.y))*0.7071067812;
    else if(c.shape>0.5)crossRadius=max(abs(local.x),abs(local.y));
    float tube=crossRadius-c.tube;
    // An upper Jacobian bound over the cylinder and the query point makes
    // the warped profile a conservative signed distance estimate, not an exact SDF.
    float L=max(1.0,c.bound+c.slope*max(c.radius,radial));
    float d=max(tube/L,clip);
    float feather=max(0.002,c.tube*0.12);
    float envelope=1.0-smoothstep(-feather,feather,clip);
    return MakerAolSample(d,local,cell,(1.0-smoothstep(-feather,feather,tube))*envelope,
        exp(-abs(tube)/c.glowWidth)*envelope,p.z,t);
}
MakerAolSample maker_aol_sample(vec3 p,MakerAolConfig c) {
    p=maker_aol_object_space(p,c);
    float radial=length(p.xy);
    float clip=max(radial-c.radius,abs(p.z)-c.height);
    return maker_aol_local_sample(p,c,clip,radial);
}
vec3 maker_aol_surface_color(MakerAolSample s,vec3 a,vec3 b) {
    float k=0.5+0.5*cos(1.570796327*(s.cell.x-s.cell.y)+0.9*sin(s.phase));
    return mix(a,b,k)*(0.75+0.25*cos(s.phase+0.8*s.cell.y));
}
vec3 maker_aol_render(vec2 view,MakerAolConfig c,vec3 a,vec3 b,vec3 halo,vec3 bg,
    float samples,float density,float glow,float exposure) {
    float extent=sqrt(c.radius*c.radius+c.height*c.height)+0.04;
    vec3 dir=normalize(vec3(-0.8,-0.45,-1.0));
    vec3 right=normalize(cross(dir,vec3(0.0,1.0,0.0)));
    vec3 up=cross(right,dir);
    vec3 offset=(right*view.x+up*view.y)*extent*2.32;
    float span2=extent*extent-dot(offset,offset);
    if(span2<=0.0)return 1.0-exp(-max(exposure,0.0)*max(bg,vec3(0.0)));
    float span=sqrt(span2),T=1.0;
    int n=int(clamp(floor(samples+0.5),16.0,128.0));
    float ds=2.0*span/float(n);
    vec3 accum=vec3(0.0);
    for(int k=0;k<128;++k) {
        if(k>=n||T<0.002)break;
        vec3 p=offset+dir*((float(k)+0.5)*ds-span);
 #if defined(GL_ES)
        MakerAolSample s=maker_aol_sample(p,c);
 #else
        // Exact empty support: both mask and proximity have the same
        // compact envelope. Keep original midpoint grid and transmittance.
        p=maker_aol_object_space(p,c);
        float radial=length(p.xy);
        float clip=max(radial-c.radius,abs(p.z)-c.height);
        if(clip>=max(0.002,c.tube*0.12))continue;
        MakerAolSample s=maker_aol_local_sample(p,c,clip,radial);
 #endif
        float tau=max(density,0.0)*s.mask*ds;
        float tr=exp(-tau);
        float weight=(tau<0.001)?1.0-tau*0.5:(1.0-tr)/tau;
        vec3 j=maker_aol_surface_color(s,a,b)*max(density,0.0)*s.mask+
            halo*max(glow,0.0)*s.proximity;
        accum+=T*j*ds*weight;T*=tr;
    }
    return 1.0-exp(-max(exposure,0.0)*(accum+T*max(bg,vec3(0.0))));
}
"#;
const TANGENT_MASK_HELPER:&str=r#"
// Stroke-only projection: nearest-point/accumulation outputs retain canonical evaluation.
float maker_accum_tangent_normal_envelope_accumulation_2d_mask_only(vec2 position, vec2 anchor, float time, float family, float mode, float extent, float count, float radius, float aspect, float lobes, float strength, float frequency_x, float frequency_y, float segment_length, float length_variation, float angle, float spin, float orientation_offset, float sampling_speed, float half_width, float softness){
#if defined(GL_ES)
 return maker_accum_tangent_normal_envelope_accumulation_2d_eval(position, anchor, time, family, mode, extent, count, radius, aspect, lobes, strength, frequency_x, frequency_y, segment_length, length_variation, angle, spin, orientation_offset, sampling_speed, half_width, softness).line_mask;
#else
 if(!maker_accum_tangent_normal_envelope_accumulation_2d_valid(position,anchor,time))return 0.;
 int n=int(clamp(floor(count+.5),2.,96.));float a=radians(mod(angle+spin*time,360.)),phase=radians(mod(sampling_speed*time,360.));
 float support=half_width+max(softness,.0001);
 float scale=max(max(abs(anchor.x),abs(anchor.y)),max(abs(position.x),abs(position.y)));
 float reach=support+0.00001*(1.+scale+abs(radius)*max(1.,abs(aspect))*(1.+abs(strength))+abs(segment_length)*(1.+abs(length_variation)));
 float bound=abs(radius)*max(1.,abs(aspect))*(family>=.5&&family<1.5?1.+abs(strength):1.)+abs(segment_length)*(1.+abs(length_variation));
 if(max(abs(position.x-anchor.x),abs(position.y-anchor.y))>bound+reach)return 0.;
 float peak=0.;
 for(int i=0;i<96;i++){
  if(i>=n)break;
  float t=6.28318530718*float(i)/float(n)+phase;vec2 p,v;
  maker_accum_tangent_normal_envelope_accumulation_2d_curve(t,family,radius,aspect,floor(lobes+.5),strength,floor(frequency_x+.5),floor(frequency_y+.5),p,v);
  if(length(v)<1e-7)continue;
  p=anchor+maker_accum_tangent_normal_envelope_accumulation_2d_rot(p,a);v=maker_accum_tangent_normal_envelope_accumulation_2d_rot(normalize(v),a+radians(orientation_offset));
  float len=segment_length*(1.+length_variation*cos(3.*t+phase));
  for(int j=0;j<2;j++){
   if(mode<1.5&&j>0)break;
   vec2 dir=(mode>.5&&mode<1.5)||j==1?vec2(-v.y,v.x):v;
   vec2 x=p,y=p;
   if(extent<.5){x-=dir*.5*len;y+=dir*.5*len;}else if(extent<1.5)y+=dir*len;else x-=dir*len;
   // Conservative segment AABB, expanded by the exact stroke support
   // and coordinate-scaled floating point slack.
   vec2 outside=max(min(x,y)-position,position-max(x,y));
   if(max(outside.x,outside.y)>reach)continue;
   float frac;vec2 q;float d=maker_accum_tangent_normal_envelope_accumulation_2d_segment(position,x,y,frac,q),m=maker_accum_tangent_normal_envelope_accumulation_2d_stroke(d,half_width,softness);
   peak=max(peak,m);
   if(peak>=1.)return 1.;
  }
 }
 return peak;
#endif
}
"#;


#[cfg(test)]
mod tests {
    use super::*;
    use crate::maker_graph::{Graph,NodeId};
    use crate::maker_compiler::{fragment_source,fragment_source_for_export,ExportFormat};
    use crate::compile_shader::multipass as mp;
    use serde_json::{Value,json};
    use std::collections::HashMap;
    // The authored module IDs, actual exported parameters and port IDs from
    // the three reported throttling graphs. No saved-state migrations.
    const FIXTURES:&str=r#"[{"nodes":[[1,"screenshaver.output.color",{}],[17,"screenshaver.coordinates.radially_modulated_affine_warp_2d",{"inner_scale_x":0.3,"inner_scale_y":1.0,"outer_scale_x":1.0,"outer_scale_y":1.0,"horizontal_shear":0.5,"vertical_shear":0.0,"influence_radius":0.5,"falloff_exponent":2.0,"orientation":0.0,"animation_speed":0.0,"falloff_profile":0.0,"warp_strength":1.0}],[112,"screenshaver.geometry.tangent_normal_envelope_accumulation_2d",{"family":0.0,"mode":0.0,"extent":0.0,"count":48.0,"radius":0.25,"aspect":0.75,"lobes":5.0,"strength":0.25,"frequency_x":2.0,"frequency_y":3.0,"segment_length":0.5,"length_variation":0.15,"angle":0.0,"spin":6.0,"orientation_offset":0.0,"sampling_speed":12.0,"half_width":0.0035,"softness":0.002}],[121,"screenshaver.geometry.axially_modulated_oblique_lattice_field_3d",{"axis":2.0,"shape":0.0,"radius":1.08,"height":1.6,"spacing_x":0.44,"spacing_y":0.52,"tube":0.23,"shear_x":0.52,"shear_y":0.34,"twist":38.0,"pulse":0.18,"frequency":0.36,"phase":0.0,"speed":0.24,"angle_x":0.0,"angle_y":0.0,"angle_z":0.0,"rpm_x":0.0,"rpm_y":2.0,"rpm_z":3.0,"width":0.02,"samples":96.0,"density":5.0,"glow":0.36,"exposure":1.2,"c0":[0.1681643,0.3797913,0.6472516],"c1":[0.88367534,0.9741346,0.9098209],"halo":[0.24764065,0.30246708,0.6810168],"bg":[0.16248561,0.09248756,0.26095778]}],[125,"screenshaver.compositing.masked_color_blend",{"influence":1.0}]],"edges":[[17,"warped_rgb_buffer",125,"rgb_b_buffer"],[112,"mask_buffer",125,"mask_buffer"],[121,"surface",125,"color_a"],[121,"rgb_buffer",17,"source_rgb_buffer"],[125,"color",1,"color"]],"buffers":3},{"nodes":[[1,"screenshaver.output.color",{}],[17,"screenshaver.coordinates.radially_modulated_affine_warp_2d",{"inner_scale_x":0.3,"inner_scale_y":1.0,"outer_scale_x":1.0,"outer_scale_y":1.0,"horizontal_shear":0.5,"vertical_shear":0.0,"influence_radius":0.5,"falloff_exponent":2.0,"orientation":0.0,"animation_speed":0.0,"falloff_profile":0.0,"warp_strength":1.0}],[98,"screenshaver.lighting.procedural_enclosure_environment_3d",{"width":8.0,"height":5.0,"depth":8.0,"layout":2.0,"panels_x":3.0,"panels_y":2.0,"panel_width":0.52,"panel_height":0.58,"edge_softness":0.025,"light_power":3.0,"ambient":0.65,"floor_mode":1.0,"tiles":8.0,"floor_brightness":0.8,"wall":[0.8137962,0.17951201,0.92735523],"ceiling":[0.09446577,0.63795686,0.47555485],"floor_color":[0.46643198,0.71354437,0.5658515],"accent":[0.8748424,0.8652989,0.24387081],"lamp":[0.28453714,0.53647834,0.51474],"outside":[0.61456925,0.6685212,0.27424884],"rotation_x":0.0,"rotation_y":0.0,"rotation_z":0.0,"rpm_x":0.0,"rpm_y":0.0,"rpm_z":0.0,"exposure":1.0}],[121,"screenshaver.geometry.axially_modulated_oblique_lattice_field_3d",{"axis":2.0,"shape":0.0,"radius":1.08,"height":1.6,"spacing_x":0.44,"spacing_y":0.52,"tube":0.23,"shear_x":0.52,"shear_y":0.34,"twist":38.0,"pulse":0.18,"frequency":0.36,"phase":0.0,"speed":0.24,"angle_x":0.0,"angle_y":0.0,"angle_z":0.0,"rpm_x":0.0,"rpm_y":2.0,"rpm_z":3.0,"width":0.02,"samples":96.0,"density":5.0,"glow":0.36,"exposure":1.2,"c0":[0.33139357,0.7352356,0.30142373],"c1":[0.31824797,0.27763095,0.5971096],"halo":[0.90691483,0.3779885,0.15772225],"bg":[0.17214939,0.20381728,0.8257343]}],[125,"screenshaver.compositing.masked_color_blend",{"influence":1.0}],[150,"screenshaver.fields.fiber_optic_splay_2d",{"splay":1.0,"count":28.0,"spread":0.37,"height":0.69,"sway":0.012,"color_mode":2.0,"color_a":[0.25484136,0.6044755,0.21351932],"color_b":[0.7647136,0.39167655,0.31625888],"speed":0.65,"width":0.0023,"shaft":0.38,"tip_size":0.007,"tip_light":1.35,"glow":0.95,"halo":0.026,"fade_palette":0.0,"change_style":0.0,"flash_style":0.0}],[160,"screenshaver.geometry.cyclic_spline_path_3d",{"duration":30.0,"offset":0.0,"count":6.0,"tension":0.0,"look_ahead":0.5,"interpolation":1.0}],[189,"screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d",{"mode":0.0,"density":13.0,"angle":23.0,"width":0.8,"fiber":7.0,"twist":2.4,"relief":0.66,"sheen":0.45,"warp":[0.5398108,0.49901274,0.84461766],"weft":[0.81056577,0.1004639,0.64599776],"background":[0.7778259,0.078859024,0.5672072]}]],"edges":[[17,"warped_rgb_buffer",1,"rgb_buffer"],[98,"rgb_buffer",125,"rgb_a_buffer"],[121,"color",150,"tint"],[125,"rgb_buffer",17,"source_rgb_buffer"],[150,"rgb_buffer",125,"rgb_b_buffer"],[160,"tangent",98,"direction"],[189,"weft",125,"mask"]],"buffers":4},{"nodes":[[1,"screenshaver.output.color",{}],[98,"screenshaver.lighting.procedural_enclosure_environment_3d",{"width":8.0,"height":5.0,"depth":8.0,"layout":2.0,"panels_x":3.0,"panels_y":2.0,"panel_width":0.52,"panel_height":0.58,"edge_softness":0.025,"light_power":3.0,"ambient":0.65,"floor_mode":1.0,"tiles":8.0,"floor_brightness":0.8,"wall":[0.46213168,0.230887,0.67353916],"ceiling":[0.029275553,0.1435202,0.71128327],"floor_color":[0.13758649,0.3751591,0.23078988],"accent":[0.6766277,0.3991667,0.95827687],"lamp":[0.73538333,0.16732256,0.88740885],"outside":[0.22668953,0.72334254,0.64953613],"rotation_x":0.0,"rotation_y":0.0,"rotation_z":0.0,"rpm_x":0.0,"rpm_y":0.0,"rpm_z":0.0,"exposure":1.0}],[121,"screenshaver.geometry.axially_modulated_oblique_lattice_field_3d",{"axis":2.0,"shape":0.0,"radius":1.08,"height":1.6,"spacing_x":0.44,"spacing_y":0.52,"tube":0.23,"shear_x":0.52,"shear_y":0.34,"twist":38.0,"pulse":0.18,"frequency":0.36,"phase":0.0,"speed":0.24,"angle_x":0.0,"angle_y":0.0,"angle_z":0.0,"rpm_x":0.0,"rpm_y":2.0,"rpm_z":3.0,"width":0.02,"samples":96.0,"density":5.0,"glow":0.36,"exposure":1.2,"c0":[0.97892785,0.2859069,0.3032883],"c1":[0.93832386,0.43437266,0.30157867],"halo":[0.4150648,0.33496568,0.5310697],"bg":[0.884973,0.7585758,0.31856397]}],[125,"screenshaver.compositing.masked_color_blend",{"influence":1.0}],[141,"screenshaver.fields.surface_gradient_optical_response_2d",{"displacement_strength":0.05,"surface_strength":1.0,"base_intensity":1.0,"slope_gain":1.0,"highlight_threshold":0.2,"highlight_strength":1.0,"highlight_exponent":2.0,"maximum_intensity":8.0,"response_mode":0.0,"response_orientation":45.0}],[150,"screenshaver.fields.fiber_optic_splay_2d",{"splay":1.0,"count":28.0,"spread":0.37,"height":0.69,"sway":0.012,"color_mode":2.0,"color_a":[0.5765058,0.2703703,0.635643],"color_b":[0.1648556,0.5443323,0.9750885],"speed":0.65,"width":0.0023,"shaft":0.38,"tip_size":0.007,"tip_light":1.35,"glow":0.95,"halo":0.026,"fade_palette":0.0,"change_style":0.0,"flash_style":0.0}],[160,"screenshaver.geometry.cyclic_spline_path_3d",{"duration":30.0,"offset":0.0,"count":6.0,"tension":0.0,"look_ahead":0.5,"interpolation":1.0}],[189,"screenshaver.procedural_textures.woven_yarn_fiber_relief_field_2d",{"mode":0.0,"density":13.0,"angle":23.0,"width":0.8,"fiber":7.0,"twist":2.4,"relief":0.66,"sheen":0.45,"warp":[0.32548258,0.39561635,0.37900752],"weft":[0.50326234,0.9415695,0.14704971],"background":[0.7210766,0.7546197,0.6741857]}]],"edges":[[98,"color",150,"tip_shape"],[121,"rgb_buffer",125,"rgb_a_buffer"],[125,"color",1,"color"],[141,"warped_rgb_buffer",125,"rgb_b_buffer"],[150,"rgb_buffer",141,"source_rgb_buffer"],[160,"tangent",98,"direction"],[189,"warp",125,"mask"]],"buffers":3}]"#;
    fn port(g:&Graph,n:NodeId,id:&str,output:bool)->usize{
        let n=g.node(n).unwrap();
        (0..if output{n.output_count()}else{n.input_count()}).find(|&i|
            (if output{n.output_port(i)}else{n.input_port(i)}).is_some_and(|p|p.id==id)
        ).unwrap_or_else(||panic!("{} missing port {id}",n.module_id))
    }
    fn fixtures()->Vec<(Graph,usize)>{
        let _=crate::maker_library::initialize();
        let data:Value=serde_json::from_str(FIXTURES).unwrap();
        data.as_array().unwrap().iter().map(|fixture|{
            let mut g=Graph::blank();let mut ids=HashMap::new();
            for n in fixture["nodes"].as_array().unwrap(){
                let kind=n[1].as_str().unwrap();
                let id=if kind=="screenshaver.output.color"{g.nodes[0].id}else{g.add(kind,[0.,0.]).unwrap()};
                for(k,v)in n[2].as_object().unwrap(){
                    assert!(g.node(id).unwrap().parameters.contains_key(k),"{kind}: {k}");
                    g.node_mut(id).unwrap().parameters.insert(k.clone(),v.clone());
                }
                ids.insert(n[0].as_u64().unwrap(),id);
            }
            for e in fixture["edges"].as_array().unwrap(){
                let a=ids[&e[0].as_u64().unwrap()];let b=ids[&e[2].as_u64().unwrap()];
                g.connect(a,port(&g,a,e[1].as_str().unwrap(),true),b,port(&g,b,e[3].as_str().unwrap(),false)).unwrap();
            }
            (g,fixture["buffers"].as_u64().unwrap() as usize)
        }).collect()
    }
    fn direct(id:&str,out:usize)->(Graph,NodeId){
        let _=crate::maker_library::initialize();
        let mut g=Graph::blank();let n=g.add(id,[0.,0.]).unwrap();
        let root=g.nodes[0].id;
        if g.node(n).unwrap().output_port(out).unwrap().ty=="vec3"{g.connect(n,out,root,0).unwrap();}
        else{let p=g.add("screenshaver.color.linear_rgb_gradient",[0.,0.]).unwrap();
             g.connect(n,out,p,0).unwrap();g.connect(p,0,root,0).unwrap();}
        (g,n)
    }
    fn manifest(source:&str)->Value{
        let line=source.lines().find_map(|l|l.strip_prefix(mp::MARKER)).unwrap();
        serde_json::from_str(line).unwrap()
    }
    fn original_stage(g:&Graph,source:&str)->String{
        let mut s=source.to_owned();
        for n in &g.nodes{
            let m=n.definition();
            match m.id.as_str(){
                LATTICE=>s=s.replace(LATTICE_HELPER,&m.helpers),
                TANGENT=>{
                    s=s.replace(TANGENT_MASK_HELPER,"");
                    // All mask-only output expressions are a single call
                    // ending at the statement's semicolon.
                    s=s.lines().map(|l|{
                        if l.contains(TANGENT_MASK){
                            let l=l.replace(TANGENT_MASK,TANGENT_EVAL);
                            let pos=l.rfind(");").expect("mask expression ending");
                            format!("{}).line_mask{}",&l[..pos],&l[pos+1..])
                        }else{l.to_owned()}
                    }).collect::<Vec<_>>().join("\n")+"\n";
                },
                FIBER=>s=s.replace("if (abs(offset) > window) break;\n        if (wrap > 0.5 && offset >= ceil(count * 0.5)) continue;",
                    "if (abs(offset) > window || (wrap > 0.5 && offset >= ceil(count * 0.5))) continue;"),
                _=>{}
            }
        }
        s
    }
    fn original(g:&Graph,source:&str)->String{
        if let Some((image,raw))=source.split_once(mp::MARKER){
            let mut m:Value=serde_json::from_str(raw.trim()).unwrap();
            for b in m["buffers"].as_array_mut().unwrap(){
                b["source"]=json!(original_stage(g,b["source"].as_str().unwrap()));
            }
            format!("{}{marker}{}\n",original_stage(g,image),m,marker=mp::MARKER)
        }else{original_stage(g,source)}
    }
    #[test]
    fn three_reported_resource_graphs_keep_ports_passes_and_native_validation(){
        for (i,(g,count)) in fixtures().into_iter().enumerate(){
            let source=fragment_source(&g).unwrap();
            assert!(source.contains("maker_aol_local_sample"));
            if i==0{assert!(source.contains(TANGENT_MASK));}
            else{assert!(source.contains("if (abs(offset) > window) break;"));}
            let m=manifest(&source);assert_eq!(m["buffers"].as_array().unwrap().len(),count);
            assert!(m["spatial"].as_bool().unwrap());
            mp::validate_manifest_header(&source).unwrap();
            let (_,errors)=crate::preprocess_shader::analyze_native_shader(&source);
            assert!(errors.is_empty(),"{errors:?}");
            assert!(crate::maker_ui::adaptive_preview_work(&g).is_ok());
            assert!(fragment_source_for_export(&g,"",ExportFormat::Shadertoy).is_err());
        }
    }
    #[test]
    fn conventional_exports_keep_point_outputs_and_mask_only_projection(){
        for id in [LATTICE,TANGENT,FIBER]{
            let (g,_)=direct(id,if id==LATTICE||id==TANGENT{1}else{0});
            for format in [ExportFormat::Native,ExportFormat::Shadertoy,ExportFormat::Isf,ExportFormat::Sandbox]{
                let source=fragment_source_for_export(&g,"",format).unwrap();
                assert!(!source.contains(mp::MARKER));
                if id==TANGENT{assert!(source.lines().any(|l|l.contains("v2_p1=")&&l.contains(TANGENT_MASK)));}
                if id==LATTICE{assert!(source.contains("maker_aol_local_sample"));}
            }
        }
        let(g,_)=direct(TANGENT,0);
        let source=fragment_source_for_export(&g,"",ExportFormat::Native).unwrap();
        assert!(source.lines().any(|l|l.contains("v2_p0=")&&l.contains(TANGENT_EVAL)&&l.contains(").distance")));
        // Audited guard: changed helper bytes or a changed trust designation
        // cannot accidentally opt an external definition into specialization.
        let m=g.nodes[1].definition();let mut changed=m.clone();changed.helpers.push(' ');
        assert!(portable_helper(&changed).is_none());
        assert!(mask_expression(&changed,&format!("{TANGENT_EVAL}x).line_mask")).is_none());
    }
    #[test]
    #[ignore="requires desktop or SDL offscreen OpenGL"]
    fn actual_reported_graphs_and_parameter_ranges_render_equivalently(){
        let sdl=sdl2::init().unwrap();let video=sdl.video().unwrap();
        let attr=video.gl_attr();attr.set_context_profile(sdl2::video::GLProfile::Core);attr.set_context_version(3,3);
        let win=video.window("Maker hotspot tests",192,108).hidden().opengl().build().unwrap();
        let _ctx=win.gl_create_context().unwrap();gl::load_with(|n|video.gl_get_proc_address(n) as *const _);
        let vertex="#version 330 core\nvoid main(){const vec2 p[3]=vec2[3](vec2(-1,-1),vec2(3,-1),vec2(-1,3));gl_Position=vec4(p[gl_VertexID],0,1);}";
        let mut cases:Vec<Graph>=fixtures().into_iter().map(|(g,_)|g).collect();
        for i in 0..9{
            let (mut g,n)=direct(TANGENT,1);
            for(k,v)in [("family",(i%3) as f64),("mode",(i/3) as f64),("extent",((i+1)%3)as f64),
                ("count",if i%2==0{96.}else{2.}),("aspect",if i%2==0{0.2}else{3.}),
                ("segment_length",if i%2==0{0.5}else{4.}),("length_variation",0.95),("spin",-180.)]{
                g.node_mut(n).unwrap().parameters.insert(k.into(),json!(v));
            }
            cases.push(g);
        }
        for i in 0..3{
            let (mut g,n)=direct(LATTICE,1);
            for(k,v)in [("shape",i as f64),("axis",(2-i)as f64),("samples",if i%2==0{128.}else{16.}),
                ("rpm_x",-120.),("rpm_y",75.),("angle_z",117.),("width",0.25),("radius",if i==0{0.2}else{3.}),
                ("height",if i==1{0.2}else{4.})]{
                g.node_mut(n).unwrap().parameters.insert(k.into(),json!(v));
            }
            cases.push(g);
        }
        for count in [4.,28.,500.]{
            let(mut g,n)=direct(FIBER,0);g.node_mut(n).unwrap().parameters.insert("count".into(),json!(count));
            g.node_mut(n).unwrap().parameters.insert("splay".into(),json!(3.0));cases.push(g);
        }
        unsafe{
            let (mut vao,mut fbo,mut texture)=(0,0,0);
            gl::GenVertexArrays(1,&mut vao);gl::BindVertexArray(vao);
            gl::GenFramebuffers(1,&mut fbo);gl::GenTextures(1,&mut texture);
            gl::BindTexture(gl::TEXTURE_2D,texture);gl::TexImage2D(gl::TEXTURE_2D,0,gl::RGBA32F as i32,192,108,0,gl::RGBA,gl::FLOAT,std::ptr::null());
            gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);gl::FramebufferTexture2D(gl::FRAMEBUFFER,gl::COLOR_ATTACHMENT0,gl::TEXTURE_2D,texture,0);
            assert_eq!(gl::CheckFramebufferStatus(gl::FRAMEBUFFER),gl::FRAMEBUFFER_COMPLETE);
            gl::Disable(gl::DITHER);gl::Disable(gl::BLEND);gl::Disable(gl::SCISSOR_TEST);gl::BindTexture(gl::TEXTURE_2D,0);
            let draw=|prog:u32,rt:&mut Option<mp::Runtime>,t:f32|{
                gl::BindFramebuffer(gl::FRAMEBUFFER,fbo);gl::Viewport(0,0,192,108);
                if let Some(rt)=rt{rt.draw(prog,(192,108),t).unwrap();}
                else{gl::UseProgram(prog);gl::Uniform3f(gl::GetUniformLocation(prog,c"iResolution".as_ptr()),192.,108.,1.);
                     gl::Uniform1f(gl::GetUniformLocation(prog,c"iTime".as_ptr()),t);gl::DrawArrays(gl::TRIANGLES,0,3);}
                let mut pixels=vec![0f32;192*108*4];gl::ReadPixels(0,0,192,108,gl::RGBA,gl::FLOAT,pixels.as_mut_ptr().cast());
                assert_eq!(gl::GetError(),gl::NO_ERROR);pixels
            };
            for(i,g)in cases.iter().enumerate(){
                let source=fragment_source_for_export(g,"",ExportFormat::Native).unwrap();
                let old=original(g,&source);
                let(a,mut ra)=mp::build(vertex,&old).unwrap_or_else(|e|panic!("case {i} baseline: {e}"));
                let(b,mut rb)=mp::build(vertex,&source).unwrap_or_else(|e|panic!("case {i} optimized: {e}"));
                let mut worst=0f32;
                for t in [0.,1.5,25.0,100.]{
                    let x=draw(a,&mut ra,t);let y=draw(b,&mut rb,t);
                    for(p,q)in x.iter().zip(y){assert!(p.is_finite()&&q.is_finite());worst=worst.max((p-q).abs());}
                }
                eprintln!("hotspot case {i}: max channel delta={worst}");
                assert!(worst<=0.001,"case {i} delta={worst}");
                drop(ra);drop(rb);gl::DeleteProgram(a);gl::DeleteProgram(b);
            }
            gl::DeleteTextures(1,&texture);gl::DeleteFramebuffers(1,&fbo);gl::DeleteVertexArrays(1,&vao);
        }
    }
}
