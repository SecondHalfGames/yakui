/// A mouse cursor icon that widgets can request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum CursorIcon {
    Default,
    Text,
    Pointer,
    Crosshair,
    Move,
    NotAllowed,
    Wait,
    Progress,
    EwResize,
    NsResize,
    NeswResize,
    NwseResize,
}
