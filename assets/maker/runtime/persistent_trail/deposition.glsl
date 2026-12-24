// Shared color-history update for all hosts. Mode zero is the original
// peak-hold algorithm; substrate and deposition settings never affect it.
vec3 maker_trail_update(vec3 source,vec3 history,float dt,bool reset,bool quantized){
    vec3 light=clamp((source-TRAIL_BLACK)/(1.0-TRAIL_BLACK),0.0,1.0);
    if(TRAIL_MODE==0){
        vec3 old=reset?vec3(0.0):history;
        old*=pow(TRAIL_RETENTION,dt);
        if(quantized)old=floor(old*255.0)/255.0;
        return max(light,old);
    }
    vec3 base=TRAIL_SUBSTRATE;
    vec3 faded=reset?base:mix(base,history,pow(TRAIL_RETENTION,dt*TRAIL_FADE));
    if(quantized&&TRAIL_FADE>0.0){
        vec3 delta=faded-base;
        faded=base+sign(delta)*floor(abs(delta)*255.0)/255.0;
    }
    vec3 signal=TRAIL_MASK==0?light:clamp((1.0-source-TRAIL_BLACK)/(1.0-TRAIL_BLACK),0.0,1.0);
    float mask=max(signal.r,max(signal.g,signal.b));
    float alpha=1.0-pow(max(0.0,1.0-TRAIL_STRENGTH*mask),max(dt,0.0001));
    vec3 pigment=TRAIL_PIGMENT_SOURCE==0?TRAIL_PIGMENT:clamp(source,0.0,1.0);
    if(TRAIL_MODE==1)return clamp(faded+signal*TRAIL_STRENGTH*dt,0.0,1.0);
    if(TRAIL_MODE==2)return mix(faded,pigment,alpha);
    // Approximate subtractive pigment deposition through optical absorption.
    return clamp(faded*exp(-2.5*alpha*(1.0-pigment)),0.0,1.0);
}
