#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cassini Oval Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Product Harmonic Coordinate Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":43,"module_id":"screenshaver.geometry.cassini_oval_accumulation_2d","name":"Cassini Oval Accumulation 2D"},{"id":206,"module_id":"screenshaver.coordinates.product_harmonic_coordinate_warp_2d","name":"Product Harmonic Coordinate Warp 2D"}],"connections":[{"from":{"node":43,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":206,"id":"warped_position","name":"Warped Position","ty":"vec2"},"to":{"node":43,"id":"position","name":"Position","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n43_focal_radius = 3.6e-1;
const float u_n43_layers = 9e0;
const float u_n43_layer_step = 6.5e-2;
const float u_n43_rotation_step = 6e-2;
const float u_n43_width = 4e-3;
const float u_n43_softness = 3e-3;
const float u_n43_hue = 5.2e-1;
const float u_n43_hue_step = 8.5e-2;
const float u_n43_fade = 9.1e-1;
const float u_n206_iterations = 7e0;
const float u_n206_strength = 1e-1;
const float u_n206_base_frequency = 1e0;
const float u_n206_frequency_exponent = 2e0;
const float u_n206_amplitude_decay_exponent = 0e0;
const float u_n206_animation_speed = 5e-1;
const float u_n206_x_phase = 0e0;
const float u_n206_y_phase = 0e0;
const float u_n206_displacement_axis = 1e0;
const float u_n206_harmonic_combination = 0e0;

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
vec4 maker_cassini_accum(vec2 position, vec2 center, float shape, float rotation,
        float focal_radius, float layers, float layer_step, float rotation_step,
        float width, float softness, float hue, float hue_step, float fade) {
    float a = max(focal_radius,0.001);
    vec2 p = (position-center)/a;
    float r2 = dot(p,p);
    float root = r2+1.0;
    vec2 q = vec2(dot(p,vec2(cos(rotation),sin(rotation))),
                  dot(p,vec2(-sin(rotation),cos(rotation))));
    vec2 turn = vec2(cos(rotation_step),sin(rotation_step));
    int n = int(clamp(round(layers),1.0,16.0));
    vec3 color = vec3(0);
    float mask = 0.0;
    float weight = 1.0;
    for (int i=0; i<n; ++i) {
        float b = clamp(shape+(float(i)-0.5*float(n-1))*layer_step,0.12,4.0);
        float b2 = b*b;
        float residual = abs(root*root-4.0*q.x*q.x-b2*b2);
        vec2 gradient = 4.0*q*vec2(r2-1.0,root);
        float slope = max(length(gradient),max(2.0*sqrt(residual),1e-5));
        float distance = a*residual/slope;
        float line = 1.0-smoothstep(width,width+max(softness,1e-5),distance);
        float h = hue+float(i)*hue_step;
        vec3 tint = clamp(abs(fract(vec3(h)+vec3(0,0.666667,0.333333))*6.0-3.0)-1.0,0.0,1.0);
        color += weight*line*tint;
        mask = max(mask,line);
        q = vec2(q.x*turn.x+q.y*turn.y,q.y*turn.x-q.x*turn.y);
        weight *= clamp(fade,0.0,1.0);
    }
    return vec4(color,mask);
}


struct MakerB330ProductHarmonicCoordinateWarp2D {vec2 warped_position;vec2 displacement;float displacement_magnitude;};
MakerB330ProductHarmonicCoordinateWarp2D maker_b330_product_harmonic_coordinate_warp_2d(vec2 position,float strength_multiplier,float time_offset,float iterations,float strength,float base_frequency,float frequency_exponent,float amplitude_decay_exponent,float animation_speed,float x_phase,float y_phase,float displacement_axis,float harmonic_combination,float tm){
vec2 q=position;float t=(tm+time_offset)*animation_speed;for(int i=0;i<16;i++){if(i>=int(round(iterations)))break;float k=float(i+1);float fr=min(base_frequency*pow(k,frequency_exponent),4096.);float a=strength*clamp(strength_multiplier,-4.,4.)/pow(k,amplitude_decay_exponent);vec2 arg=q*fr+vec2(radians(x_phase)+t,radians(y_phase)-t);float v=(harmonic_combination>1.5?cos(arg.x):sin(arg.x))*(harmonic_combination>.5?cos(arg.y):sin(arg.y));if(displacement_axis<.5||(abs(displacement_axis-2.)<.5&&i%2==0))q.x+=a*v;else if(displacement_axis>2.5)q+=vec2(a*v);else q.y+=a*v;}return MakerB330ProductHarmonicCoordinateWarp2D(q,q-position,length(q-position));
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
  vec2 v206_p0=maker_b330_product_harmonic_coordinate_warp_2d(maker_uv,1.0,0.0,u_n206_iterations,u_n206_strength,u_n206_base_frequency,u_n206_frequency_exponent,u_n206_amplitude_decay_exponent,u_n206_animation_speed,u_n206_x_phase,u_n206_y_phase,u_n206_displacement_axis,u_n206_harmonic_combination,u_time).warped_position;
  vec3 v43_p0=maker_cassini_accum(v206_p0,vec2(0.0),0.99 + 0.18*sin(u_time*0.48),u_time*0.14,u_n43_focal_radius,u_n43_layers,u_n43_layer_step,u_n43_rotation_step,u_n43_width,u_n43_softness,u_n43_hue,u_n43_hue_step,u_n43_fade).rgb;
  fragColor=vec4(clamp(v43_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
