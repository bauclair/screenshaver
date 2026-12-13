in vec2 samplePoint;
flat in vec4 gearData;
flat in vec4 frameData;
flat in vec2 viewAxis;
flat in int gearIndex;
out vec4 fragColor;

void main() {
    MakerSpurPart part = MakerSpurPart(vec2(0.0),gearData.x,gearData.y,gearData.z,int(gearData.w));
    fragColor = maker_spur_paint(samplePoint,viewAxis,part,frameData.x,
                                frameData.y,frameData.z>0.5,frameData.w>0.5,gearIndex);
}
