#version 330 core
// Screenshaver-Multipass-v1: {"buffers":[{"source":"#version 330 core\nout vec4 fragColor;\nuniform sampler2D iChannel0;\nuniform vec3 iResolution;\nuniform int iFrame;\nuniform float iTime;\nvoid main() {\n    vec2 uv=gl_FragCoord.xy/iResolution.xy;\n    vec2 center=0.5+0.28*vec2(cos(iTime*1.7),sin(iTime*2.2));\n    vec2 distanceToCenter=(uv-center)*vec2(iResolution.x/iResolution.y,1.0);\n    float dotShape=1.0-smoothstep(0.018,0.022,length(distanceToCenter));\n    float oldValue=iFrame==0 ? 0.0 : texelFetch(iChannel0,ivec2(gl_FragCoord.xy),0).r;\n    fragColor=vec4(max(oldValue*0.975,dotShape),0.0,0.0,1.0);\n}\n","channels":[{"buffer":0,"previous":true},null,null,null]},{"source":"#version 330 core\nout vec4 fragColor;\nuniform sampler2D iChannel0;\nuniform vec3 iResolution;\nvoid main() {\n    float trail=texture(iChannel0,gl_FragCoord.xy/iResolution.xy).r;\n    fragColor=vec4(0.35*trail,0.55*trail,trail,1.0);\n}\n","channels":[{"buffer":0},null,null,null]}],"image":[{"buffer":1},null,null,null]}
out vec4 fragColor;
uniform sampler2D iChannel0;
uniform vec3 iResolution;
void main() {
    vec3 trail=texture(iChannel0,gl_FragCoord.xy/iResolution.xy).rgb;
    fragColor=vec4(trail+vec3(0.01,0.014,0.022),1.0);
}
