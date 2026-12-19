#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Engraved Contour Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hyperbolic Tangent RGB Response — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":79,"module_id":"screenshaver.artistic_rendition.engraved_contour_accumulation_2d","name":"Engraved Contour Accumulation 2D"},{"id":86,"module_id":"screenshaver.color.hyperbolic_tangent_rgb_response","name":"Hyperbolic Tangent RGB Response"}],"connections":[{"from":{"node":79,"id":"color","name":"Color","ty":"vec3"},"to":{"node":86,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":86,"id":"response","name":"Response Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n79_frequency = 1.1e1;
const float u_n79_phase = 0e0;
const float u_n79_index_every = 5e0;
const float u_n79_width = 4.5e-2;
const float u_n79_index_width = 1.2e-1;
const float u_n79_softness = 4.5e-2;
const vec3 u_n79_paper = vec3(8.830138e-2,8.4035105e-1,9.5983595e-1);
const vec3 u_n79_band = vec3(3.2450143e-1,1.6595675e-1,6.130274e-1);
const vec3 u_n79_ink = vec3(8.6279815e-1,9.562497e-1,5.200257e-2);
const vec3 u_n79_accent = vec3(3.8296938e-1,1.6349451e-1,2.2032799e-1);
const float u_n86_gain = 1e0;
const float u_n86_output_gain = 1e0;
const float u_n86_response_mode = 0e0;
const float u_n86_processing_mode = 0e0;
const float u_n86_blend = 1e0;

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
struct MakerEngravedContours { vec3 color; float mask; float index_mask; };

MakerEngravedContours maker_engraved_contours(float value, float frequency, float phase,
        float index_every, float width, float index_width, float softness,
        vec3 paper, vec3 band, vec3 ink, vec3 accent) {
    float level = value*max(frequency,0.001)+phase;
    float nearest = floor(level+0.5);
    float distance = abs(level-nearest);
    float major = 1.0-step(0.5,mod(nearest,max(2.0,round(index_every))));
    float half_width = mix(width,index_width,major);
    float coverage = 1.0-smoothstep(half_width,half_width+max(softness,0.001),distance);
    float wash = 0.5+0.5*sin(value*3.14159265359);
    vec3 background = mix(paper,band,wash);
    vec3 line_color = mix(ink,accent,major);
    return MakerEngravedContours(mix(background,line_color,coverage),coverage,major*coverage);
}

struct MakerHTRGB { vec3 processed; vec3 response; float luminance; };
MakerHTRGB maker_htrgb_eval(vec3 col,float gm,float gain,float og,float mode,float processing,float blend){
 if(any(isnan(col))||any(isinf(col))||isnan(gm)||isinf(gm))return MakerHTRGB(vec3(0),vec3(0),0.0);
 col=clamp(col,vec3(-1e6),vec3(1e6)); float g=gain*clamp(gm,0.0,10.0);
 vec3 weights=vec3(0.2126,0.7152,0.0722); vec3 response;
 if(processing<0.5){response=tanh(col*g);if(mode>=0.5)response*=col;}
 else {float l=dot(abs(col),weights);float r=tanh(l*g);response=col*(mode<0.5?(l>1e-8?r/l:g):r);}
 return MakerHTRGB(mix(col,response*og,blend),response,dot(response,weights));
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
  vec3 v79_p0=maker_engraved_contours(0.45*sin(maker_uv.x*8.0+0.45*u_time)+0.35*cos(maker_uv.y*9.0-0.25*u_time)+0.22*sin((maker_uv.x+maker_uv.y)*7.0),u_n79_frequency,u_n79_phase,u_n79_index_every,u_n79_width,u_n79_index_width,u_n79_softness,u_n79_paper,u_n79_band,u_n79_ink,u_n79_accent).color;
  vec3 v86_p1=maker_htrgb_eval(v79_p0,1.0,u_n86_gain,u_n86_output_gain,u_n86_response_mode,u_n86_processing_mode,u_n86_blend).response;
  fragColor=vec4(clamp(v86_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
