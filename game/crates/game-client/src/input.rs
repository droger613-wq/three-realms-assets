//! One pointer for touch and mouse, so the whole game plays the same on a
//! phone (finger) and a computer (click and drag).
use bevy::prelude::*;

/// Movement beyond this turns a tap into a drag (logical pixels).
pub const TAP_SLOP: f32 = 14.0;

#[derive(Resource, Default)]
pub struct Pointer {
    /// Logical window pixels.
    pub pos: Vec2,
    pub start: Vec2,
    pub down: bool,
    pub just_down: bool,
    pub just_up: bool,
    /// Moved too far to still count as a tap.
    pub dragged: bool,
    touch: Option<u64>,
    /// Phones also send fake mouse events after a touch: ignore those briefly.
    mouse_muted: f32,
}

pub fn read_pointer(
    mut p: ResMut<Pointer>,
    touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    time: Res<Time>,
) {
    p.just_down = false;
    p.just_up = false;
    p.mouse_muted -= time.delta_secs();
    // A quick tap can start and end between two frames: both flags are set then.
    if p.touch.is_none() {
        if let Some(t) = touches.iter_just_pressed().next() {
            let at = t.position();
            begin(&mut p, at);
            p.touch = Some(t.id());
        }
    }
    if let Some(id) = p.touch {
        p.mouse_muted = 0.8;
        if let Some(t) = touches.get_pressed(id) {
            p.pos = t.position();
        } else {
            if let Some(t) = touches.get_released(id) {
                p.pos = t.position();
            }
            p.touch = None;
            p.down = false;
            p.just_up = true;
        }
    } else if p.mouse_muted <= 0.0 {
        if let Some(c) = windows.single().ok().and_then(|w| w.cursor_position()) {
            p.pos = c;
            if mouse.just_pressed(MouseButton::Left) {
                begin(&mut p, c);
            }
        }
        if p.down && !mouse.pressed(MouseButton::Left) {
            p.down = false;
            p.just_up = true;
        }
    }
    if p.pos.distance(p.start) > TAP_SLOP {
        p.dragged = true;
    }
}
fn begin(p: &mut Pointer, at: Vec2) {
    p.pos = at;
    p.start = at;
    p.down = true;
    p.just_down = true;
    p.dragged = false;
}
