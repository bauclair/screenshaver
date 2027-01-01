#version 330 core
uniform sampler2D positions;
uniform int count,width;
out vec4 fragColor;
void main(){
    vec3 center=vec3(0.0);
    bool valid=true;
    // Exact original serial addition order, not a tree reduction.
    for(int i=0;i<count;++i){
        vec3 neighbor=texelFetch(positions,ivec2(i%width,i/width),0).xyz;
        center+=neighbor;
        valid=valid&&!any(isnan(neighbor))&&!any(isinf(neighbor));
    }
    valid=valid&&!any(isnan(center))&&!any(isinf(center));
    fragColor=vec4(center,valid?1.0:0.0);
}
