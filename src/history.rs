//! A topology-preserving stroke only needs to retain changed vertex positions.
//! Structural operations retain the previous scene, sharing unchanged meshes.
use super::*;
pub enum Entry {
    Scene(Scene, usize, workspace::Book),
    Stroke {
        object: usize,
        points: Vec<(usize, Vec3)>,
    },
}
impl Entry {
    pub fn compact(&mut self, parts: &Scene, index: usize) {
        let Self::Scene(before, active, _) = self else {
            return;
        };
        if *active != index || before.len() != parts.len() || index >= parts.len() {
            return;
        }
        let old = &before[index].mesh;
        let new = &parts[index].mesh;
        if old.p.len() != new.p.len() || old.f != new.f {
            return;
        }
        let points = old
            .p
            .iter()
            .zip(&new.p)
            .enumerate()
            .filter_map(|(i, (&p, &q))| (p != q).then_some((i, p)))
            .collect();
        *self = Self::Stroke {
            object: index,
            points,
        };
    }
    pub fn swap(mut self, parts: &mut Scene, idx: &mut usize, book: &mut workspace::Book) -> Self {
        match &mut self {
            Self::Scene(scene, i, saved) => {
                std::mem::swap(book, saved);
                std::mem::swap(parts, scene);
                std::mem::swap(idx, i)
            }
            Self::Stroke { object, points } => {
                *idx = *object;
                let mesh = Arc::make_mut(&mut parts[*idx].mesh);
                for (i, p) in points {
                    std::mem::swap(&mut mesh.p[*i], p)
                }
            }
        }
        self
    }
}
