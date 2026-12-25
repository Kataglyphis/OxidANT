import brdf;
import constants;
import surface_lighting;
import transmission;

// KHR_materials_iridescence: a film as thin as light is long, whose two faces mirror waves that meet again and colour each other.

// CIE XYZ of a white light as linear Rec. 709: each row sums to 1, so waves of no difference stay white.
static const float3 FILM_RED = float3(2.689655, -1.275862, -0.413793);
static const float3 FILM_GREEN = float3(-1.022108, 1.978287, 0.043821);
static const float3 FILM_BLUE = float3(0.061224, -0.224490, 1.163266);
// The brightest base a film is worked out over: a whole mirror has no index.
static const float FILM_BRIGHTEST_BASE = 0.9999;

// Adds a material's film row (kataglyphis_assets' MaterialLayers) to its layers: how much of it shows, its index, its nanometres.
void lay_film(inout SurfaceLayers layers, float4 film)
{
    layers.film = film.x;
    layers.film_ior = film.y;
    layers.film_thickness = film.z;
}

// The colour of white light's waves that meet `way` nanometres and a turn of `shift` apart: the cosine of that over the CIE curves,
// which count as Gaussians (Belcour and Barla 2017, whose numbers these are).
float3 film_colour(float way, float3 shift)
{
    float turn = 2.0 * PI * 1e-9 * way;
    float squared = turn * turn;
    float3 xyz = cos(float3(1.6810e6, 1.7953e6, 2.2084e6) * turn + shift) * exp(float3(-4.3278e9, -9.3046e9, -6.6121e9) * squared);
    // The red curve has a second hump.
    xyz.x = 0.846202 * xyz.x + 0.153798 * cos(2.2399e6 * turn + shift.x) * exp(-4.5282e9 * squared);
    return float3(dot(FILM_RED, xyz), dot(FILM_GREEN, xyz), dot(FILM_BLUE, xyz));
}

// What a film of `thickness` nanometres and index `ior` mirrors of each colour at `cosine`, over a base that mirrors `base` head on.
float3 film_mirrors(float3 base, float ior, float thickness, float cosine)
{
    // Without a thickness there is no film, so its index fades out to the air's.
    float index = lerp(1.0, ior, smoothstep(0.0, 0.03, thickness));
    float inside = sqrt(1.0 - (1.0 - cosine * cosine) / (index * index));
    float face = (index - 1.0) / (index + 1.0);
    float front = fresnel_schlick(cosine, float4(float3(face * face), 1.0)).r;
    float3 root = sqrt(clamp(base, float3(0.0), float3(FILM_BRIGHTEST_BASE)));
    float3 below = (float3(1.0) + root) / (float3(1.0) - root);
    float3 step = (below - index) / (below + index);
    float3 back = fresnel_schlick(inside, float4(step * step, 1.0));
    // A mirrored wave turns by half its length off what is denser: the film's front always, its back over a denser base.
    float3 shift = PI * (float3(1.0) + float3(below < float3(index)));
    float3 echo = min(front * back, float3(FILM_BRIGHTEST_BASE));
    float3 again = (1.0 - front) * (1.0 - front) * back / (float3(1.0) - echo);
    // The waves' mean, then the first two orders of their colours, which are all that light as wide as the eye's curves keeps.
    float way = 2.0 * index * thickness * inside;
    float3 swing = 2.0 * (again - float3(1.0 - front)) * sqrt(echo);
    return saturate(float3(front) + again + swing * film_colour(way, shift) + swing * sqrt(echo) * film_colour(2.0 * way, 2.0 * shift));
}

// Fills in what the base under the film mirrors as the viewer sees it, from its `reflectance` without one and layers_toward's layers.
void film_toward(inout SurfaceLayers layers, float4 reflectance, float3 n, float3 v)
{
    if (layers.film <= 0.0)
        return;
    // As dielectric_seen has it: from inside a body the angle outside decides, and past it all light turns back.
    bool inside = layers.transmission > 0.0 && layers.bend < 1.0;
    // Below a hundredth nothing but Schlick's rim is left, and dividing by what lies under it would only find rounding.
    float cosine = inside ? dot(n, layers.through) : clamp(dot(n, v), 0.01, 1.0);
    float3 mirrored = cosine > 0.0 ? film_mirrors(reflectance.rgb, layers.film_ior, layers.film_thickness, cosine) : float3(1.0);
    // Outside the lobe takes Schlick's curve, so it gets the one through the film's value here.
    float grazing = inside ? 0.0 : pow(1.0 - cosine, 5.0);
    float3 facing = saturate((mirrored - grazing) / (1.0 - grazing));
    layers.film_seen = float4(facing, inside ? max(facing.r, max(facing.g, facing.b)) : 1.0);
}

// `reflectance` under the film, as far as that shows.
float4 filmed(float4 reflectance, SurfaceLayers layers)
{
    return lerp(reflectance, layers.film_seen, layers.film);
}

// What the base reflects towards the viewer: from inside its body as dielectric_seen has it, and under its film.
float4 reflectance_toward(inout SurfaceLayers layers, float3 albedo, float metallic, float4 dielectric, float3 n, float3 v)
{
    film_toward(layers, surface_reflectance(albedo, metallic, dielectric), n, v);
    return filmed(surface_reflectance(albedo, metallic, dielectric_seen(dielectric, layers, n)), layers);
}
