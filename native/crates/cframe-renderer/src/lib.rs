//! Minimal Android surface renderer. This phase presents a real GPU-cleared frame.
//! Geometry, camera, and touch controls are intentionally introduced in later steps.

use ndk::native_window::NativeWindow;
use raw_window_handle::{
    AndroidDisplayHandle, AndroidNdkWindowHandle, RawDisplayHandle, RawWindowHandle,
};
use wgpu::{
    Color, CommandEncoderDescriptor, Device, Instance, LoadOp, Operations, PresentMode,
    RenderPassColorAttachment, RenderPassDescriptor, StoreOp, Surface, SurfaceConfiguration,
    SurfaceError, SurfaceTexture, TextureUsages, TextureViewDescriptor,
};

pub struct GpuRenderer {
    // Drop Surface before the objects that keep its raw handles alive.
    surface: Surface<'static>,
    _instance: Instance,
    _window: NativeWindow,
    device: Device,
    queue: wgpu::Queue,
    config: SurfaceConfiguration,
    backend: String,
    adapter_name: String,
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
            raw_display_handle: Some(RawDisplayHandle::Android(AndroidDisplayHandle::new())),
            raw_window_handle: RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(
                window.ptr().cast(),
            )),
        };
        // SAFETY: `_window` is an acquired NativeWindow kept in this renderer. The Surface field
        // is dropped first, so ANativeWindow remains acquired for the entire Surface lifetime.
        let surface: Surface<'static> = unsafe { instance.create_surface_unsafe(target) }
            .map_err(|error| format!("wgpu surface creation failed: {error}"))?;

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .ok_or_else(|| "wgpu found no adapter compatible with the Android Surface".to_owned())?;

        let info = adapter.get_info();
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("CFrame Android device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::downlevel_defaults(),
            },
            None,
        ))
        .map_err(|error| format!("wgpu device creation failed: {error}"))?;

        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities
            .formats
            .iter()
            .copied()
            .find(wgpu::TextureFormat::is_srgb)
            .or_else(|| capabilities.formats.first().copied())
            .ok_or_else(|| "wgpu Surface reported no supported texture formats".to_owned())?;
        let alpha_mode = capabilities
            .alpha_modes
            .first()
            .copied()
            .ok_or_else(|| "wgpu Surface reported no alpha modes".to_owned())?;
        let config = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format,
            width: width.max(1),
            height: height.max(1),
            present_mode: PresentMode::Fifo,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let mut renderer = Self {
            surface,
            _instance: instance,
            _window: window,
            device,
            queue,
            config,
            backend: format!("{:?}", info.backend),
            adapter_name: info.name,
        };
        renderer.render_frame()?;
        Ok(renderer)
    }

    pub fn diagnostic(&self) -> String {
        format!("GPU ready • backend: {} • adapter: {} • frame presented", self.backend, self.adapter_name)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        let width = width.max(1);
        let height = height.max(1);
        if self.config.width != width || self.config.height != height {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    pub fn render_frame(&mut self) -> Result<(), String> {
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(SurfaceError::Lost | SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                self.surface
                    .get_current_texture()
                    .map_err(|error| format!("Surface reacquire failed after reconfigure: {error}"))?
            }
            Err(error) => return Err(format!("wgpu surface frame failed: {error}")),
        };
        self.present_clear_frame(frame);
        Ok(())
    }

    fn present_clear_frame(&self, frame: SurfaceTexture) {
        let view = frame.texture.create_view(&TextureViewDescriptor::default());
        let mut encoder = self.device.create_command_encoder(&CommandEncoderDescriptor {
            label: Some("CFrame clear-frame encoder"),
        });
        {
            let _pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("CFrame first native frame"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color {
                            r: 0.035,
                            g: 0.055,
                            b: 0.09,
                            a: 1.0,
                        }),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        }
        self.queue.submit(Some(encoder.finish()));
        frame.present();
    }
}
