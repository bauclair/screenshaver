#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Complex Domain Coloring — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Expanding Comoving Coordinates 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Hexagonal Grid Coordinates 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Radially Modulated Angular Warp 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spatially Modulated Cell Displacement — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Generalized Polyhedral Projection Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Ray-to-Segment Distance 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n19_hue_offset = -8.3869046e-1;
const float u_n19_saturation = 8.5e-1;
const float u_n19_brightness = 1e0;
const float u_n19_magnitude_scale = 1.855935e1;
const float u_n19_radial_frequency = 1.9523809e0;
const float u_n19_angular_frequency = 1.0476191e1;
const float u_n19_contour_strength = 5.660714e-1;
const float u_n19_contour_width = 1.5858929e-1;
const float u_n81_initial_radius = 1e-1;
const float u_n81_final_radius = 2e0;
const float u_n81_expansion_rate = 2e-1;
const float u_n81_start_delay = 0e0;
const float u_n81_cycle_duration = 2e1;
const float u_n81_power_exponent = 5e-1;
const float u_n81_radius_floor = 1e-3;
const float u_n81_expansion_profile = 0e0;
const float u_n81_direction = 0e0;
const float u_n81_playback_mode = 0e0;
const float u_n87_radius = 1.8809643e-1;
const float u_n133_amplitude = 1.3153632e2;
const float u_n133_primary_frequency = 1.8e1;
const float u_n133_secondary_frequency = 5e0;
const float u_n133_primary_speed = 5.5865645e-3;
const float u_n133_secondary_speed = -1.5530727e0;
const float u_n133_reference_radius = 4.351922e0;
const float u_n133_exponent = 2.1972067e0;
const float u_n133_phase = 1.7899442e2;
const float u_n143_cell_size = 2e0;
const float u_n143_amplitude_x = 0e0;
const float u_n143_amplitude_y = 5e-1;
const float u_n143_amplitude_z = 0e0;
const float u_n143_spatial_frequency = 7e-1;
const float u_n143_speed = 1e0;
const float u_n143_phase = 0e0;
const float u_n143_anchor_source = 0e0;
const float u_n143_radial_expansion = 0e0;
const float u_n143_expansion_mode = 0e0;
const float u_n143_displacement_combination = 0e0;
const float u_n316_size = 3.9131042e1;
const float u_n316_plane_configuration = 0e0;
const float u_n316_axial_plane_offset = 1e0;
const float u_n316_diagonal_plane_offset = 1e0;
const float u_n316_oblique_plane_offset = 1e0;
const float u_n316_oblique_plane_angle = 4.5e1;
const float u_n316_boundary_offset = 0e0;
const float u_n346_tolerance = 1e-12;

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
struct MakerDomainResult {vec3 color;float phase;float magnitude;float radial_contour;float angular_contour;float phase_valid;};
MakerDomainResult maker_complex_domain_coloring(vec2 complex_value,float hue_offset,float saturation,float brightness,float magnitude_scale,float radial_frequency,float angular_frequency,float contour_strength,float contour_width){
if(any(isnan(complex_value))||any(isinf(complex_value)))return MakerDomainResult(vec3(0.),0.,0.,0.,0.,0.);vec2 z=clamp(complex_value,vec2(-1e15),vec2(1e15));float mag=length(z),valid=step(1e-8,mag),phase=valid>.5?atan(z.y,z.x):0.;float h=fract(phase/6.28318530718+hue_offset);float r=mag*magnitude_scale;float rv=fract(log2(max(r,1e-8))*radial_frequency),av=fract(phase/6.28318530718*angular_frequency);float rc=radial_frequency>0.&&valid>.5?1.-smoothstep(0.,contour_width,min(rv,1.-rv)):0.;float ac=angular_frequency>0.&&valid>.5?1.-smoothstep(0.,contour_width,min(av,1.-av)):0.;vec3 rgb=clamp(abs(fract(h+vec3(0.,2./3.,1./3.))*6.-3.)-1.,0.,1.);float v=brightness*(r/(1.+r))*(1.-contour_strength*max(rc,ac));return MakerDomainResult(mix(vec3(1.),rgb,saturation)*v,phase,mag,rc,ac,valid);}

struct MakerB362ExpandingComovingCoordinates3D {vec3 comoving_coordinates;float expansion_radius;float expansion_velocity;float normalized_radial_distance;float elapsed_time;float expansion_progress;float active_phase_mask;};
MakerB362ExpandingComovingCoordinates3D maker_b362_expanding_comoving_coordinates_3d(vec3 position,vec3 center,float time_offset,float rate_multiplier,float initial_radius,float final_radius,float expansion_rate,float start_delay,float cycle_duration,float power_exponent,float radius_floor,float expansion_profile,float direction,float playback_mode,float tm){
float raw=tm+time_offset-start_delay,t=max(raw,0.),sg=1.;if(playback_mode<.5)t=mod(t,cycle_duration);else if(playback_mode<1.5){if(t>=cycle_duration)sg=0.;t=min(t,cycle_duration);}else{t=mod(t,2.*cycle_duration);if(t>cycle_duration){t=2.*cycle_duration-t;sg=-1.;}}float k=expansion_rate*max(rate_multiplier,0.),x=k*t,f=0.,v=0.;if(expansion_profile<.5){f=1.-exp(-x);v=k*exp(-x);}else if(expansion_profile<1.5){f=clamp(x,0.,1.);v=x<1.?k:0.;}else if(expansion_profile<2.5){f=pow(clamp(x,0.,1.),power_exponent);v=x>1e-6&&x<1.?k*power_exponent*pow(x,power_exponent-1.):0.;}else{float u=clamp(x,0.,1.);f=u*u*(3.-2.*u);v=6.*k*u*(1.-u);}float a=direction<.5?initial_radius:final_radius,b=direction<.5?final_radius:initial_radius,R=mix(a,b,f),r=max(R,radius_floor);vec3 q=(position-center)/r;return MakerB362ExpandingComovingCoordinates3D(q,R,raw>=0.?sg*(b-a)*v:0.,length(q),t,f,step(0.,raw)*(playback_mode> .5&&playback_mode<1.5?1.-step(cycle_duration,raw):1.));
}
vec2 maker_hex_axial_cell(vec2 p,float radius){
 float s=max(abs(radius),0.0001);
 vec2 a=vec2((0.5773502691896258*p.x-0.3333333333333333*p.y)/s,0.6666666666666666*p.y/s);
 vec3 c=vec3(a.x,-a.x-a.y,a.y);
 vec3 rounded=floor(c+0.5);
 vec3 err=abs(rounded-c);
 if(err.x>err.y && err.x>err.z)rounded.x=-rounded.y-rounded.z;
 else if(err.y>err.z)rounded.y=-rounded.x-rounded.z;
 else rounded.z=-rounded.x-rounded.y;
 return vec2(rounded.x,rounded.z);
}
vec2 maker_hex_center(vec2 cell,float radius){
 float s=max(abs(radius),0.0001);
 return s*vec2(1.7320508075688772*(cell.x+0.5*cell.y),1.5*cell.y);
}
vec3 maker_hex_continuous_cube(vec2 p,float radius){
 float scale=max(abs(radius),0.0001);
 float q=(p.x/sqrt(3.0)-p.y/3.0)/scale;
 float r=(2.0*p.y/3.0)/scale;
 return vec3(q,r,-q-r);
}
float maker_hex_effective_radius(float radius,float frequency){
 return max(max(abs(radius),0.0001)/max(frequency,1e-20),0.0001);
}
vec2 maker_hex_modulated_cell(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec2(0.0);
 return maker_hex_axial_cell(p,maker_hex_effective_radius(radius,frequency));
}
vec2 maker_hex_modulated_center(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec2(0.0);
 float r=maker_hex_effective_radius(radius,frequency);
 return maker_hex_center(maker_hex_axial_cell(p,r),r);
}
vec3 maker_hex_modulated_cube(vec2 p,float radius,float frequency){
 if(frequency<=0.0)return vec3(0.0);
 return maker_hex_continuous_cube(p,maker_hex_effective_radius(radius,frequency));
}
struct MakerPolarWarp {vec2 warped_position; vec2 polar_coordinates; float angular_displacement; float radius; float radial_envelope;};
MakerPolarWarp maker_polar_warp(vec2 p,vec2 c,float offset,float amp,float k,float q,float s1,float s2,float ref_r,float exponent,float phase,float tm){
 if(any(isnan(c))||any(isinf(c))) c=vec2(0.0); c=clamp(c,vec2(-1e8),vec2(1e8));
 if(any(isnan(p))||any(isinf(p))) p=c;
 vec2 v=clamp(p-c,vec2(-1e8),vec2(1e8)); float r=length(v);
 float t=tm+offset; if(isnan(t)||isinf(t)) t=0.0; t=clamp(t,-1e8,1e8);
 float env=pow(clamp(1.0-r/max(ref_r,0.001),0.0,1.0),max(exponent,0.1));
 float delta=radians(amp)*env*sin(k*r*sin(q*r+s1*t)+s2*t+radians(phase));
 float a=cos(delta),b=sin(delta); vec2 w=mat2(a,b,-b,a)*v;
 float theta=r>0.0?atan(w.y,w.x):0.0;
 return MakerPolarWarp(c+w,vec2(theta,r),delta,r,env);
}
vec3 maker_cell_displacement(vec3 p,float t,float cellSize,vec3 amplitude,float frequency,float speed,float phase,vec3 anchor,float multiplier,float source){
 vec3 cell=floor(p/max(abs(cellSize),0.0001));
 if(source>=0.5)cell=anchor;
 float theta=dot(cell,vec3(0.754877666,1.324717957,0.569840291))*frequency+t*speed+phase;
 return multiplier*amplitude*vec3(sin(theta),sin(theta+2.094395102),sin(theta+4.188790205));
}
vec3 maker_cell_displacement_extended(vec3 p,float t,float cellSize,vec3 amplitude,float frequency,float speed,float phase,vec3 anchor,float multiplier,float source,vec3 center,float expansion,float mode,float combination){
 vec3 animated=vec3(0.0);
 if(combination<0.5 || combination>=1.5) animated=maker_cell_displacement(p,t,cellSize,amplitude,frequency,speed,phase,anchor,multiplier,source);
 if(combination>=1.5 || expansion==0.0) return animated;
 float size=max(abs(cellSize),0.0001);
 vec3 cellCenter=(floor(p/size)+vec3(0.5))*size;
 if(source>=0.5) cellCenter=anchor;
 vec3 delta=cellCenter-center;
 float e=clamp(expansion,-0.9,4.0);
 vec3 radial=delta*e;
 if(mode>=0.5){
  float r=length(delta);
  radial=vec3(0.0);
  if(r>0.000001) radial=(delta/r)*max(e,-0.9*r);
 }
 return animated+radial;
}

struct MakerB330GeneralizedPolyhedralProjectionField3D {float projection_field;float interior_mask;float dominant_plane_index;vec3 dominant_plane_normal;};
MakerB330GeneralizedPolyhedralProjectionField3D maker_b330_generalized_polyhedral_projection_field_3d(vec3 position,vec3 center,float size_multiplier,float size,float plane_configuration,float axial_plane_offset,float diagonal_plane_offset,float oblique_plane_offset,float oblique_plane_angle,float boundary_offset,float tm){
vec3 q=position-center;float s=max(1e-6,size*size_multiplier);float best=-1e30;vec3 normal=vec3(1,0,0);float idx=0.;for(int i=0;i<16;i++){vec3 n;float r;bool usePlane=false;if(i<3){n=vec3(0);n[i]=1.;r=axial_plane_offset;usePlane=plane_configuration>1.5&&plane_configuration<3.5;}else if(i<9){int j=(i-3)/2;float signv=(i%2==1)?1.:-1.;n=vec3(0);n[j]=.70710678;n[(j+1)%3]=signv*.70710678;r=diagonal_plane_offset;usePlane=plane_configuration<.5||abs(plane_configuration-3.)<.5;}else if(i<13){int j=i-9;n=normalize(vec3(1.,(j%2==0)?1.:-1.,(j/2==0)?1.:-1.));r=diagonal_plane_offset;usePlane=abs(plane_configuration-1.)<.5||abs(plane_configuration-3.)<.5;}else{int j=i-13;float a=radians(oblique_plane_angle);n=vec3(0);n[j]=cos(a);n[(j+1)%3]=sin(a);r=oblique_plane_offset;usePlane=plane_configuration>3.5;}if(usePlane){float v=dot(q,n);float d=abs(v)-s*r;if(d>best){best=d;normal=v<0.?-n:n;idx=float(i);}}}best-=boundary_offset;return MakerB330GeneralizedPolyhedralProjectionField3D(best,best<=0.?1.:0.,idx,normal);
}
vec3 maker_ray_seg_position(vec3 p){
    if(any(isnan(p)) || any(isinf(p))) return vec3(0.0);
    return clamp(p,vec3(-1e12),vec3(1e12));
}
vec3 maker_ray_seg_unit(vec3 d){
    if(any(isnan(d)) || any(isinf(d))) return vec3(0.0);
    float m=max(max(abs(d.x),abs(d.y)),abs(d.z));
    if(m==0.0) return vec3(0.0);
    vec3 q=d/m;
    return q*inversesqrt(dot(q,q));
}
void maker_ray_seg_candidate(vec3 w,vec3 d,vec3 e,float t,float s,inout vec3 best){
    vec3 delta=t*d-w-s*e;
    float sq=dot(delta,delta);
    if(sq<best.z) best=vec3(t,s,sq);
}
vec3 maker_ray_seg_solve(vec3 o,vec3 d,vec3 a,vec3 b,float tolerance){
    o=maker_ray_seg_position(o); a=maker_ray_seg_position(a); b=maker_ray_seg_position(b);
    d=maker_ray_seg_unit(d);
    vec3 w=a-o, ab=b-a;
    float len=length(ab), tol=clamp(tolerance,1e-12,1e-3);
    vec3 e=len>tol?ab/len:vec3(0.0);
    if(len<=tol) len=0.0;
    float t=max(0.0,dot(w,d));
    vec3 delta=t*d-w;
    vec3 best=vec3(t,0.0,dot(delta,delta));
    maker_ray_seg_candidate(w,d,e,max(0.0,dot(w+len*e,d)),len,best);
    maker_ray_seg_candidate(w,d,e,0.0,clamp(-dot(w,e),0.0,len),best);
    vec3 n=cross(d,e);
    float det=dot(n,n);
    if(det>tol*tol){
        float ti=dot(cross(w,e),n)/det;
        float si=dot(cross(w,d),n)/det;
        if(ti>=0.0 && si>=0.0 && si<=len) maker_ray_seg_candidate(w,d,e,ti,si,best);
    }
    return vec3(best.x,len>0.0?best.y/len:0.0,sqrt(max(0.0,best.z)));
}
vec3 maker_ray_seg_ray_point(vec3 o,vec3 d,vec3 a,vec3 b,float tol){
    return maker_ray_seg_position(o)+maker_ray_seg_unit(d)*maker_ray_seg_solve(o,d,a,b,tol).x;
}
vec3 maker_ray_seg_segment_point(vec3 o,vec3 d,vec3 a,vec3 b,float tol){
    return mix(maker_ray_seg_position(a),maker_ray_seg_position(b),maker_ray_seg_solve(o,d,a,b,tol).y);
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
  vec3 v143_p0=(vec3(maker_uv,0.0)+maker_cell_displacement_extended(vec3(maker_uv,0.0),u_time,u_n143_cell_size,vec3(u_n143_amplitude_x,u_n143_amplitude_y,u_n143_amplitude_z),u_n143_spatial_frequency,u_n143_speed,u_n143_phase,vec3(0.0),1.0,u_n143_anchor_source,vec3(0.0),u_n143_radial_expansion,u_n143_expansion_mode,u_n143_displacement_combination));
  vec3 v81_p0=maker_b362_expanding_comoving_coordinates_3d(vec3(maker_uv,0.0),vec3(0.0),0.0,1.0,u_n81_initial_radius,u_n81_final_radius,u_n81_expansion_rate,u_n81_start_delay,u_n81_cycle_duration,u_n81_power_exponent,u_n81_radius_floor,u_n81_expansion_profile,u_n81_direction,u_n81_playback_mode,u_time).comoving_coordinates;
  vec3 v346_p1=maker_ray_seg_ray_point(v143_p0,v81_p0,vec3(-0.5,0.5,1.0),vec3(0.5,0.5,1.0),u_n346_tolerance);
  float v316_p1=maker_b330_generalized_polyhedral_projection_field_3d(v346_p1,vec3(0),1.0,u_n316_size,u_n316_plane_configuration,u_n316_axial_plane_offset,u_n316_diagonal_plane_offset,u_n316_oblique_plane_offset,u_n316_oblique_plane_angle,u_n316_boundary_offset,u_time).interior_mask;
  vec2 v87_p2=maker_hex_modulated_center(maker_uv,u_n87_radius,v316_p1);
  vec2 v133_p1=maker_polar_warp(maker_uv,v87_p2,0.0,u_n133_amplitude,u_n133_primary_frequency,u_n133_secondary_frequency,u_n133_primary_speed,u_n133_secondary_speed,u_n133_reference_radius,u_n133_exponent,u_n133_phase,u_time).polar_coordinates;
  vec3 v19_p0=maker_complex_domain_coloring(v133_p1,u_n19_hue_offset,u_n19_saturation,u_n19_brightness,u_n19_magnitude_scale,u_n19_radial_frequency,u_n19_angular_frequency,u_n19_contour_strength,u_n19_contour_width).color;
  fragColor=vec4(clamp(v19_p0,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
