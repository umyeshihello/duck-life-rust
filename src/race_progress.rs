//! Unlock-driven completion checkmarks embedded in Race Central and tier gates.
//!
//! Source: `frame_21` and gate-frame PlaceObject2_574 load handlers. The
//! exported static screenshots bake these checkmarks, but the SWF sets each
//! Sprite574 instance `_visible` from the saved unlock flags at load time.

use crate::save_data::RuntimeData;

/// Source display-list order is top to bottom at y=170.2, 240.2, 310.2, 380.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RaceProgressMarkers {
    /// Frame 21: Beginner/Amateur/Expert prize sets, then World Championship crown.
    pub central_by_row: [bool; 4],
    /// Frame 22: Sprite574 checks for the four Beginner prize unlocks.
    pub beginner_gate_by_row: [bool; 4],
    /// Frame 31: Sprite574 checks for the four Amateur prize unlocks.
    pub amateur_gate_by_row: [bool; 4],
    /// Frame 40: Sprite574 checks for the four Expert prize unlocks.
    pub expert_gate_by_row: [bool; 4],
}

impl RaceProgressMarkers {
    pub fn from_runtime(runtime: &RuntimeData) -> Self {
        let hat = |index: usize| runtime.hat_unlocks.get(index).copied() == Some(1.0);
        let colour = |index: usize| runtime.colour_unlocks.get(index).copied() == Some(1.0);
        let all_colours = |indices: std::ops::Range<usize>| indices.into_iter().all(colour);

        let beginner_complete = hat(0) && all_colours(0..3);
        let amateur_complete = hat(1) && all_colours(3..6);
        let expert_complete = hat(2) && all_colours(6..9);
        let championship_complete = hat(3);

        Self {
            central_by_row: [
                beginner_complete,
                amateur_complete,
                expert_complete,
                championship_complete,
            ],
            // frame_22: depth70/68/66/64 respectively check hat2/colour3/colour4/colour2.
            beginner_gate_by_row: [hat(0), colour(1), colour(2), colour(0)],
            // frame_31: depth79/77/75/73 check colour5/colour6/colour7/hat3.
            amateur_gate_by_row: [colour(3), colour(4), colour(5), hat(1)],
            // frame_40: depth84/82/80/78 check colour8/colour9/colour10/hat4.
            expert_gate_by_row: [colour(6), colour(7), colour(8), hat(2)],
        }
    }

    pub const fn rows_for_frame(self, frame: u8) -> Option<[bool; 4]> {
        match frame {
            21 => Some(self.central_by_row),
            22 => Some(self.beginner_gate_by_row),
            31 => Some(self.amateur_gate_by_row),
            40 => Some(self.expert_gate_by_row),
            _ => None,
        }
    }
}

pub const RACE_PROGRESS_MARKER_X: f32 = 287.45;
pub const RACE_PROGRESS_MARKER_Y: [f32; 4] = [170.2, 240.2, 310.2, 380.2];

/// Raster origin of the 23×18 Shape573 check texture, from its source bounds
/// (-230,230,-173,174) twips inside Sprite574.
pub fn race_progress_marker_draw_origin(row: usize) -> Option<(f32, f32)> {
    let y = *RACE_PROGRESS_MARKER_Y.get(row)?;
    Some((RACE_PROGRESS_MARKER_X - 11.5, y - 8.65))
}
