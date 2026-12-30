use super::*;
use std::collections::HashMap;

fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}
fn shells(mesh: &Mesh) -> (Vec<usize>, usize) {
    let mut parent: Vec<_> = (0..mesh.f.len()).collect();
    let mut owners = HashMap::new();
    for (i, &[a, b, c]) in mesh.f.iter().enumerate() {
        for key in [edge(a, b), edge(b, c), edge(c, a)] {
            if let Some(j) = owners.insert(key, i) {
                let left = root(&mut parent, i);
                let right = root(&mut parent, j);
                parent[left] = right;
            }
        }
    }
    let mut labels = HashMap::new();
    let ids = (0..mesh.f.len())
        .map(|i| {
            let next = labels.len();
            *labels.entry(root(&mut parent, i)).or_insert(next)
        })
        .collect();
    (ids, labels.len())
}
fn partition(part: &Part, labels: &[usize], count: usize) -> Scene {
    let mut meshes = vec![Mesh::default(); count];
    let mut vertices = HashMap::new();
    let mut local = Vec::with_capacity(labels.len());
    for (&label, &face) in labels.iter().zip(&part.mesh.f) {
        let m = &mut meshes[label];
        local.push(m.f.len());
        let tri = face.map(|v| {
            *vertices.entry((label, v)).or_insert_with(|| {
                m.p.push(part.mesh.p[v as usize]);
                (m.p.len() - 1) as u32
            })
        });
        m.f.push(tri);
    }
    let mut result: Scene = meshes
        .into_iter()
        .enumerate()
        .map(|(j, m)| {
            let mut p = Part::new(&format!("{} · {}", part.name, j + 1), m);
            p.visible = part.visible;
            p
        })
        .collect();
    for (name, ids) in &part.groups {
        for &id in ids.iter() {
            let group = result[labels[id]].groups.entry(name.clone()).or_default();
            Arc::make_mut(group).push(local[id]);
        }
    }
    result
}
pub fn divide(mut parts: Scene, i: usize, selection: Option<&HashSet<usize>>) -> Result<JobResult> {
    let part = &parts[i];
    let n = part.mesh.f.len();
    let (labels, count) = if let Some(s) = selection {
        if s.is_empty() || s.len() >= n || s.iter().any(|&id| id >= n) {
            return Err("Select some faces and leave at least one on the original.".into());
        }
        ((0..n).map(|id| usize::from(s.contains(&id))).collect(), 2)
    } else {
        shells(&part.mesh)
    };
    if count < 2 {
        return Err("Only one edge-connected shell found.".into());
    }
    if count > 2048 {
        return Err(format!(
            "{count} shells found. Separate a smaller region first (limit 2,048)."
        ));
    }
    let mut pieces = partition(part, &labels, count);
    let active = if selection.is_some() {
        pieces[0].name = part.name.clone();
        pieces[1].name = format!("{} · selection", part.name);
        i + 1
    } else {
        pieces.sort_by_key(|p| std::cmp::Reverse(p.mesh.f.len()));
        i
    };
    parts.splice(i..=i, pieces);
    Ok(JobResult::Scene(parts, active))
}
pub fn join(parts: Scene, i: usize) -> Result<JobResult> {
    if !parts[i].visible || parts.iter().filter(|p| p.visible).count() < 2 {
        return Err("Show the active object and at least one more object.".into());
    }
    let mut joined = parts[i].clone();
    let mut out = Vec::new();
    let mut active = 0;
    for (j, p) in parts.into_iter().enumerate() {
        if j == i {
            active = out.len();
            continue;
        }
        if !p.visible {
            out.push(p);
            continue;
        }
        let offset = joined.mesh.f.len();
        Arc::make_mut(&mut joined.mesh).append(&p.mesh);
        for (key, ids) in p.groups {
            let mut name = key.clone();
            let mut suffix = 2;
            while joined.groups.contains_key(&name) {
                name = format!("{key} ({suffix})");
                suffix += 1;
            }
            joined
                .groups
                .insert(name, Arc::new(ids.iter().map(|v| v + offset).collect()));
        }
    }
    joined.mesh.check()?;
    out.insert(active, joined);
    Ok(JobResult::Scene(out, active))
}
