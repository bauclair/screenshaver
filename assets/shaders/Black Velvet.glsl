#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Scalar Field Compositor — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Spiral Field — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Field Traversal — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Height Field Normal 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n21_mode = 0e0;
const float u_n21_clamp_output = 0e0;
const float u_n21_boolean_threshold = 0e0;
const float u_n48_iterations = 1.2e1;
const float u_n48_rotation = 4.5e-1;
const float u_n48_radial_scale = 1.12e0;
const float u_n48_frequency = 4e0;
const float u_n48_decay = 8.5e-1;
const float u_n48_speed = 2.5e-1;
const float u_n61_depth = 2.5e0;
const float u_n61_density = 1e0;
const float u_n61_speed = 5e-1;
const float u_n61_mode = 0e0;
const float u_n71_epsilon = 5e-3;
const float u_n71_strength = 1e0;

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
float maker_comp_scalar(float a,float b,float mode,float clamp_output){
 float v=a+b;
 if(mode>=0.5&&mode<1.5)v=a*b;
 else if(mode>=1.5&&mode<2.5)v=max(a,b);
 else if(mode>=2.5&&mode<3.5)v=min(a,b);
 else if(mode>=3.5)v=a-b;
 return clamp_output>=0.5?clamp(v,0.0,1.0):v;
}
float maker_extended_comp_scalar(float a,float b,float mode,float clamp_output,float threshold){
 if(mode<4.5)return maker_comp_scalar(a,b,mode,clamp_output);
 if(mode<5.5){float v=abs(a-b);return clamp_output>=0.5?clamp(v,0.0,1.0):v;}
 bool aa=a>=threshold,bb=b>=threshold,result=false;
 if(mode<6.5)result=aa&&bb;
 else if(mode<7.5)result=aa||bb;
 else if(mode<8.5)result=aa!=bb;
 else if(mode<9.5)result=!(aa&&bb);
 else if(mode<10.5)result=!(aa||bb);
 else result=aa==bb;
 return result?1.0:0.0;
}
float maker_aurora_spiral(vec2 p,float iterations,float rotation,float radial_scale,float frequency,float decay,float speed){int count=int(clamp(floor(iterations+0.5),1.0,32.0));float radius=length(p);float angle=atan(p.y,p.x);float sum=0.0;float total=0.0;float weight=1.0;float scale=1.0;float shrink=clamp(decay,0.1,1.0);float step_scale=clamp(radial_scale,0.5,2.0);for(int i=0;i<32;i++){if(i>=count)break;float a=angle+float(i)*rotation;float r=radius*scale;float wave=0.5+0.5*cos(6.28318530718*frequency*r+2.0*sin(a*3.0+u_time*speed));sum+=weight*wave;total+=weight;weight*=shrink;scale*=step_scale;}return clamp(sum/max(total,0.00001),0.0,1.0);}
float maker_trav_density(vec3 p, float seed, float time) {
    float w1 = sin(2.3 * p.x + 0.7 * time) * cos(1.8 * p.y - time);
    float w2 = sin(1.4 * p.z - 0.3 * time + 1.2 * p.y);
    float field = 0.5 + 0.25 * w1 + 0.2 * w2 + 0.1 * (seed / sqrt(1.0 + seed * seed));
    return clamp(field, 0.0, 1.0);
}
vec3 maker_traverse(vec3 origin, float seed, float depth, float density, float speed, float mode) {
    vec3 direction = normalize(vec3(origin.xy, 1.0));
    float travel = 0.0;
    float t = u_time * speed;
    vec3 sum = vec3(0.0);
    for (int k = 0; k < 16; ++k) {
        float baseStep = depth / 16.0;
        vec3 samplePos = vec3(origin.xy, -1.0) + direction * (travel + 0.5 * baseStep);
        float field = maker_trav_density(samplePos, seed, t);
        float adaptive = mix(1.0, 0.45 + 0.8 * (1.0 - field), step(0.5, mode));
        float stride = min(baseStep * adaptive, max(depth - travel, 0.0));
        vec3 tint = 0.55 + 0.45 * cos(vec3(0.0, 2.1, 4.2) + 0.6 * t + 1.5 * travel);
        sum += tint * field * density * stride / (1.0 + 0.2 * travel * travel);
        travel += stride;
        if (travel >= depth) break;
    }
    return sum / max(depth, 0.001);
}
float maker_callable_21_0(vec3 maker_position);
float maker_callable_48_0(vec3 maker_position);
float maker_field2d_48_1(vec2 p);
float maker_callable_21_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_extended_comp_scalar(maker_uv.x,maker_uv.y,u_n21_mode,u_n21_clamp_output,u_n21_boolean_threshold);}
float maker_callable_48_0(vec3 maker_position){vec2 maker_uv=maker_position.xy;return maker_aurora_spiral((maker_position).xy,u_n48_iterations,u_n48_rotation,u_n48_radial_scale,u_n48_frequency,u_n48_decay,u_n48_speed);}
float maker_field2d_48_1(vec2 p){return maker_callable_48_0(vec3(p,0.0));}
vec3 maker_traverse_connected_61(vec3 origin,float depth,float density,float speed,float mode){
      vec3 ray=normalize(vec3(origin.xy,1.25));
      float extent=max(depth,0.001);
      float step_size=extent/16.0;
      float optical_density=max(density,0.0);
      float t=u_time*speed;
      vec3 accumulated=vec3(0.0);
      float transmittance=1.0;
      for(int k=0;k<16;k++){
       float z=(float(k)+0.5)*step_size;
       vec3 sample_position=vec3(origin.xy,-1.0)+ray*z;
       float field=(maker_callable_21_0(sample_position));
       // Mode 0 emphasizes the field's zero crossing; mode 1 gives a
       // broader response to the same connected field, without singularities.
       float narrow=exp(-min(abs(field)*4.0,80.0));
       float broad=exp(-min(abs(field)*1.5,80.0));
       float occupancy=mix(narrow,broad,step(0.5,mode));
       float attenuation=1.0/(1.0+0.25*z*z);
       float opacity=1.0-exp(-min(optical_density*occupancy*attenuation*step_size,80.0));
       vec3 phase=vec3(0.0,2.1,4.2);
       vec3 tint=0.5+0.5*cos(phase+t*0.4+z*2.0+field*0.5);
       accumulated+=transmittance*opacity*tint;
       transmittance*=1.0-opacity;
      }
      return accumulated;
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
  vec3 v71_p0=normalize(vec3(-u_n71_strength*(maker_field2d_48_1(maker_uv+vec2(u_n71_epsilon,0.0))-maker_field2d_48_1(maker_uv-vec2(u_n71_epsilon,0.0)))/(2.0*max(u_n71_epsilon,0.00001)),-u_n71_strength*(maker_field2d_48_1(maker_uv+vec2(0.0,u_n71_epsilon))-maker_field2d_48_1(maker_uv-vec2(0.0,u_n71_epsilon)))/(2.0*max(u_n71_epsilon,0.00001)),1.0));
  vec3 v61_p0=maker_traverse_connected_61(v71_p0,u_n61_depth,u_n61_density,u_n61_speed,u_n61_mode);
  fragColor=vec4(clamp(v61_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
