#[cfg(target_os = "windows")]
mod windows;

mod state;
use dcanvas::{backend::vello::load_font, text::font};
use state::State;

use winit::{
    application::ApplicationHandler,
    event::{StartCause, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::WindowId,
};

pub fn run() {
    env_logger::init();

    #[cfg(target_os = "windows")]
    {
        if !windows::is_ran_from_console() {
            windows::hide_console();
            windows::set_panic_hook();
        }
    }

    load_font(
        include_bytes!("../../Inter_18pt-Light.ttf"),
        "Inter",
        None,
        Some(font::Weight::Number(300)),
    );
    load_font(
        include_bytes!("../../Inter_18pt-Bold.ttf"),
        "Inter",
        None,
        Some(font::Weight::Bold),
    );

    let event_loop = EventLoop::new().unwrap();
    let mut application = Application::new();
    event_loop
        .run_app(&mut application)
        .unwrap_or_else(|error| panic!("error occurred: {error}"));
}

struct Application {
    state: State,
}

impl Application {
    pub fn new() -> Self {
        Application {
            state: State::new(),
        }
    }
}

impl ApplicationHandler for Application {
    fn new_events(&mut self, event_loop: &ActiveEventLoop, _cause: StartCause) {
        if self.state.minimized || self.state.occluded || self.state.closed {
            event_loop.set_control_flow(ControlFlow::Wait);
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.state.resume(event_loop);
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.state.suspend();
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.state.closed = true;
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(window) = self.state.window() else {
            return;
        };

        if window.id() == window_id {
            match event {
                WindowEvent::CloseRequested => {
                    event_loop.exit();
                }
                WindowEvent::Resized(physical_size) => {
                    if physical_size.width == 0 || physical_size.height == 0 {
                        self.state.minimized = true;

                        // ignore
                        return;
                    }
                    self.state.minimized = false;
                    self.state.resize(physical_size);
                }
                WindowEvent::Occluded(occluded) => {
                    self.state.occluded = occluded;
                }
                WindowEvent::RedrawRequested => {
                    self.state.render();
                }
                _ => {}
            }
        }
    }
}
