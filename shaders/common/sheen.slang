import constants;

// KHR_materials_sheen's lobe: fibres that stand off a cloth, by Charlie's distribution (Estevez and Kulla, 2017).

// How densely the fibres' microfacets lie `n_dot_h` off the normal.
float sheen_distribution(float n_dot_h, float roughness)
{
    float power = 1.0 / (roughness * roughness);
    return (2.0 + power) * pow(max(1.0 - n_dot_h * n_dot_h, 1e-7), 0.5 * power) / (2.0 * PI);
}

// The extension's fit to how much the fibres hide one another towards a direction at `cosine` to the normal.
float sheen_hiding(float cosine, float roughness)
{
    float smoothness = 1.0 - roughness * roughness;
    float t = smoothness * smoothness;
    float a = lerp(21.5473, 25.3245, t);
    float b = lerp(3.82987, 3.32435, t);
    float c = lerp(0.19823, 0.16801, t);
    float d = lerp(-1.97760, -1.27393, t);
    float e = lerp(-4.32054, -4.85967, t);
    float x = clamp(cosine, 1e-4, 1.0);
    float near = x < 0.5 ? x : 1.0 - x;
    float curve = a / (1.0 + b * pow(max(near, 1e-7), c)) + d * near + e;
    if (x < 0.5)
        return exp(curve);
    return exp(2.0 * (a / (1.0 + b * pow(0.5, c)) + d * 0.5 + e) - curve);
}

// f n.l of a white sheen.
float sheen_lobe(float3 n, float3 v, float3 l, float roughness)
{
    float n_dot_l = dot(n, l);
    if (n_dot_l <= 0.0)
        return 0.0;
    float n_dot_v = max(dot(n, v), 1e-4);
    float hiding = 1.0 + sheen_hiding(n_dot_v, roughness) + sheen_hiding(n_dot_l, roughness);
    return sheen_distribution(saturate(dot(n, normalize(v + l))), roughness) / (hiding * 4.0 * n_dot_v);
}

// What a white sheen returns of a uniform sky: sheen_lobe's integral within 0.012, but too much below an n.v of 0.02.
float sheen_energy(float n_dot_v, float roughness)
{
    float u = 2.0 * sqrt(clamp(n_dot_v, 1e-4, 1.0)) - 1.0;
    float w = 2.7 * sqrt(clamp(roughness, MIN_SHEEN_ROUGHNESS, 1.0)) - 1.7;
    float4 c = float4(0.6205, 1.22595, 0.19793, -0.2126);
    c = c * w + float4(-1.14409, -2.02662, -1.08437, -0.11654);
    c = c * w + float4(0.33842, 1.52066, 1.5649, 0.45194);
    c = c * w + float4(0.02774, -1.88762, -1.37972, -0.24627);
    c = c * w + float4(0.67766, 2.00546, 1.42707, 0.49435);
    c = c * w + float4(-1.1347, -1.70413, -0.94464, -0.43809);
    return exp(dot(c, float4(1.0, u, u * u, u * u * u)));
}
