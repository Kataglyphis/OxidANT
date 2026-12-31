//! The traversal on the CPU, step for step as `bvh_traverse.slang` runs it: the oracle the GPU kernels are tested against.

use glam::{Vec2, Vec3, Vec4};

use super::bvh::{BvhNode, BLAS_MAX_DEPTH, TLAS_MAX_DEPTH};
use super::geometry::{unpack_vertex, TRIANGLE_MASKED, TRIANGLE_MATERIAL};
use super::layers::LayerArray;
use super::material::{flags, GpuMaterial, NO_LAYER};
use super::scene::TraceScene;

/// `TraceHit::instance` of a ray that hit nothing.
pub const NO_HIT: u32 = u32::MAX;
/// A box the ray misses enters at this distance.
pub const FAR: f32 = 3.0e38;
/// 1 + 16 half ulps: a triangle can catch a ray that two of its box's slabs put 9 outside, so 6 were too few.
const EXIT_SCALE: f32 = 1.000_001;
/// The traversal stack: a top-level path and a bottom-level path below it.
pub const STACK_SIZE: usize = (TLAS_MAX_DEPTH + BLAS_MAX_DEPTH) as usize;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraceRay {
    pub origin: Vec3,
    pub tmin: f32,
    pub direction: Vec3,
    pub tmax: f32,
}

/// The closest accepted triangle: its distance in units of the ray's direction, instance, global triangle and barycentrics of vertices 1 and 2.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraceHit {
    pub t: f32,
    pub instance: u32,
    pub triangle: u32,
    pub barycentrics: Vec2,
}

/// Componentwise `1 / d`, with zero components nudged so the slab test never computes `0 * inf`.
pub fn safe_inverse(d: Vec3) -> Vec3 {
    let nudge = |c: f32| {
        if c.abs() > 1e-30 {
            c
        } else if c < 0.0 {
            -1e-30
        } else {
            1e-30
        }
    };
    Vec3::new(1.0 / nudge(d.x), 1.0 / nudge(d.y), 1.0 / nudge(d.z))
}

/// Where the ray enters `node`'s box within `[tmin, tmax]`, or [`FAR`].
pub fn box_entry(node: &BvhNode, origin: Vec3, inv: Vec3, tmin: f32, tmax: f32) -> f32 {
    let t0 = (Vec3::from_array(node.min) - origin) * inv;
    let t1 = (Vec3::from_array(node.max) - origin) * inv;
    let (near, far) = (t0.min(t1), t0.max(t1));
    let enter = near.x.max(near.y).max(near.z.max(tmin));
    let exit = far.x.min(far.y).min(far.z.min(tmax)) * EXIT_SCALE;
    if enter <= exit {
        enter
    } else {
        FAR
    }
}

/// The axes turned in a ring until `axis` is z.
fn axis_last(v: Vec3, axis: usize) -> Vec3 {
    match axis {
        0 => Vec3::new(v.y, v.z, v.x),
        1 => Vec3::new(v.z, v.x, v.y),
        _ => v,
    }
}

/// The edge's weight, its sign the ray's side: never 0, and computed from one end for both triangles that share it.
fn edge_side(a: Vec3, b: Vec3) -> f32 {
    let turned = b.x < a.x || (b.x == a.x && b.y < a.y);
    let (first, last) = if turned { (b, a) } else { (a, b) };
    let area = first.x * last.y - first.y * last.x;
    let area = if area == 0.0 { 1e-30 } else { area };
    if turned {
        -area
    } else {
        area
    }
}

/// Woop, Benthin and Wald's watertight test, two-sided: the distance and the weights of vertices 1 and 2, or `None`.
fn intersect_triangle(ray: &Frame, corners: [Vec3; 3]) -> Option<(f32, Vec2)> {
    let [a, b, c] = corners.map(|p| ray.seen_corner(p));
    let w = Vec3::new(edge_side(b, c), edge_side(c, a), edge_side(a, b));
    let inside = w.min_element() > 0.0 || w.max_element() < 0.0;
    if !inside {
        return None;
    }
    let inv = 1.0 / (w.x + w.y + w.z);
    let t = w.dot(Vec3::new(a.z, b.z, c.z)) * inv;
    Some((t, Vec2::new(w.y, w.z) * inv))
}

/// Strictly closer by distance, ties broken by instance and then triangle, so any visiting order picks the same hit.
fn closer(t: f32, instance: u32, triangle: u32, best: &TraceHit) -> bool {
    t < best.t
        || (t == best.t
            && (instance < best.instance
                || (instance == best.instance && triangle < best.triangle)))
}

/// The ray as one level of the hierarchy sees it.
#[derive(Clone, Copy)]
struct Frame {
    origin: Vec3,
    inv: Vec3,
    /// How far a step along the longest axis moves the ray along the other two, and how much of its length that is.
    slant: Vec3,
    axis: usize,
}

impl Frame {
    fn new(origin: Vec3, direction: Vec3) -> Self {
        let size = direction.abs();
        let axis = if size.z >= size.x && size.z >= size.y {
            2
        } else {
            usize::from(size.x < size.y)
        };
        let inv = safe_inverse(direction);
        let (along, steep) = (axis_last(direction, axis), axis_last(inv, axis).z);
        Self {
            origin,
            inv,
            slant: Vec3::new(along.x * steep, along.y * steep, steep),
            axis,
        }
    }

    /// A corner as the ray sees it, which stands at xy = 0; z is the distance. Every triangle that has it gets the same bits.
    fn seen_corner(&self, p: Vec3) -> Vec3 {
        let c = axis_last(p - self.origin, self.axis);
        let slant = self.slant;
        Vec3::new(c.x - slant.x * c.z, c.y - slant.y * c.z, c.z * slant.z)
    }
}

/// One traversal's state: the stack over both levels, and the instance whose mesh it is in.
struct Walk<'a> {
    ray: &'a TraceRay,
    world: Frame,
    frame: Frame,
    stack: [u32; STACK_SIZE],
    sp: usize,
    /// The stack height where the current mesh began; `None` in the top level.
    floor: Option<usize>,
    instance: u32,
}

impl<'a> Walk<'a> {
    fn new(ray: &'a TraceRay) -> Self {
        let world = Frame::new(ray.origin, ray.direction);
        Self {
            ray,
            world,
            frame: world,
            stack: [0; STACK_SIZE],
            sp: 0,
            floor: None,
            instance: 0,
        }
    }

    fn hits(&self, node: &BvhNode, tmax: f32) -> bool {
        box_entry(node, self.frame.origin, self.frame.inv, self.ray.tmin, tmax) < FAR
    }

    /// The nearer child the ray enters, the farther one pushed; `None` when it misses both.
    fn descend(&mut self, scene: &TraceScene, node: &BvhNode, tmax: f32) -> Option<BvhNode> {
        let (index_a, index_b) = (node.first as usize, node.first as usize + 1);
        let (a, b) = (scene.nodes[index_a], scene.nodes[index_b]);
        let (origin, inv, tmin) = (self.frame.origin, self.frame.inv, self.ray.tmin);
        let (ta, tb) = (
            box_entry(&a, origin, inv, tmin, tmax),
            box_entry(&b, origin, inv, tmin, tmax),
        );
        let (near, t_near, far_index, t_far) = if tb < ta {
            (b, tb, index_a, ta)
        } else {
            (a, ta, index_b, tb)
        };
        if t_near >= FAR {
            return None;
        }
        if t_far < FAR && self.sp < STACK_SIZE {
            self.stack[self.sp] = far_index as u32;
            self.sp += 1;
        }
        Some(near)
    }

    /// Carries the ray into a top-level leaf's instance; its mesh's root when the ray enters it.
    fn enter(&mut self, scene: &TraceScene, leaf: &BvhNode, tmax: f32) -> Option<BvhNode> {
        self.instance = leaf.first;
        let inst = &scene.instances[self.instance as usize];
        let to_object = inst.world_to_object();
        self.frame = Frame::new(
            to_object.transform_point3(self.ray.origin),
            to_object.transform_vector3(self.ray.direction),
        );
        self.floor = Some(self.sp);
        let root = scene.nodes[inst.blas_root as usize];
        self.hits(&root, tmax).then_some(root)
    }

    /// The next pushed node the ray still enters, leaving each finished mesh for the top level.
    fn pop(&mut self, scene: &TraceScene, tmax: f32) -> Option<BvhNode> {
        loop {
            if self.floor == Some(self.sp) {
                self.floor = None;
                self.frame = self.world;
            }
            if self.sp == 0 {
                return None;
            }
            self.sp -= 1;
            let node = scene.nodes[self.stack[self.sp] as usize];
            if self.hits(&node, tmax) {
                return Some(node);
            }
        }
    }
}

impl TraceScene {
    /// The closest hit in `[tmin, tmax]`, MASK materials alpha-tested.
    pub fn trace_closest(&self, ray: &TraceRay) -> Option<TraceHit> {
        Some(self.trace(ray, false)).filter(|hit| hit.instance != NO_HIT)
    }

    /// Whether anything blocks `[tmin, tmax]`; ends at the first accepted hit.
    pub fn trace_any(&self, ray: &TraceRay) -> bool {
        self.trace(ray, true).instance != NO_HIT
    }

    fn trace(&self, ray: &TraceRay, any_hit: bool) -> TraceHit {
        let mut best = TraceHit {
            t: ray.tmax,
            instance: NO_HIT,
            triangle: 0,
            barycentrics: Vec2::ZERO,
        };
        if self.instances.is_empty() {
            return best;
        }
        let mut walk = Walk::new(ray);
        let root = self.nodes[self.tlas_root() as usize];
        let mut node = walk.hits(&root, best.t).then_some(root);
        while let Some(current) = node {
            node = if !current.is_leaf() {
                walk.descend(self, &current, best.t)
            } else if walk.floor.is_none() {
                walk.enter(self, &current, best.t)
            } else if self.test_leaf(&current, &walk.frame, ray.tmin, walk.instance, &mut best)
                && any_hit
            {
                return best;
            } else {
                None
            };
            if node.is_none() {
                node = walk.pop(self, best.t);
            }
        }
        best
    }

    /// Tests one bottom-level leaf's triangles; true when one became the best hit.
    fn test_leaf(
        &self,
        node: &BvhNode,
        frame: &Frame,
        tmin: f32,
        instance: u32,
        best: &mut TraceHit,
    ) -> bool {
        let mut found = false;
        for triangle in node.first..node.first + node.count {
            if self.test_triangle(triangle, frame, tmin, instance, best) {
                found = true;
            }
        }
        found
    }

    fn test_triangle(
        &self,
        triangle: u32,
        frame: &Frame,
        tmin: f32,
        instance: u32,
        best: &mut TraceHit,
    ) -> bool {
        let tri = self.triangles[triangle as usize];
        let p = |v: u32| Vec4::from_array(self.positions[v as usize]).truncate();
        let corners = [p(tri[0]), p(tri[1]), p(tri[2])];
        let Some((t, barycentrics)) = intersect_triangle(frame, corners) else {
            return false;
        };
        if t < tmin || !closer(t, instance, triangle, best) {
            return false;
        }
        if tri[3] & TRIANGLE_MASKED != 0 && self.alpha_masked_out(tri, barycentrics) {
            return false;
        }
        *best = TraceHit {
            t,
            instance,
            triangle,
            barycentrics,
        };
        true
    }

    /// The MASK test at a hit: base colour alpha times texture alpha times vertex alpha below the cutoff.
    pub fn alpha_masked_out(&self, tri: [u32; 4], barycentrics: Vec2) -> bool {
        let material = &self.materials[(tri[3] & TRIANGLE_MATERIAL) as usize];
        if material.alpha_mode() != flags::ALPHA_MASK {
            return false;
        }
        let w = [
            1.0 - barycentrics.x - barycentrics.y,
            barycentrics.x,
            barycentrics.y,
        ];
        let corners = [0, 1, 2].map(|k| unpack_vertex(&self.vertices[tri[k] as usize]));
        let mix = |f: &dyn Fn(usize) -> Vec4| f(0) * w[0] + f(1) * w[1] + f(2) * w[2];
        let uv0 = mix(&|k| corners[k].uv0.extend(0.0).extend(0.0))
            .truncate()
            .truncate();
        let uv1 = mix(&|k| corners[k].uv1.extend(0.0).extend(0.0))
            .truncate()
            .truncate();
        let alpha = mix(&|k| corners[k].color).w * material.base_color[3];
        let uv = material.slot_uv(0, uv0.to_array(), uv1.to_array());
        let texel_alpha = nearest_texel(&self.srgb, material, (0, 0), uv)
            .map_or(1.0, |texel| f32::from(texel[3]) / 255.0);
        alpha * texel_alpha < material.emissive_cutoff[3]
    }

    /// Every triangle of every instance, tested in the same frames as the traversal: the reference it must match.
    pub fn brute_force_closest(&self, ray: &TraceRay) -> Option<TraceHit> {
        let mut best = TraceHit {
            t: ray.tmax,
            instance: NO_HIT,
            triangle: 0,
            barycentrics: Vec2::ZERO,
        };
        for (instance, inst) in self.instances.iter().enumerate() {
            let to_object = inst.world_to_object();
            let frame = Frame::new(
                to_object.transform_point3(ray.origin),
                to_object.transform_vector3(ray.direction),
            );
            let mesh = &self.meshes[inst.mesh as usize];
            for triangle in mesh.first_triangle..mesh.first_triangle + mesh.triangle_count {
                self.test_triangle(triangle, &frame, ray.tmin, instance as u32, &mut best);
            }
        }
        Some(best).filter(|hit| hit.instance != NO_HIT)
    }
}

/// A slot's texel at a mip level, nearest, with its wrap modes; none without a layer.
pub fn nearest_texel(
    array: &LayerArray,
    material: &GpuMaterial,
    (slot, level): (usize, u32),
    uv: [f32; 2],
) -> Option<[u8; 4]> {
    let layer = material.layer(slot);
    if layer == NO_LAYER {
        return None;
    }
    let side = array.size >> level;
    let size = side as f32;
    let wrap = material.wrap(slot);
    let coord = |c: f32, mode: u32| {
        let c = match mode {
            flags::WRAP_CLAMP => c.clamp(0.0, 1.0),
            flags::WRAP_MIRROR => 1.0 - ((c * 0.5).fract().abs() * 2.0 - 1.0).abs(),
            _ => c - c.floor(),
        };
        ((c * size) as u32).min(side - 1)
    };
    let (x, y) = (coord(uv[0], wrap[0]), coord(uv[1], wrap[1]));
    let texels = array.layers[layer as usize][level as usize]
        .as_chunks::<4>()
        .0;
    Some(texels[(y * side + x) as usize])
}
