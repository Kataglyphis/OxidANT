// Specular anti-aliasing (Tokuyoshi and Kaplanyan 2019): a highlight narrower than a pixel's own spread of normals sparkles.

// The variance of a pixel's normals per squared derivative: a Gaussian pixel of half a pixel's deviation.
static const float SPECULAR_AA_VARIANCE = 0.25;
// The most a lobe is widened, in squared alpha, so that a silhouette's steep normals do not turn it matte.
static const float SPECULAR_AA_LIMIT = 0.18;

// The roughness whose lobe also spans the normals within the pixel; `across` and `down` are the normal's screen derivatives.
float roughness_over_pixel(float roughness, float3 across, float3 down)
{
    float variance = SPECULAR_AA_VARIANCE * (dot(across, across) + dot(down, down));
    float alpha = roughness * roughness;
    return sqrt(sqrt(saturate(alpha * alpha + min(2.0 * variance, SPECULAR_AA_LIMIT))));
}
