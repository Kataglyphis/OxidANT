import fullscreen;
import gtao;
import layered_brdf;
import surface_lighting;
import thin_film;
import transmission;

// What a transmissive surface shows of the picture behind it in a raster pass, whichever renderer drew that.

// scene_behind.slang's picture, level by level: its light, and the depth it stands at in the alpha.
interface IPictureBehind
{
    // Its width, height and levels.
    uint3 size();
    // Filtered within the level and between two.
    float4 texel(float2 uv, float level);
};

// The camera's frame, as the fragment sees it.
struct GlassView
{
    float4x4 view_proj;
    float farthest;     // the depth of a point infinitely far away
    float4 fragment;    // SV_Position
    float3 air;         // the light of the fog before the surface
};

// The picture at `uv`: one texel at level 0, and four taps from there on, which hide a level's squares.
float4 behind_at<P : IPictureBehind>(P picture, float2 uv, float level)
{
    float2 aside = 0.5 * min(level, 1.0) * exp2(level) / float2(picture.size().xy);
    float4 taps = picture.texel(uv + aside, level) + picture.texel(uv - aside, level)
                  + picture.texel(uv + float2(aside.x, -aside.y), level) + picture.texel(uv + float2(-aside.x, aside.y), level);
    return 0.25 * taps;
}

// The picture where the way through `layers` from `position` ends, blurred by their lobe.
float3 behind_bent<P : IPictureBehind>(P picture, GlassView view, float3 position, SurfaceLayers layers)
{
    uint3 size = picture.size();
    // Where the light comes into the body on its far side: all that lies behind is taken for as far as that.
    float4 clip = mul(view.view_proj, float4(position - layers.through * layers.thickness, 1.0));
    float near = gtao_nearness(clip.z / max(clip.w, 1e-6), view.farthest);
    float2 uv = fullscreen_ndc_to_uv(clip.xy / max(clip.w, 1e-6));
    // Bent to a surface before the glass, the way straight on stands in: the depth test says that is behind.
    if (clip.w <= 0.0
        || gtao_nearness(behind_at(picture, uv, 0.0).a, view.farthest) > gtao_nearness(view.fragment.z, view.farthest))
        uv = view.fragment.xy / float2(size.xy);
    // Pixels a unit turn covers: the projection's scale is the length of its row, as the view only turns and moves.
    float focal = 0.5 * float(size.y) * length(view.view_proj[1].xyz);
    float widest = behind_level(layers, focal, 1.0);
    float level = behind_level(layers, focal,
        1.0 - gtao_nearness(behind_at(picture, uv, 0.5 * widest).a, view.farthest) / near);
    return behind_at(picture, uv, min(level, float(size.z) - 1.0)).rgb;
}

// What `s` shows, its layers as layers_toward left them for `v`: bent, blurred by its lobe, and absorbed.
float3 seen_through_glass<P : IPictureBehind>(P picture, GlassView view, SurfacePoint s, float3 v, float2 energy)
{
    SurfaceLayers layers = s.layers;
    float4 reflectance = reflectance_toward(layers, s.albedo, s.metallic, s.dielectric, s.n, v);
    float3 behind = float3(0.0);
    // Dispersing glass shows each colour from a place of its own.
    uint ways = layers.dispersion > 0.0 ? ALL_COLORS : 1u;
    for (uint way = 0u; way < ways; way++)
    {
        SurfaceLayers bent = layers;
        if (ways > 1u)
        {
            take_color(bent, way);
            glass_toward(bent, s.n, v);
        }
        behind += behind_bent(picture, view, s.position, bent) * only_color(ways > 1u ? way : ALL_COLORS);
    }
    // The picture has the air's light before the glass in it already, which the glass keeps nothing of.
    return layered_view_through(s.albedo, s.metallic, reflectance, energy, layers) * max(behind - view.air, float3(0.0));
}
