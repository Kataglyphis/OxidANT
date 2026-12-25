// Callers implement gtao.slang's IGtaoDepth and bind denoise.slang's frame inside this one's.
__exported import denoise;
__exported import gtao;
import path_estimator;
import scene_depth;
import sun_disk;
import trace_constants;

// Ray-traced sun shadows and ambient occlusion under a raster frame, for both renderers; denoise.slang steadies them.

// The two shares of a pixel, each denoised as a grey light.
static const uint OCCLUSION_SUN = 0u;
static const uint OCCLUSION_SKY = 1u;
// How far off its surface a ray starts, as a share of the eye's distance: about what a depth's place may stray.
static const float OCCLUSION_OFFSET = 2e-4;
// The most samples a pixel keeps while its view stands still, all that its count holds.
static const float OCCLUSION_KEPT_STILL = 255.0;
// And for how many frames after the scene or the sun changed it keeps how few, to forget what no longer holds.
static const uint OCCLUSION_SETTLES = 32u;
static const float OCCLUSION_KEPT_CHANGED = 8.0;
// How far off its middle, in pixels, a pixel may find itself again and still mix in no neighbour.
static const float OCCLUSION_SAME_PLACE = 0.01;

// What every step of a frame reads.
struct OcclusionFrame
{
    // size.z holds the rays a pixel casts. The views are without the jitter of temporal anti-aliasing.
    DenoiseFrame view;
    float4 sun;  // xyz: towards it, w: its angular radius' tangent, below 0 without traced shadows
    float4 sky;  // x: how far an occluder still hides it, 0 without traced occlusion, y: the depth infinitely far away
    uint4 drawn; // x: the number of the frame's first ray, y: how many frames ago the scene or the sun changed, zw: a tile's first pixel
};

// What each renderer asks its own acceleration structure; a hit that a MASK material cuts out is none.
interface IOcclusionScene
{
    bool blocked(float3 origin, float3 direction, float reach);
    // How far along the ray the nearest surface is, `reach` when it meets none.
    float nearest(float3 origin, float3 direction, float reach);
};

// Whether a share holds noise: one that nobody asked for holds none, nor do the shadows of a sun without a size.
bool occlusion_noisy(OcclusionFrame frame, uint share)
{
    return share == OCCLUSION_SUN ? frame.sun.w > 0.0 : frame.sky.x > 0.0;
}

// What a ray to the sun (x) and one into the sky (y) leave open at `origin`, over a surface that faces `normal`.
float2 occlusion_sample<T : IOcclusionScene>(T scene, float3 origin, float3 normal, OcclusionFrame frame, uint pixel_index, uint index)
{
    PathRng rng = path_rng_seed(pixel_index, index);
    float2 at_sun = rng_next_pair(rng);
    float2 at_sky = rng_next_pair(rng);
    float2 open = float2(1.0);
    if (frame.sun.w >= 0.0)
    {
        float3 l = sun_disk_direction(frame.sun.xyz, frame.sun.w, unit_disk_point(at_sun));
        // A ray into the surface needs no scene.
        bool lit = dot(normal, l) > 0.0;
        if (lit)
            lit = !scene.blocked(origin, l, TRACE_TMAX);
        open.x = lit ? 1.0 : 0.0;
    }
    if (frame.sky.x > 0.0)
        open.y = 1.0 - gtao_falloff(scene.nearest(origin, normalize(cosine_direction(normal, at_sky)), frame.sky.x), frame.sky.x);
    return open;
}

// Two shares and the surface's normal in the words a pixel's rays leave for the passes.
uint2 occlusion_pack(float2 open, float3 normal)
{
    return uint2(packHalf2x16(open), denoise_pack_normal(normal, 0.0));
}

// Share `share` of occlusion_pack's first word.
float occlusion_unpack(uint word, uint share)
{
    float2 open = unpackHalf2x16ToFloat(word);
    return share == OCCLUSION_SUN ? open.x : open.y;
}

// The mean of the frame's rays at a pixel, with the normal its depth shows; the sky is open.
uint2 occlusion_found<S : IOcclusionScene, D : IGtaoDepth>(S scene, D depths, OcclusionFrame frame, float3 eye, int2 pixel)
{
    float depth = depths.depth(pixel);
    if (depth <= FAR_DEPTH)
        return occlusion_pack(float2(1.0), float3(0.0, 0.0, 1.0));
    float3 p = depths.position(pixel, depth);
    float3 n = gtao_normal(depths, pixel, depth, gtao_nearness(depth, frame.sky.y), p, eye);
    float3 origin = p + n * (TRACE_SURFACE_OFFSET + OCCLUSION_OFFSET * length(p - eye));
    uint pixel_index = uint(pixel.y) * frame.view.size.x + uint(pixel.x);
    uint rays = max(frame.view.size.z, 1u);
    float2 open = float2(0.0);
    for (uint i = 0u; i < rays; i++)
        open += occlusion_sample(scene, origin, n, frame, pixel_index, frame.drawn.x + i);
    return occlusion_pack(open / float(rays), n);
}

// A share and its deviation in the word of it that the passes hand on, and the lighting reads.
uint occlusion_pack_share(DenoiseLight share)
{
    return packHalf2x16(float2(share.light.x, sqrt(share.variance)));
}

DenoiseLight occlusion_unpack_share(uint word, float samples)
{
    float2 held = unpackHalf2x16ToFloat(word);
    DenoiseLight o;
    o.light = float3(held.x);
    o.variance = held.y * held.y;
    o.samples = samples;
    return o;
}

// How many samples of the frames before `pixel` goes on with, whose surface the last one drew at `place`.
float occlusion_kept(int2 pixel, float2 place, uint frames_since_change)
{
    if (frames_since_change < OCCLUSION_SETTLES)
        return OCCLUSION_KEPT_CHANGED;
    float2 off = abs(place - (float2(pixel) + 0.5));
    return max(off.x, off.y) < OCCLUSION_SAME_PLACE ? OCCLUSION_KEPT_STILL : DENOISE_KEPT;
}

// A pixel's share of this frame with those before it; `found` and `last` hold that share alone.
DenoiseLight occlusion_joined<N : IDenoiseTexels, L : IDenoiseTexels>(N found, L last, int2 pixel, OcclusionFrame frame, uint share)
{
    if (!occlusion_noisy(frame, share))
        return found.light(pixel);
    float2 place = denoise_place(frame.view.last_world_to_clip, found.surface(pixel).position, float2(frame.view.size.xy));
    float open = found.light(pixel).light.x;
    DenoiseLight o = denoise_begun(found, pixel, float2(open, open * open), last, place, frame.view.last.x != 0u,
        occlusion_kept(pixel, place, frame.drawn.y));
    // The count is packed whole, and one that was cut off instead of rounded would never grow.
    o.samples = round(o.samples);
    return o;
}
