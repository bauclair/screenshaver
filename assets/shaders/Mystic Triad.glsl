#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Stereographic Sphere Projection — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Pursuit Polygon Color Accumulation 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Optical Lens Ghost and Anamorphic Flare 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Iterative Inversion Fold 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":115,"module_id":"screenshaver.coordinates.stereographic_sphere_projection","name":"Stereographic Sphere Projection"},{"id":173,"module_id":"screenshaver.geometry.pursuit_polygon_color_accumulation_2d","name":"Pursuit Polygon Color Accumulation 2D"},{"id":180,"module_id":"screenshaver.optics.optical_lens_ghost_anamorphic_flare_2d","name":"Optical Lens Ghost and Anamorphic Flare 2D"},{"id":201,"module_id":"screenshaver.coordinates.iterative_inversion_fold_3d","name":"Iterative Inversion Fold 3D"}],"connections":[{"from":{"node":115,"id":"plane_out","name":"Projected Plane Position","ty":"vec2"},"to":{"node":180,"id":"position","name":"Position","ty":"vec2"}},{"from":{"node":173,"id":"color","name":"Color","ty":"vec3"},"to":{"node":180,"id":"light_color","name":"Light Color","ty":"vec3"}},{"from":{"node":180,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":201,"id":"logarithmic_scale","name":"Logarithmic Scale","ty":"float"},"to":{"node":173,"id":"pursuit","name":"Pursuit Fraction","ty":"float"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n115_radius = 1e0;
const float u_n115_axis = 1e0;
const float u_n115_pole = 0e0;
const float u_n115_plane_scale = 1e0;
const float u_n115_floor = 1e-6;
const float u_n115_cap = 1e4;
const float u_n173_radius = 4.9129033e-1;
const float u_n173_sides = 3e0;
const float u_n173_layers = 6.126344e0;
const float u_n173_width = 5e-3;
const float u_n173_softness = 1e-4;
const float u_n173_hue = 7.8731185e-1;
const float u_n173_hue_step = 1.6e-1;
const float u_n173_fade = 7.4731183e-1;
const float u_n173_glow = 5e-1;
const float u_n180_count = 6.7288556e0;
const float u_n180_spread = 9.236319e-1;
const float u_n180_size = 2.8007463e-1;
const float u_n180_sides = 6e0;
const float u_n180_chromatic = 2.3e-2;
const float u_n180_ghosts = 5.2e-1;
const float u_n180_streak = 9e-1;
const float u_n180_length = 6.8e-1;
const float u_n180_width = 8e-3;
const float u_n180_angle = 0e0;
const float u_n180_halo = 2.5961194e0;
const float u_n180_exposure = 4e0;
const float u_n201_iterations = 5e0;
const float u_n201_fold_center = 3.5e-1;
const float u_n201_inversion = 9e-1;
const float u_n201_radius_floor = 1.5e-1;
const float u_n201_offset = 6.5e-1;
const float u_n201_fold_convention = 0e0;
const float u_n201_translation_profile = 0e0;
const float u_n201_initial_reflection = 0e0;
const float u_n201_transform_order = 0e0;
const float u_n201_permutation = 2e0;
const float u_n201_cell_spacing = 1e0;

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
struct MakerSSP {vec3 sphere;vec2 plane;vec3 normal;float fv;float iv;};
vec3 maker_ssp_pack(vec3 p,float axis){return axis<0.5?p.zxy:(axis<1.5?p.yzx:p);}
vec3 maker_ssp_unpack(vec3 p,float axis){return axis<0.5?p.yzx:(axis<1.5?p.zxy:p);}
MakerSSP maker_ssp(vec2 plane,vec3 sphere,vec3 center,float radius,float axis,float pole,float scale,float eps,float cap){
 MakerSSP r=MakerSSP(vec3(0.0),vec2(0.0),vec3(0.0),0.0,0.0);if(any(isnan(center))||any(isinf(center))||any(greaterThan(abs(center),vec3(1e8))))return r;
 float signp=pole<0.5?1.0:-1.0;
 if(!any(isnan(plane))&&!any(isinf(plane))&&all(lessThanEqual(abs(plane),vec2(1e8)))){vec2 q=plane/scale;float d=dot(q,q);vec3 n=vec3(2.0*q,signp*(d-1.0))/(1.0+d);r.normal=maker_ssp_pack(n,axis);r.sphere=center+radius*r.normal;r.fv=1.0;}
 if(!any(isnan(sphere))&&!any(isinf(sphere))&&all(lessThanEqual(abs(sphere),vec3(1e8)))){vec3 q=maker_ssp_unpack(sphere-center,axis);float l=length(q);if(l>1e-12){q/=l;float den=1.0-signp*q.z;if(den>=eps){vec2 v=scale*q.xy/den;if(length(v)<=cap){r.plane=v;r.iv=1.0;}}}}
 return r;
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
    for (int layer=0; layer<24; ++layer) {
        if (layer>=count) break;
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


struct MakerLensGhost{vec3 color;float intensity;float ghost;float streak;float halo;};
float maker_lghost_poly(vec2 p,float blades,float a){
 float n=clamp(floor(blades+.5),3.0,12.0),sector=6.28318530718/n;
 float angle=atan(p.y,p.x+1e-9)+a;
 return length(p)*cos(mod(angle+.5*sector,sector)-.5*sector)/cos(.5*sector);
}
float maker_lghost_shape(vec2 p,float radius,float blades,float a){
 float d=maker_lghost_poly(p,blades,a)/max(radius,.001);
 float interior=1.0-smoothstep(.10,1.0,d);
 float ring=exp(-pow((d-.90)*12.0,2.0));
 return .29*interior+.71*ring;
}
MakerLensGhost maker_lghost_eval(vec2 p,vec2 source,vec3 lightColor,float lightMul,float count,float spread,float size,float blades,float chromatic,float ghostGain,float streakGain,float streakLength,float width,float angle,float haloGain,float exposure){
 float off=1.0-smoothstep(.50,1.08,length(source)),a=radians(angle);
 vec2 axis=length(source)>1e-6?normalize(source):vec2(cos(a),sin(a));
 vec3 ghosts=vec3(0.0);int n=int(clamp(floor(count+.5),1.0,8.0));
 for(int i=0;i<8;++i){
  if(i>=n)break;
  float fi=float(i),k=(fi+.5)/float(n),factor=-spread*(.15+1.65*k)+.26;
  vec2 center=source*factor;
  float radius=size*(.36+.95*sin(1.7+fi*2.13)*sin(1.7+fi*2.13));
  vec2 delta=p-center;
  vec2 shift=axis*chromatic*(.35+.75*k);
  vec3 value=vec3(maker_lghost_shape(delta-shift,radius,blades,a),maker_lghost_shape(delta,radius,blades,a),maker_lghost_shape(delta+shift,radius,blades,a));
  vec3 tint=.65+.35*cos(vec3(0,2.094,4.188)+fi*1.83);
  ghosts+=value*tint*(1.0-.52*k);
 }
 vec2 delta=p-source,d=vec2(dot(delta,vec2(cos(a),sin(a))),dot(delta,vec2(-sin(a),cos(a))));
 float narrow=exp(-abs(d.y)/max(width,.0005)),wide=exp(-abs(d.y)/max(width*4.0,.001));
 float streak=(.83*narrow+.17*wide)*exp(-abs(d.x)/max(streakLength,.005));
 float r=length(delta),halo=.56*exp(-r*r/max(size*size*.38,1e-6))+.44*exp(-pow((r-size*1.23)/max(size*.13,.002),2.0));
 vec3 g=ghostGain*ghosts*off;
 vec3 s=streakGain*streak*vec3(.38,.68,1.0);
 vec3 h=haloGain*halo*vec3(1.0,.86,.70);
 vec3 result=max(lightColor,vec3(0.0))*max(lightMul,0.0)*max(exposure,0.0)*(g+s+h);
 return MakerLensGhost(result,dot(result,vec3(.2126,.7152,.0722)),clamp(dot(g,vec3(.333333)),0.0,1.0),clamp(streak,0.0,1.0),clamp(halo,0.0,1.0));
}

struct MakerInversionResult { vec3 position; float scale; float log_scale; };
MakerInversionResult maker_modulated_inversion(vec3 p,float count,float center,float gain,float radius_floor,float shift,float cm,float gm,float tm,float convention,float profile,float reflection,vec3 axis_gain,vec3 axis_translation,float transform_order,float permutation,float cell_spacing){
 float c=clamp(center+cm,-3.0,3.0),g=clamp(gain+gm,0.0,10.0),b=clamp(shift+tm,-10.0,10.0);
 float rf=clamp(radius_floor,0.001,2.0);
 float spacing=clamp(cell_spacing,0.05,8.0);
 bool periodic=transform_order<0.5 && convention>=1.5;
 vec3 q=reflection<0.5?p:(reflection<1.5?abs(p):-abs(p));
 vec3 translation=profile<0.5?vec3(b,b*0.73,b*1.19):vec3(b);
 float ls=0.0;
 int n=int(clamp(floor(count+0.5),1.0,32.0));
 for(int i=0;i<32;++i){
  if(i>=n)break;
  vec3 v=convention<0.5?abs(q-vec3(c)):abs(q)-vec3(c);
  if(transform_order>=0.5)v=q;
  if(periodic){
   vec3 centered=q-vec3(c);
   v=centered-spacing*floor(centered/spacing+0.5);
  }
  float factor=g/max(dot(v,v),rf*rf);
  ls+=log(max(factor,1e-35));
  vec3 delta=clamp(axis_translation,vec3(-10.0),vec3(10.0));
  vec3 next=transform_order<0.5?abs(v)*factor-translation+delta:abs(v*factor-translation+delta);
  if(periodic)next=v*factor-translation+delta;
  next*=clamp(axis_gain,vec3(-10.0),vec3(10.0));
  int perm=int(clamp(floor(permutation+0.5),0.0,5.0));
  if(perm==1)next=next.xzy;
  else if(perm==2)next=next.yxz;
  else if(perm==3)next=next.yzx;
  else if(perm==4)next=next.zxy;
  else if(perm==5)next=next.zyx;
  q=clamp(next,vec3(-10000.0),vec3(10000.0));
 }
 return MakerInversionResult(q,g<=0.0?0.0:exp(clamp(ls,-80.0,80.0)),g<=0.0?-80.0:ls);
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
  vec2 v115_p1=maker_ssp(maker_uv,vec3(0.0,-1.0,0.0),vec3(0.0),u_n115_radius,u_n115_axis,u_n115_pole,u_n115_plane_scale,u_n115_floor,u_n115_cap).plane;
  float v201_p2=maker_modulated_inversion(vec3(maker_uv,0.35),u_n201_iterations,u_n201_fold_center,u_n201_inversion,u_n201_radius_floor,u_n201_offset,0.0,0.0,0.0,u_n201_fold_convention,u_n201_translation_profile,u_n201_initial_reflection,vec3(1.0),vec3(0.0),u_n201_transform_order,u_n201_permutation,u_n201_cell_spacing).log_scale;
  vec3 v173_p0=maker_pursuit_color_accum(maker_uv,vec2(0.0),u_time * 0.18,v201_p2,u_n173_radius,u_n173_sides,u_n173_layers,u_n173_width,u_n173_softness,u_n173_hue,u_n173_hue_step,u_n173_fade,u_n173_glow).rgb;
  vec3 v180_p0=maker_lghost_eval(v115_p1,vec2(-.24,.17),v173_p0,1.0,u_n180_count,u_n180_spread,u_n180_size,u_n180_sides,u_n180_chromatic,u_n180_ghosts,u_n180_streak,u_n180_length,u_n180_width,u_n180_angle,u_n180_halo,u_n180_exposure).color;
  fragColor=vec4(clamp(v180_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
