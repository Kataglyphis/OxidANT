// The sky both renderers draw, per direction: sky.slang's fragment and both path tracers' camera misses read it.

import aces;
import hdr_safe;
import sky_model;

// The C++ engine's switched-off sky: linear navy.
static const float3 SKYBOX_DISABLED = float3(0.0, 0.0, 0.5);

// Whether mode draws the sky computed from the air, sky_view.slang's.
bool sky_is_computed(float mode)
{
    return mode > 2.5;
}

// mode: 0 procedural, 1 cube map, 2 off, 3 computed; image is the cube map's display colour along dir, or computed_sky.
float3 drawn_sky(float mode, float3 image, float3 dir, float3 light_dir, float sun_intensity)
{
    if (sky_is_computed(mode))
        return hdr_safe(image);
    if (mode > 1.5)
        return aces_tonemap_inverse(SKYBOX_DISABLED);
    // The photo skybox holds display colours, so it enters as the radiance whose ACES at 0 EV reproduces them.
    if (mode > 0.5)
        return aces_tonemap_inverse(image);
    return hdr_safe(sky_gradient(dir) + sun_disk(dir, light_dir, sun_intensity));
}
