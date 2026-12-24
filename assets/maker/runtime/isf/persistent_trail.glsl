vec3 maker_isf_history_step(vec2 uv) {
    vec3 source=IMG_NORM_PIXEL(makerIsfEmitter,uv).rgb;
    vec3 history=FRAMEINDEX==0?vec3(0.0):IMG_NORM_PIXEL(makerIsfHistory,uv).rgb;
    return maker_trail_update(source,history,1.0,FRAMEINDEX==0,true);
}
