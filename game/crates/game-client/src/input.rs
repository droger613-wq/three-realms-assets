//! Input abstraction: touch, mouse and keyboard map to the same actions,
//! so gameplay code never branches on device type.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action { Confirm, Cancel, MoveUp, MoveDown, MoveLeft, MoveRight, ReleaseSkill }

#[derive(Clone, Copy, Debug)]
pub enum PointerKind { Touch, Mouse }

#[derive(Clone, Copy, Debug)]
pub struct PointerEvent { pub kind: PointerKind, pub x: f32, pub y: f32, pub pressed: bool }
