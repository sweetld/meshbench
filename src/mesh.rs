use glam::*;
use manifold3d::Manifold as Solid;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};
pub type Result<T> = std::result::Result<T, String>;
pub type Tri = [u32; 3];
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Mesh {
    pub p: Vec<Vec3>,
    pub f: Vec<Tri>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Part {
    pub name: String,
    pub mesh: Arc<Mesh>,
    pub visible: bool,
    #[serde(default)]
    pub groups: std::collections::BTreeMap<String, Arc<Vec<usize>>>,
}
impl Part {
    pub fn new(name: &str, m: Mesh) -> Self {
        Self {
            name: name.into(),
            mesh: Arc::new(m),
            visible: true,
            groups: Default::default(),
        }
    }
}
pub fn edge(a: u32, b: u32) -> [u32; 2] {
    [a.min(b), a.max(b)]
}
pub fn bounds(it: impl Iterator<Item = Vec3>) -> (Vec3, Vec3) {
    it.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), p| {
        (l.min(p), h.max(p))
    })
}
#[derive(Clone, Default)]
pub struct BrushOptions {
    pub compute: Option<Arc<crate::compute::Compute>>,
    pub hardness: f32,
    pub front_only: bool,
    pub mirror: usize,
    pub detail: usize,
}
impl Mesh {
    pub fn check(&self) -> Result<()> {
        if self.f.is_empty()
            || self.p.iter().any(|p| !p.is_finite())
            || self.f.iter().flatten().any(|&i| i as usize >= self.p.len())
        {
            return Err("Empty mesh or invalid coordinates / triangle indices".into());
        }
        Ok(())
    }
    pub fn tri(&self, i: usize) -> [Vec3; 3] {
        self.f[i].map(|v| self.p[v as usize])
    }
    pub fn bounds(&self) -> (Vec3, Vec3) {
        bounds(self.p.iter().copied())
    }
    pub fn center(&self) -> Vec3 {
        let (l, h) = self.bounds();
        (l + h) * 0.5
    }
    pub fn normal(&self, i: usize) -> Vec3 {
        let [a, b, c] = self.tri(i);
        (b - a).cross(c - a)
    }
    pub fn normals(&self) -> Vec<Vec3> {
        let mut n = vec![Vec3::ZERO; self.p.len()];
        for (i, f) in self.f.iter().enumerate() {
            let t = self.normal(i);
            for &j in f {
                n[j as usize] += t
            }
        }
        n.iter_mut().for_each(|a| *a = a.normalize_or_zero());
        n
    }
    pub fn transform(&mut self, t: Mat4) {
        for p in &mut self.p {
            *p = t.transform_point3(*p)
        }
        if t.determinant() < 0.0 {
            self.flip()
        }
    }
    pub fn flip(&mut self) {
        for f in &mut self.f {
            f.swap(1, 2)
        }
    }
    pub fn append(&mut self, m: &Self) {
        let off = self.p.len() as u32;
        self.p.extend(&m.p);
        self.f.extend(m.f.iter().map(|f| f.map(|j| j + off)))
    }
    pub fn manifold(&self) -> Result<Solid> {
        let points: Vec<_> = self.p.iter().flat_map(|v| v.to_array()).collect();
        Solid::from_mesh_f32(&points, 3, self.f.as_flattened())
            .map_err(|e| format!("Closed, consistently wound mesh required ({e:?})"))
    }
    pub fn from(s: Solid) -> Self {
        let (p, stride, f) = s.to_mesh_f32();
        if stride < 3 {
            return Self::default();
        }
        Self {
            p: p.chunks_exact(stride).map(Vec3::from_slice).collect(),
            f: f.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect(),
        }
    }
    pub fn primitive(name: &str, size: f32) -> Self {
        let d = size as f64;
        let mut m = match name {
            "Cube" => Self::from(Solid::cube(d, d, d, true)),
            "Sphere" => Self::from(Solid::sphere(d / 2., 80)),
            "Cone" | "Cylinder" => Self::from(Solid::cylinder(
                d,
                d / 2.,
                if name == "Cone" { 0. } else { d / 2. },
                80,
                false,
            )),
            _ => Self::vase(),
        };
        let (l, h) = m.bounds();
        m.transform(Mat4::from_translation(-l.z * Vec3::Z));
        m.transform(Mat4::from_scale(Vec3::splat(size / (h - l).max_element())));
        m
    }
    pub fn vase() -> Self {
        let mut m = Self::default();
        const N: u32 = 144;
        const H: u32 = 70;
        for k in 0..2 {
            for j in 0..=H {
                for i in 0..N {
                    let t = i as f32 * std::f32::consts::TAU / N as f32;
                    let z = j as f32 / H as f32;
                    let r = 23. + 9. * (z * 5.7).sin() + 5. * z + 1.8 * (t * 14. - z * 9.).cos()
                        - k as f32 * 2.3;
                    m.p.push(vec3(
                        r * t.cos(),
                        r * t.sin(),
                        z * (88. - k as f32 * 2.4) + k as f32 * 2.4,
                    ));
                }
            }
        }
        let n = N * (H + 1);
        for k in 0..2 {
            let cap = m.p.len() as u32;
            m.p.push(vec3(0., 0., k as f32 * 2.4));
            for i in 0..N {
                let a = i + k * n;
                let b = (i + 1) % N + k * n;
                m.f.push(if k == 0 { [cap, b, a] } else { [cap, a, b] });
                for j in 0..H {
                    let (mut x, mut y) = (a + j * N, b + j * N);
                    if k == 1 {
                        std::mem::swap(&mut x, &mut y)
                    }
                    m.f.extend([[x, y, y + N], [x, y + N, x + N]])
                }
                if k == 0 {
                    let (x, y) = (a + H * N, b + H * N);
                    m.f.extend([[x, y, y + n], [x, y + n, x + n]])
                }
            }
        }
        m
    }
    pub fn compact(&mut self) {
        let mut map = HashMap::new();
        let mut p = vec![];
        for f in &mut self.f {
            for j in f {
                *j = *map.entry(*j).or_insert_with(|| {
                    p.push(self.p[*j as usize]);
                    (p.len() - 1) as u32
                })
            }
        }
        self.p = p
    }
    pub fn subset(&self, sel: &HashSet<usize>, keep: bool) -> Self {
        let mut m = Self {
            p: self.p.clone(),
            f: self
                .f
                .iter()
                .enumerate()
                .filter_map(|(i, &f)| (sel.contains(&i) == keep).then_some(f))
                .collect(),
        };
        m.compact();
        m
    }
    pub fn reduce(&mut self, ratio: f32) -> Result<()> {
        self.simplify(ratio, None)
    }
    pub fn simplify(&mut self, ratio: f32, error: Option<f32>) -> Result<()> {
        let points: Vec<_> = self.p.iter().map(|p| p.to_array()).collect();
        let data = meshopt::VertexDataAdapter::new(bytemuck::cast_slice(&points), 12, 0)
            .map_err(|e| e.to_string())?;
        let f = meshopt::simplify(
            self.f.as_flattened(),
            &data,
            (self.f.len() as f32 * ratio) as usize * 3,
            error.unwrap_or(1.),
            meshopt::SimplifyOptions::LockBorder
                | if error.is_some() {
                    meshopt::SimplifyOptions::ErrorAbsolute
                } else {
                    meshopt::SimplifyOptions::None
                },
            None,
        );
        self.f = f.chunks_exact(3).map(|f| [f[0], f[1], f[2]]).collect();
        self.compact();
        self.check()
    }
    pub fn refine(&mut self, region: Option<(Vec3, f32)>) {
        self.split_edges(region, 0.32, None)
    }
    fn split_edges(&mut self, region: Option<(Vec3, f32)>, ratio: f32, mirror: Option<Vec3>) {
        let mut mid = HashMap::new();
        for i in 0..self.f.len() {
            if let Some((pt, r)) = region {
                let [a, b, c] = self.tri(i);
                if closest(pt, a, b, c).distance(pt) > r
                    && !mirror.is_some_and(|q| closest(q, a, b, c).distance(q) <= r)
                {
                    continue;
                }
            }
            let [a, b, c] = self.f[i];
            for (x, y) in [(a, b), (b, c), (c, a)] {
                let (p, q) = (self.p[x as usize], self.p[y as usize]);
                if region.is_some_and(|(_, r)| p.distance(q) <= r * ratio) {
                    continue;
                }
                if region.is_some() && self.f.len() + 2 * (mid.len() + 1) > 1_500_000 {
                    self.p.truncate(self.p.len() - mid.len());
                    return;
                }
                mid.entry(edge(x, y)).or_insert_with(|| {
                    self.p.push((p + q) * 0.5);
                    (self.p.len() - 1) as u32
                });
            }
        }
        self.apply_splits(mid);
    }
    fn apply_splits(&mut self, mid: HashMap<[u32; 2], u32>) {
        if mid.is_empty() {
            return;
        }
        let mut out = Vec::with_capacity(self.f.len() + 2 * mid.len());
        for &[a, b, c] in &self.f {
            if !mid.contains_key(&edge(a, b))
                && !mid.contains_key(&edge(b, c))
                && !mid.contains_key(&edge(c, a))
            {
                out.push([a, b, c]);
                continue;
            }
            if let (Some(&ab), Some(&bc), Some(&ca)) = (
                mid.get(&edge(a, b)),
                mid.get(&edge(b, c)),
                mid.get(&edge(c, a)),
            ) {
                out.extend([[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]);
                continue;
            }
            let mut tris = vec![[a, b, c]];
            for (x, y) in [(a, b), (b, c), (c, a)] {
                if let Some(&m) = mid.get(&edge(x, y)) {
                    for k in 0..tris.len() {
                        let t = tris[k];
                        if let Some(i) = (0..3).find(|&i| t[i] == x && t[(i + 1) % 3] == y) {
                            let z = t[(i + 2) % 3];
                            tris[k] = [x, m, z];
                            tris.push([m, y, z]);
                            break;
                        }
                    }
                }
            }
            out.extend(tris)
        }
        self.f = out
    }
    pub fn average(&self) -> Vec<Vec3> {
        let mut a = vec![Vec3::ZERO; self.p.len()];
        let mut n = vec![0.; a.len()];
        for &[x, y, z] in &self.f {
            for (i, j, k) in [(x, y, z), (y, z, x), (z, x, y)] {
                a[i as usize] += self.p[j as usize] + self.p[k as usize];
                n[i as usize] += 2.
            }
        }
        a.iter_mut().enumerate().for_each(|(i, p)| {
            if n[i] > 0. {
                *p /= n[i]
            } else {
                *p = self.p[i]
            }
        });
        a
    }
    pub fn smooth(&mut self) {
        for s in [0.48, -0.49].repeat(4) {
            let avg = self.average();
            for (p, q) in self.p.iter_mut().zip(avg) {
                *p = p.lerp(q, s)
            }
        }
    }
    pub fn refine_dab(&mut self, pt: Vec3, r: f32, options: &BrushOptions, center: Vec3) {
        let axis = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z][options.mirror];
        let other = pt - 2. * axis * (pt - center).dot(axis);
        let ratio = [0.32, 0.18, 0.09][options.detail];
        for _ in 0..14 {
            let before = self.f.len();
            if before >= 1_500_000 {
                break;
            }
            self.split_edges(Some((pt, r)), ratio, (options.mirror != 0).then_some(other));
            if before == self.f.len() {
                break;
            }
        }
    }
    pub fn sculpt(
        &mut self,
        pt: Vec3,
        n: Vec3,
        r: f32,
        strength: f32,
        kind: &str,
        adaptive: bool,
        options: &BrushOptions,
        center: Vec3,
    ) -> (bool, usize) {
        let axis = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z][options.mirror];
        let reflect = |v: Vec3| v - 2. * axis * axis.dot(v);
        let other = center + reflect(pt - center);
        let mirrored = options.mirror != 0;
        if adaptive {
            self.refine_dab(pt, r, options, center);
        }
        let normals = if matches!(kind, "Inflate" | "Polish") || options.front_only {
            self.normals()
        } else {
            Vec::new()
        };
        let avg = if matches!(kind, "Smooth" | "Polish" | "Scrape") {
            self.average()
        } else {
            Vec::new()
        };
        let weight = |d: f32| {
            let t = ((1. - d / r) / (1. - options.hardness).max(0.01)).clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let other_n = reflect(n);
        if let Some(engine) = options
            .compute
            .as_ref()
            .filter(|_| !matches!(kind, "Scrape" | "Polish"))
        {
            let mode = match kind {
                "Inflate" => 1.,
                "Smooth" => 2.,
                "Flatten" => 3.,
                "Pinch" => 4.,
                "Crease" => 5.,
                _ => 0.,
            };
            let params = [
                pt.extend(r).to_array(),
                n.extend(strength).to_array(),
                other.extend(options.hardness).to_array(),
                other_n.extend(mirrored as u8 as f32).to_array(),
                [
                    mode,
                    options.front_only as u8 as f32,
                    self.p.len() as f32,
                    (normals.len() * 3) as f32,
                ],
            ];
            if let Some(moved) = engine.run(&mut self.p, &normals, &avg, params) {
                return (true, moved);
            }
        }
        let mut moved = 0;
        for (i, p) in self.p.iter_mut().enumerate() {
            let dab = |target: Vec3, normal: Vec3| {
                let delta = target - *p;
                if delta.length_squared() >= r * r
                    || (options.front_only && normals[i].dot(normal) <= 0.)
                {
                    return (Vec3::ZERO, 0.);
                }
                let w = weight(delta.length());
                let tangent = delta - normal * normal.dot(delta);
                let motion = match kind {
                    "Smooth" => avg[i] - *p,
                    "Polish" => normals[i] * normals[i].dot(avg[i] - *p) * 0.7,
                    "Scrape" => normal * normal.dot(avg[i] - *p).min(0.),
                    "Flatten" => normal * normal.dot(delta),
                    "Inflate" => normals[i] * r * 0.16,
                    "Pinch" => tangent * 0.55,
                    "Crease" => tangent * 0.38 - normal * (r * 0.09 * w),
                    _ => normal * r * 0.16,
                };
                (motion * w, w)
            };
            let (mut change, w) = dab(pt, n);
            if mirrored {
                let (second, v) = dab(other, other_n);
                if v > 0. {
                    change = (change + second) * (w.max(v) / (w + v));
                }
            }
            let old = *p;
            *p += change * strength;
            moved += usize::from(*p != old);
        }
        (false, moved)
    }
    pub fn edges(&self) -> HashMap<[u32; 2], (u32, [u32; 2])> {
        let mut e = HashMap::new();
        for &[a, b, c] in &self.f {
            for (x, y) in [(a, b), (b, c), (c, a)] {
                e.entry(edge(x, y)).or_insert((0, [x, y])).0 += 1
            }
        }
        e
    }
    pub fn volume(&self) -> f64 {
        (0..self.f.len())
            .map(|i| {
                let [a, b, c] = self.tri(i).map(|v| v.as_dvec3());
                a.dot(b.cross(c)) / 6.
            })
            .sum()
    }
    pub fn repair(&mut self) {
        self.repair_limited(f32::INFINITY);
    }
    pub fn repair_limited(&mut self, max_span: f32) {
        let mut map = HashMap::new();
        let remap: Vec<_> = self
            .p
            .iter()
            .enumerate()
            .map(|(i, p)| {
                *map.entry(p.to_array().map(|x| if x == 0. { 0 } else { x.to_bits() }))
                    .or_insert(i as u32)
            })
            .collect();
        let mut seen = HashSet::new();
        self.f.retain_mut(|f| {
            *f = f.map(|i| remap[i as usize]);
            let mut k = *f;
            k.sort();
            let [a, b, c] = f.map(|v| self.p[v as usize]);
            (b - a).cross(c - a).length_squared() > 0. && seen.insert(k)
        });
        self.compact();
        self.orient_neighbours();
        let mut next = HashMap::new();
        let mut incoming = HashSet::new();
        // Only traverse vertices with one incoming and one outgoing rim edge.
        let mut blocked = HashSet::new();
        for (count, [a, b]) in self.edges().into_values() {
            if count > 2 {
                blocked.extend([a, b]);
            }
            if count == 1 {
                if next.insert(a, b).is_some() {
                    blocked.insert(a);
                }
                if !incoming.insert(b) {
                    blocked.insert(b);
                }
            }
        }
        next.retain(|a, b| !blocked.contains(a) && !blocked.contains(b));
        while let Some(&start) = next.keys().next() {
            let mut path = vec![start];
            while let Some(x) = next.remove(path.last().unwrap()) {
                if x == start {
                    let (lo, hi) = bounds(path.iter().map(|&v| self.p[v as usize]));
                    if path.len() >= 3 && (hi - lo).length() <= max_span {
                        let c = path.iter().map(|&i| self.p[i as usize]).sum::<Vec3>()
                            / path.len() as f32;
                        let j = self.p.len() as u32;
                        self.p.push(c);
                        path.push(start);
                        for pair in path.windows(2) {
                            self.f.push([pair[1], pair[0], j])
                        }
                    }
                    break;
                }
                path.push(x)
            }
        }
        if self.volume() < 0. {
            self.flip()
        }
    }
    #[cfg(test)]
    pub fn thickness(&self) -> Vec<f32> {
        self.measure(&Default::default(), &Default::default())
    }
    pub fn measure(
        &self,
        progress: &std::sync::atomic::AtomicUsize,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Vec<f32> {
        let tree = Bvh::build(self);
        let eps = (self.bounds().1 - self.bounds().0).length() * 1e-6;
        (0..self.f.len())
            .into_par_iter()
            .map(|i| {
                let [a, b, c] = self.tri(i);
                if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                    return f32::INFINITY;
                }
                progress.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let d = -self.normal(i).normalize_or_zero();
                tree.hit(self, (a + b + c) / 3. + d * eps, d)
                    .map_or(f32::INFINITY, |(t, _)| t + eps)
            })
            .collect()
    }
}
pub fn closest(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let n = (b - a).cross(c - a).normalize_or_zero();
    let q = p - n.dot(p - a) * n;
    let mut best = a;
    let mut inside = n != Vec3::ZERO;
    for (x, y) in [(a, b), (b, c), (c, a)] {
        let d = y - x;
        if d.cross(q - x).dot(n) < 0. {
            inside = false
        }
        let s = x + d * ((p - x).dot(d) / d.length_squared().max(1e-30)).clamp(0., 1.);
        if s.distance_squared(p) < best.distance_squared(p) {
            best = s
        }
    }
    if inside {
        q
    } else {
        best
    }
}
pub struct Bvh {
    lo: Vec3,
    hi: Vec3,
    ids: Vec<usize>,
    children: Option<Box<[Bvh; 2]>>,
}
impl Bvh {
    pub fn build(m: &Mesh) -> Self {
        Self::sub(m, (0..m.f.len()).collect())
    }
    fn sub(m: &Mesh, mut ids: Vec<usize>) -> Self {
        let (lo, hi) = bounds(ids.iter().flat_map(|&i| m.tri(i)));
        let d = hi - lo;
        let children = if ids.len() > 10 {
            let axis = if d.x >= d.y && d.x >= d.z {
                0
            } else if d.y >= d.z {
                1
            } else {
                2
            };
            let center = |i| {
                let [a, b, c] = m.tri(i);
                (a + b + c)[axis]
            };
            let mid = ids.len() / 2;
            ids.select_nth_unstable_by(mid, |&a, &b| center(a).total_cmp(&center(b)));
            let b = ids.split_off(mid);
            Some(Box::new([
                Self::sub(m, std::mem::take(&mut ids)),
                Self::sub(m, b),
            ]))
        } else {
            None
        };
        Self {
            lo,
            hi,
            ids,
            children,
        }
    }
    // Reuse the picking tree after strokes that keep the original triangle indices.
    pub fn refit(&mut self, m: &Mesh) {
        (self.lo, self.hi) = if let Some(children) = &mut self.children {
            for child in children.iter_mut() {
                child.refit(m)
            }
            (
                children[0].lo.min(children[1].lo),
                children[0].hi.max(children[1].hi),
            )
        } else {
            bounds(self.ids.iter().flat_map(|&i| m.tri(i)))
        };
    }
    pub fn near(&self, pt: Vec3, r: f32, out: &mut Vec<usize>) {
        if pt.distance_squared(pt.clamp(self.lo, self.hi)) > r * r {
            return;
        }
        if let Some(nodes) = &self.children {
            for node in nodes.iter() {
                node.near(pt, r, out);
            }
        } else {
            out.extend_from_slice(&self.ids);
        }
    }
    pub fn hit(&self, m: &Mesh, o: Vec3, d: Vec3) -> Option<(f32, usize)> {
        let mut best = (f32::INFINITY, 0);
        self.visit(m, o, d, &mut best);
        best.0.is_finite().then_some(best)
    }
    fn visit(&self, m: &Mesh, o: Vec3, d: Vec3, best: &mut (f32, usize)) {
        let (mut near, mut far) = (0f32, best.0);
        for i in 0..3 {
            if d[i].abs() < 1e-12 {
                if o[i] < self.lo[i] || o[i] > self.hi[i] {
                    return;
                }
            } else {
                let a = (self.lo[i] - o[i]) / d[i];
                let b = (self.hi[i] - o[i]) / d[i];
                near = near.max(a.min(b));
                far = far.min(a.max(b));
                if near > far {
                    return;
                }
            }
        }
        if let Some(kids) = &self.children {
            for k in kids.iter() {
                k.visit(m, o, d, best)
            }
        }
        for &i in &self.ids {
            let [a, b, c] = m.tri(i);
            let (e, f) = (b - a, c - a);
            let h = d.cross(f);
            let det = e.dot(h);
            if det.abs() < 1e-10 {
                continue;
            }
            let s = o - a;
            let u = s.dot(h) / det;
            let q = s.cross(e);
            let v = d.dot(q) / det;
            let t = f.dot(q) / det;
            if u >= 0. && v >= 0. && u + v <= 1. && t > 1e-7 && t < best.0 {
                *best = (t, i)
            }
        }
    }
}
impl Bvh {
    fn nearest(&self, m: &Mesh, p: Vec3, best: &mut f32) {
        if p.clamp(self.lo, self.hi).distance_squared(p) >= *best {
            return;
        }
        if let Some(c) = &self.children {
            let ds = |b: &Bvh| p.clamp(b.lo, b.hi).distance_squared(p);
            let i = usize::from(ds(&c[1]) < ds(&c[0]));
            c[i].nearest(m, p, best);
            c[1 - i].nearest(m, p, best)
        }
        for &i in &self.ids {
            let [a, b, c] = m.tri(i);
            *best = best.min(closest(p, a, b, c).distance_squared(p))
        }
    }
}
impl Mesh {
    pub fn offset(
        &self,
        wall: f32,
        res: f32,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<Mesh> {
        let (l, h) = self.bounds();
        let pitch = (h - l).max_element() / res;
        if wall > 0. && pitch > wall {
            return Err("Raise resolution or increase wall thickness".into());
        }
        let tree = Bvh::build(self);
        let pad = Vec3::splat(pitch * 3.);
        let inner = Solid::from_sdf(
            |x, y, z| {
                if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                    return -1.;
                }
                let p = vec3(x as f32, y as f32, z as f32);
                let d = vec3(0.384, 0.582, 0.711).normalize();
                let inside = tree
                    .hit(self, p, d)
                    .is_some_and(|(_, i)| self.normal(i).dot(d) > 0.);
                let mut dist = f32::INFINITY;
                tree.nearest(self, p, &mut dist);
                ((if inside { dist.sqrt() } else { -dist.sqrt() }) - wall) as f64
            },
            (
                (l - pad).as_dvec3().to_array(),
                (h + pad).as_dvec3().to_array(),
            ),
            pitch as f64,
            0.,
            -1.,
        );
        if inner.is_empty() {
            return Err("No solid interior at these settings".into());
        }
        Ok(Self::from(if wall > 0. {
            self.manifold()?.difference(&inner)
        } else {
            inner
        }))
    }
    pub fn supports(&self, spacing: f32, r: f32, angle: f32, branch: bool) -> Result<Self> {
        let (l, h) = self.bounds();
        let size = (h - l) / spacing;
        if size.x.ceil() * size.y.ceil() > 20000. || spacing <= 2. * r {
            return Err(
                "Increase spacing above twice the post radius and reduce the number of posts."
                    .into(),
            );
        }
        let tree = Bvh::build(self);
        let mut result = Mesh::default();
        let mut rod = |from: Vec3, to: Vec3, radius: f32| {
            let d = to - from;
            let mut m = Mesh::from(Solid::cylinder(
                d.length() as f64,
                radius as f64,
                radius as f64,
                12,
                false,
            ));
            m.transform(
                Mat4::from_translation(from)
                    * Mat4::from_quat(Quat::from_rotation_arc(Vec3::Z, d.normalize())),
            );
            result.append(&m);
        };
        for i in 0..size.x.ceil() as usize {
            let mut pending: Option<Vec3> = None;
            for j in 0..size.y.ceil() as usize {
                let x = l.x + (i as f32 + 0.5) * spacing;
                let y = l.y + (j as f32 + 0.5) * spacing;
                let Some((t, k)) = tree.hit(self, vec3(x, y, -0.01), Vec3::Z) else {
                    continue;
                };
                if t <= 0.2 || self.normal(k).normalize_or_zero().z >= -angle.to_radians().cos() {
                    continue;
                }
                let tip = vec3(x, y, t - 0.01);
                if !branch {
                    rod(vec3(x, y, 0.), tip, r);
                    continue;
                }
                if let Some(prev) = pending.take() {
                    let fork = vec3(x, (prev.y + y) * 0.5, prev.z.min(tip.z) - spacing);
                    let foot = vec3(x, fork.y, 0.);
                    let clear = |a: Vec3, b: Vec3| {
                        tree.hit(self, a, (b - a).normalize())
                            .is_none_or(|(dist, _)| dist >= (b - a).length() - 0.001)
                    };
                    if y - prev.y < 1.1 * spacing
                        && fork.z > 2. * r
                        && clear(foot - Vec3::Z * 0.01, fork)
                        && clear(fork, prev)
                        && clear(fork, tip)
                    {
                        rod(foot, fork + Vec3::Z * r * 0.5, r * 1.25);
                        for end in [prev, tip] {
                            rod(fork, end, r);
                        }
                        continue;
                    }
                    rod(vec3(prev.x, prev.y, 0.), prev, r);
                }
                pending = Some(tip);
            }
            if let Some(end) = pending {
                rod(vec3(end.x, end.y, 0.), end, r)
            }
        }
        if result.f.is_empty() {
            return Err("No exposed overhangs above the bed".into());
        }
        Ok(result)
    }
    pub fn orient(&mut self) {
        let mut best = (f32::INFINITY, Mat4::IDENTITY);
        for n in [Vec3::Z, Vec3::X, Vec3::Y, -Vec3::Z, -Vec3::X, -Vec3::Y] {
            let rot = Mat4::from_quat(Quat::from_rotation_arc(n, Vec3::Z));
            let (l, h) = bounds(self.p.iter().map(|p| rot.transform_point3(*p)));
            let score = h.z - l.z;
            if score < best.0 {
                best = (score, Mat4::from_translation(-l.z * Vec3::Z) * rot)
            }
        }
        self.transform(best.1)
    }
}
impl Mesh {
    // Traverse shared edges, never a single shared corner.
    pub fn region(&self, seed: usize, flat: bool) -> HashSet<usize> {
        let mut adjacent = HashMap::<_, Vec<usize>>::new();
        for (i, &[a, b, c]) in self.f.iter().enumerate() {
            for e in [edge(a, b), edge(b, c), edge(c, a)] {
                adjacent.entry(e).or_default().push(i);
            }
        }
        let normal = self.normal(seed).normalize_or_zero();
        let mut seen = HashSet::from([seed]);
        let mut todo = vec![seed];
        while let Some(i) = todo.pop() {
            let [a, b, c] = self.f[i];
            for e in [edge(a, b), edge(b, c), edge(c, a)] {
                if let Some(group) = adjacent.remove(&e) {
                    for j in group {
                        if (!flat || normal.dot(self.normal(j).normalize_or_zero()) > 0.99999)
                            && seen.insert(j)
                        {
                            todo.push(j)
                        }
                    }
                }
            }
        }
        seen
    }

    #[cfg(test)]
    pub fn extrude(&self, sel: &HashSet<usize>, distance: f32) -> Result<Self> {
        self.extrude_steps(sel, distance, 0, 1)
    }
    pub fn extrude_steps(
        &self,
        sel: &HashSet<usize>,
        distance: f32,
        axis: usize,
        segments: usize,
    ) -> Result<Self> {
        if axis > 3 || !(1..=32).contains(&segments) {
            return Err("Invalid axis or wall segment count".into());
        }
        if sel.is_empty()
            || !distance.is_finite()
            || distance <= 0.
            || sel.iter().any(|&i| i >= self.f.len())
        {
            return Err("Select faces and enter a positive distance.".into());
        }
        let dir = sel
            .iter()
            .map(|&i| self.normal(i))
            .sum::<Vec3>()
            .normalize_or_zero();
        let dir = if axis == 0 {
            dir
        } else {
            let v = [Vec3::X, Vec3::Y, Vec3::Z][axis - 1];
            v * dir.dot(v).signum()
        };
        if sel
            .iter()
            .any(|&i| self.normal(i).normalize_or_zero().dot(dir) < 0.001)
        {
            return Err("Select a smaller patch with faces pointing in the same direction.".into());
        }
        self.manifold()?;
        let mut out = self.clone();
        let mut rim = HashMap::new();
        let mut moved = HashMap::new();
        for (i, &[a, b, c]) in self.f.iter().enumerate() {
            if !sel.contains(&i) {
                continue;
            }
            for (u, v) in [(a, b), (b, c), (c, a)] {
                if rim.remove(&edge(u, v)).is_none() {
                    rim.insert(edge(u, v), (u, v));
                }
            }
            out.f[i] = [a, b, c].map(|k| {
                *moved.entry(k).or_insert_with(|| {
                    out.p.push(self.p[k as usize] + dir * distance);
                    out.p.len() as u32 - 1
                })
            });
        }
        let mut starts = HashSet::new();
        for &(a, _) in rim.values() {
            if !starts.insert(a) {
                return Err("Selected regions touch at a corner. Select one patch.".into());
            }
        }
        if rim.len() * segments > 1_000_000 {
            return Err("Too many wall triangles. Reduce segments.".into());
        }
        let mut prev: HashMap<u32, u32> = starts.iter().map(|&k| (k, k)).collect();
        for step in 1..=segments {
            let mut next = HashMap::new();
            for &k in &starts {
                let id = if step == segments {
                    moved[&k]
                } else {
                    out.p.push(
                        self.p[k as usize] + dir * (distance * step as f32 / segments as f32),
                    );
                    (out.p.len() - 1) as u32
                };
                next.insert(k, id);
            }
            for &(a, b) in rim.values() {
                out.f.extend([
                    [prev[&a], prev[&b], next[&b]],
                    [prev[&a], next[&b], next[&a]],
                ]);
            }
            prev = next;
        }
        out.compact();
        out.check()?;
        out.manifold()?;
        Ok(out)
    }
}

impl Mesh {
    fn orient_neighbours(&mut self) {
        let mut owners = HashMap::<_, Vec<(usize, bool)>>::new();
        for (i, &[a, b, c]) in self.f.iter().enumerate() {
            for (x, y) in [(a, b), (b, c), (c, a)] {
                owners.entry(edge(x, y)).or_default().push((i, x < y));
            }
        }
        let mut adj = vec![Vec::new(); self.f.len()];
        for group in owners.values() {
            if let &[(i, x), (j, y)] = group.as_slice() {
                adj[i].push((j, x == y));
                adj[j].push((i, x == y));
            }
        }
        let mut flips = vec![None; self.f.len()];
        for start in 0..self.f.len() {
            if flips[start].is_some() {
                continue;
            }
            flips[start] = Some(false);
            let mut stack = vec![start];
            while let Some(i) = stack.pop() {
                for &(j, diff) in &adj[i] {
                    if flips[j].is_none() {
                        flips[j] = Some(flips[i].unwrap() ^ diff);
                        stack.push(j);
                    }
                }
            }
        }
        for (tri, flip) in self.f.iter_mut().zip(flips) {
            if flip == Some(true) {
                tri.swap(1, 2);
            }
        }
    }
    pub fn bridge(&self, selected: &HashSet<usize>) -> Result<Self> {
        let mut out = self.subset(selected, false);
        let mut next = std::collections::BTreeMap::new();
        let mut ends = HashSet::new();
        for (_, (count, [a, b])) in out.edges() {
            if count > 2 {
                return Err("Non-manifold edge. Repair the mesh first.".into());
            }
            if count == 1 && (next.insert(a, b).is_some() || !ends.insert(b)) {
                return Err("Rims must be separate, consistently oriented loops.".into());
            }
        }
        let mut loops = Vec::new();
        while let Some(&start) = next.keys().next() {
            let mut ring = Vec::new();
            let mut v = start;
            loop {
                ring.push(v);
                v = next
                    .remove(&v)
                    .ok_or("Open chain found. Repair the mesh first.")?;
                if v == start {
                    break;
                }
            }
            loops.push(ring);
        }
        let [a, b] = loops.as_mut_slice() else {
            return Err("Bridge needs exactly two open rims on one object. Select two patches or clear the selection to use existing holes.".into());
        };
        let n = a.len();
        if n != b.len() || n < 3 {
            return Err(format!(
                "Rim edges: {} and {}. Counts must match.",
                n,
                b.len()
            ));
        }
        if n > 4096 {
            return Err("Reduce the mesh to 4096 or fewer edges per rim.".into());
        }
        b.reverse();
        let cost = |k: usize| {
            (0..n)
                .map(|i| {
                    out.p[a[i] as usize].distance_squared(out.p[b[(i + k) % n] as usize]) as f64
                })
                .sum::<f64>()
        };
        let offset = (0..n)
            .map(|k| (k, cost(k)))
            .min_by(|x, y| x.1.total_cmp(&y.1))
            .unwrap()
            .0;
        b.rotate_left(offset);
        for i in 0..n {
            let j = (i + 1) % n;
            for face in [[a[j], a[i], b[i]], [a[j], b[i], b[j]]] {
                let [x, y, z] = face.map(|v| out.p[v as usize]);
                if (y - x).cross(z - x).length_squared() <= 0. {
                    return Err("Overlapping rims would create a zero-area triangle.".into());
                }
                out.f.push(face);
            }
        }
        if out.edges().values().any(|e| e.0 != 2) {
            return Err("Bridge intersects existing edges. Choose different patches.".into());
        }
        out.manifold()?;
        Ok(out)
    }
}
impl Part {
    pub fn remap_removed(&mut self, removed: &HashSet<usize>) {
        if self.groups.is_empty() {
            return;
        }
        let mut map = Vec::with_capacity(self.mesh.f.len());
        let mut count = 0;
        for i in 0..self.mesh.f.len() {
            map.push(if removed.contains(&i) {
                None
            } else {
                count += 1;
                Some(count - 1)
            });
        }
        self.groups.retain(|_, ids| {
            *ids = Arc::new(
                ids.iter()
                    .filter_map(|&id| map.get(id).copied().flatten())
                    .collect(),
            );
            !ids.is_empty()
        });
    }
}

impl Mesh {
    /// Split original triangles in place, sharing each midpoint across all
    /// incident faces, even on boundary edges and non-manifold junctions.
    pub fn surface_refine(
        &self,
        length: f32,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<Self> {
        if !length.is_finite() || length <= 0. {
            return Err("Choose a positive edge length".into());
        }
        let mut out = self.clone();
        for _ in 0..32 {
            let mut mid = HashMap::new();
            let mut budget = out.f.len();
            for (i, &[a, b, c]) in out.f.iter().enumerate() {
                if i % 4096 == 0 && cancel.load(std::sync::atomic::Ordering::Relaxed) {
                    return Err("Cancelled".into());
                }
                for (u, v) in [(a, b), (b, c), (c, a)] {
                    let (p, q) = (out.p[u as usize], out.p[v as usize]);
                    if p.distance(q) <= length {
                        continue;
                    }
                    // Each split edge adds exactly one face per incidence.
                    budget += 1;
                    if budget > 3_000_000 {
                        return Err("Surface preview exceeds 3 million triangles. Increase the target edge length.".into());
                    }
                    if let std::collections::hash_map::Entry::Vacant(entry) = mid.entry(edge(u, v))
                    {
                        let point = p * 0.5 + q * 0.5;
                        if point == p || point == q {
                            return Err("Edge length is below coordinate precision.".into());
                        }
                        entry.insert(out.p.len() as u32);
                        out.p.push(point);
                    }
                }
            }
            if mid.is_empty() {
                out.check()?;
                return Ok(out);
            }
            out.apply_splits(mid);
        }
        Err("Increase target edge length for this surface.".into())
    }
    pub fn remesh(&self, length: f32) -> Result<Self> {
        if !length.is_finite() || length <= 0. {
            return Err("Choose a positive edge length".into());
        }
        // Remove redundant coplanar edges before refinement. Estimate from
        // the longest edge per triangle, including skinny triangles.
        let base = Self::from(self.manifold()?.simplify(0.));
        base.check()?;
        let mut budget = 0.;
        for i in 0..base.f.len() {
            let [a, b, c] = base.tri(i);
            let segments = (a.distance(b).max(b.distance(c)).max(c.distance(a)) / length)
                .ceil()
                .max(1.);
            budget += segments * segments;
            if budget > 3_000_000. {
                return Err(
                    "Estimated remesh exceeds 3 million triangles. Increase edge length.".into(),
                );
            }
        }
        let result = Self::from(base.manifold()?.refine_to_length(length as f64));
        result.check()?;
        result.manifold()?;
        Ok(result)
    }
    pub fn boolean_input(&self, repair: bool, label: &str) -> Result<Solid> {
        if let Ok(s) = self.manifold() {
            return Ok(s);
        }
        if !repair {
            return Err(format!(
                "{label} is not a closed solid. Try Repair inputs or inspect it in Analysis."
            ));
        }
        let mut temp = self.clone();
        temp.repair();
        temp.check()?;
        temp.manifold()
            .map_err(|_| format!("{label} still has invalid edges after repair. Try Make solid."))
    }
}

impl Mesh {
    /// For fixed-topology brushes that need no neighbours, stage only the
    /// vertices under either footprint. The picking tree is from this sample.
    pub fn sculpt_indexed(
        &mut self,
        tree: &Bvh,
        pt: Vec3,
        n: Vec3,
        r: f32,
        strength: f32,
        kind: &str,
        adaptive: bool,
        options: &BrushOptions,
        center: Vec3,
    ) -> (bool, usize) {
        if adaptive
            || options.front_only
            || matches!(kind, "Smooth" | "Inflate" | "Polish" | "Scrape")
            || self.p.len() < 4096
        {
            return self.sculpt(pt, n, r, strength, kind, adaptive, options, center);
        }
        let mut faces = Vec::new();
        tree.near(pt, r, &mut faces);
        let mut other = pt;
        if options.mirror > 0 {
            let axis = options.mirror - 1;
            other[axis] = center[axis] - (pt[axis] - center[axis]);
            tree.near(other, r, &mut faces);
        }
        if faces.len() > self.f.len() / 3 {
            return self.sculpt(pt, n, r, strength, kind, false, options, center);
        }
        let mut ids: Vec<_> = faces
            .into_iter()
            .flat_map(|i| self.f[i])
            .filter(|&k| {
                let p = self.p[k as usize];
                p.distance_squared(pt) <= r * r || p.distance_squared(other) <= r * r
            })
            .collect();
        ids.sort_unstable();
        ids.dedup();
        if ids.is_empty() {
            return (false, 0);
        }
        let mut local = Mesh {
            p: ids.iter().map(|&k| self.p[k as usize]).collect(),
            f: Vec::new(),
        };
        let result = local.sculpt(pt, n, r, strength, kind, false, options, center);
        for (k, v) in ids.into_iter().zip(local.p) {
            self.p[k as usize] = v;
        }
        result
    }
}
