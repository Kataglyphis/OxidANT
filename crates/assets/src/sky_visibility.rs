//! How much of the sky and of the lit ground each place in a scene sees: a coarse grid of ray casts against its still
//! triangles, which the raster modes scale the ambient light by (`shaders/common/sky_visibility.slang`).

use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{atomic::AtomicUsize, Arc};

use glam::{Mat4, UVec3, Vec3, Vec3A};
use kataglyphis_render_core::color::srgb_to_linear;

use crate::animator::Motion;
use crate::bounds::Aabb as Bounds;
use crate::bvh::{Aabb, Bvh, BvhBuilder, BvhNode, BvhParams, BLAS_MAX_DEPTH};
use crate::flat::{FlatMaterial, FlatModel};
use crate::levels::ChainFormat;
use crate::scene::{AlphaMode, CpuMaterial, CpuPrimitive, CpuScene};
use crate::skin::mirrors;

/// `sky_visibility.slang`'s `SKY_VISIBILITY_PARTS`: what the grid keeps of the sky, of the ground below it and of the
/// lit surfaces in between, one part behind the other along z.
pub const PARTS: u32 = 3;
/// Whether both editors' "Occluded" starts on.
pub const ON_BY_DEFAULT: bool = true;
/// More rays from a place than this share meeting the backs of one-sided triangles put it inside something solid.
const INSIDE_SHARE: f32 = 0.25;
const GOLDEN_ANGLE: f32 = 2.399_963_1;
/// How often light may be sent back between surfaces on its way from the open to a cell.
const BOUNCES: usize = 3;
/// No surface sends back more of the light than this, whatever its material says.
const MAX_ALBEDO: f32 = 0.9;
/// What a block-compressed colour texture counts as: nothing here decodes one, and stone or wood lies about there.
const TEXTURED_ALBEDO: f32 = 0.4;
/// A scene of more triangles bakes nothing: a shared mesh's copies cost its file little, but the bake their whole size.
const MAX_TRIANGLES: usize = 1 << 23;

/// How fine a bake is, which is its cost: `cells` times `rays`, and up to [`BOUNCES`] times that for the light off
/// surfaces, which mostly ends at the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkyVisibilityQuality {
    pub cells: u32,
    pub rays: u32,
}

impl Default for SkyVisibilityQuality {
    /// A second or two on eight cores natively; a browser casts from its one thread.
    fn default() -> Self {
        if cfg!(target_arch = "wasm32") {
            Self {
                cells: 12 * 1024,
                rays: 64,
            }
        } else {
            Self {
                cells: 96 * 1024,
                rays: 96,
            }
        }
    }
}

/// The baked grid. `texels` hold [`PARTS`] blocks of `size` cells as RGBA8 snorm, x running fastest.
#[derive(Clone, Debug, PartialEq)]
pub struct SkyVisibility {
    pub size: [u32; 3],
    /// The grid's lowest corner and its edges, in the space the scene was baked in.
    pub low: Vec3,
    pub extent: Vec3,
    pub texels: Vec<[i8; 4]>,
}

impl SkyVisibility {
    /// The whole bake on this thread and its helpers; `None` for a scene with nothing still, or once cancelled.
    pub fn bake(
        occluders: SkyOccluders,
        quality: SkyVisibilityQuality,
        cancelled: &AtomicBool,
    ) -> Option<Self> {
        let mut baker = SkyVisibilityBaker::new(occluders, quality)?;
        baker.occluders.finish();
        let layers: Vec<u32> = (0..baker.grid.size[2]).collect();
        let cells: Vec<Option<Vec<Cell>>> = crate::parallel::map(&layers, |&z| {
            let row = |y| (0..baker.grid.size[0]).map(move |x| [x, y, z]);
            let cells = (0..baker.grid.size[1]).flat_map(row);
            let wanted = !cancelled.load(Ordering::Relaxed);
            wanted.then(|| cells.map(|at| baker.cell(at)).collect())
        });
        baker.done = cells.into_iter().collect::<Option<Vec<_>>>()?.concat();
        Some(baker.finish())
    }

    /// Where the grid lies.
    pub fn place(&self) -> SkyVisibilityPlace {
        SkyVisibilityPlace {
            low: self.low,
            extent: self.extent,
            cell: self.extent.x / self.size[0] as f32,
        }
    }
}

/// Where a grid lies in the space its scene was baked in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyVisibilityPlace {
    low: Vec3,
    extent: Vec3,
    cell: f32,
}

impl SkyVisibilityPlace {
    /// `sky_visibility.slang`'s `SkyVisibilityGrid` for a scene `root` places in the world: three rows that take a place
    /// in the world to 0..1 over the grid, then its edges and a cell's; all zero, no grid, for a root with no way back.
    pub fn rows(&self, root: Mat4) -> [[f32; 4]; 4] {
        let place = Mat4::from_scale(self.extent.recip())
            * Mat4::from_translation(-self.low)
            * root.inverse();
        if !place.is_finite() {
            return [[0.0; 4]; 4];
        }
        let [across, up, along] = [0, 1, 2].map(|row| place.row(row).to_array());
        [across, up, along, self.extent.extend(self.cell).to_array()]
    }
}

/// A bake in flight: on a thread natively, a [`SkyVisibilityBaker::step`] a poll in a browser. Dropped, it ends.
pub struct SkyVisibilityJob {
    #[cfg(not(target_arch = "wasm32"))]
    cancelled: Arc<AtomicBool>,
    #[cfg(not(target_arch = "wasm32"))]
    thread: Option<std::thread::JoinHandle<Option<SkyVisibility>>>,
    #[cfg(target_arch = "wasm32")]
    baker: Option<SkyVisibilityBaker>,
}

/// Triangles binned and rays cast in one browser frame.
#[cfg(target_arch = "wasm32")]
const WEB_STEP_BUDGET: usize = 20_000;

impl SkyVisibilityJob {
    /// Bakes what `gather` finds, which runs on the bake's thread where there is one.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn start(
        gather: impl FnOnce() -> SkyOccluders + Send + 'static,
        quality: SkyVisibilityQuality,
    ) -> Self {
        let cancelled = Arc::new(AtomicBool::new(false));
        let seen = Arc::clone(&cancelled);
        let thread = std::thread::Builder::new()
            .name("sky-visibility".to_owned())
            .spawn(move || SkyVisibility::bake(gather(), quality, &seen))
            .inspect_err(|error| log::warn!("no sky visibility: {error}"))
            .ok();
        Self { cancelled, thread }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn start(gather: impl FnOnce() -> SkyOccluders, quality: SkyVisibilityQuality) -> Self {
        Self {
            baker: SkyVisibilityBaker::new(gather(), quality),
        }
    }

    /// `None` while it runs, then once what it baked: nothing for a scene without still triangles.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn poll(&mut self) -> Option<Option<SkyVisibility>> {
        if self
            .thread
            .as_ref()
            .is_some_and(|thread| !thread.is_finished())
        {
            return None;
        }
        let ended = self.thread.take().map(std::thread::JoinHandle::join);
        Some(ended.and_then(|result| {
            result.unwrap_or_else(|_| {
                log::warn!("no sky visibility: the bake panicked");
                None
            })
        }))
    }

    #[cfg(target_arch = "wasm32")]
    pub fn poll(&mut self) -> Option<Option<SkyVisibility>> {
        match &mut self.baker {
            Some(baker) => baker.step(WEB_STEP_BUDGET).map(Some),
            None => Some(None),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for SkyVisibilityJob {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

/// A bake in steps, for a host with one thread: the hierarchy first, then the cells.
pub struct SkyVisibilityBaker {
    occluders: Occluders,
    grid: Grid,
    rays: Vec<Vec3>,
    done: Vec<Cell>,
}

/// What one cell's rays found: the three parts, and whether it lies inside something solid.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Cell {
    parts: [[f32; 4]; PARTS as usize],
    inside: bool,
}

impl SkyVisibilityBaker {
    /// `None` for a scene whose triangles all move, let light through or are none.
    pub fn new(occluders: SkyOccluders, quality: SkyVisibilityQuality) -> Option<Self> {
        let occluders = Occluders::over(occluders.0)?;
        let grid = Grid::over(occluders.bounds, quality.cells);
        Some(Self {
            occluders,
            grid,
            rays: spiral(quality.rays.max(8)),
            done: Vec::new(),
        })
    }

    /// Up to `budget` triangles binned or rays cast; the grid once every cell is done.
    pub fn step(&mut self, budget: usize) -> Option<SkyVisibility> {
        if !self.occluders.step(budget) {
            return None;
        }
        let [width, height, depth] = self.grid.size;
        for _ in 0..(budget / self.rays.len()).max(1) {
            let next = self.done.len() as u32;
            let at = [next % width, next / width % height, next / (width * height)];
            if at[2] == depth {
                break;
            }
            let cell = self.cell(at);
            self.done.push(cell);
        }
        (self.done.len() as u32 == width * height * depth).then(|| self.finish())
    }

    fn cell(&self, at: [u32; 3]) -> Cell {
        let origin = self.grid.centre(at);
        // Each cell turns the rays its own way, so their pattern shows as no band across the cells.
        let seed = at[0]
            .wrapping_mul(73_856_093)
            .wrapping_add(at[1].wrapping_mul(19_349_663))
            .wrapping_add(at[2].wrapping_mul(83_492_791));
        let (sin, cos) =
            (seed.wrapping_mul(2_654_435_769) as f32 * GOLDEN_ANGLE / 65_536.0).sin_cos();
        let near = 1e-3 * self.grid.cell();
        let mut found = Found::default();
        for (i, ray) in self.rays.iter().enumerate() {
            let toward = Vec3::new(ray.x * cos - ray.z * sin, ray.y, ray.x * sin + ray.z * cos);
            let Some(hit) = self.occluders.closest(origin, toward, near) else {
                found.open(toward);
                continue;
            };
            if hit.back && !hit.two_sided {
                found.backs += 1;
            }
            let from = origin + toward * hit.distance;
            found.lit(
                toward,
                self.sent_back(from, hit, i * 7 + seed as usize % 31, near),
            );
        }
        found.cell(self.rays.len() as f32)
    }

    /// How much light the surface `hit` at `place` sends back, of what falls on open level ground: one path off it, each
    /// ray spread as the surface's light is, until it finds the open or has been sent back too often.
    fn sent_back(&self, mut place: Vec3, mut hit: Hit, turn: usize, near: f32) -> f32 {
        let mut share = 1.0;
        for bounce in 0..BOUNCES {
            share *= hit.albedo;
            place += hit.normal * near;
            let spread = self.rays[(turn + bounce * 37) % self.rays.len()];
            let away = (hit.normal + spread * 0.999).normalize();
            let Some(next) = self.occluders.closest(place, away, near) else {
                // The sun and the sky light what faces up more than what faces aside.
                return share * (0.5 + 0.5 * hit.normal.y);
            };
            place += away * next.distance;
            hit = next;
        }
        0.0
    }

    /// The texels once every cell is done; a cell inside something solid takes its open neighbours' mean.
    fn finish(&mut self) -> SkyVisibility {
        let mut cells = std::mem::take(&mut self.done);
        self.grid.fill_inside(&mut cells);
        let parts = 0..PARTS as usize;
        let texels = parts
            .flat_map(|part| cells.iter().map(move |cell| cell.parts[part].map(snorm)))
            .collect();
        SkyVisibility {
            size: self.grid.size,
            low: self.grid.low,
            extent: self.grid.extent,
            texels,
        }
    }
}

fn snorm(value: f32) -> i8 {
    (value.clamp(-1.0, 1.0) * 127.0).round() as i8
}

/// The sums over a cell's rays, each with the moments its part is fitted by.
#[derive(Default)]
struct Found {
    sky: [f32; 4],
    ground: [f32; 4],
    lit: [f32; 4],
    backs: u32,
}

impl Found {
    fn open(&mut self, toward: Vec3) {
        let half = if toward.y > 0.0 {
            &mut self.sky
        } else {
            &mut self.ground
        };
        add(half, 1.0, [toward.x, toward.y.abs() - 0.5, toward.z]);
    }

    fn lit(&mut self, toward: Vec3, share: f32) {
        add(&mut self.lit, share, toward.to_array());
    }

    /// The least-squares fits: 1, x, |y| - 1/2 and z over a hemisphere (its second moment is 1/12, so the coefficient
    /// is halved to fit a snorm), and 1, x, y and z over the sphere.
    fn cell(&self, rays: f32) -> Cell {
        let half = |sums: [f32; 4]| {
            let [mean, x, y, z] = sums.map(|sum| sum / (0.5 * rays));
            [mean, 3.0 * x, 6.0 * y, 3.0 * z]
        };
        let [mean, x, y, z] = self.lit.map(|sum| sum / rays);
        Cell {
            parts: [
                half(self.sky),
                half(self.ground),
                [mean, 3.0 * x, 3.0 * y, 3.0 * z],
            ],
            inside: self.backs as f32 > INSIDE_SHARE * rays,
        }
    }
}

fn add(sums: &mut [f32; 4], share: f32, [x, y, z]: [f32; 3]) {
    for (sum, moment) in sums.iter_mut().zip([1.0, x, y, z]) {
        *sum += share * moment;
    }
}

/// `count` directions spread evenly over the sphere, as many up as down.
fn spiral(count: u32) -> Vec<Vec3> {
    let count = count.next_multiple_of(2);
    let direction = |i: u32| {
        let y = 1.0 - (2 * i + 1) as f32 / count as f32;
        let (sin, cos) = (i as f32 * GOLDEN_ANGLE).sin_cos();
        let ring = (1.0 - y * y).sqrt();
        Vec3::new(ring * cos, y, ring * sin)
    };
    (0..count).map(direction).collect()
}

/// The most cubes along one axis: the blocks lie behind each other in one 3D texture, which WebGPU promises up to 2048 long.
const LONGEST: u32 = 2048 / PARTS;

/// The cubes the scene is cut into.
struct Grid {
    size: [u32; 3],
    low: Vec3,
    extent: Vec3,
}

impl Grid {
    /// About `cells` cubes over `bounds`, their outermost centres on or past its faces.
    fn over(bounds: Bounds, cells: u32) -> Self {
        let (low, high) = bounds;
        let span = (high - low).max(Vec3::splat(1e-3 * (high - low).max_element().max(1e-3)));
        let mut edge = (span.element_product() / cells as f32).cbrt();
        // The row past each face counts most for a flat scene, so the edge grows until the whole grid fits.
        let sizes = |edge: f32| (span / edge).ceil().as_uvec3() + 1;
        let fits = |size: UVec3| {
            size.max_element() <= LONGEST
                && size.as_u64vec3().element_product() <= u64::from(cells.max(64))
        };
        while !fits(sizes(edge)) {
            edge *= 1.05;
        }
        let size = sizes(edge);
        let extent = size.as_vec3() * edge;
        Self {
            size: size.to_array(),
            low: 0.5 * (low + high) - 0.5 * extent,
            extent,
        }
    }

    fn cell(&self) -> f32 {
        self.extent.x / self.size[0] as f32
    }

    fn centre(&self, at: [u32; 3]) -> Vec3 {
        self.low + (Vec3::from_array(at.map(|i| i as f32)) + 0.5) * self.cell()
    }

    /// Grows the open cells into the solid ones, a cell a round, as far as a filtered lookup can reach and once more.
    fn fill_inside(&self, cells: &mut [Cell]) {
        let [width, height, depth] = self.size.map(|n| n as i64);
        for _ in 0..2 {
            let before = cells.to_vec();
            for (index, cell) in cells.iter_mut().enumerate().filter(|(_, cell)| cell.inside) {
                let index = index as i64;
                let at = [
                    index % width,
                    index / width % height,
                    index / (width * height),
                ];
                let mut parts = [[0.0f32; 4]; PARTS as usize];
                let mut found = 0.0;
                for step in 0..27 {
                    let [x, y, z] = [
                        at[0] + step % 3 - 1,
                        at[1] + step / 3 % 3 - 1,
                        at[2] + step / 9 - 1,
                    ];
                    if x < 0 || y < 0 || z < 0 || x >= width || y >= height || z >= depth {
                        continue;
                    }
                    let neighbour = &before[((z * height + y) * width + x) as usize];
                    if neighbour.inside {
                        continue;
                    }
                    found += 1.0;
                    for (sum, value) in parts
                        .as_flattened_mut()
                        .iter_mut()
                        .zip(neighbour.parts.as_flattened())
                    {
                        *sum += value;
                    }
                }
                if found > 0.0 {
                    *cell = Cell {
                        parts: parts.map(|part| part.map(|sum| sum / found)),
                        inside: false,
                    };
                }
            }
        }
    }
}

/// The triangles of a scene that hide the sky: those that neither move nor let light through.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkyOccluders(Vec<Triangle>);

/// One triangle: a corner, its two edges, and whether its back is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Triangle {
    corner: [f32; 3],
    edges: [[f32; 3]; 2],
    surface: Surface,
}

/// What a triangle's material tells a ray: whether its back is drawn, and how much of the light it sends back.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Surface {
    two_sided: bool,
    albedo: f32,
}

impl Surface {
    fn of_material(material: &CpuMaterial) -> Self {
        let texture = material.base_color_texture.as_ref().map(|slot| {
            let texels = slot.texture.rgba8.as_chunks::<4>().0;
            mean_luminance(texels, slot.srgb).unwrap_or(TEXTURED_ALBEDO)
        });
        let [r, g, b, _] = material.base_color;
        Self::new([r, g, b], texture, material.double_sided)
    }

    fn of_flat(model: &FlatModel, material: Option<&FlatMaterial>, two_sided: bool) -> Self {
        let texture =
            material.and_then(|m| model.textures.get(usize::try_from(m.base_texture).ok()?));
        let texture = texture.map(|texture| {
            // The smallest level is the mean already.
            let last = match texture.chain.format {
                ChainFormat::Rgba8 => texture.chain.levels().last(),
                ChainFormat::Blocks(_) => None,
            };
            last.and_then(|(_, _, bytes)| mean_luminance(bytes.as_chunks::<4>().0, texture.srgb))
                .unwrap_or(TEXTURED_ALBEDO)
        });
        Self::new(material.map_or([1.0; 3], |m| m.diffuse), texture, two_sided)
    }

    fn new(color: [f32; 3], texture: Option<f32>, two_sided: bool) -> Self {
        let albedo = luminance(color) * texture.unwrap_or(1.0);
        Self {
            two_sided,
            // Not `clamp`, which would pass a NaN on.
            albedo: if albedo > 0.0 {
                albedo.min(MAX_ALBEDO)
            } else {
                0.0
            },
        }
    }
}

fn luminance([r, g, b]: [f32; 3]) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Over about a thousand texels spread through the picture; `None` without one.
fn mean_luminance(texels: &[[u8; 4]], srgb: bool) -> Option<f32> {
    let linear = |byte: u8| {
        if srgb {
            srgb_to_linear(byte)
        } else {
            f32::from(byte) / 255.0
        }
    };
    // Odd, so it does not run down one column of a power-of-two picture.
    let step = (texels.len() / 1024) | 1;
    let (sum, count) = texels
        .iter()
        .step_by(step)
        .fold((0.0, 0.0), |(sum, count), &[r, g, b, _]| {
            (sum + luminance([r, g, b].map(linear)), count + 1.0)
        });
    (count > 0.0).then(|| sum / count)
}

struct Hit {
    distance: f32,
    /// Towards where the ray came from.
    normal: Vec3,
    back: bool,
    two_sided: bool,
    albedo: f32,
}

/// The scene's still triangles that stop light, and the hierarchy over them once built.
struct Occluders {
    triangles: Vec<Triangle>,
    bounds: Bounds,
    building: Option<BvhBuilder>,
    nodes: Vec<BvhNode>,
}

impl Occluders {
    fn over(triangles: Vec<Triangle>) -> Option<Self> {
        let mut bounds = Aabb::EMPTY;
        let around = triangles
            .iter()
            .map(Triangle::bounds)
            .inspect(|around| bounds.grow(around));
        let boxes: Vec<Aabb> = around.collect();
        (!triangles.is_empty()).then(|| Self {
            triangles,
            bounds: (bounds.min.into(), bounds.max.into()),
            building: Some(BvhBuilder::new(boxes, BvhParams::BLAS)),
            nodes: Vec::new(),
        })
    }

    /// Up to `budget` more triangles into the hierarchy; true once it stands and the triangles lie in its order.
    fn step(&mut self, budget: usize) -> bool {
        let Some(builder) = &mut self.building else {
            return true;
        };
        if !builder.step(budget) {
            return false;
        }
        if let Some(builder) = self.building.take() {
            self.stand(builder.finish());
        }
        true
    }

    /// The whole hierarchy at once, on every core there is.
    fn finish(&mut self) {
        let Some(builder) = self.building.take() else {
            return;
        };
        #[cfg(not(target_arch = "wasm32"))]
        let hierarchy = {
            let threads = std::thread::available_parallelism().map_or(1, usize::from);
            crate::bvh::finish_parallel(builder, threads, &AtomicUsize::new(0))
        };
        #[cfg(target_arch = "wasm32")]
        let hierarchy = builder.finish();
        self.stand(hierarchy);
    }

    fn stand(&mut self, hierarchy: Bvh) {
        let ordered = hierarchy.order.iter().map(|&i| self.triangles[i as usize]);
        self.triangles = ordered.collect();
        self.nodes = hierarchy.nodes;
    }

    fn closest(&self, origin: Vec3, toward: Vec3, near: f32) -> Option<Hit> {
        let inverse = Vec3A::from(toward.map(|c| if c.abs() > 1e-12 { 1.0 / c } else { 1e12 }));
        let from = Vec3A::from(origin);
        let entry = |node: &BvhNode, far: f32| {
            let a = (Vec3A::from_array(node.min) - from) * inverse;
            let b = (Vec3A::from_array(node.max) - from) * inverse;
            let enter = a.min(b).max_element().max(near);
            (enter <= a.max(b).min_element().min(far) * 1.000_001).then_some(enter)
        };
        let mut stack = [0u32; BLAS_MAX_DEPTH as usize + 1];
        let mut height = 1;
        let mut far = f32::INFINITY;
        let mut hit = None;
        while height > 0 {
            height -= 1;
            let node = &self.nodes[stack[height] as usize];
            if entry(node, far).is_none() {
                continue;
            }
            if node.is_leaf() {
                for index in node.first..node.first + node.count {
                    if let Some(distance) =
                        self.triangles[index as usize].meets(origin, toward, near, far)
                    {
                        far = distance;
                        hit = Some(index);
                    }
                }
                continue;
            }
            let (left, right) = (node.first, node.first + 1);
            let ahead =
                |child: u32| entry(&self.nodes[child as usize], far).unwrap_or(f32::INFINITY);
            // The nearer child is taken off the stack first.
            let nearer_last = if ahead(left) < ahead(right) {
                [right, left]
            } else {
                [left, right]
            };
            stack[height..height + 2].copy_from_slice(&nearer_last);
            height += 2;
        }
        hit.map(|index| self.triangles[index as usize].hit(far, toward))
    }
}

impl Triangle {
    /// `None` for a corner that is nowhere.
    fn of([a, b, c]: [Vec3; 3], surface: Surface) -> Option<Self> {
        (a.is_finite() && b.is_finite() && c.is_finite()).then(|| Self {
            corner: a.to_array(),
            edges: [(b - a).to_array(), (c - a).to_array()],
            surface,
        })
    }

    fn bounds(&self) -> Aabb {
        let corner = Vec3A::from_array(self.corner);
        let [first, second] = self.edges.map(|edge| corner + Vec3A::from_array(edge));
        Aabb::from_points(&[corner, first, second])
    }

    /// Möller and Trumbore's distance along `toward` in (near, far), from either side.
    fn meets(&self, origin: Vec3, toward: Vec3, near: f32, far: f32) -> Option<f32> {
        let [first, second] = self.edges.map(Vec3::from_array);
        let across = toward.cross(second);
        let scale = 1.0 / first.dot(across);
        let from = origin - Vec3::from_array(self.corner);
        let u = from.dot(across) * scale;
        let turned = from.cross(first);
        let v = toward.dot(turned) * scale;
        let distance = second.dot(turned) * scale;
        // An edge-on triangle's infinite scale makes a NaN, which fails here.
        (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && distance > near && distance < far)
            .then_some(distance)
    }

    fn hit(&self, distance: f32, toward: Vec3) -> Hit {
        let [first, second] = self.edges.map(Vec3::from_array);
        let normal = first.cross(second).normalize_or_zero();
        let back = normal.dot(toward) > 0.0;
        Hit {
            distance,
            normal: if back { -normal } else { normal },
            back,
            two_sided: self.surface.two_sided,
            albedo: self.surface.albedo,
        }
    }
}

impl SkyOccluders {
    pub fn of_scene(scene: &CpuScene) -> Self {
        Self::of_scene_within(scene, MAX_TRIANGLES)
    }

    fn of_scene_within(scene: &CpuScene, limit: usize) -> Self {
        let motion = Motion::new(&scene.nodes, &scene.animations);
        let mut triangles = Vec::new();
        for primitive in scene.primitives.iter().filter(|p| stands_still(p, &motion)) {
            let place = |index: u32| {
                let vertex = primitive.vertices.get(index as usize)?;
                Some(primitive.transform.transform_point3(vertex.position.into()))
            };
            // A mirroring transform turns the winding about, which a swap of two corners undoes.
            let mirrored = mirrors(primitive.transform);
            let surface = Surface::of_material(&primitive.material);
            let room = (limit + 1).saturating_sub(triangles.len());
            let placed = primitive.indices.as_chunks::<3>().0.iter();
            let placed = placed.filter_map(|&[a, b, c]| {
                let (b, c) = if mirrored { (c, b) } else { (b, c) };
                Triangle::of([place(a)?, place(b)?, place(c)?], surface)
            });
            triangles.extend(placed.take(room));
        }
        Self::within(triangles, limit)
    }

    /// Nothing at all over the limit, as half the scene would hide the sky in half of it.
    fn within(triangles: Vec<Triangle>, limit: usize) -> Self {
        if triangles.len() > limit {
            log::warn!("no sky visibility: the scene has more than {limit} triangles");
            return Self(Vec::new());
        }
        Self(triangles)
    }

    /// The same of a flattened model, whose indices already wind every front face alike in their mesh's own space.
    pub fn of_flat(model: &FlatModel) -> Self {
        Self::of_flat_within(model, MAX_TRIANGLES)
    }

    fn of_flat_within(model: &FlatModel, limit: usize) -> Self {
        let mut triangles = Vec::new();
        for (index, range) in model.ranges.iter().enumerate() {
            if range.alpha_blended || model.rig.parts.iter().any(|part| part.range == index) {
                continue;
            }
            // A range has one material, which its first triangle names.
            let material = model.material_index.get(range.index_start / 3);
            let material = material.and_then(|&index| model.materials.get(index as usize));
            let surface = Surface::of_flat(model, material, range.double_sided);
            let indices = range.index_start..range.index_start + range.index_count;
            let indices = model.indices.get(indices).unwrap_or_default();
            let instances = range.first_instance..range.first_instance + range.instance_count;
            let instances = match range.instance_count {
                0 => &[Mat4::IDENTITY],
                _ => model.instances.get(instances).unwrap_or_default(),
            };
            for &at in instances {
                let room = (limit + 1).saturating_sub(triangles.len());
                if room == 0 {
                    break;
                }
                let place = |index: u32| {
                    let vertex = model.vertices.get(index as usize)?;
                    Some(at.transform_point3(vertex.position.into()))
                };
                let mirrored = mirrors(at);
                let placed = indices.as_chunks::<3>().0.iter().filter_map(|&[a, b, c]| {
                    let (b, c) = if mirrored { (c, b) } else { (b, c) };
                    Triangle::of([place(a)?, place(b)?, place(c)?], surface)
                });
                triangles.extend(placed.take(room));
            }
        }
        Self::within(triangles, limit)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Glass lets the light through, and what a clip moves would leave its place's shadow behind.
fn stands_still(primitive: &CpuPrimitive, motion: &Motion<'_>) -> bool {
    primitive.material.alpha_mode != AlphaMode::Blend
        && primitive.skin_index.is_none()
        && primitive.morph_targets.is_empty()
        && !motion.moves_node(primitive.node_index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{ChannelValues, Interpolation};
    use crate::scene::{CpuAnimation, CpuAnimationChannel, CpuNode, Vertex};
    use crate::scene::{CpuSampler, CpuTexture, CpuTextureRef};

    const QUALITY: SkyVisibilityQuality = SkyVisibilityQuality {
        cells: 1000,
        rays: 256,
    };

    /// The box from `low` to `high`, its faces outwards or inwards, without those whose normal `skip` names.
    fn boxed(low: Vec3, high: Vec3, inwards: bool, skip: &[Vec3]) -> CpuPrimitive {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            for normal in [axis, -axis]
                .into_iter()
                .filter(|normal| !skip.contains(normal))
            {
                let (u, v) = (
                    Vec3::new(axis.y, axis.z, axis.x),
                    Vec3::new(axis.z, axis.x, axis.y),
                );
                let base = vertices.len() as u32;
                for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let corner = 0.5 * (normal + u * a + v * b) + 0.5;
                    vertices.push(Vertex {
                        position: (low + corner * (high - low)).to_array(),
                        ..bytemuck::Zeroable::zeroed()
                    });
                }
                let outwards = u.cross(v).dot(normal) > 0.0;
                let order = if outwards == inwards {
                    [0, 2, 1, 0, 3, 2]
                } else {
                    [0, 1, 2, 0, 2, 3]
                };
                indices.extend(order.map(|i| base + i));
            }
        }
        CpuPrimitive {
            vertices,
            indices,
            transform: Mat4::IDENTITY,
            node_index: None,
            skin_index: None,
            material: CpuMaterial::default(),
            morph_targets: Vec::new(),
            morph_weights: Vec::new(),
        }
    }

    fn scene(primitives: Vec<CpuPrimitive>) -> CpuScene {
        CpuScene {
            primitives,
            ..CpuScene::default()
        }
    }

    fn bake(scene: &CpuScene) -> SkyVisibility {
        SkyVisibility::bake(
            SkyOccluders::of_scene(scene),
            QUALITY,
            &AtomicBool::new(false),
        )
        .expect("still triangles")
    }

    /// The three parts of the cell `at` lies in.
    fn parts_at(baked: &SkyVisibility, at: Vec3) -> [[f32; 4]; 3] {
        let size = baked.size.map(|n| n as usize);
        let place = (at - baked.low) / baked.extent;
        let cell: [usize; 3] = std::array::from_fn(|i| (place[i] * size[i] as f32) as usize);
        std::array::from_fn(|part| {
            let z = cell[2] + part * size[2];
            baked.texels[(z * size[1] + cell[1]) * size[0] + cell[0]].map(|c| f32::from(c) / 127.0)
        })
    }

    /// A floor of 10 by 10 with its top at 0, and no more.
    fn floor() -> CpuPrimitive {
        boxed(
            Vec3::new(-5.0, -0.5, -5.0),
            Vec3::new(5.0, 0.0, 5.0),
            false,
            &[],
        )
    }

    #[test]
    fn over_an_open_floor_all_of_the_sky_is_seen_and_the_floor_is_lit() {
        let post = boxed(
            Vec3::new(4.8, 0.0, 4.8),
            Vec3::new(5.0, 3.0, 5.0),
            false,
            &[],
        );
        let baked = bake(&scene(vec![floor(), post]));
        let [sky, ground, lit] = parts_at(&baked, Vec3::new(0.0, 0.4, 0.0));
        assert!(sky[0] > 0.98, "{sky:?}");
        assert!(
            sky[1..].iter().all(|c| c.abs() < 0.06),
            "alike on every side: {sky:?}"
        );
        assert!(ground[0] < 0.1, "the floor hides the ground: {ground:?}");
        assert!(
            (lit[0] - 0.5 * MAX_ALBEDO).abs() < 0.06,
            "half of all directions, and white: {lit:?}"
        );
        assert!(
            (lit[2] + 0.75 * MAX_ALBEDO).abs() < 0.08,
            "and that half is below: {lit:?}"
        );
    }

    #[test]
    fn a_closed_room_sees_no_sky_and_nothing_lit_and_its_open_side_lets_both_in() {
        let (low, high) = (Vec3::new(-3.0, 0.0, -3.0), Vec3::new(3.0, 3.0, 3.0));
        let centre = Vec3::new(0.1, 1.5, 0.1);
        let closed = bake(&scene(vec![boxed(low, high, true, &[])]));
        for part in parts_at(&closed, centre) {
            assert!(part.iter().all(|c| c.abs() < 0.01), "{part:?}");
        }
        let open = bake(&scene(vec![boxed(low, high, true, &[Vec3::X])]));
        let [sky, _, lit] = parts_at(&open, centre);
        assert!(sky[0] > 0.05 && sky[0] < 0.4, "{sky:?}");
        assert!(sky[1] > 0.2, "the sky lies towards the opening: {sky:?}");
        assert!(sky[1] > 5.0 * sky[3].abs(), "{sky:?}");
        assert!(lit[0] > 0.02, "and lights the walls: {lit:?}");
        assert!(lit[1] < 0.05, "which stand on the other sides: {lit:?}");
    }

    /// A darker floor sends less back, and white walls hand on what a dark room's swallow.
    #[test]
    fn a_surface_sends_back_what_its_colour_leaves() {
        let painted = |shade: f32, primitive: CpuPrimitive| CpuPrimitive {
            material: CpuMaterial {
                base_color: [shade, shade, shade, 1.0],
                ..CpuMaterial::default()
            },
            ..primitive
        };
        let over = Vec3::new(0.0, 0.4, 0.0);
        let post = || {
            boxed(
                Vec3::new(4.8, 0.0, 4.8),
                Vec3::new(5.0, 3.0, 5.0),
                false,
                &[],
            )
        };
        let lit =
            |shade| parts_at(&bake(&scene(vec![painted(shade, floor()), post()])), over)[2][0];
        assert!((lit(0.2) - 0.1).abs() < 0.02, "{}", lit(0.2));
        assert!((lit(0.8) - 0.4).abs() < 0.05, "{}", lit(0.8));
        let (low, high) = (Vec3::new(-3.0, 0.0, -3.0), Vec3::new(3.0, 3.0, 3.0));
        let room = |shade| {
            let walls = painted(shade, boxed(low, high, true, &[Vec3::X]));
            parts_at(&bake(&scene(vec![walls])), Vec3::new(-2.0, 1.5, 0.1))[2][0]
        };
        assert!(
            room(0.8) > 5.0 * room(0.2),
            "four times the colour and more for each bounce: {} and {}",
            room(0.8),
            room(0.2)
        );
    }

    #[test]
    fn a_textures_mean_is_its_surfaces_colour() {
        let textured = |rgba8: Vec<u8>| CpuMaterial {
            base_color: [0.5, 0.5, 0.5, 1.0],
            base_color_texture: Some(CpuTextureRef {
                texture: Arc::new(CpuTexture {
                    width: (rgba8.len() / 4) as u32,
                    height: 1,
                    rgba8,
                    compressed: None,
                }),
                sampler: CpuSampler::default(),
                srgb: false,
            }),
            ..CpuMaterial::default()
        };
        let halves = [[0, 0, 0, 255], [255, 255, 255, 255]].concat();
        let albedo = |material: &CpuMaterial| Surface::of_material(material).albedo;
        assert!((albedo(&textured(halves)) - 0.25).abs() < 1e-6);
        let compressed = albedo(&textured(Vec::new()));
        assert!((compressed - 0.5 * TEXTURED_ALBEDO).abs() < 1e-6);
        let nowhere = CpuMaterial {
            base_color: [f32::NAN, 0.0, 0.0, 1.0],
            ..CpuMaterial::default()
        };
        assert_eq!(albedo(&nowhere), 0.0);
    }

    /// Inside a block the cells take what is seen around it, so its own surface does not darken; mirrored too.
    #[test]
    fn a_cell_inside_a_solid_takes_its_open_neighbours() {
        let block = boxed(Vec3::splat(-0.6), Vec3::splat(0.6), false, &[]);
        let mirrored = CpuPrimitive {
            transform: Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)),
            ..block.clone()
        };
        for block in [block, mirrored] {
            let quality = SkyVisibilityQuality {
                cells: 64,
                rays: 64,
            };
            let scene = scene(vec![floor(), block]);
            let mut baker = SkyVisibilityBaker::new(SkyOccluders::of_scene(&scene), quality)
                .expect("triangles");
            let mut inside = 0;
            baker.occluders.finish();
            for z in 0..baker.grid.size[2] {
                for y in 0..baker.grid.size[1] {
                    for x in 0..baker.grid.size[0] {
                        let centre = baker.grid.centre([x, y, z]);
                        let within = centre.abs().max_element() < 0.6 && centre.y > 0.0;
                        inside += u32::from(within);
                        let cell = baker.cell([x, y, z]);
                        assert!(cell.inside || !within, "{centre}");
                    }
                }
            }
            let baked = bake(&scene);
            let [sky, ..] = parts_at(&baked, Vec3::new(0.0, 0.55, 0.0));
            assert!(sky[0] > 0.4, "{inside} cells inside, {sky:?}");
        }
    }

    #[test]
    fn glass_and_moving_parts_hide_nothing() {
        let room = |material: CpuMaterial, node_index| CpuPrimitive {
            material,
            node_index,
            ..boxed(
                Vec3::new(-3.0, 0.0, -3.0),
                Vec3::new(3.0, 3.0, 3.0),
                true,
                &[],
            )
        };
        let glass = CpuMaterial {
            alpha_mode: AlphaMode::Blend,
            ..CpuMaterial::default()
        };
        assert!(SkyOccluders::of_scene(&scene(vec![room(glass, None)])).is_empty());
        let mut moving = scene(vec![room(CpuMaterial::default(), Some(0))]);
        assert!(
            !SkyOccluders::of_scene(&moving).is_empty(),
            "still without a clip"
        );
        moving.nodes.push(CpuNode {
            parent: None,
            translation: Vec3::ZERO,
            rotation: glam::Quat::IDENTITY,
            scale: Vec3::ONE,
        });
        moving.animations.push(CpuAnimation {
            name: String::new(),
            duration: 1.0,
            channels: vec![CpuAnimationChannel {
                node: 0,
                times: vec![0.0, 1.0],
                values: ChannelValues::Translation(vec![Vec3::ZERO, Vec3::Y]),
                interpolation: Interpolation::Linear,
            }],
        });
        assert!(SkyOccluders::of_scene(&moving).is_empty());
        assert!(SkyVisibilityBaker::new(SkyOccluders::default(), QUALITY).is_none());
    }

    #[test]
    fn steps_bake_what_one_call_does_and_a_cancelled_bake_gives_nothing() {
        let scene = scene(vec![
            floor(),
            boxed(Vec3::splat(0.0), Vec3::splat(2.0), false, &[]),
        ]);
        let whole = bake(&scene);
        let mut baker =
            SkyVisibilityBaker::new(SkyOccluders::of_scene(&scene), QUALITY).expect("triangles");
        let mut steps = 1;
        let stepped = loop {
            if let Some(baked) = baker.step(5000) {
                break baked;
            }
            steps += 1;
        };
        assert!(steps > 10, "{steps} steps");
        assert_eq!(stepped, whole);
        assert_eq!(
            whole.texels.len() as u32,
            PARTS * whole.size.iter().product::<u32>()
        );
        assert_eq!(
            SkyVisibility::bake(
                SkyOccluders::of_scene(&scene),
                QUALITY,
                &AtomicBool::new(true)
            ),
            None
        );
    }

    #[test]
    fn the_grid_spends_its_cells_on_cubes_over_the_whole_scene() {
        for high in [
            Vec3::ONE,
            Vec3::new(100.0, 3.0, 40.0),
            Vec3::new(10.0, 0.0, 10.0),
        ] {
            let grid = Grid::over((Vec3::ZERO, high), 4000);
            let count: u32 = grid.size.iter().product();
            assert!((1000..=4000).contains(&count), "{high}: {:?}", grid.size);
            assert!(grid.size.iter().all(|&n| n >= 2), "{high}: {:?}", grid.size);
            assert!(grid.centre([0; 3]).cmple(Vec3::splat(1e-4)).all(), "{high}");
            let last = grid.centre(grid.size.map(|n| n - 1));
            assert!(last.cmpge(high - 1e-4).all(), "{high}: {last}");
        }
    }

    /// A train or a cable: cubes for its thickness alone would make a texture no device has to take.
    #[test]
    fn a_long_scene_keeps_within_the_longest_texture() {
        for axis in Vec3::AXES {
            let high = Vec3::ONE + 999.0 * axis;
            let grid = Grid::over((Vec3::ZERO, high), 96 * 1024);
            let longest = grid.size.into_iter().max();
            assert!(longest.is_some_and(|n| (600..=LONGEST).contains(&n)));
            const { assert!(LONGEST * PARTS <= 2048) };
            let last = grid.centre(grid.size.map(|n| n - 1));
            assert!(last.cmpge(high - 1e-3).all(), "{axis}: {last}");
        }
    }

    /// A flattened model hides the sky with the same triangles as its scene, for the C++ renderer's bake.
    #[test]
    fn a_flattened_model_hides_what_its_scene_does() {
        for (name, share_meshes) in [
            ("cube_on_plane.gltf", false),
            ("moving_parts.gltf", false),
            ("instanced_props.gltf", false),
            ("instanced_props.gltf", true),
        ] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/assets")
                .join(name);
            let scene = crate::load_gltf(&path).expect("loads");
            let options = crate::LoadOptions {
                share_meshes,
                ..crate::LoadOptions::default()
            };
            let model = crate::flat::load_flat(&path, &options).expect("flattens");
            assert_eq!(!model.instances.is_empty(), share_meshes, "{name}");
            let (of_scene, of_flat) = (
                SkyOccluders::of_scene(&scene),
                SkyOccluders::of_flat(&model),
            );
            assert!(!of_scene.is_empty(), "{name}");
            let corners = |occluders: &SkyOccluders| {
                let mut all: Vec<[i64; 9]> = Vec::new();
                for triangle in &occluders.0 {
                    let [a, b] = triangle
                        .edges
                        .map(|edge| Vec3::from_array(edge) + Vec3::from_array(triangle.corner));
                    let flat = [triangle.corner, a.to_array(), b.to_array()];
                    let mut rounded = [0; 9];
                    for (out, value) in rounded.iter_mut().zip(flat.as_flattened()) {
                        *out = (value * 1e4).round() as i64;
                    }
                    all.push(rounded);
                }
                all.sort_unstable();
                all
            };
            assert_eq!(corners(&of_flat), corners(&of_scene), "{name}");
            // One triangle over the limit hides nothing at all, in either renderer.
            let count = of_scene.0.len();
            assert_eq!(
                SkyOccluders::of_flat_within(&model, count).0.len(),
                count,
                "{name}"
            );
            assert!(SkyOccluders::of_flat_within(&model, count - 1).is_empty());
            assert!(!SkyOccluders::of_scene_within(&scene, count).is_empty());
            assert!(SkyOccluders::of_scene_within(&scene, count - 1).is_empty());
        }
    }

    #[test]
    fn a_job_hands_its_grid_over_once_and_places_it_with_its_model() {
        let scene = scene(vec![floor()]);
        let gather = move || SkyOccluders::of_scene(&scene);
        let mut job = SkyVisibilityJob::start(gather, QUALITY);
        let baked = loop {
            if let Some(baked) = job.poll() {
                break baked.expect("a floor");
            }
            std::thread::yield_now();
        };
        assert_eq!(job.poll(), Some(None), "handed over");
        let root = Mat4::from_translation(Vec3::new(5.0, 1.0, -3.0)) * Mat4::from_rotation_y(0.7);
        let rows = baked.place().rows(root);
        for (corner, expected) in [
            (baked.low, Vec3::ZERO),
            (baked.low + baked.extent, Vec3::ONE),
        ] {
            let at = root.transform_point3(corner).extend(1.0);
            let place = [rows[0], rows[1], rows[2]].map(|row| at.dot(row.into()));
            assert!(
                (Vec3::from_array(place) - expected).length() < 1e-5,
                "{place:?}"
            );
        }
        assert_eq!(rows[3][..3], baked.extent.to_array());
        assert_eq!(
            baked.place().rows(Mat4::from_scale(Vec3::ZERO)),
            [[0.0; 4]; 4],
            "no way back into the grid"
        );
        let mut nothing = SkyVisibilityJob::start(SkyOccluders::default, QUALITY);
        while nothing.poll().is_none() {
            std::thread::yield_now();
        }
    }
}
