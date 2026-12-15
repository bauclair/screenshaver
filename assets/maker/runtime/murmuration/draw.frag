#version 330 core
uniform int appearance, custom_shape;
uniform sampler2D member_stamp;
in vec2 local;
in float shade;
in float bank;
out vec4 color;

vec4 makerFishSprite(vec2 p);

void main() {
    if (custom_shape != 0) {
        vec3 rgb = texture(member_stamp, 0.5 + 0.5 * local).rgb;
        color = vec4(rgb, dot(rgb, vec3(0.2126, 0.7152, 0.0722))) * shade;
        return;
    }
    if (appearance == 2) {
        color = makerFishSprite(local) * shade;
        if (color.a < 0.01) discard;
        return;
    }
    float d = length(local);
    if (appearance != 0) {
        float wing = abs(local.y);
        float sweep = local.x + 0.65 * wing + 0.25 * bank * local.y;
        float body = length(local / vec2(0.75,0.14));
        float wings = max(wing / 0.88, abs(sweep) / (0.23 - 0.12 * min(wing,1.0)));
        d = min(body,wings);
    }
    float alpha = 1.0 - smoothstep(0.72,1.0,d);
    if (alpha < 0.01) discard;
    color = vec4(alpha * shade);
}
