vec2 radvRead(vec2 p){
    vec2 g=fract(p)*maker_isf_feedback_size-.5;
    vec2 a=mod(floor(g),maker_isf_feedback_size),b=mod(a+1.0,maker_isf_feedback_size),f=fract(g);
    return mix(mix(maker_isf_feedback_read(a),maker_isf_feedback_read(vec2(b.x,a.y)),f.x),
               mix(maker_isf_feedback_read(vec2(a.x,b.y)),maker_isf_feedback_read(b),f.x),f.y);
}
vec2 maker_isf_feedback_step(vec2 cell,vec2 pixel,float tick,bool reset){
    return radvStep(pixel/maker_isf_feedback_size,vec2(1.0/maker_isf_feedback_size),1.0,tick,reset);
}
