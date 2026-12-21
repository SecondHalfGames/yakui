use std::collections::HashMap;
use std::time::Instant;

use sdl3::event::{Event, WindowEvent};
use sdl3::mouse::{Cursor, SystemCursor};
use yakui::input::CursorIcon;
use yakui::{UVec2, Yakui};
use yakui_sdl3::YakuiSdl3;

use crate::graphics::Graphics;
use crate::{ExampleBody, ExampleState, get_sample_count};

pub fn run<T: ExampleBody>(mut yak: Yakui, mut state: ExampleState, title: String, body: T) {
    let start = Instant::now();

    sdl3::hint::set("SDL_MOUSE_RELATIVE_SCALING", "0");
    sdl3::hint::set("SDL_WINDOWS_DPI_AWARENESS", "permonitorv2");

    let sdl_context = sdl3::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let mut window_builder = video_subsystem.window(&title, 800, 600);

    window_builder.resizable().position_centered().metal_view();

    let window = window_builder.build().unwrap();
    let mut event_pump = sdl_context.event_pump().unwrap();

    let (width, height) = window.size();
    let size = UVec2::new(width, height);

    let mut yak_window = YakuiSdl3::new(&window, &video_subsystem);
    let mut graphics = pollster::block_on(Graphics::new(&window, size, get_sample_count()));
    let mut cursors = HashMap::<SystemCursor, Cursor>::new();
    let mut cursor_icon = SystemCursor::Arrow;

    'main_loop: loop {
        for event in event_pump.poll_iter() {
            if yak_window.handle_event(&mut yak, &event) {
                continue;
            }

            match event {
                Event::Quit { .. } => {
                    break 'main_loop;
                }

                Event::Window {
                    win_event: WindowEvent::Resized(x, y),
                    ..
                } => graphics.resize(UVec2::new(x as u32, y as u32)),
                _ => {}
            }
        }

        state.time = (Instant::now() - start).as_secs_f32();

        {
            profiling::scope!("Build UI");

            yak.start();
            body.run(&mut state);
            yak.finish();
            for command in state.commands.drain(..) {
                command(&mut yak);
            }
        }

        yak_window.update(&window, &mut yak);

        let next_cursor_icon =
            yakui_sdl3::to_system_cursor(yak.cursor_icon().unwrap_or(CursorIcon::Default));
        if next_cursor_icon != cursor_icon {
            let cursor = cursors
                .entry(next_cursor_icon)
                .or_insert_with(|| Cursor::from_system(next_cursor_icon).unwrap());

            cursor.set();
            cursor_icon = next_cursor_icon;
        }

        graphics.paint(&mut yak, yakui::colors::BACKGROUND_1);

        profiling::finish_frame!();
    }
}
