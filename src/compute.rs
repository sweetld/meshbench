use glam::Vec3;
use std::sync::{Mutex, OnceLock};
use wgpu::*;
struct Workspace {
    size: u64,
    extra: u64,
    params: Buffer,
    points: Buffer,
    aux: Buffer,
    read: Buffer,
    bind: BindGroup,
}
pub struct Compute {
    device: Device,
    queue: Queue,
    pipe: OnceLock<Option<ComputePipeline>>,
    buffers: Mutex<Option<Workspace>>,
}
impl Compute {
    pub fn new(d: &Device, q: &Queue) -> Self {
        Self {
            device: d.clone(),
            queue: q.clone(),
            pipe: OnceLock::new(),
            buffers: Mutex::new(None),
        }
    }
    pub fn run(
        &self,
        p: &mut [Vec3],
        normals: &[Vec3],
        avg: &[Vec3],
        params: [[f32; 4]; 5],
    ) -> Option<usize> {
        let d = &self.device;
        let size = p.len() as u64 * 12;
        let extra = ((normals.len() + avg.len()) as u64 * 12).max(4);
        let groups = p.len().div_ceil(64);
        let limits = d.limits();
        if size == 0
            || size.max(extra) > limits.max_storage_buffer_binding_size as u64
            || groups > limits.max_compute_workgroups_per_dimension as usize
            || limits.max_storage_buffers_per_shader_stage < 2
        {
            return None;
        }
        let Some(pipe) = self.pipe.get_or_init(|| {
            d.push_error_scope(ErrorFilter::Validation);
            let shader = d.create_shader_module(include_wgsl!("brush.wgsl"));
            let pipe = d.create_compute_pipeline(&ComputePipelineDescriptor {
                label: Some("Sculpt brush"),
                layout: None,
                module: &shader,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: None,
            });
            pollster::block_on(d.pop_error_scope())
                .is_none()
                .then_some(pipe)
        }) else {
            return None;
        };
        let Ok(mut cache) = self.buffers.lock() else {
            return None;
        };
        if cache
            .as_ref()
            .is_none_or(|b| b.size < size || b.extra < extra)
        {
            *cache = None;
            d.push_error_scope(ErrorFilter::OutOfMemory);
            let make = |size, usage| {
                d.create_buffer(&BufferDescriptor {
                    label: None,
                    size,
                    usage,
                    mapped_at_creation: false,
                })
            };
            let params = make(80, BufferUsages::UNIFORM | BufferUsages::COPY_DST);
            let points = make(
                size,
                BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
            );
            let aux = make(extra, BufferUsages::STORAGE | BufferUsages::COPY_DST);
            let read = make(size, BufferUsages::MAP_READ | BufferUsages::COPY_DST);
            if pollster::block_on(d.pop_error_scope()).is_some() {
                return None;
            }
            let bind = d.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &pipe.get_bind_group_layout(0),
                entries: &[
                    BindGroupEntry {
                        binding: 0,
                        resource: params.as_entire_binding(),
                    },
                    BindGroupEntry {
                        binding: 1,
                        resource: points.as_entire_binding(),
                    },
                    BindGroupEntry {
                        binding: 2,
                        resource: aux.as_entire_binding(),
                    },
                ],
            });
            *cache = Some(Workspace {
                size,
                extra,
                params,
                points,
                aux,
                read,
                bind,
            });
        }
        let b = cache.as_ref().unwrap();
        let q = &self.queue;
        q.write_buffer(&b.params, 0, bytemuck::cast_slice(&params));
        q.write_buffer(&b.points, 0, bytemuck::cast_slice(p));
        if !normals.is_empty() {
            q.write_buffer(&b.aux, 0, bytemuck::cast_slice(normals));
        }
        if !avg.is_empty() {
            q.write_buffer(&b.aux, normals.len() as u64 * 12, bytemuck::cast_slice(avg));
        }
        let mut enc = d.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_compute_pass(&Default::default());
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, &b.bind, &[]);
            pass.dispatch_workgroups(groups as u32, 1, 1);
        }
        enc.copy_buffer_to_buffer(&b.points, 0, &b.read, 0, size);
        q.submit([enc.finish()]);
        let slice = b.read.slice(..size);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        d.poll(Maintain::Wait);
        if !matches!(rx.recv(), Ok(Ok(()))) {
            return None;
        }
        let data = slice.get_mapped_range();
        let result: &[Vec3] = bytemuck::cast_slice(&data);
        let ok = result.iter().all(|v| v.is_finite());
        let changed = if ok {
            let moved = p.iter().zip(result).filter(|(a, b)| a != b).count();
            p.copy_from_slice(result);
            Some(moved)
        } else {
            None
        };
        drop(data);
        b.read.unmap();
        changed
    }
}
