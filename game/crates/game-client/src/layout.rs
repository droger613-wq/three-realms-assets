//! Responsive portrait/landscape layout. Never hard-code one orientation.
//! Portrait (phone): orb board bottom, battle field top.
//! Landscape (desktop/tablet): orb board side, battle field center.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Orientation {
    Portrait,
    Landscape,
}

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub orientation: Orientation,
    /// Orb board anchor in normalized screen space (0..1), center based.
    pub board_center: (f32, f32),
    pub board_width_frac: f32,
    pub hud_top: bool,
}
impl Layout {
    pub fn from_window(width: f32, height: f32) -> Self {
        if height >= width {
            Self {
                orientation: Orientation::Portrait,
                board_center: (0.5, 0.22),
                board_width_frac: 0.96,
                hud_top: true,
            }
        } else {
            Self {
                orientation: Orientation::Landscape,
                board_center: (0.78, 0.5),
                board_width_frac: 0.40,
                hud_top: true,
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orientations() {
        assert_eq!(
            Layout::from_window(390.0, 844.0).orientation,
            Orientation::Portrait
        );
        assert_eq!(
            Layout::from_window(1920.0, 1080.0).orientation,
            Orientation::Landscape
        );
    }
}
