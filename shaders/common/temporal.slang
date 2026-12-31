import exposure;
import fullscreen;
import hdr_safe;
import scene_depth;

// Temporal anti-aliasing after Karis (2014) and Salvi (2016); each pixel counts its frames, so uncovered ones restart.

// How far a moving picture's history may lie from the mean of what this frame shows around the pixel, in deviations.
static const float TEMPORAL_DEVIATIONS = 1.25;
// A history that had to move this far, of the display's range, keeps none of its frames.
static const float TEMPORAL_REFUSED = 0.1;
// The cubic's tension: over Catmull-Rom's 0.5 against the blur of each frame's reading; from 0.7 a slow motion rings.
static const float TEMPORAL_TENSION = 0.6;
// What the motion picture is cleared to, far past any motion: the camera alone moved what a pixel shows.
static const float TEMPORAL_UNMOVED = 64.0;
// How far behind the nearest surface around it a pixel still moves with that one, as a share of its distance: a MSAA rim.
static const float TEMPORAL_RIM = 0.05;
// How fast a sample of a smaller scene counts for less by its distance from a pixel, in squared pixels.
static const float TEMPORAL_FALLOFF = 2.29;
// The least that a frame counts for a pixel that none of its samples lies near.
static const float TEMPORAL_LEAST = 0.01;
// Where a pixel of four samples has them, from its middle: the places Vulkan, WebGPU and D3D12 all fix.
static const float2 TEMPORAL_SAMPLES[4] = { float2(-0.125, -0.375), float2(0.375, -0.125), float2(-0.375, 0.125),
    float2(0.125, 0.375) };

// One frame for the resolve: render_core::temporal::Resolve, and the display's exposure.
struct TemporalFrame
{
    float4x4 reprojection; // from this frame's clip space, without its jitter, to the last frame's
    float2 jitter;         // how far the projection moved this frame's picture, in NDC
    float sky_depth;       // the depth of a point infinitely far away, which the sky's pixels stand for
    float frames;          // the most frames a pixel's mean spans; 0 without a history
    bool held;             // the picture stands still, so its history is taken as it is
    bool moves;            // the motion picture was drawn: a surface moved by itself
    float exposure;
};

// What the resolve reads; each renderer binds its own pictures.
interface ITemporalTexels
{
    // This frame's radiance and depth.
    float3 color(int2 texel);
    float depth(int2 texel);
    // How many samples each of this frame's pixels has, 1 or 4, and one's radiance; asked only of a scene below the picture's size.
    int samples();
    float3 sampled(int2 texel, int index);
    // temporal_motion of the surface a pixel shows, or TEMPORAL_UNMOVED; asked only while the frame moves.
    float2 motion(int2 texel);
    // The last resolved picture, and in w the frames each pixel's mean spans.
    float4 last(int2 texel);
};

// Radiance as the display shows it, below 1: a mean of these leaves an edge against a bright sky smooth.
float3 temporal_shown(float3 radiance, float exposure)
{
    float3 exposed = radiance * exposure;
    return exposed / (1.0 + exposure_luminance(exposed));
}

// The radiance that temporal_shown shows so.
float3 temporal_radiance(float3 shown, float exposure)
{
    return shown / (max(1.0 - exposure_luminance(shown), 1e-5) * exposure);
}

// `radiance` rounded to what a half float keeps. A target may cut the rest off instead, and a long mean would darken by it.
float3 temporal_stored(float3 radiance)
{
    return asfloat((asuint(radiance) + 0x1000u) & ~0x1fffu);
}

// Luma and two colour differences, along which a neighbourhood's colours spread less than along red, green and blue.
float3 temporal_ycocg(float3 rgb)
{
    return float3(dot(rgb, float3(0.25, 0.5, 0.25)), 0.5 * (rgb.r - rgb.b), dot(rgb, float3(-0.25, 0.5, -0.25)));
}

float3 temporal_rgb(float3 ycocg)
{
    float magenta = ycocg.x - ycocg.z;
    return float3(magenta + ycocg.y, ycocg.x + ycocg.z, magenta - ycocg.y);
}

// Where the last frame drew what this one shows at `ndc`; right of the image for what lay behind the last camera.
float2 temporal_place(TemporalFrame frame, float2 ndc, float depth)
{
    float2 shown = ndc - frame.jitter;
    float4 last = mul(frame.reprojection, float4(shown, depth <= FAR_DEPTH ? frame.sky_depth : depth, 1.0));
    return last.w > 0.0 ? ndc + (last.xy / last.w - shown) : float2(2.0, 0.0);
}

// How far a surface moved over the picture from this frame to the last one, in NDC, from its two places in clip space.
float2 temporal_motion(float4 now, float4 last, float2 jitter)
{
    // Behind the last camera: off the picture.
    if (last.w <= 0.0)
        return float2(4.0, 0.0);
    return clamp(last.xy / last.w - (now.xy / now.w - jitter), float2(-4.0), float2(4.0));
}

// Whether the frame drew a surface of `depth`, which changes by `slope` over the pixel, where its depth reads `drawn`.
bool temporal_drawn(float depth, float slope, float drawn)
{
    return abs(drawn - depth) <= slope + 2e-4 * depth;
}

// `history` moved towards `mean` until no channel lies further from it than `reach`.
float3 temporal_clip(float3 history, float3 mean, float3 reach)
{
    float3 offset = history - mean;
    float3 units = abs(offset) / max(reach, float3(1e-4));
    float most = max(units.x, max(units.y, units.z));
    return most > 1.0 ? mean + offset / most : history;
}

// The frames a mean of `before` spans with a further `share` of one, when it had to move by `moved` to fit this frame.
float temporal_frames(float before, float moved, float share, float most)
{
    return min(before * saturate(1.0 - moved / TEMPORAL_REFUSED) + share, most);
}

// The scene's texel whose sample lies nearest to a pixel of a picture of another size: the jitter moved the samples.
int2 temporal_nearest(int2 texel, int2 size, int2 scene, float2 jitter)
{
    float2 at = (float2(texel) + 0.5) / float2(size) * float2(scene);
    float2 moved = (fullscreen_ndc_to_uv(jitter) - fullscreen_ndc_to_uv(float2(0.0))) * float2(scene);
    return clamp(int2(floor(at + moved)), int2(0), scene - 1);
}

// Where sample `index` of a pixel of `samples` lies from the pixel's middle, in pixels.
float2 temporal_sample_place(int index, int samples)
{
    return samples == 4 ? TEMPORAL_SAMPLES[index & 3] : float2(0.0);
}

// The radiance of a pixel's samples; `apart` where they differ, as an edge between them makes them.
struct TemporalPixel
{
    float3 shown[4];
    bool apart;
};

TemporalPixel temporal_pixel<T : ITemporalTexels>(T texels, int2 texel, int samples, float exposure)
{
    TemporalPixel pixel;
    pixel.apart = false;
    for (int index = 0; index < 4; index++)
    {
        pixel.shown[index] = index < samples ? temporal_shown(texels.sampled(texel, index), exposure) : float3(0.0);
        pixel.apart = pixel.apart || (index < samples && any(pixel.shown[index] != pixel.shown[0]));
    }
    return pixel;
}

// What the scene's samples around `nearest` show of a pixel of a larger picture; w: how much of a frame they are worth.
float4 temporal_reading<T : ITemporalTexels>(T texels, int2 texel, int2 size, int2 scene, int2 nearest,
    TemporalFrame frame)
{
    float2 at = (float2(texel) + 0.5) / float2(size) * float2(scene);
    float2 moved = (fullscreen_ndc_to_uv(frame.jitter) - fullscreen_ndc_to_uv(float2(0.0))) * float2(scene);
    int samples = texels.samples();
    float3 sum = float3(0.0);
    float total = 0.0;
    for (int y = -1; y <= 1; y++)
    {
        for (int x = -1; x <= 1; x++)
        {
            int2 other = clamp(nearest + int2(x, y), int2(0), scene - 1);
            TemporalPixel pixel = temporal_pixel(texels, other, samples, frame.exposure);
            // One surface was shaded once, in the pixel's middle: at its samples' places its texture would blur.
            int places = pixel.apart ? samples : 1;
            for (int index = 0; index < places; index++)
            {
                float2 place = float2(other) + 0.5 + temporal_sample_place(index, places);
                float2 off = (place - moved - at) * float2(size) / float2(scene);
                float weight = exp(-TEMPORAL_FALLOFF * dot(off, off)) / float(places);
                sum += weight * pixel.shown[index];
                total += weight;
            }
        }
    }
    return float4(sum / total, max(total, TEMPORAL_LEAST));
}

// The last picture at `at`, w its frames, by twelve loads: a sampler would blend radiance, where bright swallows dark.
float4 temporal_history<T : ITemporalTexels>(T texels, float2 at, int2 size, float exposure)
{
    float2 first = floor(at - 0.5);
    float2 f = at - 0.5 - first;
    float c = TEMPORAL_TENSION;
    float2 weights[4] = { c * f * (f * (2.0 - f) - 1.0), 1.0 + f * f * ((2.0 - c) * f - (3.0 - c)),
        f * (c + f * (3.0 - 2.0 * c - (2.0 - c) * f)), c * f * f * (f - 1.0) };
    float4 sum = float4(0.0);
    float2 total = float2(0.0);
    for (int y = 0; y < 4; y++)
    {
        for (int x = 0; x < 4; x++)
        {
            bool across = x == 1 || x == 2;
            bool down = y == 1 || y == 2;
            // The corners weigh next to nothing.
            if (!across && !down)
                continue;
            float weight = weights[x].x * weights[y].y;
            // The count comes from the middle four alone, whose weights are never negative.
            float counted = across && down ? weight : 0.0;
            float4 last = texels.last(clamp(int2(first) + int2(x, y) - 1, int2(0), size - 1));
            sum += float4(weight * temporal_shown(last.rgb, exposure), counted * last.w);
            total += float2(weight, counted);
        }
    }
    return sum / float4(float3(total.x), total.y);
}

// The mean with this frame in it, w: the frames it spans. A `scene` below the picture's `size` fills it over the frames.
float4 temporal_resolve<T : ITemporalTexels>(T texels, int2 texel, int2 size, int2 scene, TemporalFrame frame)
{
    bool whole = all(scene == size);
    int2 center = whole ? texel : temporal_nearest(texel, size, scene, frame.jitter);
    float3 color = texels.color(center);
    float4 reading = float4(temporal_shown(color, frame.exposure), 1.0);
    if (!whole)
    {
        reading = temporal_reading(texels, texel, size, scene, center, frame);
        color = temporal_radiance(reading.rgb, frame.exposure);
    }
    float4 alone = float4(color, reading.w);
    if (frame.frames < 1.0)
        return alone;
    float4 last;
    if (frame.held)
    {
        last = texels.last(texel);
        last.w = min(last.w + reading.w, frame.frames);
        last.rgb = temporal_shown(last.rgb, frame.exposure);
    }
    else
    {
        float3 sum = float3(0.0);
        float3 squares = float3(0.0);
        // The nearest surface around the pixel, so that its smooth edge moves with it and not with what lies behind.
        float nearest = FAR_DEPTH;
        float moved = FAR_DEPTH;
        float2 motion = float2(0.0);
        for (int y = -1; y <= 1; y++)
        {
            for (int x = -1; x <= 1; x++)
            {
                int2 other = clamp(center + int2(x, y), int2(0), scene - 1);
                float3 around = temporal_ycocg(temporal_shown(texels.color(other), frame.exposure));
                sum += around;
                squares += around * around;
                float depth = texels.depth(other);
                nearest = max(nearest, depth);
                if (!frame.moves || depth <= moved)
                    continue;
                float2 own = texels.motion(other);
                if (own.x >= TEMPORAL_UNMOVED)
                    continue;
                moved = depth;
                motion = own;
            }
        }
        float2 ndc = fullscreen_uv_to_ndc((float2(texel) + 0.5) / float2(size));
        bool carried = moved > FAR_DEPTH && moved >= (1.0 - TEMPORAL_RIM) * nearest;
        float2 place = carried ? ndc + motion : temporal_place(frame, ndc, nearest);
        if (any(abs(place) > float2(1.0)))
            return alone;
        last = temporal_history(texels, fullscreen_ndc_to_uv(place) * float2(size), size, frame.exposure);
        float3 mean = sum / 9.0;
        float3 reach = TEMPORAL_DEVIATIONS * sqrt(max(squares / 9.0 - mean * mean, float3(0.0)));
        float3 history = temporal_ycocg(last.rgb);
        float3 kept = temporal_clip(history, mean, reach);
        last.w = temporal_frames(last.w, length(kept - history), reading.w, frame.frames);
        last.rgb = temporal_rgb(kept);
    }
    float3 resolved = lerp(last.rgb, reading.rgb, reading.w / last.w);
    return float4(hdr_safe(temporal_radiance(resolved, frame.exposure)), last.w);
}
