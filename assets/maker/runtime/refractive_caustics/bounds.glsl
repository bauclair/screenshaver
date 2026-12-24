// Conservative group bounds for compact ray footprints. Groups with no hits
// receive an inverted box and never enter the receiver gather.
vec4 maker_rc_bounds(ivec2 cell){
    if(any(greaterThanEqual(cell,ivec2(2*MRC_TILES))))return vec4(1e6,1e6,-1e6,-1e6);
    ivec2 bandCell=cell/MRC_TILES;
    int band=bandCell.x+2*bandCell.y;
    if(band>=MRC_BANDS)return vec4(1e6,1e6,-1e6,-1e6);
    ivec2 group=cell-bandCell*MRC_TILES;
    vec2 lo=vec2(1e6),hi=vec2(-1e6);
    for(int j=0;j<8;j++)for(int i=0;i<8;i++){
        ivec2 ray=bandCell*MRC_GRID+group*8+ivec2(i,j);
        vec4 h=texelFetch(iChannel0,ray,0);
        if(h.w>.5){lo=min(lo,h.xy);hi=max(hi,h.xy);}
    }
    return vec4(lo-MRC_MAX_R,hi+MRC_MAX_R);
}
