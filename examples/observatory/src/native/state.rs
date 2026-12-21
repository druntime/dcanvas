use std::{num::NonZeroUsize, sync::Arc};

use dcanvas::backend::vello::Canvas;
use dcanvas_example_observatory::{render, Assets};
use vello::{
    peniko::color::palette,
    util::{RenderContext, RenderSurface},
    AaConfig, RenderParams, Renderer, RendererOptions, Scene,
};
use wgpu::{CurrentSurfaceTexture, PollType};
use winit::{
    dpi::{LogicalSize, PhysicalSize},
    event_loop::ActiveEventLoop,
    window::Window,
};

pub struct State {
    context: RenderContext,
    render_state: RenderState,
    assets: Assets,
    canvas: Canvas,
    scene: Scene,
    size: PhysicalSize<u32>,
    pub minimized: bool,
    pub occluded: bool,
    pub closed: bool,
}

pub enum RenderState {
    Active {
        renderer: Box<Renderer>,
        surface: Box<RenderSurface<'static>>,
        window: Arc<Window>,
    },
    Suspended {
        window: Option<Arc<Window>>,
    },
}

impl State {
    pub fn new() -> Self {
        State {
            context: RenderContext::new(),
            render_state: RenderState::Suspended { window: None },
            assets: Assets::load(),
            canvas: Canvas::new(0.0, 0.0),
            scene: Scene::new(),
            size: PhysicalSize {
                width: 0,
                height: 0,
            },
            minimized: false,
            occluded: false,
            closed: false,
        }
    }

    pub fn render(&mut self) {
        let RenderState::Active {
            renderer,
            surface,
            window,
        } = &mut self.render_state
        else {
            return;
        };

        let scene = &mut self.scene;
        let mut canvas = self.canvas.with_scene(scene);
        render(&mut canvas, &self.assets).expect("failed to render");

        let width = surface.config.width;
        let height = surface.config.height;

        let device_handle = &self.context.devices[surface.dev_id];
        renderer
            .render_to_texture(
                &device_handle.device,
                &device_handle.queue,
                scene,
                &surface.target_view,
                &RenderParams {
                    base_color: palette::css::BLACK, // Background color
                    width,
                    height,
                    antialiasing_method: AaConfig::Area,
                },
            )
            .expect("failed to render to surface");

        // get the surface's texture
        let surface_texture = match surface.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(surface_texture) => surface_texture,
            CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Suboptimal(_) => {
                self.context.configure_surface(surface);
                window.request_redraw();
                return;
            }
            CurrentSurfaceTexture::Occluded | CurrentSurfaceTexture::Timeout => {
                window.request_redraw();
                return;
            }
            CurrentSurfaceTexture::Lost => panic!("surface was lost"),
            CurrentSurfaceTexture::Validation => {
                panic!("validation error occurred while getting surface")
            }
        };

        // perform the copy
        let mut encoder =
            device_handle
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Surface Blit"),
                });
        surface.blitter.copy(
            &device_handle.device,
            &mut encoder,
            &surface.target_view,
            &surface_texture
                .texture
                .create_view(&wgpu::TextureViewDescriptor::default()),
        );
        device_handle.queue.submit([encoder.finish()]);

        // queue the texture to be presented on the surface
        device_handle.queue.present(surface_texture);

        device_handle
            .device
            .poll(PollType::Poll)
            .expect("failed to poll the device");
    }

    pub fn resume(&mut self, event_loop: &ActiveEventLoop) {
        let RenderState::Suspended { window } = &mut self.render_state else {
            return;
        };

        let window = window.take().unwrap_or_else(|| create_window(event_loop));

        let size = window.inner_size();
        let surface_future = self.context.create_surface(
            window.clone(),
            size.width,
            size.height,
            wgpu::PresentMode::AutoVsync,
        );
        let surface = pollster::block_on(surface_future).expect("Error creating surface");

        let renderer = Box::new(
            Renderer::new(
                &self.context.devices[surface.dev_id].device,
                RendererOptions {
                    use_cpu: false,
                    antialiasing_support: vello::AaSupport::all(),
                    num_init_threads: NonZeroUsize::new(1),
                    pipeline_cache: None,
                },
            )
            .expect("failed to create renderer"),
        );

        self.render_state = RenderState::Active {
            renderer,
            surface: Box::new(surface),
            window,
        };

        self.render();
    }

    pub fn suspend(&mut self) {
        if let RenderState::Active { window, .. } = &self.render_state {
            self.render_state = RenderState::Suspended {
                window: Some(window.clone()),
            };
        }
    }

    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        let RenderState::Active { surface, .. } = &mut self.render_state else {
            return;
        };

        self.size = new_size;

        let PhysicalSize { width, height } = new_size;
        self.context.resize_surface(surface, width, height);
        self.canvas.set_size(width as f32, height as f32);
    }

    pub fn window(&self) -> Option<&Window> {
        match &self.render_state {
            RenderState::Active { window, .. } => Some(window.as_ref()),
            RenderState::Suspended { .. } => None,
        }
    }
}

fn create_window(event_loop: &ActiveEventLoop) -> Arc<Window> {
    let window = Arc::new(
        event_loop
            .create_window(
                Window::default_attributes()
                    .with_inner_size(LogicalSize::new(1200, 760))
                    .with_title("Simple dcanvas example"),
            )
            .expect("failed to create window"),
    );
    window.set_min_inner_size(Some(PhysicalSize::new(350, 300)));
    window
}
