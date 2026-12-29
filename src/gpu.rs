use crate::mesh::*;
use eframe::egui::{self, Pos2, Rect};
use glam::*;
use std::{collections::HashSet, sync::Arc};
use wgpu::{util::DeviceExt, *};

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Camera {
    pub at: Vec3,
    pub yaw: f32,
    pub tilt: f32,
    pub span: f32,
    pub ortho: bool,
}
impl Camera {
    pub fn dir(self) -> Vec3 {
        vec3(
            self.yaw.sin() * self.tilt.cos(),
            -self.yaw.cos() * self.tilt.cos(),
            self.tilt.sin(),
        )
    }
    pub fn matrix(self, r: Rect) -> Mat4 {
        let a = r.aspect_ratio();
        let z = self.span;
        let eye = self.at + self.dir() * z * 1.55;
        let proj = if self.ortho {
            Mat4::orthographic_rh(
                -z * a * 0.5,
                z * a * 0.5,
                -z * 0.5,
                z * 0.5,
                -z * 100.,
                z * 100.,
            )
        } else {
            Mat4::perspective_rh(0.624, a, z * 0.002, z * 200.)
        };
        proj * Mat4::look_at_rh(eye, self.at, Vec3::Z)
    }
    pub fn screen(self, r: Rect, v: Vec3) -> Pos2 {
        let p = self.matrix(r).project_point3(v);
        r.center() + egui::vec2(p.x * r.width(), -p.y * r.height()) * 0.5
    }
    pub fn ray(self, r: Rect, p: Pos2) -> (Vec3, Vec3) {
        let xy = (p - r.center()) / r.size() * 2.;
        let inv = self.matrix(r).inverse();
        let a = inv.project_point3(vec3(xy.x, -xy.y, 0.));
        let b = inv.project_point3(vec3(xy.x, -xy.y, 0.99));
        (a, (b - a).normalize())
    }
}
pub struct Gpu {
    device: Device,
    pipeline: RenderPipeline,
    bind: BindGroup,
    uniform: Buffer,
}
impl Gpu {
    pub fn new(device: &Device, fmt: TextureFormat) -> Arc<Self> {
        let shader = device.create_shader_module(include_wgsl!("mesh.wgsl"));
        let attrs = vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x4];
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs"),
                buffers: &[VertexBufferLayout {
                    array_stride: 40,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &attrs,
                }],
                compilation_options: Default::default(),
            },
            primitive: Default::default(),
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                targets: &[Some(fmt.into())],
                compilation_options: Default::default(),
            }),
            multiview: None,
            cache: None,
        });
        let uniform = device.create_buffer(&BufferDescriptor {
            label: None,
            size: 112,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        Arc::new(Self {
            device: device.clone(),
            pipeline,
            bind,
            uniform,
        })
    }
    pub fn upload(
        &self,
        parts: &[Part],
        active: usize,
        sel: &HashSet<usize>,
        colour: [f32; 3],
        angle: Option<f32>,
        thick: &[f32],
        wall: f32,
    ) -> Vec<(Buffer, u32, u32)> {
        let mut batches = vec![];
        for (j, part) in parts.iter().enumerate() {
            if !part.visible {
                continue;
            }
            let m = &part.mesh;
            let normals = m.normals();
            let mut rim = HashSet::new();
            if j == active {
                for &i in sel {
                    let [a, b, c] = m.f[i];
                    for e in [edge(a, b), edge(b, c), edge(c, a)] {
                        if !rim.insert(e) {
                            rim.remove(&e);
                        }
                    }
                }
            }
            for start in (0..m.f.len()).step_by(250000) {
                let mut verts: Vec<f32> = Vec::with_capacity((m.f.len() - start).min(250000) * 30);
                for i in start..m.f.len().min(start + 250000) {
                    let n = m.normal(i).normalize_or_zero();
                    let col = if j != active {
                        [0.56, 0.63, 0.70]
                    } else if sel.contains(&i) {
                        [1., 0.48, 0.06]
                    } else if angle.is_some_and(|a| n.z < -a.to_radians().cos()) {
                        [1., 0.21, 0.12]
                    } else if let Some(&t) = thick.get(i) {
                        let ratio = t / wall;
                        if !ratio.is_finite() {
                            [0.5, 0.5, 0.5]
                        } else if ratio < 1. {
                            [1., 0.06 + 0.72 * ratio, 0.08]
                        } else {
                            let a = (ratio - 1.).min(1.);
                            [1. - 0.95 * a, 0.78, 0.08 + 0.6 * a]
                        }
                    } else {
                        colour
                    };
                    // Bits correspond to edges opposite each barycentric coordinate.
                    let mask = if !rim.is_empty() && sel.contains(&i) {
                        let [a, b, c] = m.f[i];
                        rim.contains(&edge(b, c)) as u8
                            | ((rim.contains(&edge(c, a)) as u8) << 1)
                            | ((rim.contains(&edge(a, b)) as u8) << 2)
                    } else {
                        0
                    };
                    for &k in &m.f[i] {
                        let vn = normals[k as usize];
                        verts.extend(m.p[k as usize].to_array());
                        verts.extend(if vn.dot(n) > 0.68 { vn } else { n }.to_array());
                        verts.extend(col);
                        verts.push(mask as f32);
                    }
                }
                batches.push((
                    self.device.create_buffer_init(&util::BufferInitDescriptor {
                        label: None,
                        contents: bytemuck::cast_slice(&verts),
                        usage: BufferUsages::VERTEX,
                    }),
                    verts.len() as u32 / 10,
                    u32::from(j != active),
                ))
            }
        }
        batches
    }
}
pub struct Draw {
    pub gpu: Arc<Gpu>,
    pub buffers: Arc<Vec<(Buffer, u32, u32)>>,
    pub cam: Camera,
    pub rect: Rect,
    pub wire: bool,
    pub clip: [f32; 4],
    pub shadow: bool,
    pub gloss: f32,
}
impl egui_wgpu::CallbackTrait for Draw {
    fn prepare(
        &self,
        _: &Device,
        queue: &Queue,
        _: &egui_wgpu::ScreenDescriptor,
        _: &mut CommandEncoder,
        _: &mut egui_wgpu::CallbackResources,
    ) -> Vec<CommandBuffer> {
        let mut data = self.cam.matrix(self.rect).to_cols_array().to_vec();
        data.extend(self.cam.dir().extend(self.wire as u8 as f32).to_array());
        data.extend(self.cam.at.extend(self.gloss).to_array());
        data.extend(self.clip);
        queue.write_buffer(&self.gpu.uniform, 0, bytemuck::cast_slice(&data));
        vec![]
    }
    fn paint(
        &self,
        _: egui::PaintCallbackInfo,
        pass: &mut RenderPass<'static>,
        _: &egui_wgpu::CallbackResources,
    ) {
        pass.set_pipeline(&self.gpu.pipeline);
        pass.set_bind_group(0, &self.gpu.bind, &[]);
        if self.shadow && self.cam.tilt > 0.04 {
            for (buf, count, id) in self.buffers.iter() {
                pass.set_vertex_buffer(0, buf.slice(..));
                pass.draw(0..*count, id + 2..id + 3)
            }
        }
        for (buf, count, id) in self.buffers.iter() {
            pass.set_vertex_buffer(0, buf.slice(..));
            pass.draw(0..*count, *id..id + 1)
        }
    }
}
