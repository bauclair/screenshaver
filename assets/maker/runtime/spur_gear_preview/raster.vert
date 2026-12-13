uniform float u_time;
uniform float u_gear_count, u_gear_size, u_gear_pitch, u_gear_rpm, u_gear_angle, u_gear_spread, u_gear_layout_rotation, u_gear_sizing, u_gear_gear_seed, u_gear_period, u_gear_numbers, u_gear_size_1, u_gear_size_2, u_gear_size_3, u_gear_size_4, u_gear_size_5, u_gear_size_6, u_gear_size_7, u_gear_size_8, u_gear_size_9, u_gear_size_10, u_gear_size_11, u_gear_size_12, u_gear_size_13, u_gear_size_14, u_gear_size_15, u_gear_size_16, u_gear_compound_stages, u_gear_body_1, u_gear_body_2, u_gear_body_3, u_gear_body_4, u_gear_body_5, u_gear_body_6, u_gear_body_7, u_gear_body_8, u_gear_body_9, u_gear_body_10, u_gear_body_11, u_gear_body_12, u_gear_body_13, u_gear_body_14, u_gear_body_15, u_gear_body_16, u_gear_allow_plain, u_gear_allow_spoked, u_gear_allow_hubless;

out vec2 samplePoint;
flat out vec4 gearData;
flat out vec4 frameData;
flat out vec2 viewAxis;
flat out int gearIndex;

void main() {
    MakerSpurFrame frame = maker_spur_frame(vec2(0.0), u_time, u_gear_count, u_gear_size, u_gear_pitch, u_gear_rpm, u_gear_angle, u_gear_spread, u_gear_layout_rotation, u_gear_sizing, u_gear_gear_seed, u_gear_period, u_gear_numbers, u_gear_size_1, u_gear_size_2, u_gear_size_3, u_gear_size_4, u_gear_size_5, u_gear_size_6, u_gear_size_7, u_gear_size_8, u_gear_size_9, u_gear_size_10, u_gear_size_11, u_gear_size_12, u_gear_size_13, u_gear_size_14, u_gear_size_15, u_gear_size_16, u_gear_compound_stages, u_gear_body_1, u_gear_body_2, u_gear_body_3, u_gear_body_4, u_gear_body_5, u_gear_body_6, u_gear_body_7, u_gear_body_8, u_gear_body_9, u_gear_body_10, u_gear_body_11, u_gear_body_12, u_gear_body_13, u_gear_body_14, u_gear_body_15, u_gear_body_16, u_gear_allow_plain, u_gear_allow_spoked, u_gear_allow_hubless);
    gearIndex = gl_InstanceID;
    MakerSpurPart part = frame.gears[gearIndex];
    viewAxis = frame.axis;
    vec2 normal = vec2(-viewAxis.y,viewAxis.x);
    float extent = frame.moduleSize*(0.5*part.teeth+1.0)+frame.aa;
    samplePoint = extent*vec2((gl_VertexID&1)==0 ? -1.0 : 1.0,
                             gl_VertexID<2 ? -1.0 : 1.0);
    vec2 position = frame.origin+(part.center.x+samplePoint.x)*viewAxis
                 +(part.center.y+samplePoint.y)*normal;
    gearData = vec4(part.teeth,part.spin,part.labelOffset,float(part.style));
    frameData = vec4(frame.moduleSize,frame.aa,float(frame.finePinion),float(frame.labels));
    gl_Position = vec4(2.0*position*vec2(u_resolution.y/u_resolution.x,1.0),0.0,1.0);
}
