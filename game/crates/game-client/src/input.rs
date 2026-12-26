//! Input abstraction: touch, mouse and keyboard map to the same actions,
//! so gameplay code never branches on device type.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Confirm,
    Cancel,
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    ReleaseSkill,
    Interact,
    GuildQuest,
    EnterDungeon,
    DungeonAdvance,
    Treasure,
    Retreat,
    ResolveOrbs,
    ToggleMode,
    Shop,
    Dialogue,
    ChooseSkill(usize),
    Save,
    Load,
}

#[derive(Clone, Copy, Debug)]
pub enum PointerKind {
    Touch,
    Mouse,
}

#[derive(Clone, Copy, Debug)]
pub struct PointerEvent {
    pub kind: PointerKind,
    pub x: f32,
    pub y: f32,
    pub pressed: bool,
}

/// Tap/click release position in logical window pixels, if any this
/// frame. Short taps can start+end between frames, so just-released
/// is the reliable signal (Pressed/Activate picking missed them).
pub fn tap_released(
    touches: &bevy::prelude::Touches,
    mouse: &bevy::prelude::ButtonInput<bevy::prelude::MouseButton>,
    windows: &bevy::prelude::Query<&bevy::prelude::Window>,
) -> Option<bevy::prelude::Vec2> {
    touches
        .iter_just_released()
        .next()
        .map(|t| t.position())
        .or_else(|| {
            if mouse.just_released(bevy::prelude::MouseButton::Left) {
                windows.single().ok().and_then(|w| w.cursor_position())
            } else {
                None
            }
        })
}
