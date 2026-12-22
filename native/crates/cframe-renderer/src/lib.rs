//! Native wgpu renderer for the Rook-backed local CFrame scene.
use std::time::Instant;

use bytemuck::{Pod, Zeroable};
use cframe_core::{RobloxRuntime, RenderPart};
use cframe_scene::snapshot;
use glam::{Mat4, Vec3};
use ndk::native_window::NativeWindow;
use raw_window_handle::{
    AndroidDisplayHandle, AndroidNdkWindowHandle, RawDisplayHandle, RawWindowHandle,
};
use wgpu::{
    BindGroup, BindGroupLayout, Buffer, Color, CommandEncoderDescriptor, DepthStencilState,
    Device, FragmentState, FrontFace, IndexFormat, Instance, LoadOp, Operations, PipelineLayoutDescriptor,
    PrimitiveState, PrimitiveTopology, Queue, RenderPassColorAttachment, RenderPassDepthStencilAttachment,
    RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor, ShaderModuleDescriptor, ShaderSource,
    Surface, SurfaceConfiguration, SurfaceError, SurfaceTexture, Texture, TextureDescriptor,
    TextureDimension, TextureFormat, TextureUsages, TextureView, TextureViewDescriptor, VertexAttribute,
    VertexBufferLayout, VertexFormat, VertexState, VertexStepMode, BindGroupDescriptor,
    BindGroupEntry, BindingType, BufferBindingType, BufferDescriptor, BufferUsages, ShaderStages,
    MultisampleState, StoreOp, PresentMode,
};

const MAX_VERTICES: usize = 4096;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex { position: [f32; 3], color: [f32; 3] }

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct CameraUniform { view_projection: [[f32; 4]; 4] }

pub struct GpuRenderer {
    surface: Surface<'static>,
    _instance: Instance,
    _window: NativeWindow,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    backend: String,
    adapter_name: String,
    pipeline: RenderPipeline,
    camera_buffer: Buffer,
    camera_bind_group: BindGroup,
    vertex_buffer: Buffer,
    depth_texture: Texture,
    depth_view: TextureView,
    runtime: RobloxRuntime,
    last_frame: Instant,
    camera_yaw: f32,
    camera_pitch: f32,
}

impl GpuRenderer {
    pub fn new(window: NativeWindow, width: u32, height: u32) -> Result<Self, String> {
        let instance = Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::GL,
            dx12_shader_compiler: Default::default(),
            flags: wgpu::InstanceFlags::default(),
            gles_minor_version: wgpu::Gles3MinorVersion::Automatic,
        });
        let target = wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: RawDisplayHandle::Android(AndroidDisplayHandle::new()),
            raw_window_handle: RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(window.ptr().cast())),
        };
        // SAFETY: acquired NativeWindow outlives the Surface and the Surface is dropped first.
        let surface: Surface<'static> = unsafe { instance.create_surface_unsafe(target) }
            .map_err(|error| format!("wgpu surface creation failed: {error}"))?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        })).ok_or_else(|| "wgpu found no adapter compatible with the Android Surface".to_owned())?;
        let info = adapter.get_info();
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("CFrame Android device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_defaults(),
        }, None)).map_err(|error| format!("wgpu device creation failed: {error}"))?;
        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities.formats.iter().copied().find(wgpu::TextureFormat::is_srgb)
            .or_else(|| capabilities.formats.first().copied())
            .ok_or_else(|| "Surface reported no supported formats".to_owned())?;
        let alpha_mode = capabilities.alpha_modes.first().copied()
            .ok_or_else(|| "Surface reported no alpha modes".to_owned())?;
        let config = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT, format, width: width.max(1), height: height.max(1),
            present_mode: PresentMode::Fifo, alpha_mode, view_formats: vec![], desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);
        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("CFrame lit-color scene shader"),
            source: ShaderSource::Wgsl(r#"
struct Camera { view_projection: mat4x4<f32> };
@group(0) @binding(0) var<uniform> camera: Camera;
struct In { @location(0) position: vec3<f32>, @location(1) color: vec3<f32> };
struct Out { @builtin(position) clip: vec4<f32>, @location(0) color: vec3<f32> };
@vertex fn vs_main(input: In) -> Out {
    var out: Out;
    out.clip = camera.view_projection * vec4<f32>(input.position, 1.0);
    out.color = input.color;
    return out;
}
@fragment fn fs_main(input: Out) -> @location(0) vec4<f32> {
    let light = 0.72 + 0.28 * max(input.color.y, 0.2);
    return vec4<f32>(input.color * light, 1.0);
}
"#.into()),
        });
        let camera_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("camera uniform layout"),
            entries: &[wgpu::BindGroupLayoutEntry { binding: 0, visibility: ShaderStages::VERTEX,
                ty: BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None }],
        });
        let camera_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("camera uniform"), size: std::mem::size_of::<CameraUniform>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false,
        });
        let camera_bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("camera bind group"), layout: &camera_layout,
            entries: &[BindGroupEntry { binding: 0, resource: camera_buffer.as_entire_binding() }],
        });
        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("CFrame scene pipeline layout"), bind_group_layouts: &[&camera_layout], push_constant_ranges: &[],
        });
        const ATTRS: [VertexAttribute; 2] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("CFrame 3D cuboid pipeline"), layout: Some(&pipeline_layout),
            vertex: VertexState { module: &shader, entry_point: "vs_main",
                buffers: &[VertexBufferLayout { array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: VertexStepMode::Vertex, attributes: &ATTRS }] },
            fragment: Some(FragmentState { module: &shader, entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })] }),
            primitive: PrimitiveState { topology: PrimitiveTopology::TriangleList, front_face: FrontFace::Ccw,
                cull_mode: None, ..Default::default() },
            depth_stencil: Some(DepthStencilState { format: TextureFormat::Depth32Float, depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less, stencil: Default::default(), bias: Default::default() }),
            multisample: MultisampleState::default(), multiview: None,
        });
        let vertex_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("CFrame dynamic scene vertices"), size: (MAX_VERTICES * std::mem::size_of::<Vertex>()) as u64,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST, mapped_at_creation: false,
        });
        let (depth_texture, depth_view) = create_depth(&device, config.width, config.height);
        let runtime = RobloxRuntime::new().map_err(|e| format!("Rook runtime: {e}"))?;
        Ok(Self { surface, _instance: instance, _window: window, device, queue, config,
            backend: format!("{:?}", info.backend), adapter_name: info.name, pipeline, camera_buffer,
            camera_bind_group, vertex_buffer, depth_texture, depth_view, runtime, last_frame: Instant::now(), camera_yaw: 0.0, camera_pitch: 0.25 })
    }

    pub fn diagnostic(&self) -> String {
        format!("CFrame Baseplate • {} / {} • Rook physics • native geometry", self.backend, self.adapter_name)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        let width = width.max(1); let height = height.max(1);
        if self.config.width != width || self.config.height != height {
            self.config.width = width; self.config.height = height;
            self.surface.configure(&self.device, &self.config);
            let (texture, view) = create_depth(&self.device, width, height);
            self.depth_texture = texture; self.depth_view = view;
        }
    }

    pub fn set_move_direction(&mut self, x: f32, z: f32) -> Result<(), String> {
        self.runtime.set_move_direction(x, z).map_err(|e| e.to_string())
    }

    pub fn jump(&mut self) -> Result<bool, String> { self.runtime.jump().map_err(|e| e.to_string()) }

    pub fn look(&mut self, dx: f32, dy: f32) {
        self.camera_yaw = (self.camera_yaw + dx).rem_euclid(std::f32::consts::TAU);
        self.camera_pitch = (self.camera_pitch - dy).clamp(-0.35, 0.9);
    }

    pub fn reset(&mut self) -> Result<(), String> {
        self.runtime = RobloxRuntime::new().map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn render_frame(&mut self) -> Result<(), String> {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f64();
        self.last_frame = now;
        self.runtime.advance(dt).map_err(|e| format!("Rook physics step: {e}"))?;
        let scene = snapshot(&self.runtime);
        let target = Vec3::new(scene.camera_target.x, scene.camera_target.y + 1.0, scene.camera_target.z);
        let eye = target + Vec3::new(self.camera_yaw.sin() * 18.0, 7.5 + self.camera_pitch.sin() * 12.0, self.camera_yaw.cos() * 18.0);
        let view = Mat4::look_at_rh(eye, target, Vec3::Y);
        let projection = Mat4::perspective_rh(55.0_f32.to_radians(),
            self.config.width as f32 / self.config.height.max(1) as f32, 0.1, 300.0);
        let camera = CameraUniform { view_projection: (projection * view).to_cols_array_2d() };
        self.queue.write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&camera));
        let vertices = build_vertices(&scene.parts);
        if vertices.len() > MAX_VERTICES { return Err("scene vertex capacity exceeded".into()); }
        self.queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(SurfaceError::Lost | SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                self.surface.get_current_texture().map_err(|e| format!("Surface reacquire failed: {e}"))?
            }
            Err(error) => return Err(format!("wgpu surface frame failed: {error}")),
        };
        let view = frame.texture.create_view(&TextureViewDescriptor::default());
        let mut encoder = self.device.create_command_encoder(&CommandEncoderDescriptor { label: Some("CFrame scene encoder") });
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("CFrame Baseplate 3D pass"),
                color_attachments: &[Some(RenderPassColorAttachment { view: &view, resolve_target: None,
                    ops: Operations { load: LoadOp::Clear(Color { r: 0.35, g: 0.67, b: 0.88, a: 1.0 }), store: StoreOp::Store } })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment { view: &self.depth_view,
                    depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Store }), stencil_ops: None }),
                timestamp_writes: None, occlusion_query_set: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            pass.draw(0..vertices.len() as u32, 0..1);
        }
        self.queue.submit(Some(encoder.finish()));
        frame.present();
        Ok(())
    }
}

fn create_depth(device: &Device, width: u32, height: u32) -> (Texture, TextureView) {
    let texture = device.create_texture(&TextureDescriptor { label: Some("CFrame depth buffer"),
        size: wgpu::Extent3d { width: width.max(1), height: height.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2, format: TextureFormat::Depth32Float,
        usage: TextureUsages::RENDER_ATTACHMENT, view_formats: &[] });
    let view = texture.create_view(&TextureViewDescriptor::default());
    (texture, view)
}

fn build_vertices(parts: &[RenderPart]) -> Vec<Vertex> {
    let mut out = Vec::with_capacity(parts.len() * 36);
    const FACES: [[[f32; 3]; 4]; 6] = [
        [[-1.0,-1.0, 1.0],[1.0,-1.0,1.0],[1.0,1.0,1.0],[-1.0,1.0,1.0]],
        [[1.0,-1.0,-1.0],[-1.0,-1.0,-1.0],[-1.0,1.0,-1.0],[1.0,1.0,-1.0]],
        [[-1.0,1.0,1.0],[1.0,1.0,1.0],[1.0,1.0,-1.0],[-1.0,1.0,-1.0]],
        [[-1.0,-1.0,-1.0],[1.0,-1.0,-1.0],[1.0,-1.0,1.0],[-1.0,-1.0,1.0]],
        [[1.0,-1.0,1.0],[1.0,-1.0,-1.0],[1.0,1.0,-1.0],[1.0,1.0,1.0]],
        [[-1.0,-1.0,-1.0],[-1.0,-1.0,1.0],[-1.0,1.0,1.0],[-1.0,1.0,-1.0]],
    ];
    for part in parts {
        let center = [part.center.x, part.center.y, part.center.z];
        let size = [part.size.x, part.size.y, part.size.z];
        for face in FACES {
            for index in [0usize,1,2,0,2,3] {
                let p = face[index];
                out.push(Vertex { position: [center[0] + p[0] * size[0] * 0.5,
                    center[1] + p[1] * size[1] * 0.5, center[2] + p[2] * size[2] * 0.5],
                    color: part.color });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn baseplate_scene_produces_gpu_triangles() {
        let runtime = RobloxRuntime::new().expect("runtime");
        let parts = snapshot(&runtime).parts;
        let vertices = build_vertices(&parts);
        assert_eq!(vertices.len(), 10 * 36);
        assert!(vertices.iter().any(|v| v.color[1] > 0.5));
    }
}
