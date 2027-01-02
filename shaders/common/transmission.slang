import brdf;
import constants;
import surface_lighting;

// Light that goes through a surface: KHR_materials_transmission's lobe, KHR_materials_volume's bending and its absorption.

// The density of a direction drawn through clear glass, whose light all goes one way: more than any other draw's.
static const float CLEAR_DENSITY = 1e12;
// A lobe narrower than this is clear glass's.
static const float CLEAR_ALPHA = 1e-4;

// Adds a material's glass and absorption rows (kataglyphis_assets' MaterialLayers) to its layers, front_face as they take it.
void lay_glass(inout SurfaceLayers layers, float4 glass, float4 absorption, float roughness, bool front_face)
{
    // A volume that nothing enters bends nothing, seen from either side.
    bool body = glass.x > 0.0 && glass.z > 0.0;
    layers.transmission = glass.x;
    layers.thickness = glass.z;
    layers.dispersion = body ? glass.w : 0.0;
    layers.bend = !body ? 1.0 : (front_face ? glass.y : 1.0 / glass.y);
    // Behind a body's far side lies the air again.
    layers.absorption = front_face ? absorption.rgb : float3(0.0);
    // A microfacet turns light it bends less than light it mirrors; a thin wall bends none, and its lobe is the mirrored one.
    float turned = body ? 0.5 * abs(1.0 - 1.0 / layers.bend) : 1.0;
    float alpha = roughness * roughness * turned;
    layers.through_alpha = roughness > MIN_ROUGHNESS && alpha > CLEAR_ALPHA ? alpha : 0.0;
}

// Leaves the glass as the light of one channel finds it, from red, which bends least, to blue; glass_toward has to follow.
void take_color(inout SurfaceLayers layers, uint channel)
{
    if (layers.dispersion <= 0.0)
        return;
    bool outside = layers.bend >= 1.0;
    float index = outside ? layers.bend : 1.0 / layers.bend;
    index = max(index + (float(channel) - 1.0) * (0.025 * layers.dispersion) * (index - 1.0), 1.0);
    layers.bend = outside ? index : 1.0 / index;
}

// The light of one channel alone, and of all three for any other number.
static const uint ALL_COLORS = 3u;

float3 only_color(uint channel)
{
    bool all_colors = channel >= ALL_COLORS;
    return float3(all_colors || channel == 0u ? 1.0 : 0.0, all_colors || channel == 1u ? 1.0 : 0.0,
        all_colors || channel == 2u ? 1.0 : 0.0);
}

// The channel that a path of this throughput goes on with through dispersing glass, each as often as it is bright.
uint drawn_color(float3 throughput, float u)
{
    float place = u * (throughput.r + throughput.g + throughput.b);
    return place < throughput.r ? 0u : (place < throughput.r + throughput.g ? 1u : 2u);
}

// Fills in the way back along which the light comes that goes straight through to the viewer; none past total reflection.
void glass_toward(inout SurfaceLayers layers, float3 n, float3 v)
{
    float cosine = max(dot(n, v), 1e-4);
    float eta = 1.0 / layers.bend;
    // In this order a thin wall's is the cosine's square to the last bit, and no grazing view is lost.
    float beyond = (1.0 - eta * eta) + eta * eta * cosine * cosine;
    layers.through = beyond > 0.0 ? normalize(v * eta + n * (sqrt(beyond) - eta * cosine)) : float3(0.0);
}

// Whether light along `l` goes through the surface and not off it.
bool goes_through(SurfaceLayers layers, float3 n, float3 l)
{
    return layers.transmission > 0.0 && dot(n, l) < 0.0;
}

// The dielectric's reflectance on the viewer's side: inside a body the angle outside decides, and past it all light turns back.
float4 dielectric_seen(float4 dielectric, SurfaceLayers layers, float3 n)
{
    if (layers.transmission <= 0.0 || layers.bend >= 1.0)
        return dielectric;
    float outside = dot(n, layers.through);
    if (outside <= 0.0)
        return float4(1.0);
    float3 mirrored = fresnel_schlick(outside, dielectric);
    return float4(mirrored, max(mirrored.r, max(mirrored.g, mirrored.b)));
}

// The share of each colour that goes through, tinted by the base colour: of what the diffuse lobe would take without it.
float3 through_share(float3 albedo, float metallic, float4 reflectance, float2 energy, SurfaceLayers layers)
{
    return saturate(float3(1.0) - specular_albedo(energy, reflectance)) * ((1.0 - metallic) * layers.transmission) * albedo;
}

// The density with which a microfacet visible from `u` mirrors it to `l`; it stays exact for lobes narrower than a float's cosine.
float narrow_mirror_density(float3 n, float3 u, float3 l, float alpha)
{
    float3 h = u + l;
    float size = dot(h, h);
    if (size < 1e-12 || dot(n, h) <= 0.0)
        return 0.0;
    h /= sqrt(size);
    float3 aside = cross(n, h);
    float n_dot_h = dot(n, h);
    float n_dot_u = max(dot(n, u), 1e-4);
    float a2 = alpha * alpha;
    float d = n_dot_h * n_dot_h * a2 + dot(aside, aside);
    float masked = 2.0 / (n_dot_u + sqrt(a2 + (1.0 - a2) * n_dot_u * n_dot_u));
    return a2 * masked / (4.0 * PI * d * d);
}

// f n.l of a white surface that lets all light through, and through_direction's density: light folded back up goes on down.
float through_density(SurfaceLayers layers, float3 n, float3 l)
{
    float down = -dot(n, l);
    if (down <= 0.0 || layers.through_alpha <= 0.0 || dot(n, layers.through) <= 0.0)
        return 0.0;
    return narrow_mirror_density(n, layers.through, l + 2.0 * down * n, layers.through_alpha)
           + narrow_mirror_density(n, layers.through, l, layers.through_alpha);
}

// What absorbs a ray's light once it goes on along `l` from the surface, where `medium` did before it.
float3 medium_along(SurfaceLayers layers, float3 n, float3 l, float3 medium)
{
    return goes_through(layers, n, l) && layers.thickness > 0.0 ? layers.absorption : medium;
}

// What a way of `length` inside a body leaves of the light (Beer and Lambert).
float3 body_left(float3 absorption, float length)
{
    return exp(-absorption * length);
}

// The mip of the picture behind that is as wide as the lobe there: `focal` in pixels, `beyond` how much of the way lies past it.
float behind_level(SurfaceLayers layers, float focal, float beyond)
{
    // Half of the lobe turns by less than twice its alpha; light that leaves a body bends once more, both ways at random.
    float spread = 2.0 * layers.through_alpha * (layers.thickness > 0.0 ? 1.41421356 * layers.bend : 1.0);
    // Half of what four taps of a level see lies within 0.83 of its texels.
    return log2(1.0 + 1.2 * focal * spread * saturate(beyond));
}
