#version 330 core
uniform vec2 u_resolution;
uniform float u_scale,u_thickness;
uniform vec3 u_a,u_b,u_background;
flat in vec3 segmentA;
flat in vec3 segmentB;
flat in float segmentProgress;
flat in float inverseSegmentCount;
out vec4 fragColor;

void main() {
    vec2 p=(gl_FragCoord.xy-0.5*u_resolution)/max(u_resolution.y,1.0);
    vec2 delta=segmentB.xy-segmentA.xy;
    float along=clamp(dot(p-segmentA.xy,delta)/max(dot(delta,delta),1e-10),0.0,1.0);
    vec2 offset=p-mix(segmentA.xy,segmentB.xy,along);
    float radius=u_thickness*u_scale;
    float aa=0.73/max(u_resolution.y,1.0);
    float d2=dot(offset,offset);
    if (d2>=(radius+aa)*(radius+aa)) discard;
    float coverage=1.0-smoothstep(max(0.0,radius-aa),radius+aa,sqrt(d2));
    float tube=sqrt(max(0.0,1.0-d2/max(radius*radius,1e-10)));
    float depth=mix(segmentA.z,segmentB.z,along);
    gl_FragDepth=0.5-0.25*(depth+radius*tube);
    float progress=(segmentProgress+along)*inverseSegmentCount;
    float sheen=0.71+0.32*tube+0.14*clamp(offset.y/radius,-1.0,1.0);
    float light=0.79+0.24*clamp(0.5+depth/u_scale,0.0,1.0);
    vec3 ink=mix(u_a,u_b,progress)*sheen*light;
    fragColor=vec4(clamp(mix(u_background,ink,coverage),0.0,1.0),1.0);
}
