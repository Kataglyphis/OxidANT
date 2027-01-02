import forward_lighting;
import fullscreen;
import gbuffer;
import gltf_material;
import hdr_safe;
import scene_depth;
import screen_reflection;
import skin_stream;
import specular_aa;
import thin_film;
import transmission;
import vertex_pose;

// Rust/WebGPU forward PBR pass and its deferred twin: the checked-in forward.wgsl is generated from this file.

struct PrimUniforms
{
    float4x4 model;
    float4x4 normal_matrix;
    float4 base_color;
    float4 material_factors;  // x: metallic, y: roughness, z: occlusion, w: normal scale
    float4 emissive_factor;   // rgb: emissive, w: alphaCutoff
    float4 base_uv_row0;
    float4 base_uv_row1;
    float4 mr_uv_row0;
    float4 mr_uv_row1;
    float4 normal_uv_row0;
    float4 normal_uv_row1;
    float4 emissive_uv_row0;
    float4 emissive_uv_row1;
    float4 occlusion_uv_row0;
    float4 occlusion_uv_row1;
    float4 material_flags;    // x: unlit, y: uv mask bits, z: alpha_mode.slang's mode, w: 1 while the winding tells no side
    float4 dielectric; // surface_reflectance's third input
    float4 lobes; // material_layers' first row, and its second
    float4 sheen;
    float4 glass; // transmission.slang's lay_glass's first row, and its second
    float4 absorption;
    float4 film; // thin_film.slang's lay_film's row
};

// The primitive's glTF alphaMode.
int prim_alpha_mode()
{
    return int(prim.material_flags.z);
}

// Per-slot UV accessors, so no call site pairs one slot's rows with another's; base colour is split across stages.

// Base-colour slot's uv-set selection (mask bit 1).
float2 base_color_uv_select(float2 uv0, float2 uv1)
{
    return (uint(prim.material_flags.y) & 1u) != 0u ? uv1 : uv0;
}

// Base-colour slot's KHR_texture_transform.
float2 base_color_uv_rows(float2 uv)
{
    return transform_uv(uv, prim.base_uv_row0.xyz, prim.base_uv_row1.xyz);
}

// Base-colour slot's full UV: selection composed with the row pair.
float2 base_color_uv(float2 uv0, float2 uv1)
{
    return base_color_uv_rows(base_color_uv_select(uv0, uv1));
}

// Metallic-roughness slot's uv-set selection (mask bit 2) and KHR_texture_transform.
float2 metallic_roughness_uv(float2 uv0, float2 uv1)
{
    float2 uv = (uint(prim.material_flags.y) & 2u) != 0u ? uv1 : uv0;
    return transform_uv(uv, prim.mr_uv_row0.xyz, prim.mr_uv_row1.xyz);
}

// Normal slot's uv-set selection (mask bit 4) and KHR_texture_transform.
float2 normal_uv(float2 uv0, float2 uv1)
{
    float2 uv = (uint(prim.material_flags.y) & 4u) != 0u ? uv1 : uv0;
    return transform_uv(uv, prim.normal_uv_row0.xyz, prim.normal_uv_row1.xyz);
}

// Emissive slot's uv-set selection (mask bit 8) and KHR_texture_transform.
float2 emissive_uv(float2 uv0, float2 uv1)
{
    float2 uv = (uint(prim.material_flags.y) & 8u) != 0u ? uv1 : uv0;
    return transform_uv(uv, prim.emissive_uv_row0.xyz, prim.emissive_uv_row1.xyz);
}

// Occlusion slot's uv-set selection (mask bit 16) and KHR_texture_transform; the C++ engine has no such slot.
float2 occlusion_uv(float2 uv0, float2 uv1)
{
    float2 uv = (uint(prim.material_flags.y) & 16u) != 0u ? uv1 : uv0;
    return transform_uv(uv, prim.occlusion_uv_row0.xyz, prim.occlusion_uv_row1.xyz);
}

[vk::binding(0, 0)] ConstantBuffer<PrimUniforms> prim;
[vk::binding(3, 0)] Texture2D<float4> baseColorTex;
[vk::binding(4, 0)] SamplerState baseColorSampler;
[vk::binding(5, 0)] Texture2D<float4> metalRoughTex;
[vk::binding(6, 0)] SamplerState metalRoughSampler;
[vk::binding(7, 0)] Texture2D<float4> normalTex;
[vk::binding(8, 0)] SamplerState normalSampler;
[vk::binding(9, 0)] Texture2D<float4> emissiveTex;
[vk::binding(10, 0)] SamplerState emissiveSampler;
[vk::binding(11, 0)] Texture2D<float4> occlusionTex;
[vk::binding(12, 0)] SamplerState occlusionSampler;
[vk::binding(13, 0)] StructuredBuffer<float4x4> jointMatrices;

// Which view a shadow pass draws: index.x is the cascade, or 3 for `face`'s, a punctual cube face's or the outline's.
struct ShadowView
{
    uint4 index;
    float4x4 face;
};

// Shares set 1 binding 0 with iblParams: the forward and shadow pipelines use different bind-group layouts.
[vk::binding(0, 1)] ConstantBuffer<ShadowView> shadowView;

float4x4 shadow_view_proj()
{
    uint view = shadowView.index.x;
    if (view == 1u) return frame.light_space_1;
    if (view == 2u) return frame.light_space_2;
    if (view == 3u) return shadowView.face;
    return frame.light_space;
}

// The deferred lighting pass's group 0 starts past the material's bindings, so no binding has two meanings.
[vk::binding(14, 0)] Texture2D<float4> gbufferNormal;
[vk::binding(15, 0)] Texture2D<float4> gbufferAlbedo;
[vk::binding(16, 0)] Texture2D<float4> gbufferMaterial;
[vk::binding(17, 0)] DepthTexture2D gbufferDepth;

struct DeferredUniforms
{
    float4x4 inv_view_proj;
    float4 reflections; // x: the roughness up to which a surface mirrors the picture
};
[vk::binding(18, 0)] ConstantBuffer<DeferredUniforms> deferredParams;
[vk::binding(19, 0)] Texture2D<float4> gbufferDielectric;
// fs_reflections has no shadow map, but reflection_levels.slang's nearest depths, from level 1 on, and the lit picture.
[vk::binding(21, 0)] Texture2D<float> nearestDepths;
[vk::binding(22, 0)] Texture2D<float4> litLevels;
// Beside jointMatrices, past the deferred pass's bindings.
[vk::binding(20, 0)] StructuredBuffer<SkinVertex> skinVertices;

// Rust's `BaseVertex` in the C++ engine's order, then the instance; an attribute's number is its location in the WGSL.
struct VsIn
{
    float3 position : ATTRIBUTE0;
    float3 normal : ATTRIBUTE1;
    float4 color : ATTRIBUTE2;
    float2 uv : ATTRIBUTE3;
    float4 tangent : ATTRIBUTE4;
    float2 uv1 : ATTRIBUTE5;
    float4 instance0 : ATTRIBUTE6;
    float4 instance1 : ATTRIBUTE7;
    float4 instance2 : ATTRIBUTE8;
    float4 instance3 : ATTRIBUTE9;
};

// All that an opaque caster's stream holds, Rust's `PositionVertex`, then the instance.
struct VsPositionIn
{
    float3 position : ATTRIBUTE0;
    float4 instance0 : ATTRIBUTE6;
    float4 instance1 : ATTRIBUTE7;
    float4 instance2 : ATTRIBUTE8;
    float4 instance3 : ATTRIBUTE9;
};

// Instance attributes are columns, while the Slang constructor takes rows.
float4x4 instance_matrix(float4 column0, float4 column1, float4 column2, float4 column3)
{
    return transpose(float4x4(column0, column1, column2, column3));
}

float4x4 skin_matrix(SkinVertex skin)
{
    if (!is_weighted(skin.weights)) return prim.model;
    uint4 j = uint4(skin.joints);
    return blend_joints(jointMatrices[j.x], jointMatrices[j.y], jointMatrices[j.z], jointMatrices[j.w], skin.weights);
}

// Where the passes that shade nothing need a vertex.
float4 world_position(float3 position, uint vertex, float4x4 instance)
{
    return mul(mul(instance, skin_matrix(skin_of(skinVertices, vertex))), float4(position, 1.0));
}

struct VsOut
{
    float4 svPosition : SV_Position;
    float3 worldNormal : TEXCOORD0;
    float2 uv : TEXCOORD1;
    float4 lightSpacePos : TEXCOORD2;
    float4 worldTangent : TEXCOORD3;
    float3 worldPosition : TEXCOORD4;
    // KHR_materials_volume's, in the world's units.
    float thickness : TEXCOORD5;
    float4 vertexColor : TEXCOORD6;
    float2 uv1 : TEXCOORD7;
};

[shader("vertex")]
VsOut vs_main(VsIn In, uint vertex : SV_VertexID)
{
    VsOut o;
    SkinVertex skin = skin_of(skinVertices, vertex);
    float4x4 instance = instance_matrix(In.instance0, In.instance1, In.instance2, In.instance3);
    float4x4 model = mul(instance, skin_matrix(skin));
    float4 worldPos = mul(model, float4(In.position, 1.0));
    o.svPosition = mul(frame.view_proj, worldPos);
    if (is_weighted(skin.weights))
    {
        o.worldNormal = posed_normal((float3x3)model, In.normal);
    }
    else
    {
        float3 nModel = mul(prim.normal_matrix, float4(In.normal, 0.0)).xyz;
        o.worldNormal = posed_normal((float3x3)instance, nModel);
    }
    o.worldTangent = posed_tangent((float3x3)model, In.tangent);
    o.uv = In.uv;
    o.lightSpacePos = mul(frame.light_space, worldPos);
    o.worldPosition = worldPos.xyz;
    o.thickness = prim.glass.z * pow(abs(determinant((float3x3)model)), 1.0 / 3.0);
    o.vertexColor = In.color;
    o.uv1 = In.uv1;
    return o;
}

// A wireframe's edge, where vs_main puts it; the faces are drawn with a depth bias, so they do not hide it.
[shader("vertex")]
float4 vs_wire(VsPositionIn In, uint vertex : SV_VertexID) : SV_Position
{
    float4x4 instance = instance_matrix(In.instance0, In.instance1, In.instance2, In.instance3);
    return mul(frame.view_proj, world_position(In.position, vertex, instance));
}

[shader("fragment")]
float4 fs_wire() : SV_Target
{
    return float4(debug_code(DEBUG_WIRE_EDGE), 1.0);
}

[shader("vertex")]
float4 vs_shadow(VsPositionIn In, uint vertex : SV_VertexID) : SV_Position
{
    float4x4 instance = instance_matrix(In.instance0, In.instance1, In.instance2, In.instance3);
    return mul(shadow_view_proj(), world_position(In.position, vertex, instance));
}

struct VsShadowMaskedOut
{
    float4 pos : SV_Position;
    float2 uv : TEXCOORD0;
    float alpha : TEXCOORD1;
};

[shader("vertex")]
VsShadowMaskedOut vs_shadow_masked(VsIn In, uint vertex : SV_VertexID)
{
    VsShadowMaskedOut o;
    float4x4 instance = instance_matrix(In.instance0, In.instance1, In.instance2, In.instance3);
    o.pos = mul(shadow_view_proj(), world_position(In.position, vertex, instance));
    o.uv = base_color_uv_select(In.uv, In.uv1);
    o.alpha = In.color.a;
    return o;
}

bool cut_out(VsShadowMaskedOut In)
{
    float2 uv = base_color_uv_rows(In.uv);
    float alpha = prim.base_color.a * baseColorTex.Sample(baseColorSampler, uv, 0).a * In.alpha;
    return alpha_masked_out(prim_alpha_mode(), alpha, prim.emissive_factor.w);
}

[shader("fragment")]
void fs_shadow_masked(VsShadowMaskedOut In)
{
    if (cut_out(In)) discard;
}

// The part an editor picked, white from the camera; outline.slang draws the line round it.
[shader("fragment")]
float4 fs_silhouette() : SV_Target
{
    return float4(1.0);
}

[shader("fragment")]
float4 fs_silhouette_masked(VsShadowMaskedOut In) : SV_Target
{
    if (cut_out(In)) discard;
    return float4(1.0);
}

// The material at a fragment, where fs_main and fs_gbuffer both start.
struct MaterialSample
{
    SurfacePoint surface;
    float alpha;
};

MaterialSample sample_material(VsOut In, bool isFrontFace)
{
    float2 baseUv = base_color_uv(In.uv, In.uv1);
    float2 mrUv = metallic_roughness_uv(In.uv, In.uv1);
    float2 normalUv = normal_uv(In.uv, In.uv1);
    float2 emissiveUv = emissive_uv(In.uv, In.uv1);
    float2 occlusionUv = occlusion_uv(In.uv, In.uv1);
    float bias = frame.ambient_occlusion.w;

    float4 baseSample = baseColorTex.SampleBias(baseColorSampler, baseUv, bias);
    float4 mrSample = metalRoughTex.SampleBias(metalRoughSampler, mrUv, bias);
    float4 normalSample = normalTex.SampleBias(normalSampler, normalUv, bias);
    float4 emissiveSample = emissiveTex.SampleBias(emissiveSampler, emissiveUv, bias);
    float4 occlusionSample = occlusionTex.SampleBias(occlusionSampler, occlusionUv, bias);

    float4 albedo = prim.base_color * baseSample * In.vertexColor;
    MaterialSample m;
    m.alpha = albedo.a;
    m.surface.position = In.worldPosition;
    m.surface.albedo = albedo.rgb;
    m.surface.metallic = material_metallic(prim.material_factors.x, mrSample.b);
    m.surface.dielectric = prim.dielectric;
    m.surface.roughness = material_roughness(prim.material_factors.y, mrSample.g);
    m.surface.occlusion = material_occlusion(prim.material_factors.z, occlusionSample.r);
    m.surface.emissive = prim.emissive_factor.rgb * emissiveSample.rgb;

    float3 v = normalize(frame.camera_position.xyz - In.worldPosition);
    // A fragment whose vertices all collapsed faces the camera; a zero tangent leaves the mapped normal at nGeom.
    float3 nGeom = normalize_or(In.worldNormal, v);
    float3 nTs = tangent_space_normal(normalSample.xyz, prim.material_factors.w);
    bool front = shows_front(isFrontFace, prim.material_flags.w > 0.5, nGeom, v);
    float3 n = apply_normal_map(nGeom, In.worldTangent, nTs, front);
    m.surface.n = n;
    float roughness = m.surface.roughness;
    m.surface.roughness = roughness_over_pixel(m.surface.roughness, ddx(n), ddy(n));
    m.surface.layers = material_layers(prim.lobes, prim.sheen, nGeom, In.worldTangent, front);
    // The file's roughness: light that goes through a wall is not turned with its normals over the pixel.
    lay_glass(m.surface.layers, float4(prim.glass.xy, In.thickness, prim.glass.w), prim.absorption, roughness, front);
    lay_film(m.surface.layers, prim.film);
    float3 coatNormal = m.surface.layers.coat_normal;
    m.surface.layers.coat_roughness =
        roughness_over_pixel(m.surface.layers.coat_roughness, ddx(coatNormal), ddy(coatNormal));
    return m;
}

[shader("fragment")]
float4 fs_main(VsOut In, bool isFrontFace : SV_IsFrontFace) : SV_Target
{
    MaterialSample m = sample_material(In, isFrontFace);
    if (alpha_masked_out(prim_alpha_mode(), m.alpha, prim.emissive_factor.w)) discard;
    bool unlit = prim.material_flags.x > 0.5;
    if (frame_debug_view() != DEBUG_VIEW_OFF)
    {
        SurfacePoint s = gbuffer_unpack(gbuffer_pack(m.surface, unlit), m.surface.position);
        // A BLEND surface shows whole wherever it shows at all: a mix of two values would be neither's.
        return float4(frame_debug_color(s), m.alpha > 0.0 ? 1.0 : 0.0);
    }
    float3 color = m.surface.albedo;
    bool transmissive = !unlit && m.surface.layers.transmission > 0.0;
    float2 energy = float2(0.0);
    if (!unlit)
        color = shade_surface(m.surface, In.svPosition, transmissive || prim_alpha_mode() == ALPHA_BLEND, energy);
    color = through_fog(color, m.surface.position);
    if (transmissive)
        color += light_through(m.surface, energy, In.svPosition);
    return float4(hdr_safe(color), m.alpha);
}

// SSAO's depth on the forward path, drawn before the forward pass shades: the opaque and MASK fragments fs_main keeps.
[shader("fragment")]
void fs_depth_prepass(VsOut In)
{
    float alpha = prim.base_color.a * baseColorTex.SampleBias(baseColorSampler, base_color_uv(In.uv, In.uv1),
                                                                  frame.ambient_occlusion.w).a
                  * In.vertexColor.a;
    if (alpha_masked_out(prim_alpha_mode(), alpha, prim.emissive_factor.w)) discard;
}

// gbuffer.slang's texels at their targets.
struct GBufferOut
{
    float4 normalMetallic : SV_Target0;
    float4 albedoOcclusion : SV_Target1;
    float4 roughnessEmissive : SV_Target2;
    float4 dielectric : SV_Target3;
};

[shader("fragment")]
GBufferOut fs_gbuffer(VsOut In, bool isFrontFace : SV_IsFrontFace)
{
    MaterialSample m = sample_material(In, isFrontFace);
    if (alpha_masked_out(prim_alpha_mode(), m.alpha, prim.emissive_factor.w)) discard;
    GBufferTexels t = gbuffer_pack(m.surface, prim.material_flags.x > 0.5);
    GBufferOut g;
    g.normalMetallic = t.normalMetallic;
    g.albedoOcclusion = t.albedoOcclusion;
    g.roughnessEmissive = t.roughnessEmissive;
    g.dielectric = t.dielectric;
    return g;
}

// Returned directly: a copy into a local struct makes Slang emit FullscreenVsOut with two @location(0), which Tint rejects.
[shader("vertex")]
FullscreenVsOut vs_deferred_lighting(uint vid : SV_VertexID)
{
    return fullscreen_vs(vid);
}

[shader("fragment")]
float4 fs_deferred_lighting(FullscreenVsOut In) : SV_Target
{
    int3 texel = int3(int2(In.svPosition.xy), 0);
    float depth = gbufferDepth.Load(texel);
    // Nothing was drawn here: the sky fills it after this pass, testing the same depth.
    if (depth <= FAR_DEPTH) discard;
    GBufferTexels t;
    t.normalMetallic = gbufferNormal.Load(texel);
    t.albedoOcclusion = gbufferAlbedo.Load(texel);
    float4 world = mul(deferredParams.inv_view_proj, float4(fullscreen_uv_to_ndc(In.uv), depth, 1.0));
    float3 position = world.xyz / world.w;
    if (frame_debug_view() != DEBUG_VIEW_OFF)
    {
        t.roughnessEmissive = gbufferMaterial.Load(texel);
        t.dielectric = gbufferDielectric.Load(texel);
        return float4(frame_debug_color(gbuffer_unpack(t, position)), 1.0);
    }
    float3 color = t.albedoOcclusion.rgb;
    if (!gbuffer_unlit(t.normalMetallic))
    {
        t.roughnessEmissive = gbufferMaterial.Load(texel);
        t.dielectric = gbufferDielectric.Load(texel);
        SurfacePoint surface = gbuffer_unpack(t, position);
        float2 energy;
        color = shade_surface(surface, float4(In.svPosition.xy, depth, 1.0), false, energy);
    }
    return float4(hdr_safe(through_fog(color, position)), 1.0);
}

struct PictureDepths : ISsrDepths
{
    float nearest(int2 texel, int level)
    {
        if (level == 0) return gbufferDepth.Load(int3(texel, 0));
        return nearestDepths.Load(int3(texel, level - 1));
    }
};

float3 world_at(float2 pixel, float depth, float2 size)
{
    float4 world = mul(deferredParams.inv_view_proj, float4(fullscreen_uv_to_ndc(pixel / size), depth, 1.0));
    return world.xyz / world.w;
}

// The lit picture where a surface mirrors it: what the ray meets there takes the place of the sky's reflection.
[shader("fragment")]
float4 fs_reflections(FullscreenVsOut In) : SV_Target
{
    int3 texel = int3(int2(In.svPosition.xy), 0);
    float depth = gbufferDepth.Load(texel);
    GBufferTexels t;
    t.normalMetallic = gbufferNormal.Load(texel);
    t.roughnessEmissive = gbufferMaterial.Load(texel);
    float share = ssr_roughness_share(t.roughnessEmissive.r, deferredParams.reflections.x);
    if (depth <= FAR_DEPTH || gbuffer_unlit(t.normalMetallic) || share <= 0.0) discard;
    t.albedoOcclusion = gbufferAlbedo.Load(texel);
    t.dielectric = gbufferDielectric.Load(texel);
    uint width, height, levels;
    gbufferDepth.GetDimensions(width, height);
    int2 pixels = int2(int(width), int(height));
    float2 size = float2(pixels);
    SurfacePoint s = gbuffer_unpack(t, world_at(In.svPosition.xy, depth, size));
    float3 v = normalize(frame.camera_position.xyz - s.position);
    float3 r = reflect(-v, s.n);

    nearestDepths.GetDimensions(0u, width, height, levels);
    PictureDepths depths;
    SsrRay ray = ssr_ray(mul(frame.view_proj, float4(s.position, 1.0)), mul(frame.view_proj, float4(r, 0.0)), pixels);
    float4 plane = ssr_plane(deferredParams.inv_view_proj, s.position, s.n);
    SsrHit hit = ssr_march(depths, pixels, int(levels) + 1, ray, plane, frame.ambient_occlusion.y, SSR_STEPS);
    if (hit.share <= 0.0) discard;
    int2 met = clamp(int2(floor(hit.place.xy)), int2(0, 0), pixels - 1);
    float3 facing = gbufferNormal.Load(int3(met, 0)).xyz;
    share *= hit.share * ssr_hit_share(hit.place.xy / size, dot(facing, -r));
    if (share <= 0.0) discard;

    float3 position = world_at(hit.place.xy, hit.place.z, size);
    float pixel = distance(world_at(hit.place.xy + float2(0.0, 1.0), hit.place.z, size), position);
    float level = ssr_level(s.roughness, distance(position, s.position), pixel);
    // Its alpha is the share of the lobe's width that the picture shows a surface in; the sky keeps the rest.
    float4 seen = litLevels.SampleLevel(iblSampler, hit.place.xy / size, level);
    MirroredSky sky = mirrored_sky(s, v, float4(In.svPosition.xy, depth, 1.0));
    float3 gained = share * s.occlusion * seen.rgb * sky.albedo;
    float3 lost = share * seen.a * sky.light;
    float3 lit = litLevels.Load(texel).rgb;
    // Both through the same fog, whose own light the difference drops.
    return float4(hdr_safe(lit + through_fog(gained, s.position) - through_fog(lost, s.position)), 1.0);
}
