#version 330 core
/*
 * Created using Screenshaver Maker
 * Download Screenshaver at https://github.com/bauclair/screenshaver
 * GLSL_format: Native
 * Curated by: Screenshaver
 * Maker modules used to create this shader:
 * Output Color — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Generalized Ruled Surface Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Spectral Thin-Film Interference Response — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Indexed Mesh Rasterizer 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 * Cyclic Spline Path 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me
 */
// Screenshaver-Maker-Graph-v1: {"nodes":[{"id":1,"module_id":"screenshaver.output.color","name":"Output Color"},{"id":157,"module_id":"screenshaver.fields.generalized_ruled_surface_mapping_3d","name":"Generalized Ruled Surface Mapping 3D"},{"id":260,"module_id":"screenshaver.optics.spectral_thin_film_interference_response","name":"Spectral Thin-Film Interference Response"},{"id":396,"module_id":"screenshaver.geometry.indexed_mesh_rasterizer_3d","name":"Indexed Mesh Rasterizer 3D"},{"id":521,"module_id":"screenshaver.geometry.cyclic_spline_path_3d","name":"Cyclic Spline Path 3D"}],"connections":[{"from":{"node":157,"id":"indexed_mesh3d","name":"Mesh 3D","ty":"mesh3d"},"to":{"node":396,"id":"indexed_mesh3d","name":"Mesh 3D","ty":"mesh3d"}},{"from":{"node":260,"id":"reflection","name":"RGB Reflectance","ty":"vec3"},"to":{"node":1,"id":"color","name":"Color","ty":"vec3"}},{"from":{"node":396,"id":"normal","name":"Surface Normal","ty":"vec3"},"to":{"node":260,"id":"normal","name":"Surface Normal","ty":"vec3"}},{"from":{"node":521,"id":"tangent","name":"Tangent Direction","ty":"vec3"},"to":{"node":260,"id":"view","name":"View Direction","ty":"vec3"}}]}
out vec4 fragColor;
uniform vec3 iResolution;
uniform float iTime;
#define u_resolution (iResolution.xy)
#define u_time (iTime)
const vec2 u_viewport_origin=vec2(0.0);
uniform sampler2D iChannel0;

struct MakerMeshHit {vec3 color;float mask;vec3 normal;float surface_z;};
vec4 maker_mesh_record(sampler2D atlas,int i){return texelFetch(atlas,ivec2(i,0),0);}
float maker_mesh_cross(vec2 a,vec2 b){return a.x*b.y-a.y*b.x;}
float maker_mesh_segment(vec2 p,vec2 a,vec2 b){vec2 v=b-a;return length(p-a-v*clamp(dot(p-a,v)/max(dot(v,v),1e-12),0.0,1.0));}
MakerMeshHit maker_mesh_draw(sampler2D atlas,vec2 p,float span,vec3 surface,vec3 wire,vec3 background,float lineWidth,float wireMix,float ambient,float flatMix,float shininess){
 vec2 q=p*max(span,0.01);float best=-1e20;vec3 normal=vec3(0,0,1);float edge=1e20;bool hit=false;
 for(int group=0;group<16;group++){
  vec4 bound=maker_mesh_record(atlas,626+group);
  if(any(lessThan(q,bound.xy))||any(greaterThan(q,bound.zw)))continue;
  for(int k=0;k<18;k++){
   vec4 indices=maker_mesh_record(atlas,338+group*18+k);if(indices.w<0.5)continue;
   ivec3 ix=ivec3(indices.xyz+0.5);if(any(lessThan(ix,ivec3(0)))||any(greaterThan(ix,ivec3(168))))continue;
   vec4 a=maker_mesh_record(atlas,ix.x),b=maker_mesh_record(atlas,ix.y),c=maker_mesh_record(atlas,ix.z);
   if(min(min(a.w,b.w),c.w)<0.5)continue;
   vec2 ab=b.xy-a.xy,ac=c.xy-a.xy,ap=q-a.xy;
   float det=maker_mesh_cross(ab,ac);if(abs(det)<1e-10)continue;
   float v=maker_mesh_cross(ap,ac)/det,w=maker_mesh_cross(ab,ap)/det,u=1.0-v-w;
   if(min(min(u,v),w)<-0.000001)continue;
   float z=dot(vec3(u,v,w),vec3(a.z,b.z,c.z));if(z<=best)continue;
   vec3 face=normalize(cross(b.xyz-a.xyz,c.xyz-a.xyz));if(face.z<0.0)face=-face;
   vec3 n=u*maker_mesh_record(atlas,169+ix.x).xyz+v*maker_mesh_record(atlas,169+ix.y).xyz+w*maker_mesh_record(atlas,169+ix.z).xyz;
   n=dot(n,n)>1e-12?normalize(n):face;if(dot(n,face)<0.0)n=-n;
   normal=normalize(mix(n,face,clamp(flatMix,0.0,1.0)));if(normal.z<0.0)normal=-normal;
   best=z;hit=true;
   edge=min(maker_mesh_segment(q,a.xy,b.xy),min(maker_mesh_segment(q,b.xy,c.xy),maker_mesh_segment(q,c.xy,a.xy)));
  }
 }
 if(!hit)return MakerMeshHit(background,0.0,vec3(0),0.0);
 vec3 light=normalize(vec3(-0.45,0.75,1.0));float diff=max(dot(normal,light),0.0);
 float spec=pow(max(dot(normal,normalize(light+vec3(0,0,1))),0.0),max(shininess,1.0));
 vec3 col=surface*(clamp(ambient,0.0,1.0)+(1.0-clamp(ambient,0.0,1.0))*diff)+vec3(0.36*spec);
 float aa=max(span/max(u_resolution.y,1.0),1e-5);
 float line=(1.0-smoothstep(max(0.0,lineWidth-aa),lineWidth+aa,edge))*clamp(wireMix,0.0,1.0);
 return MakerMeshHit(mix(col,wire,line),1.0,normal,best);
}
#define maker_mesh_sampler_396 iChannel0
const float u_n260_thickness = 6.4e2;
const float u_n260_film_ior = 1.36e0;
const float u_n260_substrate_ior = 1e0;
const float u_n260_illuminant = 0e0;
const float u_n260_quality = 2e0;
const float u_n260_strength = 1e0;
const float u_n260_exposure = 5e0;
const float u_n260_saturation = 1.15e0;
const float u_n396_span = 2.1416667e0;
const float u_n396_line_width = 5e-3;
const float u_n396_wire_mix = 5e-1;
const float u_n396_ambient = 2.5e-1;
const float u_n396_flat_mix = 5.238095e-1;
const float u_n396_shininess = 4.8e1;
const vec3 u_n396_surface = vec3(6.065751e-1,6.379028e-1,4.379734e-1);
const vec3 u_n396_wire = vec3(2.5767967e-1,1.904905e-1,3.731125e-1);
const vec3 u_n396_background = vec3(2.6934302e-1,7.4732e-1,3.85437e-1);
const float u_n521_duration = 1.0006666e1;
const float u_n521_offset = 0e0;
const float u_n521_count = 6e0;
const float u_n521_tension = 0e0;
const float u_n521_look_ahead = 5e-1;
const float u_n521_interpolation = 1e0;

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
// Lossless three-medium film. Numerical quadrature of published observer data.
// The color-matching table is sampled independently of the film model.
// CIE 2019, Colour-matching functions of CIE 1931 standard colorimetric observer.
// International Commission on Illumination (CIE), Vienna. DOI: 10.25039/CIE.DS.xvudnb9b.
// Source: https://cie.co.at/datatable/cie-1931-colour-matching-functions-2-degree-observer
// Data licensed CC BY-SA 4.0 (https://creativecommons.org/licenses/by-sa/4.0/).
// Adaptation: selected 380–780 nm at 5 nm intervals; encoded as a GLSL decision tree.
// Adapted for Screenshaver under GNU GPLv3 (CC BY-SA 4.0 one-way compatibility).
vec3 maker_stfi_observer(int i){
    if(i<=40){
        if(i<=20){
            if(i<=10){
                if(i<=5){
                    if(i<=2){
                        if(i<=1){
                            if(i<=0){
                                return vec3(0.0013680000,0.0000390000,0.0064500010);
                            }else{
                                return vec3(0.0022360000,0.0000640000,0.0105499900);
                            }
                        }else{
                            return vec3(0.0042430000,0.0001200000,0.0200500100);
                        }
                    }else{
                        if(i<=4){
                            if(i<=3){
                                return vec3(0.0076500000,0.0002170000,0.0362100000);
                            }else{
                                return vec3(0.0143100000,0.0003960000,0.0678500100);
                            }
                        }else{
                            return vec3(0.0231900000,0.0006400000,0.1102000000);
                        }
                    }
                }else{
                    if(i<=8){
                        if(i<=7){
                            if(i<=6){
                                return vec3(0.0435100000,0.0012100000,0.2074000000);
                            }else{
                                return vec3(0.0776300000,0.0021800000,0.3713000000);
                            }
                        }else{
                            return vec3(0.1343800000,0.0040000000,0.6456000000);
                        }
                    }else{
                        if(i<=9){
                            return vec3(0.2147700000,0.0073000000,1.0390501000);
                        }else{
                            return vec3(0.2839000000,0.0116000000,1.3856000000);
                        }
                    }
                }
            }else{
                if(i<=15){
                    if(i<=13){
                        if(i<=12){
                            if(i<=11){
                                return vec3(0.3285000000,0.0168400000,1.6229600000);
                            }else{
                                return vec3(0.3482800000,0.0230000000,1.7470600000);
                            }
                        }else{
                            return vec3(0.3480600000,0.0298000000,1.7826000000);
                        }
                    }else{
                        if(i<=14){
                            return vec3(0.3362000000,0.0380000000,1.7721100000);
                        }else{
                            return vec3(0.3187000000,0.0480000000,1.7441000000);
                        }
                    }
                }else{
                    if(i<=18){
                        if(i<=17){
                            if(i<=16){
                                return vec3(0.2908000000,0.0600000000,1.6692000000);
                            }else{
                                return vec3(0.2511000000,0.0739000000,1.5281000000);
                            }
                        }else{
                            return vec3(0.1953600000,0.0909800000,1.2876400000);
                        }
                    }else{
                        if(i<=19){
                            return vec3(0.1421000000,0.1126000000,1.0419000000);
                        }else{
                            return vec3(0.0956400000,0.1390200000,0.8129501000);
                        }
                    }
                }
            }
        }else{
            if(i<=30){
                if(i<=25){
                    if(i<=23){
                        if(i<=22){
                            if(i<=21){
                                return vec3(0.0579500100,0.1693000000,0.6162000000);
                            }else{
                                return vec3(0.0320100000,0.2080200000,0.4651800000);
                            }
                        }else{
                            return vec3(0.0147000000,0.2586000000,0.3533000000);
                        }
                    }else{
                        if(i<=24){
                            return vec3(0.0049000000,0.3230000000,0.2720000000);
                        }else{
                            return vec3(0.0024000000,0.4073000000,0.2123000000);
                        }
                    }
                }else{
                    if(i<=28){
                        if(i<=27){
                            if(i<=26){
                                return vec3(0.0093000000,0.5030000000,0.1582000000);
                            }else{
                                return vec3(0.0291000000,0.6082000000,0.1117000000);
                            }
                        }else{
                            return vec3(0.0632700000,0.7100000000,0.0782499900);
                        }
                    }else{
                        if(i<=29){
                            return vec3(0.1096000000,0.7932000000,0.0572500100);
                        }else{
                            return vec3(0.1655000000,0.8620000000,0.0421600000);
                        }
                    }
                }
            }else{
                if(i<=35){
                    if(i<=33){
                        if(i<=32){
                            if(i<=31){
                                return vec3(0.2257499000,0.9148501000,0.0298400000);
                            }else{
                                return vec3(0.2904000000,0.9540000000,0.0203000000);
                            }
                        }else{
                            return vec3(0.3597000000,0.9803000000,0.0134000000);
                        }
                    }else{
                        if(i<=34){
                            return vec3(0.4334499000,0.9949501000,0.0087499990);
                        }else{
                            return vec3(0.5120501000,1.0000000000,0.0057499990);
                        }
                    }
                }else{
                    if(i<=38){
                        if(i<=37){
                            if(i<=36){
                                return vec3(0.5945000000,0.9950000000,0.0039000000);
                            }else{
                                return vec3(0.6784000000,0.9786000000,0.0027499990);
                            }
                        }else{
                            return vec3(0.7621000000,0.9520000000,0.0021000000);
                        }
                    }else{
                        if(i<=39){
                            return vec3(0.8425000000,0.9154000000,0.0018000000);
                        }else{
                            return vec3(0.9163000000,0.8700000000,0.0016500010);
                        }
                    }
                }
            }
        }
    }else{
        if(i<=60){
            if(i<=50){
                if(i<=45){
                    if(i<=43){
                        if(i<=42){
                            if(i<=41){
                                return vec3(0.9786000000,0.8163000000,0.0014000000);
                            }else{
                                return vec3(1.0263000000,0.7570000000,0.0011000000);
                            }
                        }else{
                            return vec3(1.0567000000,0.6949000000,0.0010000000);
                        }
                    }else{
                        if(i<=44){
                            return vec3(1.0622000000,0.6310000000,0.0008000000);
                        }else{
                            return vec3(1.0456000000,0.5668000000,0.0006000000);
                        }
                    }
                }else{
                    if(i<=48){
                        if(i<=47){
                            if(i<=46){
                                return vec3(1.0026000000,0.5030000000,0.0003400000);
                            }else{
                                return vec3(0.9384000000,0.4412000000,0.0002400000);
                            }
                        }else{
                            return vec3(0.8544499000,0.3810000000,0.0001900000);
                        }
                    }else{
                        if(i<=49){
                            return vec3(0.7514000000,0.3210000000,0.0001000000);
                        }else{
                            return vec3(0.6424000000,0.2650000000,0.0000500000);
                        }
                    }
                }
            }else{
                if(i<=55){
                    if(i<=53){
                        if(i<=52){
                            if(i<=51){
                                return vec3(0.5419000000,0.2170000000,0.0000300000);
                            }else{
                                return vec3(0.4479000000,0.1750000000,0.0000200000);
                            }
                        }else{
                            return vec3(0.3608000000,0.1382000000,0.0000100000);
                        }
                    }else{
                        if(i<=54){
                            return vec3(0.2835000000,0.1070000000,0.0000000000);
                        }else{
                            return vec3(0.2187000000,0.0816000000,0.0000000000);
                        }
                    }
                }else{
                    if(i<=58){
                        if(i<=57){
                            if(i<=56){
                                return vec3(0.1649000000,0.0610000000,0.0000000000);
                            }else{
                                return vec3(0.1212000000,0.0445800000,0.0000000000);
                            }
                        }else{
                            return vec3(0.0874000000,0.0320000000,0.0000000000);
                        }
                    }else{
                        if(i<=59){
                            return vec3(0.0636000000,0.0232000000,0.0000000000);
                        }else{
                            return vec3(0.0467700000,0.0170000000,0.0000000000);
                        }
                    }
                }
            }
        }else{
            if(i<=70){
                if(i<=65){
                    if(i<=63){
                        if(i<=62){
                            if(i<=61){
                                return vec3(0.0329000000,0.0119200000,0.0000000000);
                            }else{
                                return vec3(0.0227000000,0.0082100000,0.0000000000);
                            }
                        }else{
                            return vec3(0.0158400000,0.0057230000,0.0000000000);
                        }
                    }else{
                        if(i<=64){
                            return vec3(0.0113591600,0.0041020000,0.0000000000);
                        }else{
                            return vec3(0.0081109160,0.0029290000,0.0000000000);
                        }
                    }
                }else{
                    if(i<=68){
                        if(i<=67){
                            if(i<=66){
                                return vec3(0.0057903460,0.0020910000,0.0000000000);
                            }else{
                                return vec3(0.0041094570,0.0014840000,0.0000000000);
                            }
                        }else{
                            return vec3(0.0028993270,0.0010470000,0.0000000000);
                        }
                    }else{
                        if(i<=69){
                            return vec3(0.0020491900,0.0007400000,0.0000000000);
                        }else{
                            return vec3(0.0014399710,0.0005200000,0.0000000000);
                        }
                    }
                }
            }else{
                if(i<=75){
                    if(i<=73){
                        if(i<=72){
                            if(i<=71){
                                return vec3(0.0009999493,0.0003611000,0.0000000000);
                            }else{
                                return vec3(0.0006900786,0.0002492000,0.0000000000);
                            }
                        }else{
                            return vec3(0.0004760213,0.0001719000,0.0000000000);
                        }
                    }else{
                        if(i<=74){
                            return vec3(0.0003323011,0.0001200000,0.0000000000);
                        }else{
                            return vec3(0.0002348261,0.0000848000,0.0000000000);
                        }
                    }
                }else{
                    if(i<=78){
                        if(i<=77){
                            if(i<=76){
                                return vec3(0.0001661505,0.0000600000,0.0000000000);
                            }else{
                                return vec3(0.0001174130,0.0000424000,0.0000000000);
                            }
                        }else{
                            return vec3(0.0000830753,0.0000300000,0.0000000000);
                        }
                    }else{
                        if(i<=79){
                            return vec3(0.0000587065,0.0000212000,0.0000000000);
                        }else{
                            return vec3(0.0000415099,0.0000149900,0.0000000000);
                        }
                    }
                }
            }
        }
    }
}

vec3 maker_stfi_xyzrgb(vec3 c) {
    return vec3(dot(c,vec3(3.2404542,-1.5371385,-0.4985314)),
                dot(c,vec3(-0.9692660,1.8760108,0.0415560)),
                dot(c,vec3(0.0556434,-0.2040259,1.0572252)));
}
float maker_stfi_planck(float wavelength,float temperature) {
    float x=560.0/wavelength;
    return pow(x,5.0)*(exp(14387769.0/(560.0*temperature))-1.0)/
                       max(exp(14387769.0/(wavelength*temperature))-1.0,1e-6);
}
float maker_stfi_pair(float a,float b,float phaseCos) {
    float ab=a*b;
    return clamp((a*a+b*b+2.0*ab*phaseCos)/max(1.0+ab*ab+2.0*ab*phaseCos,1e-8),0.0,1.0);
}
struct maker_stfi_Result { vec3 color; vec3 reflection; vec3 transmission; float intensity; float opd; };
maker_stfi_Result maker_stfi_eval(vec3 normal,vec3 view,float thicknessScale,
 float thickness,float filmIor,float substrateIor,float illuminant,float quality,float strength,float exposure,float saturation) {
    float ln=length(normal),lv=length(view);
    float c0=(ln>1e-7 && lv>1e-7)?abs(dot(normal/ln,view/lv)):1.0;
    c0=clamp(c0,0.00001,1.0);
    float n1=max(1.0,filmIor),n2=max(1.0,substrateIor);
    float tang2=max(0.0,1.0-c0*c0);
    float c1=sqrt(max(1e-10,1.0-tang2/(n1*n1)));
    float c2=sqrt(max(1e-10,1.0-tang2/(n2*n2)));
    float rs01=(c0-n1*c1)/max(c0+n1*c1,1e-8);
    float rs12=(n1*c1-n2*c2)/max(n1*c1+n2*c2,1e-8);
    float rp01=(n1*c0-c1)/max(n1*c0+c1,1e-8);
    float rp12=(n2*c1-n1*c2)/max(n2*c1+n1*c2,1e-8);
    float opd=2.0*n1*c1*clamp(thickness*max(thicknessScale,0.0),0.0,1500.0);
    int stride=quality<0.5?4:(quality<1.5?2:1);
    vec3 reflXYZ=vec3(0.0),whiteXYZ=vec3(0.0);
    for(int j=0;j<=80;j+=stride){
        float wl=380.0+5.0*float(j);
        float lamp=1.0;
        if(illuminant>0.5) lamp=maker_stfi_planck(wl,illuminant<1.5?6500.0:2856.0);
        vec3 weight=maker_stfi_observer(j)*lamp;
        if(j==0 || j==80) weight*=0.5;
        float phaseCos=cos(6.28318530718*opd/wl);
        float r=0.5*(maker_stfi_pair(rs01,rs12,phaseCos)+maker_stfi_pair(rp01,rp12,phaseCos));
        // Blend the interference term toward the incoherent film response.
        float incoherent=0.5*((rs01*rs01+rs12*rs12-2.0*(rs01*rs12)*(rs01*rs12))/max(1.0-(rs01*rs12)*(rs01*rs12),1e-6)
                              +(rp01*rp01+rp12*rp12-2.0*(rp01*rp12)*(rp01*rp12))/max(1.0-(rp01*rp12)*(rp01*rp12),1e-6));
        r=mix(incoherent,r,clamp(strength,0.0,1.0));
        whiteXYZ+=weight;
        reflXYZ+=weight*r;
    }
    float yNorm=max(whiteXYZ.y,1e-6);
    vec3 rgb=maker_stfi_xyzrgb(reflXYZ/yNorm);
    vec3 white=maker_stfi_xyzrgb(whiteXYZ/yNorm);
    vec3 reflection=clamp(rgb/max(white,vec3(1e-5)),0.0,1.0);
    float intensity=clamp(reflXYZ.y/yNorm,0.0,1.0);
    vec3 color=max(vec3(0.0),mix(vec3(intensity),rgb,max(0.0,saturation)))*max(exposure,0.0);
    return maker_stfi_Result(color,reflection,vec3(1.0)-reflection,intensity,opd);
}

#if __VERSION__ < 130
vec3 maker_isf_cyclic_spline_path_3d_point(int index, vec3 p0, vec3 p1, vec3 p2, vec3 p3, vec3 p4, vec3 p5) {
    if (index == 0) return p0;
    if (index == 1) return p1;
    if (index == 2) return p2;
    if (index == 3) return p3;
    if (index == 4) return p4;
    return p5;
}
vec3 maker_cyclic_path(float t,float duration,float offset,float count,float tension,float mode,vec3 p0,vec3 p1,vec3 p2,vec3 p3,vec3 p4,vec3 p5,int outputMode){
 int n=int(clamp(floor(count+0.5),4.0,6.0)); float dur=max(duration,0.1); float x=mod(mod(t,dur)+offset,dur)/dur*float(n); int j=min(int(floor(x)),n-1); float u=clamp(x-float(j),0.0,1.0); 
 vec3 a=maker_isf_cyclic_spline_path_3d_point((((j+n-1)) - (((j+n-1)) / (n)) * (n)), p0, p1, p2, p3, p4, p5),b=maker_isf_cyclic_spline_path_3d_point(j, p0, p1, p2, p3, p4, p5),c=maker_isf_cyclic_spline_path_3d_point((((j+1)) - (((j+1)) / (n)) * (n)), p0, p1, p2, p3, p4, p5),d=maker_isf_cyclic_spline_path_3d_point((((j+2)) - (((j+2)) / (n)) * (n)), p0, p1, p2, p3, p4, p5); vec3 m=(1.0-clamp(tension,0.0,1.0))*0.5*(c-a),k=(1.0-clamp(tension,0.0,1.0))*0.5*(d-b);
 vec3 v=mix(b,c,u),dv=c-b; if(mode>=0.5){v=(2.0*u*u*u-3.0*u*u+1.0)*b+(u*u*u-2.0*u*u+u)*m+(-2.0*u*u*u+3.0*u*u)*c+(u*u*u-u*u)*k; dv=(6.0*u*u-6.0*u)*b+(3.0*u*u-4.0*u+1.0)*m+(-6.0*u*u+6.0*u)*c+(3.0*u*u-2.0*u)*k;} dv*=float(n)/dur;
 return outputMode==1?dv:(outputMode==2?vec3(float(j)):(outputMode==3?vec3(u):v));
}
vec3 maker_cyclic_path_tangent(vec3 v){float l=length(v);return l>1e-8?v/l:vec3(0.0,0.0,1.0);}
#else
vec3 maker_cyclic_path(float t,float duration,float offset,float count,float tension,float mode,vec3 p0,vec3 p1,vec3 p2,vec3 p3,vec3 p4,vec3 p5,int outputMode){
 int n=int(clamp(floor(count+0.5),4.0,6.0)); float dur=max(duration,0.1); float x=mod(mod(t,dur)+offset,dur)/dur*float(n); int j=min(int(floor(x)),n-1); float u=clamp(x-float(j),0.0,1.0); vec3 points[6]=vec3[6](p0,p1,p2,p3,p4,p5);
 vec3 a=points[(((j+n-1)) - (((j+n-1)) / (n)) * (n))],b=points[j],c=points[(((j+1)) - (((j+1)) / (n)) * (n))],d=points[(((j+2)) - (((j+2)) / (n)) * (n))]; vec3 m=(1.0-clamp(tension,0.0,1.0))*0.5*(c-a),k=(1.0-clamp(tension,0.0,1.0))*0.5*(d-b);
 vec3 v=mix(b,c,u),dv=c-b; if(mode>=0.5){v=(2.0*u*u*u-3.0*u*u+1.0)*b+(u*u*u-2.0*u*u+u)*m+(-2.0*u*u*u+3.0*u*u)*c+(u*u*u-u*u)*k; dv=(6.0*u*u-6.0*u)*b+(3.0*u*u-4.0*u+1.0)*m+(-6.0*u*u+6.0*u)*c+(3.0*u*u-2.0*u)*k;} dv*=float(n)/dur;
 return outputMode==1?dv:(outputMode==2?vec3(float(j)):(outputMode==3?vec3(u):v));
}
vec3 maker_cyclic_path_tangent(vec3 v){float l=length(v);return l>1e-8?v/l:vec3(0.0,0.0,1.0);}
#endif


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
  MakerMeshHit maker_mesh_hit_396=maker_mesh_draw(maker_mesh_sampler_396,maker_uv,u_n396_span,u_n396_surface,u_n396_wire,u_n396_background,u_n396_line_width,u_n396_wire_mix,u_n396_ambient,u_n396_flat_mix,u_n396_shininess);
  vec3 v396_p0=maker_mesh_hit_396.color;
  float v396_p1=maker_mesh_hit_396.mask;
  vec3 v396_p2=maker_mesh_hit_396.normal;
  float v396_p3=maker_mesh_hit_396.surface_z;
  vec3 v521_p1=maker_cyclic_path_tangent(maker_cyclic_path(u_time,u_n521_duration,u_n521_offset,u_n521_count,u_n521_tension,u_n521_interpolation,vec3(3.0,0.0,0.0),vec3(1.5,0.0,2.59808),vec3(-1.5,0.0,2.59808),vec3(-3.0,0.0,0.0),vec3(-1.5,0.0,-2.59808),vec3(1.5,0.0,-2.59808),1));
  vec3 v260_p1=maker_stfi_eval(v396_p2,v521_p1,mix(0.15,1.0,smoothstep(-0.5,0.5,maker_uv.x)),u_n260_thickness,u_n260_film_ior,u_n260_substrate_ior,u_n260_illuminant,u_n260_quality,u_n260_strength,u_n260_exposure,u_n260_saturation).reflection;
  fragColor=vec4(clamp(v260_p1,0.0,1.0),1.0);
  fragColor.rgb=maker_wm_composite(fragColor.rgb,gl_FragCoord.xy);
}
// Screenshaver-Multipass-v1: {"buffers":[{"channels":[null,null,null,null],"size":[672,1],"source":"#version 330 core\n/*\n * Created using Screenshaver Maker\n * Download Screenshaver at https://github.com/bauclair/screenshaver\n * GLSL_format: Native\n * Maker modules used to create this shader:\n * Generalized Ruled Surface Mapping 3D — Created by: Screenshaver — Creator Email: screenshaver@proton.me\n */\nout vec4 fragColor;\nuniform vec3 iResolution;\nuniform float iTime;\n#define u_resolution (iResolution.xy)\n#define u_time (iTime)\nconst vec2 u_viewport_origin=vec2(0.0);\n\nivec2 maker_mesh_group_start(int group){return ivec2(group%4,group/4)*3;}\nint maker_mesh_vertex(ivec2 q){return q.y*13+q.x;}\nvec2 maker_mesh_parameter(int index){return vec2(index%13,index/13)/12.0;}\nvec4 maker_mesh_indices(int n){\n int group=n/18,local=n%18,cell=local/2;\n ivec2 q=maker_mesh_group_start(group)+ivec2(cell%3,cell/3);\n int a=maker_mesh_vertex(q),b=a+1,c=a+13,d=c+1;\n return (local%2==0)?vec4(a,b,d,1):vec4(a,d,c,1);\n}\nbool maker_mesh_finite(vec3 p){return !any(isnan(p))&&!any(isinf(p));}\nvec4 maker_mesh_position_record(vec3 p){return maker_mesh_finite(p)?vec4(p,1):vec4(0);}\nvec4 maker_mesh_normal_record(vec3 n){float q=dot(n,n);return maker_mesh_finite(n)&&q>1e-12?vec4(n*inversesqrt(q),1):vec4(0);}\nconst float u_n157_radius_a = 1e0;\nconst float u_n157_radius_b = 7e-1;\nconst float u_n157_height = 1e0;\nconst float u_n157_twist = 1.5e0;\nconst float u_n157_pitch = 0e0;\n\nfloat maker_twisted_ring(vec3 p,float radius,float w,float h,float twists,float fold){\n vec2 q=vec2(length(p.xz)-radius,p.y);float a=atan(p.x,p.z)*twists;\n mat2 r=mat2(cos(a),sin(a),-sin(a),cos(a));q=r*q;q.y=abs(q.y)-fold;\n vec2 d=abs(q)-vec2(w,h);return length(max(d,0.0))+min(max(d.x,d.y),0.0);\n}\nfloat maker_sequential_morph(float a,float b,float c,float d,float time,float hold){\n float t=mod(time,4.0);float f=clamp((fract(t)-hold)/max(1.0-hold,0.001),0.0,1.0);f=f*f*(3.0-2.0*f);\n return t<1.0?mix(a,b,f):t<2.0?mix(b,c,f):t<3.0?mix(c,d,f):mix(d,a,f);\n}\nvec3 maker_rotate_3d(vec3 p,float xy,float yz,float xz){\n mat2 a=mat2(cos(xy),sin(xy),-sin(xy),cos(xy));\n mat2 b=mat2(cos(yz),sin(yz),-sin(yz),cos(yz));\n mat2 c=mat2(cos(xz),sin(xz),-sin(xz),cos(xz));\n p.xy=a*p.xy;p.yz=b*p.yz;p.xz=c*p.xz;return p;\n}\nstruct MakerY_generalized_ruled_surface_mapping_3d{vec3 point;vec3 normal;float area_scale;float valid;};\nMakerY_generalized_ruled_surface_mapping_3d maker_y_generalized_ruled_surface_mapping_3d(vec2 position,float radius_a,float radius_b,float height,float twist,float pitch){\nfloat t=position.x*6.28318530718,v=position.y;vec3 a=vec3(radius_a*cos(t),radius_a*sin(t),pitch*position.x);vec3 b=vec3(radius_b*cos(t+twist),radius_b*sin(t+twist),height+pitch*position.x);vec3 da=vec3(-radius_a*sin(t)*6.28318530718,radius_a*cos(t)*6.28318530718,pitch);vec3 db=vec3(-radius_b*sin(t+twist)*6.28318530718,radius_b*cos(t+twist)*6.28318530718,pitch);vec3 n=cross(mix(da,db,v),b-a);float area=length(n);return MakerY_generalized_ruled_surface_mapping_3d(mix(a,b,v),n/max(area,1e-8),area,area>1e-8?1.:0.);\n}\nvoid main(){\n  vec2 maker_uv=(gl_FragCoord.xy-u_viewport_origin-0.5*u_resolution)/max(u_resolution.y,1.0);\n  int slot=int(gl_FragCoord.x);\n\n  if(slot<169){vec2 uv=maker_mesh_parameter(slot);fragColor=maker_mesh_position_record(maker_y_generalized_ruled_surface_mapping_3d(uv,u_n157_radius_a,u_n157_radius_b,u_n157_height,u_n157_twist,u_n157_pitch).point);}\n  else if(slot<338){vec2 uv=maker_mesh_parameter(slot-169);fragColor=maker_mesh_normal_record(maker_y_generalized_ruled_surface_mapping_3d(uv,u_n157_radius_a,u_n157_radius_b,u_n157_height,u_n157_twist,u_n157_pitch).normal);}\n  else if(slot<626)fragColor=maker_mesh_indices(slot-338);\n  else if(slot<642){\n    ivec2 start=maker_mesh_group_start(slot-626);vec2 lo=vec2(1e20),hi=vec2(-1e20);\n    for(int j=0;j<16;j++){vec2 uv=maker_mesh_parameter(maker_mesh_vertex(start+ivec2(j%4,j/4)));vec3 p=maker_y_generalized_ruled_surface_mapping_3d(uv,u_n157_radius_a,u_n157_radius_b,u_n157_height,u_n157_twist,u_n157_pitch).point;\n      if(maker_mesh_finite(p)){lo=min(lo,p.xy);hi=max(hi,p.xy);}\n    }fragColor=vec4(lo,hi);\n  }else fragColor=vec4(0);\n}\n"}],"image":[{"buffer":0,"previous":false},null,null,null],"spatial":true}
