use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use glam::Vec2;
use smallvec::SmallVec;

use crate::dom::{Dom, DomNode};
use crate::event::{Event, EventInterest, EventResponse, WidgetEvent};
use crate::geometry::Rect;
use crate::id::WidgetId;
use crate::layout::LayoutDom;
use crate::navigation::{NavDirection, NavigationKey, navigate};
use crate::widget::{EventContext, FocusPolicy};

use super::mouse::MouseButton;
use super::{CursorIcon, KeyCode, Modifiers};

/// Holds yakui's input state, like cursor position, hovered, and focused
/// widgets.
#[derive(Debug)]
pub struct InputState {
    /// State for the mouse, like buttons and position.
    mouse: RefCell<Mouse>,

    /// State of the keyboard modifier keys
    modifiers: Cell<Modifiers>,

    /// Details about widgets and their mouse intersections.
    intersections: RefCell<Intersections>,

    /// The widget that is currently focused.
    focus: Cell<Option<WidgetId>>,

    /// Whether the latest focus change was due to navigation.
    focus_navigation: Cell<bool>,

    /// The widget that was focused last frame.
    last_focus: Cell<Option<WidgetId>>,

    /// If there's a pending navigation event, it's stored here!
    pending_navigation: Cell<Option<NavDirection>>,

    /// If set, navigation is enabled.
    navigation_enabled: Cell<bool>,

    /// Keys that navigate the UI.
    navigation_keys: RefCell<Vec<NavigationKey>>,

    /// If set, text input should be active.
    text_input_enabled: Cell<bool>,

    /// If there's a text input active with a cursor, this will be set and forwarded to the window.
    text_cursor: Cell<Option<(Rect, i32)>>,

    /// The mouse cursor icon requested by a widget this frame, if any.
    cursor_icon: Cell<Option<CursorIcon>>,
}

#[derive(Debug)]
struct Mouse {
    /// The current mouse position, or `None` if it's outside the window.
    position: Option<Vec2>,

    /// The state of each mouse button. If missing from the map, the button is
    /// up and has not yet been pressed.
    buttons: HashMap<MouseButton, ButtonState>,
}

#[derive(Debug)]
struct Intersections {
    /// All of the widgets with mouse interest that the current mouse position
    /// intersects with.
    ///
    /// All lists like this are stored with the deepest widgets first.
    mouse_hit: Vec<WidgetId>,

    /// All of the widgets that have had a mouse enter event sent to them
    /// without a corresponding mouse leave event yet. This is different from
    /// mouse_hit because hover events can be sunk by event handlers.
    mouse_entered: Vec<WidgetId>,

    /// All of the widgets that had a mouse enter event sent to them and then
    /// sunk it that are still being hovered. This helps us ensure that a widget
    /// that sunk a hover event will continue to occupy that space even if we
    /// don't send it more events.
    mouse_entered_and_sunk: Vec<WidgetId>,

    /// All widgets that had the corresponding mouse button pressed while the
    /// mouse cursor was over them.
    #[allow(unused)]
    mouse_down_in: HashMap<MouseButton, Vec<WidgetId>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonState {
    JustDown,
    Down,
    JustUp,
    Up,
}

impl ButtonState {
    pub fn is_down(&self) -> bool {
        matches!(self, Self::JustDown | Self::Down)
    }

    pub fn settle(&mut self) {
        match self {
            Self::JustDown => {
                *self = Self::Down;
            }
            Self::JustUp => {
                *self = Self::Up;
            }
            _ => (),
        }
    }
}

impl InputState {
    /// Create a new, empty `InputState`.
    pub fn new() -> Self {
        Self {
            mouse: RefCell::new(Mouse {
                position: None,
                buttons: HashMap::new(),
            }),
            modifiers: Cell::new(Modifiers::default()),
            intersections: RefCell::new(Intersections {
                mouse_hit: Vec::new(),
                mouse_entered: Vec::new(),
                mouse_entered_and_sunk: Vec::new(),
                mouse_down_in: HashMap::new(),
            }),
            focus: Cell::new(None),
            focus_navigation: Cell::new(false),
            last_focus: Cell::new(None),
            pending_navigation: Cell::new(None),
            text_input_enabled: Cell::new(false),
            navigation_enabled: Cell::new(true),
            navigation_keys: RefCell::new(NavigationKey::DEFAULT.to_vec()),
            text_cursor: Cell::new(None),
            cursor_icon: Cell::new(None),
        }
    }

    /// Begin a new frame for input handling.
    pub fn start(&self, dom: &Dom, layout: &LayoutDom) {
        self.text_input_enabled.set(false);
        self.text_cursor.set(None);
        self.cursor_icon.set(None);
        self.notify_focus(dom, layout);
    }

    /// Finish applying input events for this frame.
    pub fn finish(&self, dom: &Dom, layout: &LayoutDom) {
        self.refresh_mouse_hover(dom, layout);
        self.settle_buttons();
        self.handle_navigation(dom, layout);
    }

    pub(crate) fn is_mouse_sunk(&self) -> bool {
        !self
            .intersections
            .borrow()
            .mouse_entered_and_sunk
            .is_empty()
    }

    fn handle_navigation(&self, dom: &Dom, layout: &LayoutDom) {
        if let Some(dir) = self.pending_navigation.take() {
            if let Some(new_focus) = navigate(dom, layout, self, dir) {
                self.set_focus(Some(new_focus), true);
            }
        }
    }

    /// Enables text input. Should be called every update from a widget that
    /// expects text events when it's focused.
    pub fn enable_text_input(&self) {
        self.text_input_enabled.set(true);
    }

    /// Tells whether a widget is currently looking for text input, like a
    /// focused textbox.
    pub fn text_input_enabled(&self) -> bool {
        self.text_input_enabled.get()
    }

    /// Sets the text cursor. Should be called every update from an active text input.
    ///
    /// Should be in physical pixels. The [`Rect`] is the input box, and the [`i32`] is the cursor's position inside.
    pub fn set_text_cursor(&self, cursor: (Rect, i32)) {
        self.text_cursor.set(Some(cursor));
    }

    /// Gets the text cursor, if any.
    ///
    /// Should be in physical pixels. The [`Rect`] is the input box, and the [`i32`] is the cursor's position inside.
    pub fn get_text_cursor(&self) -> Option<(Rect, i32)> {
        self.text_cursor.get()
    }

    /// Requests a cursor icon. Should be called every update from a widget
    /// that wants a cursor icon.
    pub fn set_cursor_icon(&self, icon: CursorIcon) {
        self.cursor_icon.set(Some(icon));
    }

    /// Reports the cursor icon requested by a widget.
    pub fn cursor_icon(&self) -> Option<CursorIcon> {
        self.cursor_icon.get()
    }

    /// Returns the mouse position, or [`None`] if it's outside the window.
    pub fn mouse_pos(&self, layout: &LayoutDom) -> Option<Vec2> {
        self.mouse
            .borrow()
            .position
            .map(|pos| pos / layout.scale_factor())
    }

    /// Return the currently focused widget, if there is one.
    pub fn focus(&self) -> Option<WidgetId> {
        self.focus.get()
    }

    /// Set the currently focused widget.
    pub fn set_focus(&self, id: Option<WidgetId>, from_navigation: bool) {
        self.focus.set(id);
        self.focus_navigation.set(from_navigation);
    }

    /// Sets whether navigation is enabled.
    pub fn set_navigation_enabled(&self, enabled: bool) {
        self.navigation_enabled.set(enabled);
    }

    /// Returns the keys that navigate the UI.
    pub fn navigation_keys(&self) -> Vec<NavigationKey> {
        self.navigation_keys.borrow().clone()
    }

    /// Sets the keys that navigate the UI, replacing the existing ones.
    pub fn set_navigation_keys(&self, keys: impl IntoIterator<Item = NavigationKey>) {
        let mut navigation_keys = self.navigation_keys.borrow_mut();
        navigation_keys.clear();
        navigation_keys.extend(keys);
    }

    /// Attempt to navigate in a direction within the UI.
    pub fn navigate(&self, dir: NavDirection) {
        self.pending_navigation.set(Some(dir));
    }

    pub(crate) fn handle_event(
        &self,
        dom: &Dom,
        layout: &LayoutDom,
        event: Event,
    ) -> EventResponse {
        let res = match event {
            Event::CursorMoved(pos) => {
                self.mouse_moved(dom, layout, pos);
                EventResponse::Bubble
            }
            Event::MouseButtonChanged { button, down } => {
                // Left clicking clears focus, unless the widget handling the event sets the
                // same focus again
                if button == MouseButton::One && down {
                    self.set_focus(None, false);
                }
                self.mouse_button_changed(dom, layout, button, down)
            }
            Event::MouseScroll { delta } => self.send_mouse_scroll(dom, layout, delta),
            Event::KeyChanged {
                key,
                down,
                modifiers,
            } => self.keyboard_key_changed(dom, layout, key, down, modifiers),
            Event::ModifiersChanged(modifiers) => self.modifiers_changed(modifiers),
            Event::TextInput(c) => self.text_input(dom, layout, c),
            Event::TextPreedit(text, position) => self.text_preedit(dom, layout, text, position),
            Event::RequestFocus(id) => {
                self.set_focus(id, false);
                EventResponse::Bubble
            }
            Event::Navigate(direction) => {
                if self.navigation_enabled.get() {
                    self.navigate(direction);
                    EventResponse::Sink
                } else {
                    EventResponse::Bubble
                }
            }
            _ => EventResponse::Bubble,
        };

        // Any input events can change focus, notify of changes immediately
        self.notify_focus(dom, layout);

        res
    }

    fn notify_focus(&self, dom: &Dom, layout: &LayoutDom) {
        let mut current = self.focus.get();
        let last = self.last_focus.get();
        let navigation = self.focus_navigation.get();

        if current == last {
            return;
        }

        if let Some(entered) = current {
            if let Some(mut node) = dom.get_mut(entered) {
                self.fire_event(
                    dom,
                    layout,
                    entered,
                    &mut node,
                    &WidgetEvent::FocusChanged {
                        focused: true,
                        navigation,
                    },
                );
            } else {
                self.set_focus(None, false);
                current = None;
            }
        }

        if let Some(left) = last {
            if let Some(mut node) = dom.get_mut(left) {
                self.fire_event(
                    dom,
                    layout,
                    left,
                    &mut node,
                    &WidgetEvent::FocusChanged {
                        focused: false,
                        navigation,
                    },
                );
            }
        }

        self.last_focus.set(current);
    }

    /// Signal that the mouse has moved.
    fn mouse_moved(&self, dom: &Dom, layout: &LayoutDom, pos: Option<Vec2>) {
        {
            let mut mouse = self.mouse.borrow_mut();
            mouse.position = pos;
        }

        self.send_mouse_move(dom, layout);
        self.refresh_mouse_hover(dom, layout);
    }

    fn refresh_mouse_hover(&self, dom: &Dom, layout: &LayoutDom) {
        self.mouse_hit_test(dom, layout);
        self.send_mouse_enter(dom, layout);
        self.send_mouse_leave(dom, layout);
    }

    /// Signal that a mouse button's state has changed.
    fn mouse_button_changed(
        &self,
        dom: &Dom,
        layout: &LayoutDom,
        button: MouseButton,
        down: bool,
    ) -> EventResponse {
        {
            let mut mouse = self.mouse.borrow_mut();
            let state = mouse.buttons.entry(button).or_insert(ButtonState::Up);

            match (state.is_down(), down) {
                // If the state didn't actually change, leave the current value
                // alone.
                (true, true) | (false, false) => (),

                (false, true) => {
                    *state = ButtonState::JustDown;
                }

                (true, false) => {
                    *state = ButtonState::JustUp;
                }
            }
        }

        self.send_button_change(dom, layout, button, down)
    }

    fn keyboard_key_changed(
        &self,
        dom: &Dom,
        layout: &LayoutDom,
        key: KeyCode,
        down: bool,
        modifiers: Option<Modifiers>,
    ) -> EventResponse {
        let modifiers = modifiers.unwrap_or(self.modifiers.get());
        let res = self.send_key_to_focus(dom, layout, key, down, modifiers);
        if res == EventResponse::Sink {
            // don't attempt key navigation
            return res;
        }

        if down {
            self.key_navigate(key, modifiers)
        } else {
            EventResponse::Bubble
        }
    }

    fn send_key_to_focus(
        &self,
        dom: &Dom,
        layout: &LayoutDom,
        key: KeyCode,
        down: bool,
        modifiers: Modifiers,
    ) -> EventResponse {
        let Some(id) = self.focus.get() else {
            return EventResponse::Bubble;
        };
        let Some(layout_node) = layout.get(id) else {
            return EventResponse::Bubble;
        };

        if !layout_node
            .event_interest
            .contains(EventInterest::FOCUSED_KEYBOARD)
        {
            return EventResponse::Bubble;
        }

        // Panic safety: if this node is in the layout DOM, it must be
        // in the DOM.
        let mut node = dom.get_mut(id).unwrap();
        let event = WidgetEvent::KeyChanged {
            key,
            down,
            modifiers,
        };
        self.fire_event(dom, layout, id, &mut node, &event)
    }

    fn key_navigate(&self, key: KeyCode, modifiers: Modifiers) -> EventResponse {
        if !self.navigation_enabled.get() {
            return EventResponse::Bubble;
        }

        let direction = {
            let keys = self.navigation_keys.borrow();
            let binding = keys
                .iter()
                .find(|binding| binding.key == key && binding.modifiers == modifiers);

            match binding {
                Some(binding) => binding.direction,
                None => return EventResponse::Bubble,
            }
        };

        if self.focus().is_none()
            && matches!(
                direction,
                NavDirection::Down | NavDirection::Up | NavDirection::Left | NavDirection::Right
            )
        {
            return EventResponse::Bubble;
        }

        self.navigate(direction);
        EventResponse::Sink
    }

    fn modifiers_changed(&self, modifiers: Modifiers) -> EventResponse {
        self.modifiers.set(modifiers);
        EventResponse::Bubble
    }

    fn text_preedit(
        &self,
        dom: &Dom,
        layout: &LayoutDom,
        text: String,
        position: Option<(usize, usize)>,
    ) -> EventResponse {
        if let Some(id) = self.focus() {
            let Some(layout_node) = layout.get(id) else {
                return EventResponse::Bubble;
            };

            if layout_node
                .event_interest
                .contains(EventInterest::FOCUSED_KEYBOARD)
            {
                // Panic safety: if this node is in the layout DOM, it must be
                // in the DOM.
                let mut node = dom.get_mut(id).unwrap();
                let event = WidgetEvent::TextPreedit(text, position);
                return self.fire_event(dom, layout, id, &mut node, &event);
            }
        }

        EventResponse::Bubble
    }

    fn text_input(&self, dom: &Dom, layout: &LayoutDom, c: char) -> EventResponse {
        if let Some(id) = self.focus() {
            let Some(layout_node) = layout.get(id) else {
                return EventResponse::Bubble;
            };

            if layout_node
                .event_interest
                .contains(EventInterest::FOCUSED_KEYBOARD)
            {
                // Panic safety: if this node is in the layout DOM, it must be
                // in the DOM.
                let mut node = dom.get_mut(id).unwrap();
                let event = WidgetEvent::TextInput(c, self.modifiers.get());
                return self.fire_event(dom, layout, id, &mut node, &event);
            }
        }

        EventResponse::Bubble
    }

    fn send_button_change(
        &self,
        dom: &Dom,
        layout: &LayoutDom,
        button: MouseButton,
        down: bool,
    ) -> EventResponse {
        let mouse = self.mouse.borrow();
        let intersections = self.intersections.borrow();
        let mut overall_response = EventResponse::Bubble;

        for &id in &intersections.mouse_hit {
            if let Some(mut node) = dom.get_mut(id) {
                let event = WidgetEvent::MouseButtonChanged {
                    button,
                    down,
                    inside: true,
                    position: mouse.position.unwrap_or(Vec2::ZERO) / layout.scale_factor(),
                    modifiers: self.modifiers.get(),
                };
                let response = self.fire_event(dom, layout, id, &mut node, &event);
                drop(node);

                if button == MouseButton::One
                    && down
                    && response == EventResponse::Sink
                    && self.focus().is_none()
                {
                    if let Some(target) = pointer_focus_target(dom, id) {
                        self.set_focus(Some(target), false);
                    }
                }

                if response == EventResponse::Sink {
                    overall_response = response;
                    break;
                }
            }
        }

        for (id, interest) in layout.interest_mouse.iter() {
            if interest.contains(EventInterest::MOUSE_OUTSIDE)
                && !intersections.mouse_hit.contains(&id)
            {
                if let Some(mut node) = dom.get_mut(id) {
                    let event = WidgetEvent::MouseButtonChanged {
                        button,
                        down,
                        inside: false,
                        position: mouse.position.unwrap_or(Vec2::ZERO) / layout.scale_factor(),
                        modifiers: self.modifiers.get(),
                    };
                    self.fire_event(dom, layout, id, &mut node, &event);
                }
            }
        }

        overall_response
    }

    fn send_mouse_scroll(&self, dom: &Dom, layout: &LayoutDom, delta: Vec2) -> EventResponse {
        let intersections = self.intersections.borrow();

        let mut overall_response = EventResponse::Bubble;

        for &id in &intersections.mouse_hit {
            if let Some(mut node) = dom.get_mut(id) {
                let event = WidgetEvent::MouseScroll {
                    delta,
                    modifiers: self.modifiers.get(),
                };
                let response = self.fire_event(dom, layout, id, &mut node, &event);

                if response == EventResponse::Sink {
                    overall_response = response;
                    break;
                }
            }
        }

        overall_response
    }

    fn send_mouse_move(&self, dom: &Dom, layout: &LayoutDom) {
        let mouse = self.mouse.borrow();
        let pos = mouse.position.map(|pos| pos / layout.scale_factor());
        let event = WidgetEvent::MouseMoved(pos);

        for (id, interest) in layout.interest_mouse.iter() {
            if interest.intersects(EventInterest::MOUSE_MOVE) {
                if let Some(mut node) = dom.get_mut(id) {
                    self.fire_event(dom, layout, id, &mut node, &event);
                }
            }
        }
    }

    fn send_mouse_enter(&self, dom: &Dom, layout: &LayoutDom) {
        let mut intersections = self.intersections.borrow_mut();
        let intersections = &mut *intersections;

        for &hit in &intersections.mouse_hit {
            if let Some(mut node) = dom.get_mut(hit) {
                if !intersections.mouse_entered.contains(&hit) {
                    intersections.mouse_entered.push(hit);

                    let response =
                        self.fire_event(dom, layout, hit, &mut node, &WidgetEvent::MouseEnter);

                    if response == EventResponse::Sink {
                        intersections.mouse_entered_and_sunk.push(hit);
                        break;
                    }
                } else if intersections.mouse_entered_and_sunk.contains(&hit) {
                    // This widget was hovered previously, is still hovered, and
                    // sunk the mouse enter event before. In order to prevent
                    // erroneously hovering other widgets, continue sinking this
                    // event.
                    break;
                }
            }
        }
    }

    fn send_mouse_leave(&self, dom: &Dom, layout: &LayoutDom) {
        let mut intersections = self.intersections.borrow_mut();

        let mut to_remove = SmallVec::<[WidgetId; 4]>::new();

        for &hit in &intersections.mouse_entered {
            if !intersections.mouse_hit.contains(&hit) {
                if let Some(mut node) = dom.get_mut(hit) {
                    self.fire_event(dom, layout, hit, &mut node, &WidgetEvent::MouseLeave);
                }

                to_remove.push(hit);
            }
        }

        for remove in to_remove {
            intersections.mouse_entered.retain(|&id| id != remove);
            intersections
                .mouse_entered_and_sunk
                .retain(|&id| id != remove);
        }
    }

    fn mouse_hit_test(&self, dom: &Dom, layout: &LayoutDom) {
        let mut intersections = self.intersections.borrow_mut();
        let mouse = self.mouse.borrow();

        intersections.mouse_hit.clear();

        if let Some(mut mouse_pos) = mouse.position {
            mouse_pos /= layout.scale_factor();
            hit_test(dom, layout, mouse_pos, &mut intersections.mouse_hit);
        }
    }

    fn settle_buttons(&self) {
        let mut mouse = self.mouse.borrow_mut();

        for state in mouse.buttons.values_mut() {
            state.settle();
        }
    }

    /// Notify the widget of an event, pushing it onto the stack first to ensure
    /// that the DOM will have the correct widget at the top of the stack if
    /// queried.
    fn fire_event(
        &self,
        dom: &Dom,
        layout: &LayoutDom,
        id: WidgetId,
        node: &mut DomNode,
        event: &WidgetEvent,
    ) -> EventResponse {
        let context = EventContext {
            dom,
            layout,
            input: self,
        };

        dom.enter(id);
        let response = node.widget.event(context, event);
        dom.exit(id);

        response
    }
}

/// Calculate the set of widgets that are under the given point, sorted by
/// relative height, highest to lowest.
#[profiling::function]
fn hit_test(_dom: &Dom, layout: &LayoutDom, coords: Vec2, output: &mut Vec<WidgetId>) {
    for (id, _interest) in layout.interest_mouse.iter() {
        let Some(layout_node) = layout.get(id) else {
            continue;
        };

        let rect = layout_node.clip.constrain(layout_node.rect);

        if rect.contains_point(coords) {
            output.push(id);
        }
    }
}

fn pointer_focus_target(dom: &Dom, mut current: WidgetId) -> Option<WidgetId> {
    loop {
        let node = dom.get(current)?;
        if node.widget.focus_policy().contains(FocusPolicy::POINTER) {
            return Some(current);
        }
        current = node.parent?;
    }
}
