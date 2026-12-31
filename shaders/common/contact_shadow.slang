// Shadows the cascades' texels are too coarse for: a short walk over the depth buffer from a surface towards the sun.

static const int CONTACT_STEPS = 12;
// How thick a caster is taken to be, as a share of the walk: the depth shows its front alone, and light passes behind it.
static const float CONTACT_THICKNESS = 0.25;
// The walk's last share, over which a caster fades out, so one that leaves its reach does not pop.
static const float CONTACT_FADE = 0.3;

// What the depth shows along the walk.
interface IContactDepth
{
    // How far behind the visible surface the walk is after the share `along` of it; negative before it or off the image.
    float buried(float along);
};

// The sun's share one sample of a walk of `reach` hides.
float contact_hidden(float buried, float reach, float along)
{
    if (buried <= 0.0 || buried >= CONTACT_THICKNESS * reach) return 0.0;
    return saturate((1.0 - along) / CONTACT_FADE);
}

// The sun's share that arrives, 1 in the open; `shift` in [0, 1) moves a pixel's samples between its neighbours'.
float contact_visibility<T : IContactDepth>(T depth, float reach, float shift)
{
    float hidden = 0.0;
    for (int i = 0; i < CONTACT_STEPS; i++)
    {
        float along = (float(i + 1) - shift) / float(CONTACT_STEPS);
        hidden = max(hidden, contact_hidden(depth.buried(along), reach, along));
    }
    return 1.0 - hidden;
}
