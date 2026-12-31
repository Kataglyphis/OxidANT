import cascade_visibility;
import fog;
import frame_sun;
import limits;

// The share of the sun's light that reaches the fog over the whole view: a thread walks one column away from the eye.

[vk::binding(0, 1)] [format("rgba16f")] WTexture3D<float4> fogSlices;

// The cascades and the clouds' shadow, one tap of each: the volume's own texels blur them wider than a filter would.
struct FrameFogSun : IFogSun
{
    float sunlit(float3 position, float depth)
    {
        float3 l = normalize(frame.light_dir_ambient.xyz);
        int count = clamp(int(frame.shadow_params.x), 0, CASCADE_COUNT);
        FrameCascadeMap map;
        return cascaded_visibility(map, position, depth, frame.cascade_splits.xy, count, l, 1.0, 0, 0.0)
               * frame_cloud_transmittance(position, l);
    }
};

struct FogColumn : IFogSlices
{
    int2 column;

    [mutating]
    void store(int slice, float sunlit)
    {
        fogSlices.Store(uint3(uint2(column), uint(slice)), float4(sunlit));
    }
};

[shader("compute")]
[numthreads(FOG_WORKGROUP, FOG_WORKGROUP, 1)]
void cs_fog_volume(uint3 id : SV_DispatchThreadID)
{
    FrameFogSun sun;
    FogColumn slices;
    slices.column = int2(id.xy);
    fog_column(sun, slices, fog_unpack(frame.fog), slices.column);
}
