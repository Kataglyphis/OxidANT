// What an HDR display shows: the SDR picture with room for its highlights, and the editor laid over it.

import tonemappers;

// Up to here, in the display's linear colours, an HDR picture is the SDR one.
static const float HDR_KNEE = 0.5;

// Where SDR ends at 1 the brightest channel ends at `peak`, in paper whites; the hue stays, and a peak of 1 is SDR.
float3 hdr_highlights(float3 mapped, float peak)
{
    float brightest = max(mapped.r, max(mapped.g, mapped.b));
    if (peak <= 1.0 || brightest <= HDR_KNEE)
        return mapped;
    // SDR's shoulder undone and laid again towards the peak: both leave the knee with the same slope.
    float room = (peak - HDR_KNEE) / (1.0 - HDR_KNEE);
    float t = min((brightest - HDR_KNEE) / (1.0 - HDR_KNEE), 1.0);
    float shown = HDR_KNEE + (1.0 - HDR_KNEE) * t * room / (room - (room - 1.0) * t);
    return mapped * (shown / brightest);
}

// `ui` is premultiplied and blended in sRGB codes; `white` is a linear surface's paper white, 0 where it takes codes.
float3 hdr_surface(float3 encoded_scene, float4 ui, float white)
{
    float3 encoded = ui.rgb + encoded_scene * (1.0 - ui.a);
    if (white <= 0.0)
        return encoded;
    return srgb_to_linear(encoded) * white;
}
