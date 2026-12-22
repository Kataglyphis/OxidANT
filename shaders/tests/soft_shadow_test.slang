import kernel_vectors;
import soft_shadow;

// Every public soft_shadow.slang function, one thread per case of vectors/soft_shadow.json.

// A card and a wall behind it, each past its own line across the map; filtering blurs a border to a texel for a tap.
struct TwoCards : IShadowTaps
{
    float2 normal;
    float edge;
    float card;
    float wallEdge;
    float wall;
    float texel;

    float past_card(float2 uv)
    {
        return dot(uv, normal) - edge;
    }

    float past_wall(float2 uv)
    {
        return dot(uv, float2(-normal.y, normal.x)) - wallEdge;
    }

    float lit(float2 uv, float reference)
    {
        float overCard = reference > card ? saturate(0.5 - past_card(uv) / texel) : 1.0;
        float overWall = reference > wall ? saturate(0.5 - past_wall(uv) / texel) : 1.0;
        return min(overCard, overWall);
    }

    float depth(float2 uv)
    {
        if (past_card(uv) > 0.0)
            return card;
        return past_wall(uv) > 0.0 ? wall : 1.0;
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void soft_shadow_test_main(uint3 tid : SV_DispatchThreadID)
{
    VectorInputs inputs = vector_inputs(tid.x);
    float2 uv = inputs.f32x2();
    float texel = inputs.f32();
    float reference = inputs.f32();
    float2 slope = inputs.f32x2();
    float reach = inputs.f32();
    float least = inputs.f32();
    TwoCards taps;
    taps.normal = inputs.f32x2();
    taps.edge = inputs.f32();
    taps.card = inputs.f32();
    taps.wallEdge = inputs.f32();
    taps.wall = inputs.f32();
    taps.texel = texel;
    int radius = inputs.i32();

    VectorOutputs outputs = vector_outputs(tid.x);
    outputs.put(golden_turn(taps.normal));
    outputs.put(pcf_disk_radius(radius));
    outputs.put(soft_visibility(taps, uv, texel, reference, slope, reach, least));
}
