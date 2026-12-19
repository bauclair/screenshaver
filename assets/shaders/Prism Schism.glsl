#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Crystallographic Symmetry Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cassini Oval Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":72,"module_id":"screenshaver.coordinates.crystallographic_symmetry_coordinates_2d","name":"Crystallographic Symmetry Coordinates 2D"},{"id":94,"module_id":"screenshaver.geometry.cassini_oval_accumulation_2d","name":"Cassini Oval Accumulation 2D"}],"connections":[{"from":{"node":72,"id":"uv","name":"Domain UV","ty":"vec2"},"to":{"node":94,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":94,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n72_group = 2e0;
const float u_n72_spacing = 1e0;
const float u_n72_orientation = 0e0;
const float u_n94_focal_radius = 1.0082142e0;
const float u_n94_layers = 9e0;
const float u_n94_layer_step = 6.5e-2;
const float u_n94_rotation_step = -6.2023815e-2;
const float u_n94_width = 5e-2;
const float u_n94_softness = 3e-3;
const float u_n94_hue = 8.3845234e-1;
const float u_n94_hue_step = 1.07023776e-1;
const float u_n94_fade = 1e0;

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
struct MakerCSResult { vec2 fundamental; vec2 uv; vec2 cell; float boundary; };
vec2 maker_cs_rot(vec2 p,float a){float c=cos(a),s=sin(a);return vec2(c*p.x-s*p.y,s*p.x+c*p.y);}
MakerCSResult maker_cs_eval(vec2 p,vec2 center,float scale,float am,float group,float spacing,float orientation){
 if(any(isnan(p))||any(isinf(p))||any(isnan(center))||any(isinf(center))||isnan(scale)||isinf(scale)||isnan(am)||isinf(am))return MakerCSResult(vec2(0),vec2(0),vec2(0),0.);
 vec2 q=clamp(maker_cs_rot(clamp(p,vec2(-1e6),vec2(1e6))-clamp(center,vec2(-1e6),vec2(1e6)),-radians(orientation)-mod(am,6.28318530718))/(spacing*clamp(scale,0.0001,100.)),vec2(-1e6),vec2(1e6));
 bool hex=group>=1.5;bool mirror=group<1.5?group>=0.5:group>=2.5;float h=0.866025403784;vec2 cell;vec2 v;
 if(hex){vec2 a=vec2(q.x-q.y/(2.*h),q.y/h);vec2 b=floor(a+0.5);float best=1e20;cell=b;v=vec2(0);for(int j=-1;j<=1;j++)for(int i=-1;i<=1;i++){vec2 k=b+vec2(i,j);vec2 z=q-vec2(k.x+0.5*k.y,h*k.y);float d=dot(z,z);if(d<best){best=d;cell=k;v=z;}}}else{cell=floor(q+0.5);v=q-cell;}
 float sector=hex?1.047197551197:1.570796326795;float r=length(v);float a=r>0.?mod(atan(v.y,v.x),sector):0.;if(mirror)a=min(a,sector-a);vec2 f=r*vec2(cos(a),sin(a));float end=mirror?sector*0.5:sector;
 float boundary=min(f.y,abs(sin(end)*f.x-cos(end)*f.y));boundary=min(boundary,0.5-f.x);if(!mirror)boundary=min(boundary,hex?0.5-dot(f,vec2(0.5,h)):0.5-f.y);
 vec2 uv=clamp(f/vec2(0.5,mirror?(hex?0.288675134595:0.5):(hex?0.57735026919:0.5)),0.,1.);
 return MakerCSResult(f,uv,cell,max(boundary,0.));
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
  vec2 v72_p1=maker_cs_eval(maker_uv,vec2(0.0),1.0,0.0,u_n72_group,u_n72_spacing,u_n72_orientation).uv;
  vec3 v94_p0=maker_cassini_accum(v72_p1,vec2(0.0),0.99 + 0.18*sin(u_time*0.48),u_time*0.14,u_n94_focal_radius,u_n94_layers,u_n94_layer_step,u_n94_rotation_step,u_n94_width,u_n94_softness,u_n94_hue,u_n94_hue_step,u_n94_fade).rgb;
  fragColor=vec4(clamp(v94_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
