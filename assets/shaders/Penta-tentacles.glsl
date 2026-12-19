#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Polar Coordinate Mapping 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Pursuit Polygon Color Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Parametric Ring Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Sinusoidal Wave Fold — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":38,"module_id":"screenshaver.coordinates.polar_coordinate_mapping_2d","name":"Polar Coordinate Mapping 2D"},{"id":60,"module_id":"screenshaver.geometry.pursuit_polygon_color_accumulation_2d","name":"Pursuit Polygon Color Accumulation 2D"},{"id":135,"module_id":"screenshaver.fields.parametric_ring_accumulation_2d","name":"Parametric Ring Accumulation 2D"},{"id":188,"module_id":"screenshaver.coordinates.iterative_sinusoidal_wave_fold","name":"Iterative Sinusoidal Wave Fold"}],"connections":[{"from":{"node":38,"id":"angle","name":"Angle","ty":"float"},"to":{"node":135,"id":"phase_offset","name":"Phase Offset","ty":"float"}},{"from":{"node":60,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":135,"id":"intensity","name":"Intensity","ty":"float"},"to":{"node":60,"id":"pursuit","name":"Pursuit Fraction","ty":"float"}},{"from":{"node":188,"id":"position","name":"Position","ty":"vec2"},"to":{"node":135,"id":"position","name":"Position 2D","ty":"vec2"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n38_center_x = 0e0;
const float u_n38_center_y = 0e0;
const float u_n38_radial_scale = 1e0;
const float u_n38_angular_scale = 1e0;
const float u_n38_radial_speed = 0e0;
const float u_n38_angular_speed = 0e0;
const float u_n38_angular_offset = 0e0;
const float u_n38_radial_mapping = 0e0;
const float u_n38_radius_floor = 1e-2;
const float u_n38_radial_exponent = 1e0;
const float u_n38_angular_mapping = 0e0;
const float u_n60_radius = 6.2e-1;
const float u_n60_sides = 5e0;
const float u_n60_layers = 1.2e1;
const float u_n60_width = 5e-3;
const float u_n60_softness = 3e-3;
const float u_n60_hue = 4e-2;
const float u_n60_hue_step = 1.6e-1;
const float u_n60_fade = 9.183562e-1;
const float u_n60_glow = 2.3753425e-1;
const float u_n135_ring_count = 1.6e1;
const float u_n135_distribution_radius = 4.5e-1;
const float u_n135_ring_radius = 2.5e-1;
const float u_n135_line_width = 1.5e-2;
const float u_n135_softness = 8e-3;
const float u_n135_frequency_x = 1e0;
const float u_n135_frequency_y = 1e0;
const float u_n135_frequency_radial = 2e0;
const float u_n135_modulation = 5e-1;
const float u_n135_speed = 3e-1;
const float u_n135_phase = 0e0;
const float u_n135_rotation = 0e0;
const float u_n135_mode = 0e0;
const float u_n135_period = 5e-1;
const float u_n135_gain = 1e0;
const float u_n188_iterations = 7e0;
const float u_n188_frequency = 2.5e0;
const float u_n188_amplitude = 1.2e-1;
const float u_n188_speed = 5e-1;
const float u_n188_phase_offset = 6.5e-1;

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
float maker_linear_polar_angle(vec2 v){
 if(dot(v,v)<1e-16)return 0.0;
 if(v.x==0.0)return sign(v.y)*1.5707963267948966;
 return atan(v.y,v.x);
}
vec2 maker_linear_polar_direction(vec2 v){float r=length(v);return r<1e-8?vec2(1.0,0.0):v/r;}
vec2 maker_linear_polar_map(vec2 v,float t,float rs,float ascale,float rv,float av,float offset){
 return vec2(rs*length(v)-rv*t,ascale*maker_linear_polar_angle(v)-av*t+radians(offset));
}
vec2 maker_extended_polar_map(vec2 v,float t,float rs,float ascale,float rv,float av,float offset,float rm,float eps,float exponent,float am){
 if(rm<0.5 && am<0.5)return maker_linear_polar_map(v,t,rs,ascale,rv,av,offset);
 float r=length(v), a=maker_linear_polar_angle(v);
 if(rm>=0.5 && rm<1.5)r=1.0/max(r,max(eps,0.0001));
 else if(rm>=1.5 && rm<2.5)r=log(1.0+r);
 else if(rm>=2.5)r=pow(r,max(exponent,0.1));
 if(am>=0.5)a=mod(a+1.5707963267948966,3.141592653589793)-1.5707963267948966;
 return vec2(rs*r-rv*t,ascale*a-av*t+radians(offset));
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

vec3 maker_parametric_ring_accumulation(vec2 position, vec2 center, float time, float radiusMultiplier, float phaseOffset, float count, float spread, float radius, float width, float softness, float fx, float fy, float fr, float modulation, float speed, float phase, float rotation, float mode, float period, float gain) {
    int n = int(clamp(floor(count + 0.5), 1.0, 64.0));
    float stepAngle = 6.283185307179586 / float(n);
    float animation = time * speed + radians(phase) + phaseOffset;
    float turn = radians(rotation);
    float ringRadius = max(radius * clamp(radiusMultiplier, 0.0, 16.0), 0.001);
    float halfWidth = max(width, 0.001) * 0.5;
    float edge = max(softness, 0.0001);
    float repeatDistance = max(period, 0.01);
    float sum = 0.0;
    float coverage = 0.0;
    for(int j=0;j<64;j++) {
        if(j >= n) break;
        float angle = stepAngle * float(j);
        float envelope = spread * mix(1.0, sin(fr * angle + animation), clamp(modulation, 0.0, 1.0));
        vec2 offset = envelope * vec2(cos(fx * angle + animation), sin(fy * angle + animation));
        float a = turn * float(j);
        float c = cos(a), s = sin(a);
        vec2 ringCenter = center + vec2(c * offset.x - s * offset.y, s * offset.x + c * offset.y);
        float delta = length(position - ringCenter) - ringRadius;
        float distanceToRing = abs(delta);
        if(mode >= 0.5) distanceToRing = abs(mod(delta + 0.5 * repeatDistance, repeatDistance) - 0.5 * repeatDistance);
        float mask = 1.0 - smoothstep(halfWidth, halfWidth + edge, distanceToRing);
        sum += mask;
        coverage = max(coverage, mask);
    }
    return vec3(sum * gain, sum / float(n), coverage);
}
vec2 maker_iterative_sinusoidal_wave_fold(vec2 p,float time,float iterations,float frequency,float amplitude,float speed,float phase_offset){vec2 q=p;int count=clamp(int(floor(iterations+0.5)),1,8);float t=time*speed;for(int j=0;j<8;j++){if(j>=count)break;float layer=float(j)+1.0;float fx=frequency*(1.0+0.38*layer);float fy=frequency*(1.0+0.27*layer);float wave=sin(q.x*fx+t+layer*phase_offset)*cos(q.y*fy-t*0.7+layer*0.43);q.y+=amplitude*wave/(1.0+0.24*layer);}return q;}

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
  vec2 v188_p0=maker_iterative_sinusoidal_wave_fold(maker_uv,u_time,u_n188_iterations,u_n188_frequency,u_n188_amplitude,u_n188_speed,u_n188_phase_offset);
  float v38_p2=maker_linear_polar_angle((maker_uv-vec2(u_n38_center_x,u_n38_center_y)));
  float v135_p0=maker_parametric_ring_accumulation(v188_p0,vec2(0.0),u_time,1.0,v38_p2,u_n135_ring_count,u_n135_distribution_radius,u_n135_ring_radius,u_n135_line_width,u_n135_softness,u_n135_frequency_x,u_n135_frequency_y,u_n135_frequency_radial,u_n135_modulation,u_n135_speed,u_n135_phase,u_n135_rotation,u_n135_mode,u_n135_period,u_n135_gain).x;
  vec3 v60_p0=maker_pursuit_color_accum(maker_uv,vec2(0.0),u_time * 0.18,v135_p0,u_n60_radius,u_n60_sides,u_n60_layers,u_n60_width,u_n60_softness,u_n60_hue,u_n60_hue_step,u_n60_fade,u_n60_glow).rgb;
  fragColor=vec4(clamp(v60_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
