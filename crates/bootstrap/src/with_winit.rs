#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowAttributes, WindowId},
};
use yakui::input::CursorIcon;
use yakui::{Rect, UVec2, Vec2, Yakui};
use yakui_winit::YakuiWinit;

use crate::custom_texture;
use crate::{
    ExampleBody, ExampleState, get_inset_override, get_sample_count, get_scale_override,
    graphics::Graphics,
};

pub fn run<T: ExampleBody>(yak: Yakui, state: ExampleState, title: String, body: T) {
    // Normal winit setup for an EventLoop and Window.
    let event_loop = EventLoop::new().unwrap();
    let window_attribute = Window::default_attributes().with_title(title);

    // Set up some default state that we'll modify later.
    let mut app = App {
        yak,
        attributes: window_attribute,
        start: Instant::now(),
        state,
        window: None,
        graphics: None,
        yak_window: None,
        cursor_icon: CursorIcon::Default,
        body,
    };

    event_loop.set_control_flow(ControlFlow::Poll);

    event_loop.run_app(&mut app).unwrap();
}

struct App<T: ExampleBody> {
    state: ExampleState,
    yak: Yakui,

    attributes: WindowAttributes,
    start: Instant,

    window: Option<Window>,
    graphics: Option<Graphics>,
    yak_window: Option<YakuiWinit>,
    cursor_icon: CursorIcon,

    body: T,
}

impl<T: ExampleBody> ApplicationHandler for App<T> {
    // This is a common indicator that you can create a window.
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = event_loop.create_window(self.attributes.clone()).unwrap();
        window.set_ime_allowed(true);

        #[cfg(target_arch = "wasm32")]
        {
            use winit::platform::web::WindowExtWebSys;

            // On wasm, append the canvas to the document body
            web_sys::window()
                .and_then(|win| win.document())
                .and_then(|doc| doc.body())
                .and_then(|body| {
                    body.append_child(&web_sys::Element::from(window.canvas().unwrap()))
                        .ok()
                })
                .expect("couldn't append canvas to document body");
        }

        let size = window.inner_size();
        let size = UVec2::new(size.width, size.height);
        let sample_count = get_sample_count();

        let mut graphics = pollster::block_on(Graphics::new(&window, size, sample_count));
        let mut yak_window = yakui_winit::YakuiWinit::new(&window);

        // By default, yakui_winit will measure the system's scale factor and pass
        // it to yakui.
        //
        // Sometimes, it might be desirable to scale the UI by a different factor,
        // like if your game has a "UI scale" option, if you're writing tests, or
        // you want to ensure your widgets work at a different scale.
        //
        // In these examples, setting the YAKUI_FORCE_SCALE environment variable to
        // a number will override the automatic scaling.
        if let Some(scale) = get_scale_override() {
            yak_window.set_automatic_scale_factor(false);
            self.yak.set_scale_factor(scale);
        }

        // In these examples, set YAKUI_INSET to force the UI to be contained within
        // a sub-viewport with the given edge inset on all sides.
        let inset = get_inset_override();
        if inset.is_some() {
            yak_window.set_automatic_viewport(false);
        }

        let custom = {
            let data = custom_texture::generate();

            cfg_select! {
                feature = "vulkan" => {
                    use ash::vk;

                    let vulkan_context = yakui_vulkan::VulkanContext::new(
                        &graphics.device,
                        graphics.present_queue,
                        graphics.device_memory_properties,
                        graphics.device_properties,
                    );

                    graphics.yakui_vulkan.create_user_texture(
                        &vulkan_context,
                        yakui_vulkan::VulkanTextureCreateInfo::new(
                            data,
                            vk::Format::R8G8B8A8_UNORM,
                            vk::Extent2D {
                                width: custom_texture::WIDTH as _,
                                height: custom_texture::HEIGHT as _,
                            },
                            vk::Filter::NEAREST,
                            vk::Filter::NEAREST,
                            vk::SamplerAddressMode::CLAMP_TO_EDGE,
                        ),
                    )
                }
                feature = "wgpu" => {
                    let size = wgpu::Extent3d {
                        width: custom_texture::WIDTH as _,
                        height: custom_texture::HEIGHT as _,
                        depth_or_array_layers: 1,
                    };

                    let texture = graphics.device.create_texture(&wgpu::TextureDescriptor {
                        label: Some("Custom Texture"),
                        size,
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: wgpu::TextureFormat::Rgba8UnormSrgb,
                        view_formats: &[],
                        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    });

                    graphics.queue.write_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture: &texture,
                            mip_level: 0,
                            origin: wgpu::Origin3d::ZERO,
                            aspect: wgpu::TextureAspect::All,
                        },
                        &data,
                        wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(custom_texture::BYTES_PER_ROW as u32),
                            rows_per_image: None,
                        },
                        size,
                    );

                    graphics.yakui_wgpu.add_texture(
                        texture.create_view(&wgpu::TextureViewDescriptor::default()),
                        wgpu::FilterMode::Nearest,
                        wgpu::FilterMode::Nearest,
                        wgpu::MipmapFilterMode::Nearest,
                        wgpu::AddressMode::ClampToEdge,
                    )
                }
            }
        };

        self.state.custom = Some(custom);

        self.window = Some(window);
        self.graphics = Some(graphics);
        self.yak_window = Some(yak_window);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if self.yak_window.as_mut().unwrap().handle_window_event(
            &mut self.yak,
            &event,
            self.window.as_ref().unwrap(),
        ) {
            return;
        }

        // Handle window event.
        match event {
            WindowEvent::RedrawRequested => {
                self.state.time = (Instant::now() - self.start).as_secs_f32();

                {
                    profiling::scope!("Build UI");

                    // Every frame, call yak.start() to begin building the UI for
                    // this frame. Any yakui widget calls that happen on this thread
                    // between start() and finish() will be applied to this yakui
                    // State.
                    self.yak.start();

                    // Call out to the body of the program, passing in a bit of
                    // shared state that all the examples can use.
                    self.body.run(&mut self.state);

                    // Finish building the UI and compute this frame's layout.
                    self.yak.finish();

                    // Run any deferred commands that were queued up during UI
                    // building.
                    for command in self.state.commands.drain(..) {
                        command(&mut self.yak);
                    }
                }

                let cursor_icon = self.yak.cursor_icon().unwrap_or(CursorIcon::Default);
                if cursor_icon != self.cursor_icon {
                    self.cursor_icon = cursor_icon;
                    self.window
                        .as_ref()
                        .unwrap()
                        .set_cursor(yakui_winit::to_cursor_icon(cursor_icon));
                }

                // The example graphics abstraction calls yak.paint() to get
                // access to the underlying PaintDom, which holds all the state
                // about how to paint widgets.
                if let Some(graphics) = self.graphics.as_mut() {
                    graphics.paint(&mut self.yak, yakui::colors::BACKGROUND_1);
                }

                profiling::finish_frame!();

                self.window.as_ref().unwrap().request_redraw();
            }

            // This print is a handy way to show which mouse events are
            // handled by yakui, and which ones will make it to the
            // underlying application.
            WindowEvent::MouseInput {
                state,
                button: winit::event::MouseButton::Left,
                ..
            } => {
                println!("Left mouse button {state:?}");
            }

            WindowEvent::Resized(size) => {
                let inset = get_inset_override();
                if let Some(inset) = inset {
                    let size = Vec2::new(size.width as f32, size.height as f32);
                    self.yak.set_unscaled_viewport(Rect::from_pos_size(
                        Vec2::splat(inset),
                        size - Vec2::splat(inset * 2.0),
                    ));
                }

                if let Some(graphics) = &mut self.graphics {
                    graphics.resize(self.yak.surface_size().as_uvec2());
                }
            }

            WindowEvent::CloseRequested => {
                self.graphics = None;

                event_loop.exit();
            }

            _ => (),
        }
    }
}
