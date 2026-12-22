// The camera's depth is 1 near and 0 far: a float is finest near 0, where the projection crowds the far distances.
#pragma once

static const float NEAR_DEPTH = 1.0;
// A cleared buffer and a ray that meets nothing hold it: the sky lies there, behind every surface.
static const float FAR_DEPTH = 0.0;
