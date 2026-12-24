vec2 radvRead(vec2 p){
    ivec2 size=clamp(ivec2(iResolution.xy),ivec2(1),ivec2(256));
    vec2 g=fract(p)*vec2(size)-.5;
    ivec2 a=(ivec2(floor(g))+size)%size,b=(a+1)%size;vec2 f=fract(g);
    return mix(mix(texelFetch(iChannel0,a,0).rg,texelFetch(iChannel0,ivec2(b.x,a.y),0).rg,f.x),
               mix(texelFetch(iChannel0,ivec2(a.x,b.y),0).rg,texelFetch(iChannel0,b,0).rg,f.x),f.y);
}
void mainImage(out vec4 color,in vec2 pixel){
    ivec2 size=clamp(ivec2(iResolution.xy),ivec2(1),ivec2(256));
    color=vec4(0,0,0,1);
    if(any(greaterThanEqual(ivec2(pixel),size)))return;
    vec2 p=pixel/vec2(size);
    color.rg=radvStep(p,1.0/vec2(size),clamp(makerFeedbackStep(),0.0,1.0),float(makerFeedbackTick()),iFrame==0);
}
