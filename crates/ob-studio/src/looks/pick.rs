//! Picking a texture in the 3D view: the texture of the surface a mouse ray meets first.
//!
//! The viewport finds the placements near the ray ([`ob_assets::world::World`]'s boxes); this tests a placed solid's
//! triangles, in the solid's own space, and says which texture the nearest hit triangle's material draws.

use glam::{Mat4, Vec3};
use ob_formats::formats::solid::Solid;

/// The nearest triangle of `solid` (placed with `transform`) the ray from `eye` along `dir` meets: the distance
/// along `dir` (world units) and the hash of the texture its material draws. `dir` need not be unit length.
pub fn triangle_hit(solid: &Solid, transform: &Mat4, eye: Vec3, dir: Vec3) -> Option<(f32, u32)> {
    let inv = transform.inverse();
    let (o, d) = (inv.transform_point3(eye), inv.transform_vector3(dir.normalize_or_zero()));
    let mut best: Option<(f32, u32)> = None;
    for m in &solid.materials {
        let Some(&hash) = solid.textures.get(m.texture_slot as usize) else { continue };
        let first = m.first_index as usize;
        let end = (first + m.index_count as usize).min(solid.indices.len());
        let mut k = first;
        while k + 3 <= end {
            let v = |j: usize| solid.vertices.get(solid.indices[k + j] as usize).map(|v| Vec3::from_array(v.position));
            if let (Some(a), Some(b), Some(c)) = (v(0), v(1), v(2))
                && let Some(t) = ray_triangle(o, d, a, b, c)
                && best.is_none_or(|(bt, _)| t < bt)
            {
                best = Some((t, hash));
            }
            k += 3;
        }
    }
    best
}

/// Möller–Trumbore, both faces: the distance along `d` to the triangle `a b c`.
pub fn ray_triangle(o: Vec3, d: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let (e1, e2) = (b - a, c - a);
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-9 {
        return None;
    }
    let inv = 1.0 / det;
    let s = o - a;
    let u = s.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = d.dot(q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = e2.dot(q) * inv;
    (t > 1e-4).then_some(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_hits_a_triangle_from_either_side_and_misses_beside_it() {
        let (a, b, c) = (Vec3::new(-1.0, -1.0, 0.0), Vec3::new(1.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(ray_triangle(Vec3::new(0.0, 0.0, 5.0), -Vec3::Z, a, b, c), Some(5.0));
        assert_eq!(ray_triangle(Vec3::new(0.0, 0.0, -5.0), Vec3::Z, a, b, c), Some(5.0));
        assert_eq!(ray_triangle(Vec3::new(3.0, 0.0, 5.0), -Vec3::Z, a, b, c), None);
        // Behind the start.
        assert_eq!(ray_triangle(Vec3::new(0.0, 0.0, 5.0), Vec3::Z, a, b, c), None);
    }
}

#[cfg(test)]
mod solid_tests {
    use ob_formats::formats::solid::{Material, Vertex};

    use super::*;

    fn quad() -> Solid {
        let v = |x: f32, y: f32| Vertex { position: [x, y, 0.0], color: [255; 4], uv: [0.0; 2] };
        Solid {
            name: "QUAD".into(),
            hash: 1,
            bbox_min: [-1.0, -1.0, 0.0],
            bbox_max: [1.0, 1.0, 0.0],
            textures: vec![0xAA, 0xBB],
            vertices: vec![v(-1.0, -1.0), v(1.0, -1.0), v(1.0, 1.0), v(-1.0, 1.0)],
            normals: vec![],
            light_materials: vec![],
            indices: vec![0, 1, 2, 0, 2, 3],
            materials: vec![
                Material { texture_slot: 0, light_material: 0xFF, first_index: 0, index_count: 3, flags: 0 },
                Material { texture_slot: 1, light_material: 0xFF, first_index: 3, index_count: 3, flags: 0 },
            ],
            mesh_flags: 0,
            markers: vec![],
            light_markers: vec![],
        }
    }

    #[test]
    fn the_hit_triangle_names_its_materials_texture_in_the_placed_space() {
        let s = quad();
        let at = Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0));
        // Down onto the lower right half (first triangle) and the upper left half (second).
        let hit = |x: f32, y: f32| triangle_hit(&s, &at, Vec3::new(10.0 + x, y, 5.0), -Vec3::Z);
        assert_eq!(hit(0.5, -0.5), Some((5.0, 0xAA)));
        assert_eq!(hit(-0.5, 0.5), Some((5.0, 0xBB)));
        // Beside the quad, and where the quad is not placed.
        assert_eq!(hit(3.0, 0.0), None);
        assert_eq!(triangle_hit(&s, &at, Vec3::new(0.0, 0.0, 5.0), -Vec3::Z), None);
    }
}
