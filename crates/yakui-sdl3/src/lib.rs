mod keys;

use std::collections::HashMap;

use sdl3::VideoSubsystem;
use sdl3::event::{Event as SdlEvent, WindowEvent};
use sdl3::keyboard::TextInputUtil;
use sdl3::mouse::{Cursor, MouseButton as SdlMouseButton, SystemCursor};
use sdl3::video::Window;
use yakui_core::event::Event;
use yakui_core::geometry::{Rect, UVec2, Vec2};
use yakui_core::input::{CursorIcon, MouseButton};

use self::keys::{from_sdl_modifiers, from_sdl_scancode};

pub struct YakuiSdl3 {
    init: Option<InitState>,
    text_input: TextInputUtil,
    auto_cursor: bool,
    cursors: HashMap<SystemCursor, Cursor>,
    cursor: Option<SystemCursor>,
}

struct InitState {
    size: UVec2,
    scale: f32,
}

impl YakuiSdl3 {
    pub fn new(window: &Window, video_subsystem: &VideoSubsystem) -> Self {
        let size = window.size().into();
        let scale = window.display_scale();

        let text_input = video_subsystem.text_input();

        Self {
            init: Some(InitState { size, scale }),
            text_input,
            auto_cursor: true,
            cursors: HashMap::new(),
            cursor: None,
        }
    }

    /// Configure whether the mouse cursor requested by yakui widgets, like the
    /// text cursor over a textbox, should be applied to the window
    /// automatically. Disable this to apply it yourself.
    pub fn set_automatic_cursor(&mut self, enabled: bool) {
        self.auto_cursor = enabled;
        if !enabled {
            self.cursor = None;
        }
    }

    pub fn update(&mut self, window: &Window, state: &mut yakui_core::Yakui) {
        if self.auto_cursor {
            let cursor = to_system_cursor(state.cursor_icon().unwrap_or(CursorIcon::Default));
            if self.cursor != Some(cursor) {
                self.cursors
                    .entry(cursor)
                    .or_insert_with(|| Cursor::from_system(cursor).unwrap())
                    .set();
                self.cursor = Some(cursor);
            }
        }

        let current_value = self.text_input.is_active(window);
        let new_value = state.text_input_enabled();
        match (new_value, current_value) {
            (true, false) => {
                self.text_input.start(window);
            }
            (false, true) => {
                self.text_input.stop(window);
            }
            _ => {}
        }

        if new_value && let Some((rect, cursor)) = state.get_text_cursor() {
            let pos = rect.pos();
            let size = rect.size();

            self.text_input.set_rect(
                window,
                sdl3::rect::Rect::new(pos.x as i32, pos.y as i32, size.x as u32, size.y as u32),
                cursor,
            );
        }
    }

    pub fn handle_event(&mut self, state: &mut yakui_core::Yakui, event: &SdlEvent) -> bool {
        if let Some(init) = self.init.take() {
            state.set_surface_size(init.size.as_vec2());
            state.set_unscaled_viewport(Rect::from_pos_size(Vec2::ZERO, init.size.as_vec2()));
            state.set_scale_factor(init.scale);
        }

        match event {
            SdlEvent::Window { win_event, .. } => {
                match win_event {
                    WindowEvent::Resized(x, y) => {
                        let size = Vec2::new(*x as f32, *y as f32);
                        state.set_surface_size(size);
                        state.set_unscaled_viewport(Rect::from_pos_size(Vec2::ZERO, size));

                        false
                    }

                    WindowEvent::MouseLeave => state.handle_event(Event::CursorMoved(None)),

                    // FIXME: scale factor changed
                    _ => false,
                }
            }

            SdlEvent::MouseMotion { x, y, .. } => {
                let pos = Vec2::new(*x, *y);
                state.handle_event(Event::CursorMoved(Some(pos)))
            }

            SdlEvent::MouseButtonDown { mouse_btn, .. } => {
                let button = match mouse_btn {
                    SdlMouseButton::Left => MouseButton::One,
                    SdlMouseButton::Right => MouseButton::Two,
                    SdlMouseButton::Middle => MouseButton::Three,
                    _ => return false,
                };

                state.handle_event(Event::MouseButtonChanged { button, down: true })
            }

            SdlEvent::MouseButtonUp { mouse_btn, .. } => {
                let button = match mouse_btn {
                    SdlMouseButton::Left => MouseButton::One,
                    SdlMouseButton::Right => MouseButton::Two,
                    SdlMouseButton::Middle => MouseButton::Three,
                    _ => return false,
                };

                state.handle_event(Event::MouseButtonChanged {
                    button,
                    down: false,
                })
            }

            SdlEvent::MouseWheel { x, y, .. } => {
                // Observed logical pixels per scroll wheel increment in Windows on Chrome
                const LINE_HEIGHT: f32 = 100.0 / 3.0;

                state.handle_event(Event::MouseScroll {
                    delta: Vec2::new(*x, -*y) * LINE_HEIGHT,
                })
            }

            SdlEvent::TextInput { text, .. } => {
                for c in text.chars() {
                    state.handle_event(Event::TextInput(c));
                }

                false
            }

            SdlEvent::TextEditing {
                text,
                start,
                length,
                ..
            } => {
                let byte_lens = text.chars().map(|v| v.len_utf8()).collect::<Vec<_>>();
                let start = *start as usize;
                let end = start + *length as usize;
                let start = byte_lens[..start].iter().sum();
                let end = byte_lens[..end].iter().sum();

                state.handle_event(Event::TextPreedit(text.clone(), Some((start, end))))
            }

            SdlEvent::KeyDown {
                scancode, keymod, ..
            } => {
                state.handle_event(Event::ModifiersChanged(from_sdl_modifiers(*keymod)));
                if let Some(key) = scancode.and_then(from_sdl_scancode) {
                    state.handle_event(Event::KeyChanged {
                        key,
                        down: true,
                        modifiers: Some(from_sdl_modifiers(*keymod)),
                    })
                } else {
                    false
                }
            }

            SdlEvent::KeyUp {
                scancode, keymod, ..
            } => {
                state.handle_event(Event::ModifiersChanged(from_sdl_modifiers(*keymod)));
                if let Some(key) = scancode.and_then(from_sdl_scancode) {
                    state.handle_event(Event::KeyChanged {
                        key,
                        down: false,
                        modifiers: Some(from_sdl_modifiers(*keymod)),
                    })
                } else {
                    false
                }
            }

            _ => false,
        }
    }
}

pub fn to_system_cursor(icon: CursorIcon) -> SystemCursor {
    match icon {
        CursorIcon::Default => SystemCursor::Arrow,
        CursorIcon::Text => SystemCursor::IBeam,
        CursorIcon::Pointer => SystemCursor::Hand,
        CursorIcon::Crosshair => SystemCursor::Crosshair,
        CursorIcon::Move => SystemCursor::SizeAll,
        CursorIcon::NotAllowed => SystemCursor::No,
        CursorIcon::Wait => SystemCursor::Wait,
        CursorIcon::Progress => SystemCursor::WaitArrow,
        CursorIcon::EwResize => SystemCursor::SizeWE,
        CursorIcon::NsResize => SystemCursor::SizeNS,
        CursorIcon::NeswResize => SystemCursor::SizeNESW,
        CursorIcon::NwseResize => SystemCursor::SizeNWSE,
    }
}
