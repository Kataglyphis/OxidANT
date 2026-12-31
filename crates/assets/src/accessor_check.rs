//! The glTF 2.0 accessor rules gltf 1.4.1's reader assumes but never checks: it panics on a file that breaks them.
//! An attribute may take any format KHR_mesh_quantization adds, whether or not the file declares it.

use anyhow::{ensure, Context};
use gltf::accessor::{DataType, Dimensions};
use gltf::animation::Property;
use gltf::json::validation::Checked;
use gltf::mesh::Semantic;
use DataType::{F32, I16, I8, U16, U32, U8};
use Dimensions::{Mat4, Scalar, Vec2, Vec3, Vec4};

/// Every accessor a primitive reads has a format its semantic allows, at least one element, and fits its view.
pub(crate) fn check_primitive_accessors(document: &gltf::Document) -> anyhow::Result<()> {
    for mesh in document.meshes() {
        for primitive in mesh.primitives() {
            let at = || format!("meshes[{}].primitives[{}]", mesh.index(), primitive.index());
            for (semantic, accessor) in primitive.attributes() {
                let rule = attribute_rule(&semantic);
                check(&accessor, rule).with_context(|| format!("{}.{semantic:?}", at()))?;
            }
            if let Some(indices) = primitive.indices() {
                check(&indices, INDICES).with_context(|| format!("{}.indices", at()))?;
            }
            for target in primitive.morph_targets() {
                let deltas = [
                    (target.positions(), MORPH_POSITIONS),
                    (target.normals(), MORPH_DIRECTIONS),
                    (target.tangents(), MORPH_DIRECTIONS),
                ];
                for (accessor, rule) in deltas {
                    if let Some(accessor) = accessor {
                        check(&accessor, rule).with_context(|| format!("{} morph target", at()))?;
                    }
                }
            }
        }
    }
    Ok(())
}

/// Every skin's inverse bind matrices are float MAT4s that fit their view: `load_flat` poses skins with them.
pub(crate) fn check_skin_accessors(document: &gltf::Document) -> anyhow::Result<()> {
    for skin in document.skins() {
        if let Some(accessor) = skin.inverse_bind_matrices() {
            check(&accessor, INVERSE_BINDS)
                .with_context(|| format!("skins[{}].inverseBindMatrices", skin.index()))?;
        }
    }
    Ok(())
}

/// One animation channel names a node and a property, and its sampler's times and values have the formats that property
/// allows and fit their views.
pub(crate) fn check_channel(
    document: &gltf::Document,
    channel: &gltf::animation::Channel,
) -> anyhow::Result<()> {
    // gltf-json validates a channel's sampler but not its target, both of whose fields `Target` unwraps.
    let animation = &document.as_json().animations[channel.animation().index()];
    let target = &animation.channels[channel.index()].target;
    let (node, nodes) = (target.node.value(), document.nodes().len());
    ensure!(node < nodes, "it moves node {node} of {nodes}");
    ensure!(
        matches!(target.path, Checked::Valid(_)),
        "it moves no property glTF has"
    );
    let sampler = channel.sampler();
    let output = match channel.target().property() {
        Property::Translation | Property::Scale => KEY_VECTORS,
        Property::Rotation => KEY_ROTATIONS,
        Property::MorphTargetWeights => KEY_WEIGHTS,
    };
    check(&sampler.input(), KEY_TIMES).context("sampler input")?;
    check(&sampler.output(), output).context("sampler output")
}

/// One attribute of `EXT_mesh_gpu_instancing` has the format the extension allows it and fits its view.
pub(crate) fn check_instance_attribute(
    accessor: &gltf::Accessor,
    rotation: bool,
) -> anyhow::Result<()> {
    // Without a view nothing in the file bounds the count, and each element is one more copy of a mesh.
    ensure!(
        accessor.view().is_some(),
        "accessor {} has no buffer view",
        accessor.index()
    );
    let rule = if rotation {
        INSTANCE_ROTATIONS
    } else {
        KEY_VECTORS
    };
    check(accessor, rule)
}

/// The formats an accessor may have; `unit` when an integer one must be `normalized`, as a direction's or a rotation's.
#[derive(Clone, Copy)]
struct Rule {
    formats: &'static [(DataType, Dimensions)],
    unit: bool,
}

const fn any(formats: &'static [(DataType, Dimensions)]) -> Rule {
    Rule {
        formats,
        unit: false,
    }
}

const fn unit(formats: &'static [(DataType, Dimensions)]) -> Rule {
    Rule {
        formats,
        unit: true,
    }
}

const POSITIONS: Rule = any(&[
    (F32, Vec3),
    (I8, Vec3),
    (U8, Vec3),
    (I16, Vec3),
    (U16, Vec3),
]);
const NORMALS: Rule = unit(&[(F32, Vec3), (I8, Vec3), (I16, Vec3)]);
const TANGENTS: Rule = unit(&[(F32, Vec4), (I8, Vec4), (I16, Vec4)]);
const TEX_COORDS: Rule = any(&[
    (F32, Vec2),
    (I8, Vec2),
    (U8, Vec2),
    (I16, Vec2),
    (U16, Vec2),
]);
const COLORS: Rule = any(&[
    (F32, Vec3),
    (U8, Vec3),
    (U16, Vec3),
    (F32, Vec4),
    (U8, Vec4),
    (U16, Vec4),
]);
const JOINTS: Rule = any(&[(U8, Vec4), (U16, Vec4)]);
const WEIGHTS: Rule = any(&[(F32, Vec4), (U8, Vec4), (U16, Vec4)]);
const INDICES: Rule = any(&[(U8, Scalar), (U16, Scalar), (U32, Scalar)]);
const MORPH_POSITIONS: Rule = any(&[(F32, Vec3), (I8, Vec3), (I16, Vec3)]);
const INVERSE_BINDS: Rule = any(&[(F32, Mat4)]);
/// Morph NORMAL and TANGENT deltas, both vec3.
const MORPH_DIRECTIONS: Rule = unit(&[(F32, Vec3), (I8, Vec3), (I16, Vec3)]);

const KEY_TIMES: Rule = any(&[(F32, Scalar)]);
const KEY_VECTORS: Rule = any(&[(F32, Vec3)]);
const KEY_ROTATIONS: Rule = unit(&[
    (F32, Vec4),
    (I8, Vec4),
    (U8, Vec4),
    (I16, Vec4),
    (U16, Vec4),
]);
const INSTANCE_ROTATIONS: Rule = unit(&[(F32, Vec4), (I8, Vec4), (I16, Vec4)]);
const KEY_WEIGHTS: Rule = unit(&[
    (F32, Scalar),
    (I8, Scalar),
    (U8, Scalar),
    (I16, Scalar),
    (U16, Scalar),
]);

/// The rule per semantic; exhaustive, so gltf's `extras` feature (application attributes) must choose one here.
fn attribute_rule(semantic: &Semantic) -> Rule {
    match semantic {
        Semantic::Positions => POSITIONS,
        Semantic::Normals => NORMALS,
        Semantic::Tangents => TANGENTS,
        Semantic::TexCoords(_) => TEX_COORDS,
        Semantic::Colors(_) => COLORS,
        Semantic::Joints(_) => JOINTS,
        Semantic::Weights(_) => WEIGHTS,
    }
}

fn check(accessor: &gltf::Accessor, rule: Rule) -> anyhow::Result<()> {
    let format = (accessor.data_type(), accessor.dimensions());
    ensure!(
        rule.formats.contains(&format),
        "accessor {} is {format:?}, which this attribute cannot be",
        accessor.index()
    );
    ensure!(
        !rule.unit || format.0 == F32 || accessor.normalized(),
        "accessor {} is {format:?} but not normalized, as it must be",
        accessor.index()
    );
    ensure!(
        accessor.count() > 0,
        "accessor {} has no elements",
        accessor.index()
    );
    let size = accessor.size();
    if let Some(view) = accessor.view() {
        fits(&view, accessor.offset(), accessor.count(), size)
            .with_context(|| format!("accessor {}", accessor.index()))?;
    }
    if let Some(sparse) = accessor.sparse() {
        let count = sparse.count();
        ensure!(
            count > 0,
            "accessor {}'s sparse block has no elements",
            accessor.index()
        );
        let indices = sparse.indices();
        fits(
            &indices.view(),
            indices.offset(),
            count,
            indices.index_type().size(),
        )
        .with_context(|| format!("accessor {}'s sparse indices", accessor.index()))?;
        let values = sparse.values();
        fits(&values.view(), values.offset(), count, size)
            .with_context(|| format!("accessor {}'s sparse values", accessor.index()))?;
    }
    Ok(())
}

/// `count` elements of `size` bytes from `offset`, at the view's stride, end inside the view.
fn fits(view: &gltf::buffer::View, offset: usize, count: usize, size: usize) -> anyhow::Result<()> {
    let stride = view.stride().unwrap_or(size);
    ensure!(
        stride >= size,
        "stride {stride} is below the element size {size}"
    );
    let end = stride
        .checked_mul(count - 1)
        .and_then(|span| span.checked_add(offset))
        .and_then(|start| start.checked_add(size));
    ensure!(
        end.is_some_and(|end| end <= view.length()),
        "{count} elements of {size} bytes at offset {offset} overrun buffer view {} ({} bytes)",
        view.index(),
        view.length()
    );
    Ok(())
}
