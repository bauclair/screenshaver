#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multiscale Harmonic Recurrence Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Pursuit Polygon Color Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Rectangular Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":19,"module_id":"screenshaver.fields.multiscale_harmonic_recurrence_field_3d","name":"Multiscale Harmonic Recurrence Field 3D"},{"id":38,"module_id":"screenshaver.geometry.pursuit_polygon_color_accumulation_2d","name":"Pursuit Polygon Color Accumulation 2D"},{"id":54,"module_id":"screenshaver.coordinates.rectangular_grid_coordinates_2d","name":"Rectangular Grid Coordinates 2D"}],"connections":[{"from":{"node":19,"id":"accumulated_field","name":"Accumulated Field","ty":"float"},"to":{"node":38,"id":"pursuit","name":"Pursuit Fraction","ty":"float"}},{"from":{"node":38,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":54,"id":"local","name":"Local Position","ty":"vec2"},"to":{"node":38,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n19_harmonic_levels = 6e0;
const float u_n19_initial_frequency = 1e0;
const float u_n19_animation_speed = 5e-1;
const float u_n19_harmonic_decay = 5e-1;
const float u_n19_coupling_strength = 5e-1;
const float u_n19_response_gain = 1e0;
const float u_n19_response_profile = 0e0;
const float u_n19_accumulation_mode = 0e0;
const float u_n38_radius = 6.2e-1;
const float u_n38_sides = 5e0;
const float u_n38_layers = 1.2e1;
const float u_n38_width = 5e-3;
const float u_n38_softness = 3e-3;
const float u_n38_hue = 4e-2;
const float u_n38_hue_step = 1.6e-1;
const float u_n38_fade = 9.457534e-1;
const float u_n38_glow = 1.8e-1;
const float u_n54_cell_width = 1e-1;
const float u_n54_cell_height = 1e-1;
const float u_n54_gap_x = 1e-1;
const float u_n54_gap_y = 1e-1;
const float u_n54_softness = 1e-2;
const float u_n54_offset_x = 0e0;
const float u_n54_offset_y = 0e0;

float maker_twisted_ring(vec3 p,float radius,float w,float h,float twists,float fold){
 vec2 q=vec2(length(p.xz)-radius,p.y);float a=atan(p.x,p.z)*twists;
 mat2 r=mat2(cos(a),sin(a),-sin(a),cos(a));q=r*q;q.y=abs(q.y)-fold;
 vec2 d=abs(q)-vec2(w,h);return length(max(d,0.0))+min(max(d.x,d.y),0.0);
}
float maker_sequential_morph(float a,float b,float c,float d,float time,float hold){
 float t=mod(time,4.0);float f=clamp((fract(t)-hold)/max(1.0-hold,0.001),0.0,1.0);f=f*f*(3.0-2.0*f);
 return t<1.0?mix(a,b,f):t<2.0?mix(b,c,f):t<3.0?mix(c,d,f):mix(d,a,f);
}
vec3 maker_rotate_3d(vec3 p,float xy,float yz,float xz){
 mat2 a=mat2(cos(xy),sin(xy),-sin(xy),cos(xy));
 mat2 b=mat2(cos(yz),sin(yz),-sin(yz),cos(yz));
 mat2 c=mat2(cos(xz),sin(xz),-sin(xz),cos(xz));
 p.xy=a*p.xy;p.yz=b*p.yz;p.xz=c*p.xz;return p;
}
struct MakerB354MultiscaleHarmonicRecurrenceField3D {float accumulated_field;float normalized_field;float peak_response;vec3 final_cosine_vector;vec3 final_sine_vector;float mean_response;};
MakerB354MultiscaleHarmonicRecurrenceField3D maker_b354_multiscale_harmonic_recurrence_field_3d(vec3 position,float time_offset,float frequency_multiplier,float strength_multiplier,float harmonic_levels,float initial_frequency,float animation_speed,float harmonic_decay,float coupling_strength,float response_gain,float response_profile,float accumulation_mode,float tm){
vec3 p=position*initial_frequency*frequency_multiplier+vec3((tm+time_offset)*animation_speed),s=sin(p),c=cos(p);float w=1.,sumv=0.,weights=0.,peak=0.;int n=int(clamp(round(harmonic_levels),1.,12.));for(int j=0;j<12;j++){if(j>=n)break;float v=response_profile<.5?length(s)/sqrt(3.):(response_profile<1.5?abs(s.x*s.y*s.z):abs(dot(s,c.yzx))/3.);sumv+=w*v;weights+=w;peak=max(peak,w*v);if(j+1<n){vec3 ns=2.*s*c,nc=c*c-s*s,ph=coupling_strength*s.yzx; s=ns*cos(ph)+nc*sin(ph);c=nc*cos(ph)-ns*sin(ph);vec3 normv=inversesqrt(max(s*s+c*c,vec3(1e-8)));s*=normv;c*=normv;}w*=harmonic_decay;}float m=sumv/max(weights,1e-8),g=response_gain*strength_multiplier;return MakerB354MultiscaleHarmonicRecurrenceField3D(g*(accumulation_mode<.5?m:(accumulation_mode<1.5?sumv:peak)),m,g*peak,c,s,g*m);
}
vec4 maker_pursuit_color_accum(vec2 position, vec2 center, float rotation, float pursuit,
        float radius, float sides, float layers, float width, float softness,
        float hue, float hue_step, float fade, float glow) {
    float sector = 6.28318530718/clamp(round(sides),3.0,16.0);
    float half_sector = 0.5*sector;
    float signed_sine = (pursuit < 0.0 ? -1.0 : 1.0)*sin(sector);
    vec2 step_value = mix(vec2(1,0),vec2(cos(sector),signed_sine),clamp(abs(pursuit),0.0,1.0));
    float shrink = length(step_value);
    float step_angle = atan(step_value.y,step_value.x);
    float current_radius = max(radius,0.001);
    vec2 p = position-center;
    float r = length(p);
    float angle = r>1e-8 ? atan(p.y,p.x) : 0.0;
    float relative = angle-rotation;
    float apothem_factor = cos(half_sector);
    float edge_factor = sin(half_sector);
    int count = int(clamp(round(layers),1.0,24.0));
    vec3 rgb = vec3(0);
    float mask = 0.0;
    float weight = 1.0;
    for (int layer=0; layer<count; ++layer) {
        float local = mod(relative,sector)-half_sector;
        float normal = r*cos(local)-current_radius*apothem_factor;
        float along = max(abs(r*sin(local))-current_radius*edge_factor,0.0);
        float d = length(vec2(normal,along));
        float stroke = 1.0-smoothstep(width,width+max(softness,1e-5),d);
        float halo = clamp(glow,0.0,1.0)*exp(-d/max(width*4.0,0.001));
        float h = hue+float(layer)*hue_step;
        vec3 tint = clamp(abs(fract(vec3(h)+vec3(0,0.666667,0.333333))*6.0-3.0)-1.0,0.0,1.0);
        rgb += weight*(stroke+halo)*tint;
        mask = max(mask,stroke);
        current_radius *= shrink;
        relative -= step_angle;
        weight *= clamp(fade,0.0,1.0);
    }
    return vec4(rgb,mask);
}

vec2 maker_rect_grid_size(vec2 s){return max(abs(s),vec2(0.001));}
vec2 maker_rect_grid_index(vec2 p,vec2 s,vec2 o){return floor((p-o)/maker_rect_grid_size(s));}
vec2 maker_rect_grid_center(vec2 p,vec2 s,vec2 o){return o+maker_rect_grid_size(s)*(maker_rect_grid_index(p,s,o)+0.5);}
float maker_rect_grid_axis(float x,float gap,float soft){
 gap=clamp(gap,0.0,1.0); if(gap<=0.0)return 1.0; if(gap>=1.0)return 0.0;
 float margin=0.5*(1.0-gap)-abs(x-0.5);
 float w=min(max(soft,0.0),0.5*(1.0-gap));
 return w<=0.0?step(0.0,margin):smoothstep(0.0,w,margin);
}
float maker_rect_grid_mask(vec2 p,vec2 s,vec2 o,vec2 gap,float soft){
 vec2 q=fract((p-o)/maker_rect_grid_size(s));
 return maker_rect_grid_axis(q.x,gap.x,soft)*maker_rect_grid_axis(q.y,gap.y,soft);
}

// Screenshaver Maker export watermark
// Original SVG geometry, expressed in its 1024-unit coordinate system.
vec3 maker_wm_logo(vec2 p) {
    if (p.x<16.0 || p.y<16.0 || p.x>=1008.0 || p.y>=1008.0) return vec3(0.0);
    float s=p.x+p.y;
    float d=p.x-p.y;
    if ((s>=910.0 && s<=1122.0) || (s>=1008.0 && d>=28.0 && d<=222.0)) return vec3(0.0);
    float t=(p.y-16.0)/992.0;
    vec3 a=vec3(255.0,0.0,0.0), b=vec3(255.0,106.0,0.0), c=vec3(255.0,242.0,0.0);
    vec3 e=vec3(69.0,224.0,0.0), f=vec3(0.0,184.0,120.0), g=vec3(0.0,76.0,255.0);
    if(t<0.18) return mix(a,b,t/0.18)/255.0;
    if(t<0.42) return mix(b,c,(t-0.18)/0.24)/255.0;
    if(t<0.67) return mix(c,e,(t-0.42)/0.25)/255.0;
    if(t<0.84) return mix(e,f,(t-0.67)/0.17)/255.0;
    return mix(f,g,(t-0.84)/0.16)/255.0;
}
vec3 maker_wm_composite(vec3 base,vec2 pixel) {
    vec2 res=max(u_resolution,vec2(1.0));
    float shortSide=min(res.x,res.y);
    // Fixed pixel dimensions, reduced only to fit exceptionally tiny viewports.
    float margin=min(4.0,shortSide*0.125);
    float size=min(32.0,shortSide-2.0*margin);
    vec2 origin=vec2(res.x-margin-size,res.y-margin-size);
    vec2 local=(pixel-origin)/size;
    if(all(greaterThanEqual(local,vec2(0.0))) && all(lessThan(local,vec2(1.0)))) {
        return maker_wm_logo(vec2(local.x,1.0-local.y)*1024.0);
    }
    return base;
}
void main(){
  vec2 maker_uv=(gl_FragCoord.xy-u_viewport_origin-0.5*u_resolution)/max(u_resolution.y,1.0);
  vec2 v54_p0=(maker_uv-maker_rect_grid_center(maker_uv,vec2(u_n54_cell_width,u_n54_cell_height),vec2(u_n54_offset_x,u_n54_offset_y)));
  float v19_p0=maker_b354_multiscale_harmonic_recurrence_field_3d(vec3(maker_uv,0.0),0.0,1.0,1.0,u_n19_harmonic_levels,u_n19_initial_frequency,u_n19_animation_speed,u_n19_harmonic_decay,u_n19_coupling_strength,u_n19_response_gain,u_n19_response_profile,u_n19_accumulation_mode,u_time).accumulated_field;
  vec3 v38_p0=maker_pursuit_color_accum(v54_p0,vec2(0.0),u_time * 0.18,v19_p0,u_n38_radius,u_n38_sides,u_n38_layers,u_n38_width,u_n38_softness,u_n38_hue,u_n38_hue_step,u_n38_fade,u_n38_glow).rgb;
  fragColor=vec4(clamp(v38_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
