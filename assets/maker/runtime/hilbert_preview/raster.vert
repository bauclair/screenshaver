uniform float u_order,u_form,u_interval,u_spin,u_pitch,u_scale,u_thickness,u_time;
uniform vec3 u_angles,u_rpm;
flat out vec3 segmentA;
flat out vec3 segmentB;
flat out float segmentProgress;
flat out float inverseSegmentCount;

void main() {
    int order=int(clamp(floor(u_order+0.5),1.0,4.0));
    int side=1<<order;
    int segments=side*side*side-1;
    MakerHilbertView view=maker_hilbert_view(u_time,u_form,u_interval,u_spin,u_pitch,u_scale,maker_cv_rotation(u_angles,u_rpm,u_time));
    segmentA=maker_hilbert_project((vec3(maker_hilbert_cell(gl_InstanceID,side))+0.5)/float(side)-0.5,view);
    segmentB=maker_hilbert_project((vec3(maker_hilbert_cell(gl_InstanceID+1,side))+0.5)/float(side)-0.5,view);
    segmentProgress=float(gl_InstanceID);
    inverseSegmentCount=1.0/float(segments);
    float pad=u_thickness*u_scale+0.73/max(u_resolution.y,1.0);
    vec2 lo=min(segmentA.xy,segmentB.xy)-pad;
    vec2 hi=max(segmentA.xy,segmentB.xy)+pad;
    vec2 corner=vec2((gl_VertexID&1)==0?lo.x:hi.x,gl_VertexID<2?lo.y:hi.y);
    gl_Position=vec4(2.0*corner*vec2(u_resolution.y/u_resolution.x,1.0),0.0,1.0);
}
