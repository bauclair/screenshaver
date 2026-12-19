#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Supernova Remnant & Pulsar Field 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":2,"module_id":"screenshaver.volumetrics.supernova_remnant_pulsar_field_3d","name":"Supernova Remnant & Pulsar Field 3D"}],"connections":[{"from":{"node":2,"id":"color","name":"Color","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
const float u_n2_cycle = 4.501954e1;
const float u_n2_speed = 1e0;
const float u_n2_phase = 0e0;
const float u_n2_mode = 0e0;
const float u_n2_expansion = 2.5534482e0;
const float u_n2_size = 1.35e0;
const float u_n2_nebula_shape = 5e0;
const float u_n2_flash_power = 5e0;
const float u_n2_detail = 1.1376436e1;
const float u_n2_irregularity = 1e0;
const float u_n2_filament = 6e0;
const float u_n2_gas = 5.5172414e-1;
const float u_n2_dark_coverage = 9.321839e-1;
const float u_n2_dark_width = 9.943966e-2;
const float u_n2_dark_opacity = 1.0862068e1;
const float u_n2_density = 5.25862e-1;
const float u_n2_seed = 1.054e3;
const float u_n2_pulsar = 1e0;
const float u_n2_jets = 1e0;
const float u_n2_pulsar_rpm = 2.4e1;
const float u_n2_pulsar_size = 1.0413794e-1;
const float u_n2_pulsar_power = 3.0551724e0;
const float u_n2_jet_length = 1.2669541e0;
const float u_n2_jet_width = 3.9137922e-2;
const float u_n2_jet_power = 3.1298852e0;
const float u_n2_tilt_x = -1.0344815e-1;
const float u_n2_tilt_z = 3.448105e-2;
const float u_n2_wobble_degrees = 5e0;
const float u_n2_wobble_rpm = 3e1;
const float u_n2_hole_size = 5.5e-2;
const float u_n2_lens_strength = 1.0011495e0;
const float u_n2_ax = -3.4482002e-2;
const float u_n2_ay = -1.6e1;
const float u_n2_az = -3.448105e-2;
const float u_n2_rx = -6.8965524e-2;
const float u_n2_ry = -4.431038e-1;
const float u_n2_rz = 0e0;
const float u_n2_samples = 4.8e1;
const float u_n2_zoom = 1.3517241e0;
const float u_n2_exposure = 7.535632e-1;
const float u_n2_stars = 1e0;
const float u_n2_mapping = 1e0;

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
// Procedural supernova remnant and pulsar wind nebula for Screenshaver Maker.
// Evolution is analytic and time-compressed; no stellar or fluid simulation.
const float MAKER_SN_PI=3.14159265359;
// Preserve saved radius-slider values while reducing the actual shadow
// diameter to 18% of the original; disk and lens scales remain independent.
const float MAKER_SN_SHADOW_SCALE=.18;
// Fixed world-space disk geometry, independent of the expanding nebula,
// seeded randomization, shadow slider and jet/lensing scales.
const float MAKER_SN_DISK_RADIUS=.120;
const float MAKER_SN_DISK_THICKNESS=.012;
const float MAKER_SN_DISK_DENSITY=5.4;
const float MAKER_SN_LENS_SCALE=.10;
const float MAKER_SN_JET_BASE_SCALE=.10;
const float MAKER_SN_DWARF_FIELD_RADIUS=.006;
struct MakerSnConfig {
    float age, radius, flash, envelope, remnant, core, spin;
    float detail, irregularity, filament, gas, density, seed, morphology, mapping;
    float remnantType, jets, pulsarSize, pulsarPower, jetLength, jetWidth, jetPower;
    float holeSize, lensStrength;
    float darkCoverage, darkWidth, darkOpacity;
    mat3 rotation, pulsarTilt;
};
struct MakerSnSample { float density; vec3 emission; };
struct MakerSnView { vec3 color; float opacity; };
mat3 maker_sn_rx(float a){float c=cos(a),s=sin(a);return mat3(1.,0.,0.,0.,c,s,0.,-s,c);}
mat3 maker_sn_ry(float a){float c=cos(a),s=sin(a);return mat3(c,0.,-s,0.,1.,0.,s,0.,c);}
mat3 maker_sn_rz(float a){float c=cos(a),s=sin(a);return mat3(c,s,0.,-s,c,0.,0.,0.,1.);}
mat3 maker_sn_rotation(vec3 a){return maker_sn_rz(a.z)*maker_sn_ry(a.y)*maker_sn_rx(a.x);}
float maker_sn_sq(float x){return x*x;}
float maker_sn_hash(vec3 p) {
    p=fract(p*vec3(.1031,.11369,.13787));
    p+=dot(p,p.yzx+19.19);
    return fract((p.x+p.y)*p.z);
}
float maker_sn_noise(vec3 p) {
    vec3 i=floor(p),f=fract(p);
    f=f*f*(3.-2.*f);
    return mix(mix(mix(maker_sn_hash(i),maker_sn_hash(i+vec3(1,0,0)),f.x),
                   mix(maker_sn_hash(i+vec3(0,1,0)),maker_sn_hash(i+vec3(1,1,0)),f.x),f.y),
               mix(mix(maker_sn_hash(i+vec3(0,0,1)),maker_sn_hash(i+vec3(1,0,1)),f.x),
                   mix(maker_sn_hash(i+vec3(0,1,1)),maker_sn_hash(i+vec3(1,1,1)),f.x),f.y),f.z);
}
float maker_sn_clock(float time,float cycle,float speed,float phase) {
    return time*clamp(speed,-4.,4.)/max(cycle,1.)+phase;
}
float maker_sn_age(float time,float cycle,float speed,float phase,float mode,float morphology){
    float x=maker_sn_clock(time,cycle,speed,phase);
    return mode<.5 || morphology>4.5 ? fract(x):clamp(x,0.,1.);
}
// Five-mode seeded shuffle. First and last slots come from disjoint
// sets, and the remaining three are permuted. A seeded bijection of the
// five indices makes the permutation project-specific. No immediate
// repeat, even across five-cycle blocks or when time runs backwards.
float maker_sn_shape(float time,float cycle,float speed,float phase,float morphology,float seed) {
    if(morphology<4.5)return clamp(floor(morphology+.5),0.,4.);
    float index=floor(maker_sn_clock(time,cycle,speed,phase));
    float block=mod(floor(index/5.),4096.);
    float slot=mod(index,5.);
    float first=floor(maker_sn_hash(vec3(block,seed*.29,41.))*2.);
    float last=3.+floor(maker_sn_hash(vec3(block,seed*.17,97.))*2.);
    float mid=mod(floor(maker_sn_hash(vec3(block,seed*.31,113.))*3.)+
                  (slot-1.)*(maker_sn_hash(vec3(block,seed*.23,71.))<.5?-1.:1.),3.);
    float pick=slot<.5?first:slot>3.5?last:mid<.5?1.-first:mid<1.5?2.:7.-last;
    float shift=floor(maker_sn_hash(vec3(seed,37.,19.))*5.);
    float stride=1.+floor(maker_sn_hash(vec3(seed,59.,29.))*4.);
    return mod(shift+stride*pick,5.);
}
// Each aligned group of fifteen cycles covers all five shapes crossed
// with all three remnant types once, in a seeded order.
float maker_sn_remnant_type(float time,float cycle,float speed,float phase,float morphology,float seed,float selection) {
    if(morphology<4.5)return clamp(floor(selection+.5),0.,3.);
    float index=floor(maker_sn_clock(time,cycle,speed,phase));
    float group=mod(floor(index/15.),4096.);
    float block=mod(floor(index/5.),3.);
    float shape=maker_sn_shape(time,cycle,speed,phase,morphology,seed);
    float shift=floor(maker_sn_hash(vec3(group,seed*.31,137.))*3.);
    float direction=maker_sn_hash(vec3(group,seed*.23,109.))<.5?-1.:1.;
    return 1.+mod(direction*mod(shape,3.)+shift+block,3.);
}
// A per-event key, independent of the fractional age. The randomized
// geometry cannot flicker or drift to another setting within an explosion.
float maker_sn_event_key(float time,float cycle,float speed,float phase) {
    return mod(floor(maker_sn_clock(time,cycle,speed,phase)),8192.);
}
vec4 maker_sn_random_axis(float time,float cycle,float speed,float phase,float seed) {
    float k=maker_sn_event_key(time,cycle,speed,phase);
    return vec4(
        mix(.55,1.45,maker_sn_hash(vec3(k,seed*.19,151.))),
        mix(-55.,55.,maker_sn_hash(vec3(k,seed*.23,163.))),
        mix(-180.,180.,maker_sn_hash(vec3(k,seed*.29,179.))),
        mix(4.,46.,maker_sn_hash(vec3(k,seed*.31,193.))));
}
float maker_sn_random_precession(float time,float cycle,float speed,float phase,float seed) {
    float k=maker_sn_event_key(time,cycle,speed,phase);
    float spinDirection=maker_sn_hash(vec3(k,seed*.37,211.))<.5?-1.:1.;
    return spinDirection*mix(.75,8.,maker_sn_hash(vec3(k,seed*.41,227.)));
}
// Separate per-event hashes, so the existing shape/remnant and jet
// sequences are not changed. Parameters remain stable until the next cycle.
vec3 maker_sn_random_dark_gas(float time,float cycle,float speed,float phase,float seed) {
    float k=maker_sn_event_key(time,cycle,speed,phase);
    float coverage=maker_sn_hash(vec3(k,seed*.43,239.));
    return vec3(coverage<.10?0.:mix(.18,.94,coverage),
                mix(.040,.19,maker_sn_hash(vec3(k,seed*.47,251.))),
                mix(2.0,11.0,maker_sn_hash(vec3(k,seed*.53,263.))));
}
MakerSnConfig maker_sn_config(float time,float cycle,float speed,float phase,float mode,
    float expansion,float size,float morphology,float detail,float irregularity,float filament,float gas,
    float density,float multiplier,float seed,float pulsar,float jets,float pulsarRPM,
    float pulsarSize,float pulsarPower,float jetLength,float jetWidth,float jetPower,
    float tiltX,float tiltZ,float wobbleDegrees,float wobbleRPM,float mapping,
    float holeSize,float lensStrength,
    float ax,float ay,float az,float rx,float ry,float rz,
    float darkCoverage,float darkWidth,float darkOpacity) {
    MakerSnConfig c;
    c.age=maker_sn_age(time,cycle,speed,phase,mode,morphology);
    if(morphology>4.5)mode=0.;
    float stage=clamp((c.age-.035)/.89,0.,1.);
    float grow=1.-pow(max(0.,1.-stage),clamp(expansion,.4,3.6));
    c.radius=max(.035,clamp(size,.35,1.35)*mix(.055,1.,grow));
    c.envelope=mode<.5?1.-smoothstep(.90,1.,c.age):1.;
    // Slow-onset, localized flash and long, gradual cooling; no full-screen strobe.
    c.flash=smoothstep(.005,.027,c.age)*(1.-smoothstep(.035,.16,c.age))*c.envelope;
    c.remnant=smoothstep(.033,.16,c.age)*c.envelope;
    c.core=smoothstep(.066,.22,c.age)*c.envelope;
    c.spin=mod(time*speed*clamp(pulsarRPM,-180.,180.)*(2.*MAKER_SN_PI/60.),2.*MAKER_SN_PI);
    c.rotation=maker_sn_rotation((vec3(ax,ay,az)*MAKER_SN_PI/180.)
                 +mod(time*speed*vec3(rx,ry,rz)*(2.*MAKER_SN_PI/60.),2.*MAKER_SN_PI));
    // A true conical precession around the nominal tilted local Y axis.
    // Wobble affects only the pulsar wind and both antipodal jets; spin stays
    // independent. At zero amplitude the former fixed-axis orientation is exact.
    if(morphology>4.5) {
        vec4 eventAxis=maker_sn_random_axis(time,cycle,speed,phase,seed);
        jetLength=eventAxis.x;
        tiltX=eventAxis.y;
        tiltZ=eventAxis.z;
        wobbleDegrees=eventAxis.w;
        wobbleRPM=maker_sn_random_precession(time,cycle,speed,phase,seed);
        vec3 dark=maker_sn_random_dark_gas(time,cycle,speed,phase,seed);
        darkCoverage=dark.x;darkWidth=dark.y;darkOpacity=dark.z;
    }
    mat3 baseTilt=maker_sn_rz(tiltZ*MAKER_SN_PI/180.)*maker_sn_rx(tiltX*MAKER_SN_PI/180.);
    float cone=clamp(wobbleDegrees,0.,60.)*MAKER_SN_PI/180.;
    float precession=mod(time*speed*clamp(wobbleRPM,-60.,60.)*(2.*MAKER_SN_PI/60.),2.*MAKER_SN_PI);
    c.remnantType=maker_sn_remnant_type(time,cycle,speed,phase,morphology,seed,pulsar);
    c.pulsarTilt=baseTilt;
    // Only the pulsar can precess. The black-hole disk and jets use the
    // static tilted axis, independently of whole-object view rotation.
    if(c.remnantType==1. && cone>0.) {
        c.pulsarTilt=baseTilt*maker_sn_ry(precession)*maker_sn_rx(cone)*maker_sn_ry(-precession);
    }
    c.mapping=step(.5,mapping);
    c.morphology=maker_sn_shape(time,cycle,speed,phase,morphology,seed);
    c.detail=clamp(detail,3.,14.);c.irregularity=clamp(irregularity,0.,1.);
    c.filament=clamp(filament,0.,6.);c.gas=clamp(gas,0.,3.);
    c.density=clamp(density,0.,4.)*clamp(multiplier,0.,8.);
    c.seed=clamp(seed,0.,4096.);
    c.jets=(c.remnantType==1. || c.remnantType==2.)?step(.5,jets):0.;
    c.holeSize=clamp(holeSize,.055,.20);
    c.lensStrength=clamp(lensStrength,0.,2.);
    c.darkCoverage=clamp(darkCoverage,0.,1.);
    c.darkWidth=clamp(darkWidth,.025,.22);
    c.darkOpacity=clamp(darkOpacity,0.,12.);
    c.pulsarSize=clamp(pulsarSize,.04,.28);c.pulsarPower=clamp(pulsarPower,0.,4.);
    c.jetLength=clamp(jetLength,.15,1.45);c.jetWidth=clamp(jetWidth,.015,.14);c.jetPower=clamp(jetPower,0.,5.);
    return c;
}
// Synthetic narrowband signals in the order S II, H-alpha, O III. These
// are artistic emissivity proxies, not measured abundances or spectra.
// Balance the deliberately stronger H-alpha proxy before channel assignment.
vec3 maker_sn_map_bands(vec3 sho,float mapping) {
    vec3 balanced=pow(max(sho*vec3(1.42,.66,1.08),vec3(0.)),vec3(.84));
    // SHO is RGB; HOS is H-alpha red, O III green, S II blue.
    return mapping<.5?balanced:balanced.gbr;
}
// Fixed broadband-like colors for the hot compact source and starfield;
// they are not part of the narrowband gas line mapping.
const vec3 MAKER_SN_FLASH_COLOR=vec3(1.,.91,.73);
const vec3 MAKER_SN_PULSAR_COLOR=vec3(.51,.80,1.);
const vec3 MAKER_SN_JET_COLOR=vec3(.30,.58,1.);
const vec3 MAKER_SN_BACKGROUND=vec3(.002,.003,.007);
// Low-frequency rotating asymmetry: avoid the old dense sinusoidal rings.
float maker_sn_disk_texture(vec3 j,float spin) {
    return .92+.08*dot(j.xz,vec2(cos(spin),sin(spin)))/max(.045,length(j.xz));
}
vec3 maker_sn_disk_heat(float radial) {
    return mix(vec3(1.,.32,.075),vec3(1.,.86,.58),1.-smoothstep(.367*MAKER_SN_DISK_RADIUS,.810*MAKER_SN_DISK_RADIUS,radial));
}
// Keep the spatial density/emission interface for external integrators.
// The direct renderer separately composites a continuous projected disk.
MakerSnSample maker_sn_sample_impl(vec3 position,vec3 center,MakerSnConfig c,bool spatialDisk) {
    MakerSnSample s;s.density=0.;s.emission=vec3(0.);
    if(c.density<=0. || c.remnant+c.core<=0.)return s;
    vec3 p=((position-center)*c.rotation)/c.radius;
    // Elongated lumpy ejecta: all material coordinates expand together.
    vec3 q=p/vec3(.88,1.17,.81);
    float rad=length(q);
    float den=0.;vec3 light=vec3(0.);
    if(rad<1.48 && c.remnant>0.) {
        vec3 seed=vec3(c.seed*.173,c.seed*.297,c.seed*.461);
        float coarse=maker_sn_noise(q*3.1+seed);
        float disturbed=(coarse-.5)*.52*c.irregularity+
            .085*c.irregularity*sin(5.1*q.x-3.3*q.y)*cos(5.7*q.z+2.1*q.y);
        float shape=rad+disturbed;
        float outer=1.-smoothstep(.93,1.23,shape);
        float shell=exp(-maker_sn_sq((shape-.79)/(.16+.16*smoothstep(.12,.7,c.age))))*outer;
        float gasProfile=outer*(.33*shell+.67*exp(-2.9*rad*rad));
        float filamentScale=1.,gasScale=1.;
        // Preserve the diverse asymmetries in comoving material coordinates.
        // Each mode changes the actual three-dimensional density, not just color.
        if(c.morphology<.5) {
            float d=length((q-vec3(.12,-.13,.06))/vec3(1.02,.80,.87))+disturbed*1.5;
            float cavity=length((q-vec3(-.31,.21,.14))/vec3(.50,.56,.52));
            float cloud=(1.-smoothstep(.70,1.20,d))*smoothstep(.25,.72,cavity);
            float ridge=exp(-maker_sn_sq((d-.82)/.22));
            shell=cloud*(.20+.80*ridge);
            gasProfile=cloud*(.35+.65*coarse);
            filamentScale=.31;gasScale=2.1;
        } else if(c.morphology<1.5) {
            float d=length(p)+disturbed*.32;
            shell=exp(-maker_sn_sq((d-.91)/.075))+.18*exp(-maker_sn_sq((d-.64)/.055));
            gasProfile=.58*shell+.06*exp(-3.*d*d);
        } else if(c.morphology<2.5) {
            float upper=length((q-vec3(0.,.58,0.))/vec3(.53,.67,.48));
            float lower=length((q+vec3(0.,.58,0.))/vec3(.53,.67,.48));
            float d=min(upper,lower)+disturbed*.55;
            float waist=length(vec2(length(q.xz)-.31,q.y*1.4));
            shell=exp(-maker_sn_sq((d-.82)/.15))+.45*exp(-maker_sn_sq(waist/.085));
            gasProfile=(1.-smoothstep(.80,1.10,d))*(.40+.60*coarse);
        } else if(c.morphology<3.5) {
            float a=length((q-vec3(-.55,.34,.02))/vec3(.48,.51,.57));
            float b=length((q-vec3(.55,.32,-.10))/vec3(.46,.55,.52));
            float cc=length((q-vec3(.03,-.65,.13))/vec3(.48,.43,.52));
            float d=min(a,min(b,cc))+disturbed*.7;
            float lane=smoothstep(.045,.19,abs(q.x+.15*sin(q.y*4.))+.6*abs(q.y+.06));
            shell=exp(-maker_sn_sq((d-.81)/.18))*lane;
            gasProfile=(1.-smoothstep(.8,1.12,d))*(.35+.65*lane)+.20*exp(-5.*rad*rad);
        }
        // The earliest ejecta are a nearly round shock; shape emerges gradually.
        float mature=smoothstep(.09,.36,c.age);
        float shock=exp(-maker_sn_sq((length(p)-.85)/.18));
        shell=mix(shock,shell,mature);
        gasProfile=mix(.5*shock,gasProfile,mature);
        // Two intertwined families of warped level surfaces give bright narrow
        // filaments, branching knots, gaps and embedded wisps rather than points.
        vec3 warp=q*c.detail+vec3(2.4,1.7,2.1)*(coarse-.5)*c.irregularity
             +.58*c.irregularity*sin(q.zxy*6.3+vec3(1.3,2.7,.6));
        float fine=maker_sn_noise(warp+seed);
        float detail=maker_sn_noise(warp*2.17+seed.yzx+vec3(3.2,9.1,1.7));
        float ridge=1.-smoothstep(.025,.143,abs(fine-.50));
        float strands=ridge*ridge*(.30+.70*smoothstep(.22,.71,detail));
        // Different comoving fields separate the three ionization tracers.
        // Sulfur responds to narrow shocks, hydrogen follows a broader gas
        // distribution, and oxygen has a separate smooth seeded field.
        float sulfurNoise=smoothstep(.21,.76,detail);
        float hydrogenNoise=smoothstep(.18,.83,coarse);
        float oxygenNoise=maker_sn_noise(q*4.7+seed.zxy+vec3(17.2,3.6,11.8));
        float oxygenRich=smoothstep(.17,.79,oxygenNoise);
        float hotInterior=1.-smoothstep(.28,1.12,rad);
        float support=1.-smoothstep(1.32,1.48,rad);
        float fden=support*c.remnant*c.filament*mix(1.,filamentScale,mature)*shell*strands*(.35+1.35*coarse);
        float gden=support*c.remnant*c.gas*mix(1.,gasScale,mature)*gasProfile*(.21+.79*coarse)*(.40+.60*detail);
        // Independent synthetic line strengths. H-alpha is strongest before
        // balancing, S II clusters along shocks, and O III occupies hot gas.
        // Keep geometry and opacity independent of the selected mapping.
        den+=fden+gden;
        float sulphur=fden*(.38+.90*sulfurNoise)+gden*(.035+.13*sulfurNoise);
        float hydrogen=(fden*1.78+gden*1.72)*(.55+.45*hydrogenNoise);
        float oxygen=fden*(.045+.28*oxygenRich*hotInterior)
                   +gden*(.60+1.95*hotInterior)*(.26+.74*oxygenRich);
        float gasDensity=fden+gden;
        vec3 bands=vec3(sulphur,hydrogen,oxygen)/max(gasDensity,.00001);
        light+=gasDensity*maker_sn_map_bands(bands,c.mapping)*1.12;
        // Cool, nonemitting gas follows a separate warped sheet/ribbon
        // field in comoving coordinates. The absorbing material is confined
        // to the nebula's morphology, expands and rotates with it, and never
        // modifies the compact objects, disk geometry, or jet settings.
        if(c.darkCoverage>0. && c.darkOpacity>0. && (c.filament+c.gas)>0.) {
            vec3 dustQ=q*vec3(3.45,1.75,3.05)+vec3(1.65,-1.2,1.45)*(coarse-.5);
            float field=maker_sn_noise(dustQ+seed.zxy+vec3(31.7,12.4,8.6));
            float branches=maker_sn_noise(dustQ*vec3(1.43,1.18,1.30)+seed.yxz+vec3(9.3,41.2,17.8));
            float width=c.darkWidth;
            float lane=1.-smoothstep(.20*width,width,abs(field-.50));
            float fork=1.-smoothstep(.15*width,.80*width,abs(branches-.50));
            // Coverage primarily gates the number/length of connected lanes,
            // while thickness sets the local level-surface bandwidth.
            float threshold=mix(.91,.14,c.darkCoverage);
            float gate=smoothstep(threshold-.12,threshold+.12,coarse)*smoothstep(0.,.15,c.darkCoverage);
            float tendril=lane*(.34+.66*fork)*gate;
            float cloud=clamp(.95*shell+.90*gasProfile,0.,1.);
            float carrier=clamp(.40*c.filament+.80*c.gas,0.,1.);
            float dust=support*c.remnant*mature*carrier*cloud*tendril*c.darkOpacity*1.85;
            // Additional extinction plus reduced emission where dense cold
            // dust replaces hot gas. Geometry/opacity are palette-independent.
            den+=dust;
            light*=1.-.82*(1.-exp(-dust));
        }
    }
    if(c.remnantType>.5 && c.core>0.) {
        vec3 j=p*c.pulsarTilt;
        float cyl=length(j.xz),h=abs(j.y);
        float angle=atan(j.z,abs(j.x)+abs(j.z)<.00001?.00001:j.x);
        if(c.remnantType==1.) {
            // A compact, spherical neutron-star source only. Accretion
            // disks, equatorial rings and the broad wind glow are excluded.
            // Preserve the old size parameter as the compact core size.
            float coreRadius=.065*c.pulsarSize;
            float pden=c.core*c.pulsarPower*3.8*exp(-dot(p,p)/maker_sn_sq(coreRadius));
            den+=pden;light+=pden*MAKER_SN_PULSAR_COLOR*3.2;
        } else if(c.remnantType==2.) {
            if(spatialDisk) {
                // The callable field retains a warm physical volume, with
                // a wider smooth profile and no repeated radial texture.
                vec3 diskP=j*c.radius;
                float diskCyl=length(diskP.xz),diskH=abs(diskP.y);
                float inner=smoothstep(.028*MAKER_SN_DISK_RADIUS,.056*MAKER_SN_DISK_RADIUS,diskCyl);
                float outer=1.-smoothstep(.823*MAKER_SN_DISK_RADIUS,MAKER_SN_DISK_RADIUS,diskCyl);
                float thin=exp(-maker_sn_sq(diskH/MAKER_SN_DISK_THICKNESS));
                float disk=c.core*c.pulsarPower*inner*outer*thin*MAKER_SN_DISK_DENSITY*maker_sn_disk_texture(diskP/MAKER_SN_DISK_RADIUS*.395,c.spin);
                den+=disk;light+=disk*maker_sn_disk_heat(diskCyl)*3.5;
                // The callable absorber alone follows the shadow slider.
                float shadowR=c.holeSize*MAKER_SN_SHADOW_SCALE;
                float absorb=c.core*38.*(1.-smoothstep(.83*shadowR,shadowR,length(p)));
                den+=absorb;
            }
        } else {
            // White dwarf: only a small hot star, never a wind torus or jets.
            float dwarf=c.core*c.pulsarPower*4.5*exp(-dot(p,p)/(MAKER_SN_DWARF_FIELD_RADIUS*MAKER_SN_DWARF_FIELD_RADIUS));
            den+=dwarf;light+=dwarf*vec3(.88,.95,1.)*4.;
        }
        if(c.jets>.5 && h<c.jetLength) {
            float width=c.jetWidth*(.55+.65*h/c.jetLength);
            float axial=smoothstep(.025,.10,h)*(1.-smoothstep(c.jetLength*.66,c.jetLength,h));
            if(c.remnantType==2.)axial*=smoothstep(MAKER_SN_JET_BASE_SCALE,1.55*MAKER_SN_JET_BASE_SCALE,h);
            // A rotating jet texture is distinct from precession of its axis.
            float helix=.42+.58*pow(.5+.5*cos(2.*angle-c.spin+sign(j.y)*h*22.),3.);
            float spine=exp(-pow(cyl/max(.008,width*.45),2.));
            float sheath=exp(-maker_sn_sq((cyl-width*.60)/max(.008,width*.48)))*helix;
            float jden=c.core*c.jetPower*axial*(spine+.70*sheath);
            den+=jden;light+=jden*MAKER_SN_JET_COLOR*4.3;
        }
    }
    s.density=den*c.density;
    s.emission=light/max(den,.00001);
    return s;
}
MakerSnSample maker_sn_sample(vec3 position,vec3 center,MakerSnConfig c) {
    return maker_sn_sample_impl(position,center,c,true);
}
// Continuous orthographic projection of a flattened, finite-thickness
// emission layer. Closest approach in ellipsoidal coordinates avoids
// division by the disk normal (and stays smooth even exactly edge-on).
// Return premultiplied emission and alpha, plus the effective layer depth.
vec4 maker_sn_disk_projection(vec2 offset,float pixel,MakerSnConfig c,out float depth) {
    depth=0.;
    if(c.remnantType!=2. || c.core<=0. || c.density<=0. || c.pulsarPower<=0.)return vec4(0.);
    mat3 local=c.rotation*c.pulsarTilt;
    vec3 orig=vec3(offset,0.)*local;
    vec3 ray=vec3(0.,0.,1.)*local;
    // A small pixel footprint is used only at low resolutions.
    float thick=clamp(max(MAKER_SN_DISK_THICKNESS,.70*pixel),MAKER_SN_DISK_THICKNESS,MAKER_SN_DISK_RADIUS);
    vec3 metric=vec3(1.,MAKER_SN_DISK_RADIUS/thick,1.);
    vec3 q=orig*metric,v=ray*metric;
    float vv=max(dot(v,v),.000001);
    float along=-dot(q,v)/vv;
    depth=along;
    float radial=length(q+along*v);
    float aa=max(.001,.50*pixel);
    float profile=1.-smoothstep(max(0.,.823*MAKER_SN_DISK_RADIUS-aa),MAKER_SN_DISK_RADIUS+aa,radial);
    if(profile<=0.)return vec4(0.);
    vec3 j=orig+along*ray;
    float column=2.*sqrt(max(0.,MAKER_SN_DISK_RADIUS*MAKER_SN_DISK_RADIUS-radial*radial))/sqrt(vv);
    // Smooth light profile, slightly softened at the limb; no thin
    // oscillating bands. Surface projection is independent of ray steps.
    float tau=c.density*c.core*c.pulsarPower*MAKER_SN_DISK_DENSITY*maker_sn_disk_texture(j/MAKER_SN_DISK_RADIUS*.395,c.spin)*profile*(column+.018/sqrt(vv));
    float alpha=1.-exp(-max(0.,tau));
    return vec4(maker_sn_disk_heat(radial)*3.5*alpha,alpha);
}
float maker_sn_starfield(vec2 uv,float seed){
    vec2 cell=floor(uv*80.),f=fract(uv*80.)-.5;
    float h=maker_sn_hash(vec3(cell,seed+64.));
    vec2 off=vec2(maker_sn_hash(vec3(cell,seed+11.)),maker_sn_hash(vec3(cell,seed+29.)))-.5;
    vec2 delta=f-off*.78;
    return step(.972,h)*exp(-dot(delta,delta)*52.)*(.18+.82*h);
}
MakerSnView maker_sn_preview(vec2 uv,vec3 center,MakerSnConfig c,float samples,float zoom,
        float exposure,float flashPower,float stars) {
    MakerSnView result;
    vec2 xy=uv*3.45/max(.25,zoom);
    vec2 offset=xy-center.xy;
    float dist=length(offset);
    float holeActive=(c.remnantType==2. && c.density>0.)?c.core:0.;
    float lensScale=c.radius*MAKER_SN_LENS_SCALE;
    float shadowRadius=c.radius*c.holeSize*MAKER_SN_SHADOW_SCALE;
    // Screen-space pixel footprint keeps the tiny dot and pinpoint legible
    // without creating a large halo at a small preview resolution.
    float pixel=max(length(dFdx(xy)),length(dFdy(xy)));
    float shadowEdge=max(.04*shadowRadius,.42*pixel);
    // Softened point-lens mapping, applied to material behind the lens
    // and the background only. Bounded deflection avoids sampling blowups.
    float lensRadius=2.20*lensScale;
    float deflection=holeActive*c.lensStrength*lensRadius*lensRadius/
        max(dot(offset,offset)+maker_sn_sq(lensScale*.48),.000001);
    vec2 bend=offset*min(deflection,3.4);
    vec2 backgroundXY=xy-bend;
    vec3 sum=vec3(0.);
    float trans=1.;
    float diskZ;
    vec4 diskLayer=maker_sn_disk_projection(offset,pixel,c,diskZ);
    bool diskPending=diskLayer.a>0.;
    float bound=max(.11,c.radius*1.75);
    // During the earliest expansion, allow the fixed compact disk to fit
    // even when the growing remnant is still smaller than the disk.
    if(holeActive>0.)bound=max(bound,MAKER_SN_DISK_RADIUS+pixel);
    float discriminant=bound*bound-dot(offset,offset);
    if(discriminant>0. && c.density>0. && c.remnant+c.core>0.) {
        float extent=sqrt(discriminant);
        int steps=int(clamp(floor(samples+.5),20.,64.));
        float ds=2.*extent/float(steps);
        for(int i=0;i<64;++i) {
            if(i>=steps || trans<.007)break;
            float z=extent-(float(i)+.5)*ds;
            float behind=holeActive>0.?smoothstep(0.,max(.035,c.radius*.85),-z):0.;
            vec3 pos=vec3(xy-bend*behind,center.z+z);
            // No thin disk or shadow absorber in the coarse ray samples.
            // Insert the independent disk layer once at its projected depth.
            MakerSnSample s=maker_sn_sample_impl(pos,center,c,false);
            if(diskPending && z-.5*ds<=diskZ) {
                float front=clamp((z+.5*ds-diskZ)/ds,0.,1.);
                float frontT=exp(-s.density*ds*front);
                sum+=trans*(1.-frontT)*s.emission;
                trans*=frontT;
                sum+=trans*diskLayer.rgb;
                trans*=1.-diskLayer.a;
                float backT=exp(-s.density*ds*(1.-front));
                sum+=trans*(1.-backT)*s.emission;
                trans*=backT;
                diskPending=false;
            } else {
                float loss=1.-exp(-s.density*ds);
                sum+=trans*loss*s.emission;
                trans*=1.-loss;
            }
        }
    }
    // Localized analytic optical glow means a tiny newborn star and neutron
    // star remain visible even if a ray step misses their small physical core.
    float base=exp(-pow(dist/.013,2.))*.8+exp(-dist/.027)*.26;
    float flR=.035+.34*smoothstep(.015,.12,c.age);
    float flash=c.flash*clamp(flashPower,0.,5.)*
        (2.7*exp(-pow(dist/max(.007,flR*.23),2.))+
         .9*exp(-dist/max(.01,flR))+
         .48*exp(-maker_sn_sq((dist-flR*.75)/max(.009,flR*.15))));
    float pre=(1.-smoothstep(.015,.08,c.age))*c.envelope*smoothstep(0.,.007,c.age);
    float pulse=.83+.17*cos(c.spin);
    float compact=c.remnantType==1.?c.core*c.pulsarPower*pulse:0.;
    // Bright compact pulsar with a subpixel footprint, no equatorial
    // disk and no extended halo. Signed spin still modulates its light.
    float pulsarWidth=max(.10*c.pulsarSize,.54*pixel);
    float core=compact*5.0*exp(-maker_sn_sq(dist/pulsarWidth));
    // White-dwarf optical point source is independent of spin and jets.
    float dwarf=c.remnantType==3.?c.core*c.pulsarPower:0.;
    float dwarfWidth=max(.0055,.54*pixel);
    // High peak radiance, with no broad surrounding halo. A minimum
    // subpixel footprint keeps the source visible on even-sized viewports.
    float dwarfGlow=dwarf*8.5*exp(-maker_sn_sq(dist/dwarfWidth));
    if(c.density>0.) {
        sum+=(MAKER_SN_FLASH_COLOR*(flash+pre*base)+MAKER_SN_PULSAR_COLOR*core+
              vec3(.91,.97,1.)*dwarfGlow)*sqrt(max(0.,trans));
    }
    vec3 bg=MAKER_SN_BACKGROUND+vec3(.65,.78,1.)*clamp(stars,0.,1.)*maker_sn_starfield(backgroundXY,c.seed);
    vec3 radiance=max(vec3(0.),sum+trans*bg);
    // Deliberately keep the central black dot recognizable, even through
    // bright foreground filaments. Fade with the remnant at the loop seam.
    float shadow=holeActive*(1.-smoothstep(max(0.,shadowRadius-shadowEdge),shadowRadius+shadowEdge,dist));
    radiance*=1.-shadow;
    trans*=1.-shadow;
    // Bounded exposure compression, then an astronomical-style mild stretch.
    result.color=pow(clamp(1.-exp(-radiance*clamp(exposure,.2,3.)),0.,1.),vec3(.80));
    result.opacity=1.-trans;
    return result;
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
  vec3 v2_p1=maker_sn_preview(maker_uv,vec3(0.0),maker_sn_config(u_time,u_n2_cycle,u_n2_speed,u_n2_phase,u_n2_mode,u_n2_expansion,u_n2_size,u_n2_nebula_shape,u_n2_detail,u_n2_irregularity,u_n2_filament,u_n2_gas,u_n2_density,1.0,u_n2_seed,u_n2_pulsar,u_n2_jets,u_n2_pulsar_rpm,u_n2_pulsar_size,u_n2_pulsar_power,u_n2_jet_length,u_n2_jet_width,u_n2_jet_power,u_n2_tilt_x,u_n2_tilt_z,u_n2_wobble_degrees,u_n2_wobble_rpm,u_n2_mapping,u_n2_hole_size,u_n2_lens_strength,u_n2_ax,u_n2_ay,u_n2_az,u_n2_rx,u_n2_ry,u_n2_rz,u_n2_dark_coverage,u_n2_dark_width,u_n2_dark_opacity),u_n2_samples,u_n2_zoom,u_n2_exposure,u_n2_flash_power,u_n2_stars).color;
  fragColor=vec4(clamp(v2_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
