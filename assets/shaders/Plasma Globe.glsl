#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Plasma Globe Discharge Field 2D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":2,"module_id":"screenshaver.fields.plasma_globe_discharge_field_2d","name":"Plasma Globe Discharge Field 2D"}],"connections":[{"from":{"node":2,"id":"color","name":"Plasma Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n2_radius = 4.7642857e-1;
const float u_n2_count = 1.2223215e1;
const float u_n2_roughness = 1.2e-1;
const float u_n2_branch_reach = 1.3e-1;
const float u_n2_core_width = 9e-3;
const float u_n2_halo_width = 1.03416674e-1;
const float u_n2_speed = 1.1053572e0;
const vec3 u_n2_plasma_color = vec3(5.5e-1,2.4e-1,1e0);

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
struct MakerPlasmaGlobe { float core; float halo; vec3 color; };

float maker_plasma_band(float distance_to_center, float width) {
    float x = distance_to_center / width;
    return exp(-x * x);
}

float maker_plasma_angle_gap(float delta) {
    return abs(fract(delta / 6.2831853 + 0.5) - 0.5) * 6.2831853;
}

MakerPlasmaGlobe maker_plasma_globe(vec2 position, vec2 center, float clock, float radius,
                                   float channels, float roughness, float branch_reach,
                                   float core_width, float halo_width, float speed, vec3 tint) {
    vec2 p = (position - center) / max(radius, 0.05);
    float r = length(p);
    if (isnan(r) || isinf(r) || r >= 1.0 || isnan(clock) || isinf(clock)) {
        return MakerPlasmaGlobe(0.0, 0.0, vec3(0.0));
    }

    const float electrode = 0.153;
    const float wall = 0.972;
    float angle = atan(p.y, p.x + 1e-8);
    float time = clamp(clock, -1e6, 1e6) * speed;
    int count = int(clamp(floor(channels + 0.5), 1.0, 16.0));
    float s = clamp((r - electrode) / (wall - electrode), 0.0, 1.0);
    float body = smoothstep(electrode - 0.012, electrode + 0.014, r)
               * (1.0 - smoothstep(wall, 0.992, r));
    float aa = min(fwidth(r) * 0.55, 0.02);
    float width = max(core_width, aa);
    float arch = 4.0 * s * (1.0 - s);
    float core = 0.0;
    float gas = 0.0;
    float impact = 0.0;
    float impact_core = 0.0;

    for (int i = 0; i < count; ++i) {
        float seed = float(i) * 2.3999632;
        float terminal = seed + time * 0.23 + 0.32 * sin(time * 0.83 + 1.79 * seed);
        float twist = roughness * ((1.0 - s) * 3.1 * sin(seed * 1.4 - time * 0.37)
                    + arch * (2.15 * sin(8.8 * s + seed - time * 1.2)
                             + 0.66 * sin(19.1 * s - seed + time * 1.8)));
        float pulse = 0.72 + 0.20 * sin(14.0 * s - 2.9 * time + seed)
                           + 0.08 * sin(29.0 * s + 3.1 * time + seed);
        float strand_width = width * mix(1.25, 0.58, s) * mix(0.75, 1.2, pulse);
        float distance_to_strand = r * maker_plasma_angle_gap(angle - terminal - twist);
        core = max(core, pulse * maker_plasma_band(distance_to_strand, strand_width));
        gas += pulse * maker_plasma_band(distance_to_strand, max(strand_width * 2.1, halo_width * 0.67));

        // A thin offshoot separates from the same channel and reaches its own point on the glass.
        float branch_start = 0.47 + 0.19 * sin(seed * 2.7);
        float b = clamp((s - branch_start) / (1.0 - branch_start), 0.0, 1.0);
        float split = branch_reach * (0.62 + 0.38 * sin(seed + time * 0.6));
        split *= mod(float(i), 2.0) < 0.5 ? -1.0 : 1.0;
        float branch = smoothstep(0.0, 0.2, b) * smoothstep(0.0, 0.07, branch_reach);
        float separation = split * (b + 0.48 * sin(3.14159265 * b) * sin(8.0 * b + seed + time));
        float branch_distance = r * maker_plasma_angle_gap(angle - terminal - twist - separation);
        core = max(core, 0.62 * branch * pulse * maker_plasma_band(branch_distance, strand_width * 0.69));
        gas += 0.39 * branch * maker_plasma_band(branch_distance, max(strand_width, halo_width * 0.48));

        // Each wall contact spreads sideways into a fan of luminous gas.
        float breathing = 0.72 + 0.28 * sin(seed * 2.6 + time * 2.3);
        float gap = maker_plasma_angle_gap(angle - terminal);
        float inward = max(0.0, wall - r);
        float spread = 0.035 + 0.088 * exp(-inward * 14.0);
        float wisps = 0.70 + 0.30 * sin(63.0 * maker_plasma_angle_gap(angle - terminal) + 53.0 * inward + seed + time);
        float contact = maker_plasma_band(r - wall, 0.029) * maker_plasma_band(gap, spread);
        impact += breathing * (contact + 0.46 * exp(-inward * 16.0) * maker_plasma_band(gap, spread * 0.84) * wisps);
        impact_core = max(impact_core, breathing * maker_plasma_band(r - wall, 0.019)
                                                   * maker_plasma_band(gap, 0.014));
        float split_gap = maker_plasma_angle_gap(angle - terminal - split);
        impact += 0.48 * branch * breathing * maker_plasma_band(r - wall, 0.037)
                                            * maker_plasma_band(split_gap, spread * 0.67);
    }

    float glass_edge = 1.0 - smoothstep(0.993, 1.0, r);
    float filaments = core * body;
    gas = (1.0 - exp(-gas * 0.64)) * body;
    impact = (1.0 - exp(-impact * 1.12)) * glass_edge;
    impact_core *= glass_edge;
    float rim = maker_plasma_band(r - 0.988, 0.009) * glass_edge;
    float glass_light = 0.22 + 0.78 * pow(0.5 + 0.5 * cos(angle - 2.05), 4.0);

    vec2 ball = p / electrode;
    float face = 1.0 - smoothstep(electrode - 0.009, electrode + 0.005, r);
    float z = sqrt(max(0.0, 1.0 - dot(ball, ball)));
    float diffuse = max(0.0, dot(vec3(ball, z), vec3(-0.44, 0.59, 0.68)));
    float specular = pow(max(0.0, dot(vec3(ball, z), vec3(-0.28, 0.42, 0.86))), 20.0);
    float marbling = 0.84 + 0.16 * sin(ball.x * 11.0 + ball.y * 9.0 + sin(ball.y * 15.0));
    float collar = maker_plasma_band(r - electrode, 0.039);
    float ball_rim = maker_plasma_band(r - electrode, 0.009);

    vec3 gas_tint = tint;
    // Violet shifts toward magenta at the brighter electrode and wall contacts.
    vec3 hot_tint = clamp(tint * vec3(1.65, 0.55, 0.78) + vec3(0.14, 0.01, 0.03) * tint.b, 0.0, 1.0);
    vec3 color = gas * 0.83 * gas_tint + filaments * mix(gas_tint, vec3(1.0), 0.52);
    color += hot_tint * (impact * 1.08 + collar * 0.27)
           + mix(hot_tint, vec3(1.0), 0.38) * impact_core * 0.56;
    color += gas_tint * (0.30 * rim * glass_light + 0.04 * pow(r, 5.0))
           + hot_tint * ball_rim * 0.50;
    color += face * (hot_tint * (0.18 + 0.55 * diffuse) * marbling
                    + mix(hot_tint, vec3(1.0), 0.52) * specular * 0.54);

    float mask = max(max(filaments, 0.8 * face), impact_core);
    float halo = clamp(gas + 0.7 * impact + 0.32 * collar + 0.19 * rim * glass_light, 0.0, 1.0);
    return MakerPlasmaGlobe(mask, halo, clamp(color * glass_edge, 0.0, 1.0));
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
  vec3 v2_p2=maker_plasma_globe(maker_uv,vec2(0.0),u_time,u_n2_radius,u_n2_count,u_n2_roughness,u_n2_branch_reach,u_n2_core_width,u_n2_halo_width,u_n2_speed,u_n2_plasma_color).color;
  fragColor=vec4(clamp(v2_p2,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
