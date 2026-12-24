// Edge-preserving resolve guided by logarithmic irradiance.
// The logarithmic guide remains meaningful over large irradiance variations.
vec4 maker_rc_fetch(ivec2 p){return texelFetch(iChannel0,clamp(p,ivec2(0),ivec2(MRC_MAP-1)),0);}
float maker_rc_guide(vec4 x){return log(1.0+max(dot(x.rgb,vec3(.2126,.7152,.0722)),0.0));}
vec4 maker_rc_filter(ivec2 p){
    if(any(greaterThanEqual(p,ivec2(MRC_MAP))))return vec4(0.0);
    vec4 raw=maker_rc_fetch(p);
    if(MRC_FILTER<=0.0)return raw;
    float c=maker_rc_guide(raw);
    vec2 g=.5*vec2(maker_rc_guide(maker_rc_fetch(p+ivec2(1,0)))-maker_rc_guide(maker_rc_fetch(p-ivec2(1,0))),
                  maker_rc_guide(maker_rc_fetch(p+ivec2(0,1)))-maker_rc_guide(maker_rc_fetch(p-ivec2(0,1))));
    float mag=length(g);
    vec2 n=mag>1e-7?g/mag:vec2(0.0);
    float a=MRC_ANISOTROPY*mag/(mag+.08);
    vec4 sum=vec4(0.0);float count=0.0;
    for(int j=-2;j<=2;j++)for(int i=-2;i<=2;i++){
        vec2 offset=vec2(float(i),float(j));
        vec4 v=maker_rc_fetch(p+ivec2(i,j));
        float d=maker_rc_guide(v)-c,z=dot(offset,n);
        float weight=exp(-.35*(dot(offset,offset)+a*z*z)-.5*d*d/(MRC_RANGE*MRC_RANGE));
        sum+=weight*v;count+=weight;
    }
    return mix(raw,sum/max(count,1e-8),MRC_FILTER);
}
