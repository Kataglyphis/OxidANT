import brdf;
import constants;
import path_estimator;

// KHR_materials_anisotropy's lobe: brdf.slang's GGX stretched one way. In its frame x runs along it, z is the normal.

// The GGX widths along and across the stretch.
float2 stretched_alpha(float roughness, float strength)
{
    float r = max(roughness, MIN_ROUGHNESS);
    float across = r * r;
    return float2(lerp(across, 1.0, strength * strength), across);
}

// A world direction in the frame of a normal and a stretch at right angles to it.
float3 stretched_frame(float3 n, float3 stretch, float3 direction)
{
    return float3(dot(direction, stretch), dot(direction, cross(n, stretch)), dot(direction, n));
}

float stretched_distribution(float3 h, float2 alpha)
{
    float2 slope = h.xy / alpha;
    float d = dot(slope, slope) + h.z * h.z;
    return 1.0 / (PI * alpha.x * alpha.y * d * d);
}

// The roughness an even lobe as wide as this one towards `direction` has; along the normal, the mean of both widths.
float stretched_roughness(float3 direction, float2 alpha)
{
    float2 squares = direction.xy * direction.xy;
    float aside = squares.x + squares.y;
    float wide = aside > 1e-12 ? dot(alpha * alpha, squares) / aside : alpha.x * alpha.y;
    return sqrt(sqrt(wide));
}

// geometry_smith_k's half for one direction, with the remap its own roughness gives.
float stretched_masking(float3 direction, float2 alpha, bool sampled)
{
    float roughness = stretched_roughness(direction, alpha);
    float k = sampled ? smith_k_sampled(roughness) : smith_k_analytic(roughness);
    float cosine = max(direction.z, 1e-4);
    return cosine / (cosine * (1.0 - k) + k);
}

// A microfacet normal visible from v: sample_ggx_visible_normal where both widths are 1, then stretched back.
float3 stretched_normal(float3 v, float2 alpha, float2 u)
{
    float3 h = sample_ggx_visible_normal(normalize(float3(alpha * v.xy, v.z)), 1.0, u);
    return normalize(float3(alpha * h.xy, h.z));
}

// ggx_visible_normal_pdf of the direction stretched_normal's h reflects v to.
float stretched_pdf(float3 v, float3 h, float2 alpha)
{
    float2 aside = alpha * v.xy;
    float n_dot_v = max(v.z, 1e-4);
    return stretched_distribution(h, alpha) / (2.0 * (n_dot_v + sqrt(dot(aside, aside) + n_dot_v * n_dot_v)));
}

// ggx_energy of the stretched lobe, by 32 of its own samples: two widths and two angles are too many for a fit.
float2 stretched_energy(float3 v, float2 alpha)
{
    const uint SAMPLES = 32;
    float3 view = float3(v.xy, max(v.z, 1e-4));
    float2 kept = float2(0.0);
    for (uint i = 0u; i < SAMPLES; i++)
    {
        // A golden-angle spiral; this first turn leaves the least error: 1 % on average, 3.5 % at worst.
        float2 u = float2((float(i) + 0.5) / float(SAMPLES), frac(float(i) * 0.6180340 + 0.90625));
        float3 h = stretched_normal(view, alpha, u);
        float v_dot_h = dot(view, h);
        float3 l = 2.0 * v_dot_h * h - view;
        if (l.z <= 0.0)
            continue;
        float grazing = pow(clamp(1.0 - v_dot_h, 0.0, 1.0), 5.0);
        kept += stretched_masking(l, alpha, true) * float2(1.0 - grazing, grazing);
    }
    // The samples hold the exact masking towards the viewer, the lobe the remapped one.
    float2 aside = alpha * view.xy;
    float exact = 2.0 * view.z / (view.z + sqrt(dot(aside, aside) + view.z * view.z));
    return kept * (stretched_masking(view, alpha, true) / (exact * float(SAMPLES)));
}

// brdf_smith_k with the stretched lobe; energy is stretched_energy(v, alpha).
float3 stretched_brdf(float3 v, float3 l, float3 albedo, float metallic, float2 alpha, float4 reflectance, float3 radiance,
    float2 energy, bool sampled)
{
    if (l.z <= 0.0)
        return float3(0.0);
    float3 h = normalize(v + l);
    float masking = stretched_masking(v, alpha, sampled) * stretched_masking(l, alpha, sampled);
    float shape = stretched_distribution(h, alpha) * masking / max(4.0 * max(v.z, 1e-4) * l.z, 1e-6);
    float3 specular = multiscatter_gain(energy, reflectance) * fresnel_schlick(max(dot(h, v), 0.0), reflectance) * shape;
    float3 diffuse = saturate(float3(1.0) - specular_albedo(energy, reflectance)) * (1.0 - metallic) * lambert_diffuse(albedo);
    return (diffuse + specular) * radiance * l.z;
}

// The normal the sky's reflection takes in the lobe's place, bent as the extension proposes: a stretched one is a band.
float3 stretched_mirror_normal(float3 n, float3 v, float3 stretch, float roughness, float strength)
{
    float3 across = cross(n, stretch);
    float3 band = v - across * dot(across, v);
    // A viewer along the grooves sees them all alike.
    if (dot(band, band) < 1e-4)
        return n;
    float even = 1.0 - strength * (1.0 - roughness);
    even *= even;
    return normalize(lerp(normalize(band), n, even * even));
}
