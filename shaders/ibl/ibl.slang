import aces;
import constants;
import fullscreen;
import sky_view;
import sun_mask;

// The split-sum IBL precompute both renderers bake: ibl.wgsl is generated from this file, the C++ SPIR-V too.

// Each tap reads the mip matching its patch: 2048 taps stay within 0.2% of 8192 (median) at a quarter of the cost.
static const uint IRRADIANCE_PHI_STEPS = 64u;
static const uint IRRADIANCE_THETA_STEPS = 32u;

// Most bilinear taps per cube texel side: an 8K panorama has 16 texels per cube texel, and one tap drops a small sun.
static const uint MAX_EQUIRECT_TAPS = 16u;

struct IblParams
{
    float4 face_roughness_samples_mip; // x: face, y: roughness, z: samples, w: mip
    float4 source_resolution; // x: source texels a side, y: 1 leaves out the sun fs_find_sun found
};
[vk::binding(0, 0)] ConstantBuffer<IblParams> params;
// The panorama, or the computed sky's table for fs_sky_view_to_cube.
[vk::binding(1, 0)] Texture2D<float4> srcImage;
[vk::binding(2, 0)] TextureCube<float4> srcCube;
[vk::binding(3, 0)] SamplerState srcSampler;
// fs_find_sun's 2x1 result: the sun's direction, then the ring's radiance.
[vk::binding(4, 0)] Texture2D<float4> sunMask;

// fullscreen_vs's uv puts (0, 0) on the target's top-left texel on both targets, so faces and the LUT never mirror.
[shader("vertex")]
FullscreenVsOut vs_fullscreen(uint vid : SV_VertexID)
{
    return fullscreen_vs(vid);
}

// The C++ renderer's SPIR-V entry: SV_VertexID subtracts BaseVertex, which needs draw parameters a Raspberry Pi 5's v3dv lacks.
[shader("vertex")]
FullscreenVsOut vs_vulkan_fullscreen(uint vid : SV_VulkanVertexID)
{
    return fullscreen_vs(vid);
}

float3 cube_direction(uint face, float2 uv)
{
    float a = 2.0 * uv.x - 1.0;
    float b = 1.0 - 2.0 * uv.y;
    float3 dir;
    switch (face)
    {
        case 0u: dir = float3(1.0, b, -a); break;
        case 1u: dir = float3(-1.0, b, a); break;
        case 2u: dir = float3(a, 1.0, -b); break;
        case 3u: dir = float3(a, -1.0, b); break;
        case 4u: dir = float3(a, b, 1.0); break;
        default: dir = float3(-a, b, -1.0); break;
    }
    return normalize(dir);
}

float2 equirect_uv(float3 dir)
{
    float longitude = atan2(dir.z, dir.x);
    float latitude = asin(clamp(dir.y, -1.0, 1.0));
    return float2(longitude / (2.0 * PI) + 0.5, 0.5 - latitude / PI);
}

// Manual bilinear Load: the source is bound non-filterable (no FLOAT32_FILTERABLE), and longitude must wrap.
float3 sample_equirect(float3 dir)
{
    uint dimsX, dimsY;
    srcImage.GetDimensions(dimsX, dimsY);
    int2 dims = int2(int(dimsX), int(dimsY));
    float2 texel = equirect_uv(dir) * float2(dims) - 0.5;
    float2 base = floor(texel);
    float2 frac = texel - base;

    int x0 = int(base.x);
    int y0 = int(base.y);
    int xa = ((x0 % dims.x) + dims.x) % dims.x;
    int xb = (((x0 + 1) % dims.x) + dims.x) % dims.x;
    int ya = clamp(y0, 0, dims.y - 1);
    int yb = clamp(y0 + 1, 0, dims.y - 1);

    float3 c00 = srcImage.Load(int3(xa, ya, 0)).rgb;
    float3 c10 = srcImage.Load(int3(xb, ya, 0)).rgb;
    float3 c01 = srcImage.Load(int3(xa, yb, 0)).rgb;
    float3 c11 = srcImage.Load(int3(xb, yb, 0)).rgb;
    return lerp(lerp(c00, c10, frac.x), lerp(c01, c11, frac.x), frac.y);
}

// The sun a bake leaves out; the first environment pass, which the search reads, leaves out none.
SunMask baked_sun_mask()
{
    SunMask mask;
    mask.dir = sunMask.Load(int3(0, 0, 0)).xyz * params.source_resolution.y;
    mask.ring = sunMask.Load(int3(1, 0, 0)).rgb;
    return mask;
}

[shader("fragment")]
float4 fs_equirect_to_cube(FullscreenVsOut In) : SV_Target
{
    uint face = uint(params.face_roughness_samples_mip.x);
    SunMask mask = baked_sun_mask();
    float2 texel = fwidth(In.uv);
    // Taps under one panorama texel apart: a face-centre cube texel spans about 5 of them per 4 on average.
    uint taps = clamp(uint(ceil(0.5 * params.source_resolution.x * texel.x)), 1u, MAX_EQUIRECT_TAPS);
    float3 sum = float3(0.0);
    for (uint y = 0u; y < taps; y++)
    {
        for (uint x = 0u; x < taps; x++)
        {
            float2 offset = (float2(float(x), float(y)) + 0.5) / float(taps) - 0.5;
            float3 dir = cube_direction(face, In.uv + offset * texel);
            sum += sun_masked(sample_equirect(dir), dir, mask);
        }
    }
    return float4(sum / float(taps * taps), 1.0);
}

// The drawn skybox's radiance as sky.slang untonemaps it, a tap per texel: an inverted average dims a small sun.
[shader("fragment")]
float4 fs_skybox_to_cube(FullscreenVsOut In) : SV_Target
{
    uint face = uint(params.face_roughness_samples_mip.x);
    SunMask mask = baked_sun_mask();
    float2 texel = fwidth(In.uv);
    uint taps = clamp(uint(ceil(params.source_resolution.x * texel.x)), 1u, MAX_EQUIRECT_TAPS);
    float3 sum = float3(0.0);
    for (uint y = 0u; y < taps; y++)
    {
        for (uint x = 0u; x < taps; x++)
        {
            float2 offset = (float2(float(x), float(y)) + 0.5) / float(taps) - 0.5;
            float3 dir = cube_direction(face, In.uv + offset * texel);
            sum += sun_masked(aces_tonemap_inverse(srcCube.SampleLevel(srcSampler, dir, 0.0).rgb), dir, mask);
        }
    }
    return float4(sum / float(taps * taps), 1.0);
}

struct SkyViewSource : ISkyViewTexels
{
    float3 texel(int2 at)
    {
        return srcImage.Load(int3(at, 0)).rgb;
    }
};

// The computed sky with its sun towards +X; the disk is not in its table, so the directional Sun alone lights with it.
[shader("fragment")]
float4 fs_sky_view_to_cube(FullscreenVsOut In) : SV_Target
{
    SkyViewSource texels;
    float3 dir = cube_direction(uint(params.face_roughness_samples_mip.x), In.uv);
    return float4(sky_view_radiance(texels, dir, float3(1.0, 0.0, 0.0)), 1.0);
}

// The unmasked environment's mips as find_sun reads them.
struct EnvironmentMips : ISkyRadiance
{
    float3 radiance(float3 dir, float lod)
    {
        return srcCube.SampleLevel(srcSampler, dir, lod).rgb;
    }
};

// A 2x1 target: both texels run the one search, texel 0 keeps its direction and texel 1 its ring.
[shader("fragment")]
float4 fs_find_sun(FullscreenVsOut In) : SV_Target
{
    EnvironmentMips environment;
    SunMask mask = find_sun(environment);
    return In.uv.x < 0.5 ? float4(mask.dir, 0.0) : float4(mask.ring, 0.0);
}

// A texel sits on the corner of its four parents, so one bilinear tap is their box average.
[shader("fragment")]
float4 fs_downsample_cube(FullscreenVsOut In) : SV_Target
{
    float3 dir = cube_direction(uint(params.face_roughness_samples_mip.x), In.uv);
    return srcCube.SampleLevel(srcSampler, dir, params.face_roughness_samples_mip.w);
}

[shader("fragment")]
float4 fs_irradiance(FullscreenVsOut In) : SV_Target
{
    float3 dir = cube_direction(uint(params.face_roughness_samples_mip.x), In.uv);
    float3 up = abs(dir.y) < 0.999 ? float3(0.0, 1.0, 0.0) : float3(1.0, 0.0, 0.0);
    float3 right = normalize(cross(up, dir));
    up = cross(dir, right);
    float3 irradiance = float3(0.0);
    float weightSum = 0.0;
    // A tap stands for its patch of the hemisphere, so it reads the mip whose texels match that patch.
    float texelSolidAngle = 4.0 * PI / (6.0 * params.source_resolution.x * params.source_resolution.x);
    float patchSolidAngle = (2.0 * PI / float(IRRADIANCE_PHI_STEPS)) * (0.5 * PI / float(IRRADIANCE_THETA_STEPS));
    for (uint phi_i = 0u; phi_i < IRRADIANCE_PHI_STEPS; phi_i++)
    {
        float phi = 2.0 * PI * (float(phi_i) + 0.5) / float(IRRADIANCE_PHI_STEPS);
        for (uint theta_i = 0u; theta_i < IRRADIANCE_THETA_STEPS; theta_i++)
        {
            float theta = 0.5 * PI * (float(theta_i) + 0.5) / float(IRRADIANCE_THETA_STEPS);
            float3 tangent = float3(sin(theta) * cos(phi), sin(theta) * sin(phi), cos(theta));
            float3 sampleDir = tangent.x * right + tangent.y * up + tangent.z * dir;
            float lod = max(0.5 * log2(patchSolidAngle * sin(theta) / texelSolidAngle) + 1.0, 0.0);
            float weight = cos(theta) * sin(theta);
            irradiance += srcCube.SampleLevel(srcSampler, sampleDir, lod).rgb * weight;
            weightSum += weight;
        }
    }
    // The weights' own sum, not their integral, so a uniform sky stays exact on the coarse grid.
    return float4(irradiance / weightSum, 1.0);
}

// Van der Corput radical inverse, base 2.
float radical_inverse_vdc(uint bits_in)
{
    uint bits = bits_in;
    bits = (bits << 16u) | (bits >> 16u);
    bits = ((bits & 0x55555555u) << 1u) | ((bits & 0xAAAAAAAAu) >> 1u);
    bits = ((bits & 0x33333333u) << 2u) | ((bits & 0xCCCCCCCCu) >> 2u);
    bits = ((bits & 0x0F0F0F0Fu) << 4u) | ((bits & 0xF0F0F0F0u) >> 4u);
    bits = ((bits & 0x00FF00FFu) << 8u) | ((bits & 0xFF00FF00u) >> 8u);
    return float(bits) * 2.3283064365386963e-10;
}

float2 hammersley(uint i, uint count)
{
    return float2(float(i) / float(count), radical_inverse_vdc(i));
}

// GGX/Trowbridge-Reitz importance sample around `normal`.
float3 importance_sample_ggx(float2 xi, float3 normal, float roughness)
{
    float a = roughness * roughness;
    float phi = 2.0 * PI * xi.x;
    // Both clamps matter: near roughness 0 the ratio rounds above 1 and sqrt(-epsilon) NaNs drop samples.
    float cosTheta = sqrt(clamp((1.0 - xi.y) / (1.0 + (a * a - 1.0) * xi.y), 0.0, 1.0));
    float sinTheta = sqrt(max(1.0 - cosTheta * cosTheta, 0.0));
    float3 halfLocal = float3(sinTheta * cos(phi), sinTheta * sin(phi), cosTheta);

    float3 up = abs(normal.z) < 0.999 ? float3(0.0, 0.0, 1.0) : float3(0.0, 1.0, 0.0);
    float3 tangent = normalize(cross(up, normal));
    float3 bitangent = cross(normal, tangent);
    return normalize(halfLocal.x * tangent + halfLocal.y * bitangent + halfLocal.z * normal);
}

float distribution_ggx(float nDotH, float roughness)
{
    float a = roughness * roughness;
    float a2 = a * a;
    float denom = nDotH * nDotH * (a2 - 1.0) + 1.0;
    return a2 / max(PI * denom * denom, 1e-6);
}

// Prefiltered specular for one roughness mip, under the split-sum N = V = R simplification.
[shader("fragment")]
float4 fs_prefilter(FullscreenVsOut In) : SV_Target
{
    float3 normal = cube_direction(uint(params.face_roughness_samples_mip.x), In.uv);
    float roughness = params.face_roughness_samples_mip.y;
    uint sampleCount = uint(params.face_roughness_samples_mip.z);
    float resolution = params.source_resolution.x;

    // At roughness 0 importance sampling degenerates to identical taps; this is the exact answer.
    if (roughness <= 0.0)
    {
        return srcCube.SampleLevel(srcSampler, normal, 0.0);
    }

    float3 color = float3(0.0);
    float totalWeight = 0.0;
    for (uint i = 0u; i < sampleCount; i++)
    {
        float2 xi = hammersley(i, sampleCount);
        float3 halfVector = importance_sample_ggx(xi, normal, roughness);
        float3 sampleDir = normalize(2.0 * dot(normal, halfVector) * halfVector - normal);
        float nDotL = dot(normal, sampleDir);
        if (nDotL > 0.0)
        {
            // Krivanek/Colbert mip selection prevents fireflies; with V = N the pdf collapses to D / 4.
            float nDotH = max(dot(normal, halfVector), 0.0);
            float pdf = distribution_ggx(nDotH, roughness) * 0.25 + 1e-4;
            float texelSolidAngle = 4.0 * PI / (6.0 * resolution * resolution);
            float sampleSolidAngle = 1.0 / (float(sampleCount) * pdf);
            float mip = max(0.5 * log2(sampleSolidAngle / texelSolidAngle), 0.0);

            color += srcCube.SampleLevel(srcSampler, sampleDir, mip).rgb * nDotL;
            totalWeight += nDotL;
        }
    }
    return float4(color / max(totalWeight, 1e-4), 1.0);
}

static const uint BRDF_SAMPLE_COUNT = 1024u;

[shader("fragment")]
float4 fs_brdf_lut(FullscreenVsOut In) : SV_Target
{
    float2 uv = In.uv;
    float nDotV = uv.x;
    float roughness = uv.y;
    float3 v = float3(sqrt(1.0 - nDotV * nDotV), 0.0, nDotV);
    float3 normal = float3(0.0, 0.0, 1.0);
    float2 result = float2(0.0);
    for (uint i = 0u; i < BRDF_SAMPLE_COUNT; i++)
    {
        float2 xi = hammersley(i, BRDF_SAMPLE_COUNT);
        float3 halfVector = importance_sample_ggx(xi, normal, roughness);
        float3 light = normalize(2.0 * dot(v, halfVector) * halfVector - v);
        float nDotL = max(light.z, 0.0);
        if (nDotL > 0.0)
        {
            float nDotH = max(halfVector.z, 0.0);
            float vDotH = max(dot(v, halfVector), 0.0);
            float g = geometry_smith_ibl(max(nDotV, 1e-4), nDotL, roughness);
            float gVis = (g * vDotH) / max(nDotH * max(nDotV, 1e-4), 1e-6);
            // Fresnel as (1 - fc) * F0 + fc splits the integral into an F0 scale and a bias.
            float fc = pow(1.0 - vDotH, 5.0);
            result += float2((1.0 - fc) * gVis, fc * gVis);
        }
    }
    return float4(result / float(BRDF_SAMPLE_COUNT), 0.0, 1.0);
}

float geometry_smith_ibl(float nDotV, float nDotL, float roughness)
{
    float k = (roughness * roughness) / 2.0;
    float gv = nDotV / max(nDotV * (1.0 - k) + k, 1e-4);
    float gl = nDotL / max(nDotL * (1.0 - k) + k, 1e-4);
    return gv * gl;
}