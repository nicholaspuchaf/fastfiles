//! GPUI recebe uma textura compartilhada. O dispositivo auxiliar vive apenas
//! durante o cálculo do vidro, sem leituras da GPU no movimento do cursor.
use gpui::RenderImage;
use std::sync::{Arc, OnceLock};
use wgpu::*;

pub(crate) fn glass() -> Option<Arc<RenderImage>> {
    static GLASS: OnceLock<Option<Arc<RenderImage>>> = OnceLock::new();
    GLASS
        .get_or_init(|| std::panic::catch_unwind(render).ok().flatten())
        .clone()
}

fn render() -> Option<Arc<RenderImage>> {
    const WIDTH: u32 = 768;
    const HEIGHT: u32 = 384;
    let instance = Instance::default();
    let adapter =
        pollster::block_on(instance.request_adapter(&RequestAdapterOptions::default())).ok()?;
    let (device, queue) =
        pollster::block_on(adapter.request_device(&DeviceDescriptor::default())).ok()?;
    let shader = device.create_shader_module(ShaderModuleDescriptor {
        label: Some("Liquid Glass"),
        source: ShaderSource::Wgsl(include_str!("../../assets/glass.wgsl").into()),
    });
    let pipeline = device.create_compute_pipeline(&ComputePipelineDescriptor {
        label: None,
        layout: None,
        module: &shader,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let buffer = device.create_buffer(&BufferDescriptor {
        label: None,
        size: u64::from(WIDTH * HEIGHT * 4),
        usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let bind = device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.dispatch_workgroups(WIDTH / 8, HEIGHT / 8, 1);
    }
    queue.submit([encoder.finish()]);
    let (tx, rx) = std::sync::mpsc::channel();
    util::DownloadBuffer::read_buffer(&device, &queue, &buffer.slice(..), move |result| {
        let _ = tx.send(result.ok().map(|bytes| bytes.to_vec()));
    });
    device.poll(PollType::wait_indefinitely()).ok()?;
    let pixels = image::RgbaImage::from_raw(WIDTH, HEIGHT, rx.recv().ok()??)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
}
