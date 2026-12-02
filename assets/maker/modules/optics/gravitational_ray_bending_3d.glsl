void maker_gravity_ID_trace(vec3 origin, vec3 direction, vec3 center, vec2 uv,
                           out vec3 color, out vec3 bent, out float captured) {
    vec3 straight = normalize(vec3(uv * clamp(u_nID_fov, 0.2, 4.0), 1.0));
    float directionSquared = dot(direction, direction);
    if (directionSquared > 1e-10)
        straight = direction * inversesqrt(directionSquared);

    vec3 relative = origin - center;
    float along = dot(relative, straight);
    vec3 offset = relative - along * straight;
    float impactSquared = dot(offset, offset);
    float radius = clamp(u_nID_capture_radius, 0.0, 4.0);
    float radiusSquared = radius * radius;
    bool hits = radius > 0.0 && (
        dot(relative, relative) <= radiusSquared
        || (along < 0.0 && impactSquared <= radiusSquared)
    );
    captured = hits ? 1.0 : 0.0;
    bent = vec3(0.0);
    if (hits) {
        color = max(u_nID_shadow_color, vec3(0.0));
        return;
    }

    // Integrate the transverse inverse-square attraction along the original
    // straight ray. Soften the core and map the result to a bounded turn.
    float softening = max(0.02, radius * 0.25);
    float softenedSquared = impactSquared + softening * softening;
    float forwardWeight = clamp(1.0 - along * inversesqrt(along * along + softenedSquared), 0.0, 2.0);
    float slope = clamp(u_nID_bend_strength, 0.0, 4.0) * forwardWeight / softenedSquared;
    bent = normalize(straight - slope * offset);
    vec3 sample_direction = bent;
    color = ENVIRONMENT_EXPRESSION;
}
