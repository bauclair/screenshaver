#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spherical Orbital Path 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multilayer Interference Material Response — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Algebraic Implicit Surface Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Multiscale Cyclic Vector Warp 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":90,"module_id":"screenshaver.geometry.spherical_orbital_path_3d","name":"Spherical Orbital Path 3D"},{"id":113,"module_id":"screenshaver.materials.multilayer_interference_material_response","name":"Multilayer Interference Material Response"},{"id":120,"module_id":"screenshaver.geometry.algebraic_implicit_surface_field_3d","name":"Algebraic Implicit Surface Field 3D"},{"id":174,"module_id":"screenshaver.coordinates.multiscale_cyclic_vector_warp_3d","name":"Multiscale Cyclic Vector Warp 3D"}],"connections":[{"from":{"node":90,"id":"lateral_direction","name":"Lateral Direction","ty":"vec3"},"to":{"node":113,"id":"view","name":"View Direction","ty":"vec3"}},{"from":{"node":113,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":120,"id":"normal","name":"Normal","ty":"vec3"},"to":{"node":113,"id":"normal","name":"Surface Normal","ty":"vec3"}},{"from":{"node":174,"id":"warped","name":"Warped Position","ty":"vec3"},"to":{"node":120,"id":"center","name":"Center","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n90_radius = 1e0;
const float u_n90_inclination = 3e1;
const float u_n90_orbital_speed = 4.5e1;
const float u_n90_precession_speed = 5e0;
const float u_n90_wobble_amplitude = 5e0;
const float u_n90_wobble_frequency = 1e0;
const float u_n90_initial_phase = 0e0;
const float u_n113_pairs = 4e0;
const float u_n113_ior_a = 1.46e0;
const float u_n113_ior_b = 2.05e0;
const float u_n113_thickness_a = 8.4e1;
const float u_n113_thickness_b = 6.4e1;
const float u_n113_substrate = 1.52e0;
const float u_n113_strength = 1e0;
const float u_n113_exposure = 1e0;
const float u_n120_surface = 0e0;
const float u_n120_scale = 2e0;
const float u_n120_level = 0e0;
const float u_n120_contour_width = 3e-2;
const float u_n174_iterations = 3e0;
const float u_n174_frequency = 3.0472918e0;
const float u_n174_frequency_multiplier = 2e0;
const float u_n174_amplitude = 5e-1;
const float u_n174_amplitude_multiplier = 5e-1;
const float u_n174_speed = 1e0;
const float u_n174_phase_x = 0e0;
const float u_n174_phase_y = 0e0;
const float u_n174_phase_z = 0e0;
const float u_n174_permutation = 0e0;
const float u_n174_waveform = 0e0;
const float u_n174_sampling_mode = 0e0;
const float u_n174_cell_size = 1.5e-1;
const float u_n174_edge_softness = 1.2e-1;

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
struct MakerOrbit {vec3 p;vec3 radial;vec3 tangent;vec3 velocity;vec3 lateral;float speed;};
vec3 maker_orbit_rx(vec3 p,float a){return vec3(p.x,cos(a)*p.y-sin(a)*p.z,sin(a)*p.y+cos(a)*p.z);}
vec3 maker_orbit_rz(vec3 p,float a){return vec3(cos(a)*p.x-sin(a)*p.y,sin(a)*p.x+cos(a)*p.y,p.z);}
MakerOrbit maker_orbit(float t,vec3 c,float r,float inc,float os,float ps,float wa,float wf,float phase){r=clamp(r,0.0,20.0);float w=radians(os),v=radians(ps),k=6.28318530718*wf,a=w*t+radians(phase),b=radians(wa)*sin(k*t),bd=radians(wa)*k*cos(k*t);vec3 u=vec3(cos(a)*cos(b),sin(a)*cos(b),sin(b));vec3 du=w*vec3(-sin(a)*cos(b),cos(a)*cos(b),0.0)+bd*vec3(-cos(a)*sin(b),-sin(a)*sin(b),cos(b));vec3 n=maker_orbit_rz(maker_orbit_rx(u,radians(inc)),v*t);vec3 vel=r*(maker_orbit_rz(maker_orbit_rx(du,radians(inc)),v*t)+v*cross(vec3(0,0,1),n));float s=length(vel);vec3 tangent=s>1e-8?vel/s:normalize(cross(abs(n.z)<0.9?vec3(0,0,1):vec3(1,0,0),n));return MakerOrbit(c+r*n,n,tangent,vel,normalize(cross(n,tangent)),s);}

struct MakerMultiFilm{vec3 color;vec3 reflectance;vec3 transmittance;float intensity;};
vec4 maker_mfilm_layer(vec4 m,float n,float thickness,float wavelength,float snell,float polarization){
 float cosine=sqrt(max(1.0-snell*snell/(n*n),1e-8));
 float y=polarization<.5?n*cosine:n/cosine;
 float phase=6.28318530718*n*thickness*cosine/wavelength,c=cos(phase),s=sin(phase);
 return vec4(m.x*c-m.y*y*s,m.x*s/y+m.y*c,m.z*c+m.w*y*s,m.w*c-m.z*s/y);
}
float maker_mfilm_reflect(float wl,float snell,float ci,float na,float nb,float ta,float tb,float substrate,int count,float pol){
 vec4 m=vec4(1,0,0,1);
 for(int i=0;i<6;++i){
  if(i>=count)break;
  m=maker_mfilm_layer(m,na,ta,wl,snell,pol);
  m=maker_mfilm_layer(m,nb,tb,wl,snell,pol);
 }
 float cs=sqrt(max(1.0-snell*snell/(substrate*substrate),1e-8));
 float y0=pol<.5?ci:1.0/ci,ys=pol<.5?substrate*cs:substrate/cs;
 vec2 a=y0*vec2(m.x,m.y*ys),b=vec2(m.w*ys,m.z);
 return clamp(dot(a-b,a-b)/max(dot(a+b,a+b),1e-12),0.0,1.0);
}
float maker_mfilm_band(float wl,float snell,float ci,float na,float nb,float ta,float tb,float sub,int count){
 return .5*(maker_mfilm_reflect(wl,snell,ci,na,nb,ta,tb,sub,count,0.0)+maker_mfilm_reflect(wl,snell,ci,na,nb,ta,tb,sub,count,1.0));
}
MakerMultiFilm maker_mfilm_eval(vec3 n,vec3 view,float mult,vec3 base,float pairs,float na,float nb,float ta,float tb,float sub,float strength,float exposure){
 float nl=length(n),vl=length(view);n=nl>1e-7?n/nl:vec3(0,0,-1);view=vl>1e-7?view/vl:n;
 float ci=clamp(abs(dot(n,view)),.0001,1.0),snell=sqrt(max(1.0-ci*ci,0.0));
 int count=int(clamp(floor(pairs+.5),1.0,6.0));
 na=max(na,1.0001);nb=max(nb,1.0001);sub=max(sub,1.0001);mult=clamp(mult,0.0,8.0);
 ta=clamp(ta,0.0,450.0)*mult;tb=clamp(tb,0.0,450.0)*mult;
 vec3 R=vec3(maker_mfilm_band(650.0,snell,ci,na,nb,ta,tb,sub,count),maker_mfilm_band(550.0,snell,ci,na,nb,ta,tb,sub,count),maker_mfilm_band(450.0,snell,ci,na,nb,ta,tb,sub,count));
 vec3 T=1.0-R;
 vec3 result=mix(max(base,vec3(0.0)),R+T*max(base,vec3(0.0)),clamp(strength,0.0,1.0));
 return MakerMultiFilm(max(exposure,0.0)*result,R,T,dot(R,vec3(.2126,.7152,.0722)));
}

struct MakerTopology_algebraic_implicit_surface_field_3d {float residual; vec3 gradient; float gradient_magnitude; vec3 normal; float linearized_residual; float negative_mask; float contour_mask;};
MakerTopology_algebraic_implicit_surface_field_3d maker_algebraic_implicit_surface_field_3d(vec3 position,vec3 center,float surface,float scale,float level,float contour_width){
vec3 v=clamp((position-center)*scale,vec3(-100.),vec3(100.));float x=v.x,y=v.y,z=v.z,X=x*x,Y=y*y,Z=z*z;float f;vec3 g;int m=int(clamp(floor(surface+.5),0.,4.));if(m==0){f=X*X+Y*Y+Z*Z-5.*(X+Y+Z)+11.8;g=4.*v*v*v-10.*v;}else if(m==1){f=X+Y+Z+2.*x*y*z-1.;g=2.*vec3(x+y*z,y+x*z,z+x*y);}else if(m==2){f=X*Y+Y*Z+Z*X-x*y*z;g=vec3(2.*x*(Y+Z)-y*z,2.*y*(X+Z)-x*z,2.*z*(X+Y)-x*y);}else if(m==3){f=X-Y*z;g=vec3(2.*x,-2.*y*z,-Y);}else{float t=2.61803398875,k=4.2360679775,A=t*X-Y,B=t*Y-Z,C=t*Z-X,S=X+Y+Z-1.;f=4.*A*B*C-k*S*S;g=vec3(8.*x*B*(t*C-A),8.*y*C*(t*A-B),8.*z*A*(t*B-C))-4.*k*S*v;}f-=level;g*=scale;float mag=length(g);vec3 n=mag>1e-8?g/mag:vec3(0.);float d=f/max(mag,1e-6);return MakerTopology_algebraic_implicit_surface_field_3d(f,g,mag,n,d,step(f,0.),1.-smoothstep(0.,contour_width,abs(d)));
}
struct MakerMCVW { vec3 warped; vec3 displacement; float magnitude; };
MakerMCVW maker_mcvw_eval(vec3 p,float t,float strength,vec3 phase,float count,float freq,float fm,float amp,float am,float speed,float px,float py,float pz,float perm,float wave,float sampling_mode,float cell_size,float edge_softness){
 if(any(isnan(p))||any(isinf(p))||any(isnan(phase))||any(isinf(phase))||isnan(t)||isinf(t)||isnan(strength)||isinf(strength))return MakerMCVW(vec3(0),vec3(0),0.0);
 p=clamp(p,vec3(-1e4),vec3(1e4)); vec3 delta=vec3(0.0);
 phase=clamp(phase,vec3(-1e5),vec3(1e5))+radians(vec3(px,py,pz))+clamp(t,-1e5,1e5)*speed;
 int n=int(clamp(floor(count+0.5),1.0,8.0));
 float a=amp*clamp(strength,-4.0,4.0);
 for(int k=0;k<8;k++){
  if(k>=n)break;
  vec3 q=p+delta;
  if(sampling_mode>=0.5){
   float cell=max(cell_size,0.005);
   vec3 grid=q/cell;
   vec3 base=floor(grid);
   float softness=clamp(edge_softness,0.0,1.0);
   vec3 blend=step(vec3(0.5),fract(grid));
   if(softness>0.0){
    float half_transition=0.5*softness;
    blend=smoothstep(vec3(0.5-half_transition),vec3(0.5+half_transition),fract(grid));
   }
   q=(base+blend)*cell;
  }
  vec3 v=perm<0.5?q.yzx:(perm<1.5?q.zxy:q);
  vec3 arg=v*freq+phase;
  delta+=a*(wave<0.5?sin(arg):cos(arg));
  freq=min(freq*fm,4096.0); a*=am;
 }
 return MakerMCVW(p+delta,delta,length(delta));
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
  vec3 v174_p0=maker_mcvw_eval(vec3(maker_uv,0.0),u_time+0.0,1.0,vec3(0.0),u_n174_iterations,u_n174_frequency,u_n174_frequency_multiplier,u_n174_amplitude,u_n174_amplitude_multiplier,u_n174_speed,u_n174_phase_x,u_n174_phase_y,u_n174_phase_z,u_n174_permutation,u_n174_waveform,u_n174_sampling_mode,u_n174_cell_size,u_n174_edge_softness).warped;
  vec3 v120_p3=maker_algebraic_implicit_surface_field_3d(vec3(maker_uv-vec2(0.5),0.0),v174_p0,u_n120_surface,u_n120_scale,u_n120_level,u_n120_contour_width).normal;
  vec3 v90_p4=maker_orbit(u_time+0.0,vec3(0.0),u_n90_radius+0.0,u_n90_inclination,u_n90_orbital_speed,u_n90_precession_speed,u_n90_wobble_amplitude,u_n90_wobble_frequency,u_n90_initial_phase).lateral;
  vec3 v113_p0=maker_mfilm_eval(v120_p3,v90_p4,1.0,vec3(.06,.04,.09),u_n113_pairs,u_n113_ior_a,u_n113_ior_b,u_n113_thickness_a,u_n113_thickness_b,u_n113_substrate,u_n113_strength,u_n113_exposure).color;
  fragColor=vec4(clamp(v113_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
