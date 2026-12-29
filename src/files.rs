use crate::mesh::*;
use glam::*;
use std::{
    fs::File,
    io::{BufReader, BufWriter, Write},
    path::Path,
};
pub fn ext(p: &Path) -> String {
    p.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn triangles(m: &mut Mesh, v: &[u32]) {
    for t in v.get(1..).unwrap_or_default().windows(2) {
        m.f.push([v[0], t[0], t[1]])
    }
}
fn node(n: gltf::Node, b: &[u8], world: Mat4, m: &mut Mesh) -> Result<()> {
    let t = world * Mat4::from_cols_array_2d(&n.transform().matrix());
    if let Some(g) = n.mesh() {
        for prim in g.primitives() {
            if prim.mode() != gltf::mesh::Mode::Triangles {
                continue;
            }
            let r = prim.reader(|buf| (buf.index() == 0).then_some(b));
            let p: Vec<_> = r
                .read_positions()
                .ok_or("GLB needs embedded positions")?
                .map(Vec3::from_array)
                .collect();
            let idx: Vec<_> = r
                .read_indices()
                .map(|v| v.into_u32().collect())
                .unwrap_or_else(|| (0..p.len() as u32).collect());
            let mut part = Mesh {
                p,
                f: idx.chunks_exact(3).map(|a| [a[0], a[1], a[2]]).collect(),
            };
            part.check()?;
            part.transform(t);
            m.append(&part)
        }
    }
    for child in n.children() {
        node(child, b, t, m)?
    }
    Ok(())
}
fn validate_project(parts: &[Part]) -> Result<()> {
    for p in parts {
        p.mesh.check()?;
        if p.groups
            .values()
            .any(|ids| ids.iter().any(|&i| i >= p.mesh.f.len()))
        {
            return Err("Project contains invalid face group indices.".into());
        }
    }
    Ok(())
}
use crate::workspace::Book;
#[derive(serde::Deserialize)]
struct Project {
    parts: Vec<Part>,
    bookmarks: Book,
}
#[derive(serde::Serialize)]
struct Snapshot<'a> {
    parts: &'a [Part],
    bookmarks: &'a Book,
}
fn validate_book(book: &Book) -> Result<()> {
    for b in book {
        let c = b.camera;
        if !c.at.is_finite()
            || !c.span.is_finite()
            || c.span <= 0.
            || !c.yaw.is_finite()
            || !c.tilt.is_finite()
            || b.pair.is_some_and(|[a, z]| !a.distance(z).is_finite())
        {
            return Err("Invalid bookmark coordinates".into());
        }
    }
    Ok(())
}
pub fn open_scene(path: &Path) -> Result<(Vec<Part>, Book)> {
    if ext(path) != "mb3" {
        return load(path).map(|p| (p, vec![]));
    }
    use std::io::BufRead;
    let mut f = BufReader::new(File::open(path).map_err(err)?);
    let object = loop {
        let buf = f.fill_buf().map_err(err)?;
        if buf.is_empty() {
            return Err("Empty project".into());
        }
        if let Some(first) = buf.iter().find(|b| !b.is_ascii_whitespace()) {
            break *first == b'{';
        }
        let n = buf.len();
        f.consume(n);
    };
    let Project { parts, bookmarks } = if object {
        serde_json::from_reader(f).map_err(err)?
    } else {
        Project {
            parts: serde_json::from_reader(f).map_err(err)?,
            bookmarks: vec![],
        }
    };
    validate_project(&parts)?;
    validate_book(&bookmarks)?;
    Ok((parts, bookmarks))
}
pub fn load(path: &Path) -> Result<Vec<Part>> {
    let mut file = BufReader::new(File::open(path).map_err(err)?);
    let mut m = Mesh::default();
    match ext(path).as_str() {
        "mb3" => {
            return open_scene(path).map(|s| s.0);
        }
        "stl" => {
            let s = stl_io::read_stl(&mut file).map_err(err)?;
            m.p = s.vertices.iter().map(|v| vec3(v[0], v[1], v[2])).collect();
            m.f = s
                .faces
                .iter()
                .map(|t| t.vertices.map(|i| i as u32))
                .collect()
        }
        "obj" => {
            let (models, _) = tobj::load_obj_buf(
                &mut file,
                &tobj::LoadOptions {
                    triangulate: true,
                    ignore_lines: true,
                    ignore_points: true,
                    ..Default::default()
                },
                |_| Ok(Default::default()),
            )
            .map_err(err)?;
            for model in models {
                let g = model.mesh;
                m.append(&Mesh {
                    p: g.positions.chunks_exact(3).map(Vec3::from_slice).collect(),
                    f: g.indices
                        .chunks_exact(3)
                        .map(|f| [f[0], f[1], f[2]])
                        .collect(),
                })
            }
        }
        "off" => {
            let s = std::fs::read_to_string(path).map_err(err)?;
            let mut lines = s
                .lines()
                .map(|l| l.split('#').next().unwrap().trim())
                .filter(|l| !l.is_empty());
            if lines.next() != Some("OFF") {
                return Err("Expected OFF header".into());
            }
            let mut sizes = lines.next().ok_or("Missing counts")?.split_whitespace();
            let n = sizes
                .next()
                .ok_or("Missing vertices")?
                .parse::<usize>()
                .map_err(err)?;
            let f = sizes
                .next()
                .ok_or("Missing faces")?
                .parse::<usize>()
                .map_err(err)?;
            for _ in 0..n {
                let v = lines
                    .next()
                    .ok_or("Short vertex list")?
                    .split_whitespace()
                    .take(3)
                    .map(str::parse::<f32>)
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .map_err(err)?;
                if v.len() != 3 {
                    return Err("Invalid vertex".into());
                }
                m.p.push(Vec3::from_slice(&v))
            }
            for _ in 0..f {
                let v = lines
                    .next()
                    .ok_or("Short face list")?
                    .split_whitespace()
                    .map(str::parse::<u32>)
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .map_err(err)?;
                triangles(&mut m, v.get(1..=v[0] as usize).ok_or("Bad face")?)
            }
        }
        "ply" => {
            use ply_rs::{
                parser::Parser,
                ply::{DefaultElement, Property::*},
            };
            let data = Parser::<DefaultElement>::new()
                .read_ply(&mut file)
                .map_err(err)?
                .payload;
            for row in data.get("vertex").ok_or("No vertices")? {
                let value = |s: &str| match row.get(s) {
                    Some(Float(x)) => *x,
                    Some(Double(x)) => *x as f32,
                    _ => f32::NAN,
                };
                m.p.push(vec3(value("x"), value("y"), value("z")))
            }
            for row in data.get("face").ok_or("No faces")? {
                match row
                    .get("vertex_indices")
                    .or_else(|| row.get("vertex_index"))
                {
                    Some(ListInt(v)) => {
                        triangles(&mut m, &v.iter().map(|&x| x as u32).collect::<Vec<_>>())
                    }
                    Some(ListUInt(v)) => triangles(&mut m, v),
                    _ => return Err("Unsupported PLY face type".into()),
                }
            }
        }
        "glb" => {
            let g = gltf::Gltf::from_reader(file).map_err(err)?;
            let b = g.blob.as_ref().ok_or("Missing binary payload")?;
            for n in g
                .default_scene()
                .or_else(|| g.scenes().next())
                .ok_or("Missing scene")?
                .nodes()
            {
                node(n, b, Mat4::IDENTITY, &mut m)?
            }
        }
        _ => return Err("Choose STL, OBJ, PLY, OFF, GLB or MB3".into()),
    }
    m.check()?;
    m.compact();
    Ok(vec![Part::new(
        &path.file_stem().unwrap_or_default().to_string_lossy(),
        m,
    )])
}
fn glb(w: &mut impl Write, m: &Mesh) -> std::io::Result<()> {
    let (l, h) = m.bounds();
    let n = m.p.len() * 12;
    let f = m.f.len() * 12;
    let mut json = serde_json::to_vec(
        &serde_json::json!({"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0},"indices":1}]}],"buffers":[{"byteLength":n+f}],"bufferViews":[{"buffer":0,"byteLength":n},{"buffer":0,"byteOffset":n,"byteLength":f}],"accessors":[{"bufferView":0,"componentType":5126,"count":m.p.len(),"type":"VEC3","min":l.to_array(),"max":h.to_array()},{"bufferView":1,"componentType":5125,"count":m.f.len()*3,"type":"SCALAR"}]}),
    )?;
    while json.len() % 4 != 0 {
        json.push(b' ')
    }
    w.write_all(bytemuck::cast_slice(&[
        0x46546c67u32,
        2,
        (28 + json.len() + n + f) as u32,
        json.len() as u32,
        0x4e4f534a,
    ]))?;
    w.write_all(&json)?;
    w.write_all(bytemuck::cast_slice(&[(n + f) as u32, 0x004e4942]))?;
    for p in &m.p {
        w.write_all(bytemuck::cast_slice(&p.to_array()))?
    }
    w.write_all(bytemuck::cast_slice(&m.f))
}
pub fn save(path: &Path, parts: &[Part]) -> Result<()> {
    save_scene(path, parts, &vec![])
}
pub fn save_scene(path: &Path, parts: &[Part], bookmarks: &Book) -> Result<()> {
    validate_book(bookmarks)?;
    let kind = ext(path);
    if !["stl", "obj", "off", "ply", "glb", "mb3"].contains(&kind.as_str()) {
        return Err("Use .stl .obj .ply .off .glb or .mb3".into());
    }
    if kind == "mb3" {
        validate_project(parts)?;
    }
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let tmp = path.with_file_name(format!(
        ".meshbench-{}-{nonce}-{id}.tmp",
        std::process::id()
    ));
    let mut w = BufWriter::with_capacity(262144, File::create_new(&tmp).map_err(err)?);
    let result = (|| -> std::io::Result<()> {
        if kind == "mb3" {
            if bookmarks.is_empty() {
                serde_json::to_writer(&mut w, parts)?
            } else {
                serde_json::to_writer(&mut w, &Snapshot { parts, bookmarks })?
            }
        } else {
            let mut m = Mesh::default();
            for part in parts {
                m.append(&part.mesh)
            }
            m.check().map_err(std::io::Error::other)?;
            match kind.as_str() {
                "glb" => glb(&mut w, &m)?,
                "stl" => stl_io::write_stl(
                    &mut w,
                    (0..m.f.len()).map(|i| stl_io::Triangle {
                        normal: stl_io::Normal::new(m.normal(i).normalize_or_zero().to_array()),
                        vertices: m.tri(i).map(|v| stl_io::Vertex::new(v.to_array())),
                    }),
                )?,
                _ => {
                    let obj = kind == "obj";
                    if kind == "ply" {
                        writeln!(w,"ply\nformat ascii 1.0\nelement vertex {}\nproperty float x\nproperty float y\nproperty float z\nelement face {}\nproperty list uchar uint vertex_indices\nend_header",m.p.len(),m.f.len())?
                    }
                    if kind == "off" {
                        writeln!(w, "OFF\n{} {} 0", m.p.len(), m.f.len())?
                    }
                    for p in &m.p {
                        writeln!(w, "{}{} {} {}", if obj { "v " } else { "" }, p.x, p.y, p.z)?
                    }
                    for &[a, b, c] in &m.f {
                        if obj {
                            writeln!(w, "f {} {} {}", a + 1, b + 1, c + 1)?
                        } else {
                            writeln!(w, "3 {a} {b} {c}")?
                        }
                    }
                }
            }
        }
        w.flush()?;
        w.get_ref().sync_all()?;
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(tmp);
    }
    result.map_err(err)
}
