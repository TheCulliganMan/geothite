//! One Blender object per independent, node-named scenery piece. Keep
//! material seams in the index buffer, without spawning material entities
//! per flower or mineral. All models share the terrain upload and cutaway.

mod glazing;

use std::collections::{BTreeMap, HashMap};

use bevy::math::{Quat, Vec3};

use super::{Source, geometry};
use crate::mesh::SurfaceMeshData;
use crate::scenery_finish;

pub(crate) type Collection = BTreeMap<String, Piece>;

#[derive(Default)]
pub(crate) struct Piece {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    radius: f32,
    windows: Vec<glazing::Corner>,
}

struct Vertex {
    position: Vec3,
    normal: Vec3,
    pigment: Vec3,
    emission: Vec3,
    finish_v: f32,
}

/// Decode a bounded selection of texture-free, opaque objects. The named
/// parts use the Blender origin as the anchor for all rotations and scales.
pub(crate) fn read(source: Source<'_>, max_indices: usize) -> Option<Collection> {
    decode(source, max_indices, None)
}

/// Read an exterior lot in source pixels, with its southwest corner at zero.
/// Only its rectangular outward-facing window materials receive pane UVs.
pub(crate) fn street(
    source: Source<'_>,
    max_indices: usize,
    [width, depth]: [f32; 2],
) -> Option<Collection> {
    decode(source, max_indices, Some(Vec3::new(width, 0., -depth) * 0.5))
}

fn decode(source: Source<'_>, max_indices: usize, center: Option<Vec3>) -> Option<Collection> {
    let mut collection = Collection::new();
    geometry::read(source, max_indices, |primitive| {
        if primitive.node.is_empty() {
            return None;
        }
        let piece = collection.entry(primitive.node.to_owned()).or_default();
        if let Some(center) = center {
            glazing::capture(piece, &primitive, center);
        }
        let pbr = primitive.material.pbr_metallic_roughness();
        let pigment = Vec3::from_slice(&pbr.base_color_factor()[..3]);
        let emission = Vec3::from_array(primitive.material.emissive_factor());
        let finish_v = if pbr.metallic_factor() > 0. || pbr.roughness_factor() < 0.6 {
            scenery_finish::material_uv(pbr.roughness_factor(), pbr.metallic_factor())[1]
        } else {
            scenery_finish::ATLAS_PAINT_UV[1]
        };
        let first = piece.vertices.len() as u32;
        for (point, normal) in primitive.positions.into_iter().zip(primitive.normals) {
            let position = Vec3::from_array(point);
            piece.radius = piece.radius.max(position.x.hypot(position.z));
            piece.vertices.push(Vertex {
                position,
                normal: Vec3::from_array(normal),
                pigment,
                emission,
                finish_v,
            });
        }
        piece.indices.extend(primitive.indices.into_iter().map(|i| i + first));
        Some(())
    })?;
    Some(collection)
}

impl Piece {
    /// Share light across paint seams on rounded volumes before instancing.
    /// Preserve the artist's smooth normals and the sharp lips of overhangs.
    pub(crate) fn soften_creases(&mut self) {
        // Several paint groups may repeat one side of the same crease.
        // Count that direction only once, irrespective of triangulation.
        let key = |p: Vec3| p.to_array().map(|v| (v * 4096.).round() as i32);
        let mut corners = HashMap::<[i32; 3], Vec<Vec3>>::new();
        for vertex in &self.vertices {
            let normals = corners.entry(key(vertex.position)).or_default();
            if !normals.iter().any(|n| n.dot(vertex.normal) > 0.9999) {
                normals.push(vertex.normal);
            }
        }
        for vertex in &mut self.vertices {
            let normals = &corners[&key(vertex.position)];
            if normals.len() < 2 || vertex.emission.max_element() > 0. {
                continue;
            }
            // A rolling surface shares light freely. Across a right angle
            // borrow just a narrow highlight from the adjoining face.
            let mut sum = Vec3::ZERO;
            for &n in normals {
                let share = ((vertex.normal.dot(n) + 0.10) * 1.20).clamp(0., 1.);
                sum += n * share;
            }
            vertex.normal = sum.try_normalize().unwrap_or(vertex.normal);
        }
    }

    /// Horizontal extent in model pixels, before placement. The hoist and
    /// fly of a sewn flag follow this span even on differently sized masts.
    pub(crate) fn x_bounds(&self) -> Option<[f32; 2]> {
        let start = self.vertices.first()?.position.x;
        Some(self.vertices.iter().fold([start; 2], |[lo, hi], v| {
            [lo.min(v.position.x), hi.max(v.position.x)]
        }))
    }

    /// Smallest yaw-independent ground circle about the authored anchor.
    pub(crate) fn radius(&self) -> f32 {
        self.radius
    }

    /// Place a piece with positive scale. The caller shades each original
    /// pigment using the scaled offset, final normal, base color and emission.
    pub(crate) fn append(
        &self,
        mesh: &mut SurfaceMeshData,
        root: Vec3,
        scale: Vec3,
        turn: Quat,
        paint: impl Fn(Vec3, Vec3, Vec3, Vec3) -> (Vec3, [f32; 2]),
    ) {
        self.append_finished(mesh, root, scale, turn, |p, n, base, light, _| {
            paint(p, n, base, light)
        });
    }

    /// Offer the source finish to the painter. Transparent, emissive and
    /// animated parts may supply a different material for a whole primitive.
    pub(crate) fn append_finished(
        &self,
        mesh: &mut SurfaceMeshData,
        root: Vec3,
        scale: Vec3,
        turn: Quat,
        paint: impl Fn(Vec3, Vec3, Vec3, Vec3, [f32; 2]) -> (Vec3, [f32; 2]),
    ) {
        let first = mesh.positions.len() as u32;
        let inverse = scale.recip();
        for v in &self.vertices {
            let local = v.position * scale;
            let normal = turn * (v.normal * inverse).normalize_or_zero();
            let finish = [scenery_finish::ATLAS_PAINT_UV[0], v.finish_v];
            let (color, uv) = paint(local, normal, v.pigment, v.emission, finish);
            mesh.positions.push((root + turn * local).to_array());
            mesh.normals.push(normal.to_array());
            mesh.colors.push(color.extend(1.).to_array());
            mesh.uvs.push(uv);
        }
        for pane in &self.windows {
            mesh.uvs[first as usize + pane.index] = pane.uv;
        }
        mesh.indices.extend(self.indices.iter().map(|&i| i + first));
    }
}
