void mainImage(out vec4 color, in vec2 pixel) {
    ivec2 cell=ivec2(pixel);
    vec3 source=texelFetch(iChannel0,cell,0).rgb;
    vec3 history=iFrame==0?vec3(0.0):texelFetch(iChannel1,cell,0).rgb;
    color=vec4(maker_trail_update(source,history,makerFeedbackStep(),iFrame==0,false),1.0);
}
