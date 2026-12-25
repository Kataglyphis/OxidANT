// Both path tracers' estimator: the sampler, Russian roulette and the bounce over both lobes; target-independent, the C++ kernel imports it too.

import brdf;
import constants;

// One path's numbers, dimension by dimension: each pair of dimensions is a scrambled Sobol (0,2) sequence over the pixel's samples.
struct PathRng
{
    // The pixel's own scramble, so neighbours draw unrelated numbers.
    uint seed;
    // The sample among the pixel's: any first 2^m of them stratify every pair.
    uint index;
    // The next number's dimension.
    uint dimension;
};

// PCG's output permutation (pcg_output_rxs_mxs_32_32) as a hash.
uint mix_bits(uint x)
{
    uint state = x * 747796405u + 2891336453u;
    uint word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

// Owen's nested uniform scramble: each bit flips by a hash of the bits above it (Laine and Karras 2011, Vegdahl's constants).
uint owen_scramble(uint x, uint seed)
{
    x = reversebits(x);
    x ^= x * 0x3d20adeau;
    x += seed;
    x *= (seed >> 16u) | 1u;
    x ^= x * 0x05526c56u;
    x ^= x * 0x53a22864u;
    return reversebits(x);
}

// Sobol's second dimension at `index`, its Pascal matrix applied a power of two at a time; the first is reversebits.
uint sobol_second(uint index)
{
    uint x = reversebits(index);
    x ^= x << 16u;
    x ^= (x & 0x00ff00ffu) << 8u;
    x ^= (x & 0x0f0f0f0fu) << 4u;
    x ^= (x & 0x33333333u) << 2u;
    x ^= (x & 0x55555555u) << 1u;
    return x;
}

// A pixel's sampler at its sample `stream`.
PathRng path_rng_seed(uint pixel_index, uint stream)
{
    PathRng rng = { mix_bits(pixel_index), stream, 0u };
    return rng;
}

// The next number in [0, 1]; shuffling the index per pair keeps the pairs independent (Burley 2020).
float rng_next(inout PathRng rng)
{
    uint pair = mix_bits(rng.seed ^ mix_bits(rng.dimension >> 1u));
    uint index = owen_scramble(rng.index, pair);
    bool second = (rng.dimension & 1u) != 0u;
    uint bits = second ? sobol_second(index) : reversebits(index);
    rng.dimension += 1u;
    return float(owen_scramble(bits, mix_bits(pair ^ (second ? 2u : 1u)))) / 4294967295.0;
}

// The next two numbers as one stratified pair, whatever was drawn before.
float2 rng_next_pair(inout PathRng rng)
{
    rng.dimension += rng.dimension & 1u;
    float x = rng_next(rng);
    return float2(x, rng_next(rng));
}

// One of `count` things alike by a uniform number, which may be 1.
uint drawn_index(float u, uint count)
{
    return min(uint(u * float(count)), count - 1u);
}

// Russian roulette from the fourth segment, survival in [0.05, 0.95]; the 1/survival reweight keeps it unbiased.
bool russian_roulette_survives(uint bounce, inout float3 throughput, inout PathRng rng)
{
    if (bounce < 3u)
        return true;
    float survival = clamp(max(throughput.r, max(throughput.g, throughput.b)), 0.05, 0.95);
    if (rng_next(rng) > survival)
        return false;
    throughput /= survival;
    return true;
}

// Unit t and b completing n to a right-handed frame, without a branch on n (Duff et al. 2017).
void orthonormal_basis(float3 n, out float3 t, out float3 b)
{
    float s = n.z >= 0.0 ? 1.0 : -1.0;
    float a = -1.0 / (s + n.z);
    float c = n.x * n.y * a;
    t = float3(1.0 + s * n.x * n.x * a, s * c, -s * n.x);
    b = float3(c, s + n.y * n.y * a, -n.y);
}

// Cosine-weighted, not unit: a random unit-sphere point around the normal tip (RTIOW 8.5); landing on -n leaves n.
float3 cosine_direction(float3 n, float2 u)
{
    float theta = 2.0 * PI * u.x;
    float z = 2.0 * u.y - 1.0;
    float r = sqrt(max(1.0 - z * z, 0.0));
    float3 direction = n + float3(r * cos(theta), r * sin(theta), z);
    return dot(direction, direction) < 1e-8 ? n : direction;
}

// A GGX microfacet normal visible from v (Heitz 2018), in the frame where n is +z; alpha is distribution_ggx's.
float3 sample_ggx_visible_normal(float3 v, float alpha, float2 u)
{
    float3 vh = normalize(float3(alpha * v.x, alpha * v.y, v.z));
    float length_squared = vh.x * vh.x + vh.y * vh.y;
    float3 t1 = length_squared > 0.0 ? float3(-vh.y, vh.x, 0.0) / sqrt(length_squared) : float3(1.0, 0.0, 0.0);
    float3 t2 = cross(vh, t1);
    float r = sqrt(u.x);
    float phi = 2.0 * PI * u.y;
    float p1 = r * cos(phi);
    float p2 = r * sin(phi);
    float s = 0.5 * (1.0 + vh.z);
    p2 = (1.0 - s) * sqrt(max(1.0 - p1 * p1, 0.0)) + s * p2;
    float3 nh = p1 * t1 + p2 * t2 + sqrt(max(1.0 - p1 * p1 - p2 * p2, 0.0)) * vh;
    return normalize(float3(alpha * nh.x, alpha * nh.y, max(nh.z, 1e-6)));
}

// Density of the direction sample_ggx_visible_normal reflects to: D(h) G1(v) / (4 n.v), exact GGX and Smith G1.
float ggx_visible_normal_pdf(float n_dot_v, float n_dot_h, float alpha)
{
    float a2 = alpha * alpha;
    float d = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    // Unfloored, unlike distribution_ggx: the density must be the one the sampler draws.
    float ndf = a2 / (PI * d * d);
    float g1 = 2.0 * n_dot_v / (n_dot_v + sqrt(a2 + (1.0 - a2) * n_dot_v * n_dot_v));
    return ndf * g1 / (4.0 * n_dot_v);
}

// Chance to sample the GGX lobe: its Fresnel share at n.v; the floor keeps a white dielectric's highlight sampled.
float specular_lobe_probability(float3 albedo, float metallic, float4 reflectance, float n_dot_v)
{
    const float3 LUMA = float3(0.2126, 0.7152, 0.0722);
    float3 fresnel = fresnel_schlick(n_dot_v, reflectance);
    float specular = dot(fresnel, LUMA);
    float diffuse = dot((float3(1.0) - fresnel) * (1.0 - metallic) * albedo, LUMA);
    return clamp(specular / max(specular + diffuse, 1e-6), 0.1, 1.0);
}

// How much a sample counts that another technique could have drawn too (Veach's power heuristic); 1 if none could.
float power_heuristic(float pdf, float other)
{
    if (other <= 0.0)
        return 1.0;
    // By the larger one, or the square of a small light's density overflows.
    float largest = max(pdf, other);
    float a = pdf / largest;
    float b = other / largest;
    return a * a / (a * a + b * b);
}

// The next segment: its direction, weight f n.l / pdf and density per steradian; a zero weight ends the path.
struct Bounce
{
    float3 direction;
    float3 weight;
    float pdf;
};

// The bounce that leaves along `direction`, of any length: what sample_bounce returns when it draws it.
Bounce bounce_towards(float3 direction, float3 n, float3 face_normal, float3 v, float3 albedo, float metallic, float roughness,
    float4 reflectance, float2 energy)
{
    Bounce o;
    o.direction = normalize(direction);
    o.weight = float3(0.0);
    o.pdf = 0.0;
    float n_dot_l = dot(n, o.direction);
    // Below either surface ends the path: past the face normal, a tilted map would leak light through it.
    if (n_dot_l <= 0.0 || dot(face_normal, o.direction) <= 0.0)
        return o;
    float n_dot_v = max(dot(n, v), 1e-4);
    float specular = specular_lobe_probability(albedo, metallic, reflectance, n_dot_v);
    float n_dot_h = max(dot(n, normalize(v + o.direction)), 0.0);
    float alpha = roughness * roughness;
    o.pdf = specular * ggx_visible_normal_pdf(n_dot_v, n_dot_h, alpha) + (1.0 - specular) * n_dot_l / PI;
    o.weight = brdf_sampled(n, v, o.direction, albedo, metallic, roughness, reflectance, energy) / max(o.pdf, 1e-6);
    return o;
}

// One-sample MIS over the GGX and Lambert lobes; the weight takes brdf_sampled's f n.l, NEE and raster brdf_direct's.
Bounce sample_bounce(float3 n, float3 face_normal, float3 v, float3 albedo, float metallic, float roughness, float4 reflectance,
    float2 energy, inout PathRng rng)
{
    float n_dot_v = max(dot(n, v), 1e-4);
    float specular = specular_lobe_probability(albedo, metallic, reflectance, n_dot_v);
    float alpha = roughness * roughness;
    float3 t;
    float3 b;
    orthonormal_basis(n, t, b);
    float3 direction;
    // One pair picks the lobe and the direction in it, so each lobe's share of the samples stays stratified.
    float2 u = rng_next_pair(rng);
    bool glossy = u.x < specular;
    u.x = glossy ? u.x / specular : (u.x - specular) / (1.0 - specular);
    if (glossy)
    {
        float3 local = float3(dot(v, t), dot(v, b), dot(v, n));
        float3 h = sample_ggx_visible_normal(local, alpha, u);
        direction = reflect(-v, h.x * t + h.y * b + h.z * n);
    }
    else
        direction = cosine_direction(n, u);
    return bounce_towards(direction, n, face_normal, v, albedo, metallic, roughness, reflectance, energy);
}
