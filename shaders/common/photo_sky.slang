// The photo sky's cube lookup once it turns about up by yaw; render_core::photo_sun::turn_about_up is the CPU twin.

float3 turn_about_up(float3 dir, float yaw)
{
    float c = cos(yaw);
    float s = sin(yaw);
    return float3(c * dir.x + s * dir.z, dir.y, c * dir.z - s * dir.x);
}
