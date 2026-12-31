import camera_ray;
import sun_disk;

// Depth of field for the path tracers: a camera ray starts at a point of the lens and still meets its pinhole ray at the focus plane.

// The lens is a disk of `radius` in the near plane, `focus` in front of it the plane that stays sharp; `u` picks the point.
CameraRay thin_lens_ray(float4x4 clip_to_world, CameraRay pinhole, float radius, float focus, float2 u)
{
    float3 right = normalize(camera_ray(clip_to_world, float2(1.0, 0.0)).origin
        - camera_ray(clip_to_world, float2(-1.0, 0.0)).origin);
    float3 up = normalize(camera_ray(clip_to_world, float2(0.0, 1.0)).origin
        - camera_ray(clip_to_world, float2(0.0, -1.0)).origin);
    float3 axis = cross(right, up);
    float2 at = unit_disk_point(u) * radius;
    float along = abs(dot(pinhole.direction, axis));
    float3 offset = right * at.x + up * at.y;
    CameraRay ray;
    ray.origin = pinhole.origin + offset;
    ray.direction = normalize(pinhole.direction * (focus / along) - offset);
    // To the same far plane.
    ray.length = pinhole.length * along / abs(dot(ray.direction, axis));
    return ray;
}
