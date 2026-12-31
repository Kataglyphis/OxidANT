# GPU particles

Sparks, smoke and the like: small round sprites that live on the GPU from birth to death. The editor's Model tab adds
them under PARTICLES. A scene without an emitter has no particle pass, no buffer and the same picture as before.

## Where the code lives

| Part | Place |
| --- | --- |
| Settings, ranges, presets, budgets, births per step, the clock | `kataglyphis_render_core::particles` |
| Motion, birth, curves, sort order, soft edge | `shaders/common/particles.slang`, with test vectors |
| The compute kernels | `shaders/particles/simulate.slang` |
| The sprites | `shaders/particles/sprites.slang` |
| Buffers, pipelines, the pass | `src/render/particles.rs`, `src/render/forward/particles.rs` |

The Slang is written for both renderers. `crates/cxx_bridge/src/particles.rs` hands the C++ engine the settings, the clock,
a step's uniforms and the sort.

## One frame

One row of the frame graph, `particles`, comes after the scene, the clouds and the temporal mean, and before the
exposure, bloom and the tonemap. It has three steps.

1. **Simulate.** One thread a slot. It moves the particle, or makes a new one in its place. It writes the slot's sort key
   and counts the living ones into the indirect draw's instance count.
2. **Sort.** A bitonic sort by depth, farthest first, dead slots last. A shared kernel does the first 256 at a time in
   workgroup memory, so 4096 slots take 15 dispatches and 65536 take 45.
3. **Draw.** One indirect draw of four vertices an instance. The CPU reads nothing back.

## Births without a dead list

Every emitter owns a fixed range of slots, its budget. Its births are numbered, and birth `n` takes slot
`n mod budget`. So the oldest particle's slot is the next to be used, and no two threads compete for a slot. The rate is
held to `budget / longest life`, so that slot is always free by then. The editor shows the rate that is left.

The CPU only counts: how many births fall into the step, and how long ago each was. A hash of the seed, the emitter and
the birth's number gives everything that is random. The same seed and the same steps therefore give the same picture on
one device.

## Motion

Gravity and drag that grows with the speed have an exact solution, and the kernel uses it. A particle's path does not
depend on the frame rate, except for rounding. A step of 0 changes no bit, so a paused clock holds the picture.

A particle keeps the life and the speed it was born with. Gravity, drag, size, colour and blending are the emitter's and
act at once. An emitter added or removed, or another budget, starts all of them over.

## What a sprite looks like

- It faces the camera and is a soft disk without a texture. Size, colour and opacity go from a start to an end value over
  its life. It fades in over the first tenth and out over the last three.
- Additive sprites add light. Blended ones cover what is behind them. Both write premultiplied colour, so one sorted draw
  mixes them right.
- Its colour is light, and goes through the fog, the exposure, bloom and the tonemapper. A lit sprite takes its colour
  from the sun and the mean sky, as smoke that scatters alike in every direction.
- It fades where it comes near a surface, over the emitter's softness, and near the camera's near plane. It writes no
  depth.

## Temporal anti-aliasing

Particles are drawn over the resolved mean, and never enter the history. So they leave no trails, and need no motion
vectors and no reactive mask. The mean goes on over a still scene while sparks fly. The price is that the mean does not
smooth them, which a soft disk does not need. The scene's depth has the frame's jitter, and the sprite takes that into
account where it reads it.

## Limits

- **Ray and path tracing draw particles as raster does,** over the traced picture and against its depth. Rays do not meet
  them: no mirror, no shadow and no glass shows them, and they light nothing. In return the path tracer's mean goes on.
- They cast no shadow in raster either, and none falls on them.
- Glass and blended surfaces are not in the scene's depth. A particle behind them is drawn over them.
- Without temporal anti-aliasing, the clouds are composited over the particles.
- A debug view shows none.
- At most 4 emitters with 16384 particles each.
- Emitters belong to the scene on screen. Loading another drops them, and no preference keeps them.
