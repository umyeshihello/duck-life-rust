//! Source-faithful display-list composition for running symbol DefineSprite_288.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub tx: f32,
    pub ty: f32,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RunningFrame {
    pub pose_shape: Option<u16>,
    pub colour: Matrix,
    pub pose: Matrix,
    pub hat: Option<Matrix>,
    pub extra_shape: Option<u16>,
    pub helper_shape: Option<u16>,
    pub helper: Matrix,
    pub outline: bool,
}
const I: Matrix = Matrix {
    a: 1.0,
    b: 0.0,
    c: 0.0,
    d: 1.0,
    tx: 0.0,
    ty: 0.0,
};
const fn m(a: f32, b: f32, tx: f32, d: f32, ty: f32) -> Matrix {
    Matrix {
        a,
        b,
        c: -b,
        d,
        tx,
        ty,
    }
}
/// ActionScript currentFrame is 1-based; transforms and bounds are SWF twips.
pub fn frame(frame: usize) -> RunningFrame {
    let (shape, colour, hat, extra_shape) = match frame {
        1 => (
            Some(121),
            m(1.0, 0.0, -50.0, 1.0, -50.0),
            Some(m(1.0, 0.0, 200.0, 1.0, -327.0)),
            None,
        ),
        2 => (
            Some(122),
            m(0.9923706, -0.10852051, -3.0, 0.9923706, -93.0),
            Some(m(0.9931183, -0.11276245, 276.0, 0.9931183, -338.0)),
            None,
        ),
        3 => (
            Some(123),
            m(0.97273254, -0.22624207, 62.0, 0.97273254, -128.0),
            Some(m(0.9659271, -0.25881958, 369.0, 0.9659271, -334.0)),
            None,
        ),
        4 => (
            Some(124),
            m(0.97273254, -0.22624207, 122.0, 0.97273254, -203.0),
            Some(m(0.9734802, -0.22824097, 430.0, 0.9734802, -411.0)),
            None,
        ),
        5 => (
            Some(125),
            m(0.98231506, -0.17913818, 220.0, 0.98231506, -298.0),
            Some(m(0.98880005, -0.14663696, 517.0, 0.98880005, -529.0)),
            None,
        ),
        6 => (
            Some(126),
            m(0.9922638, -0.109451294, 340.0, 0.9922638, -346.0),
            Some(m(0.99816895, -0.05732727, 618.0, 0.99816895, -599.0)),
            None,
        ),
        7 => (
            Some(127),
            m(0.9960785, 0.05744934, 469.0, 0.9960785, -367.0),
            Some(m(0.9986572, 0.04849243, 702.0, 0.9986572, -655.0)),
            None,
        ),
        8 => (
            Some(128),
            m(0.98254395, 0.17121887, 640.0, 0.98254395, -300.0),
            Some(m(0.98709106, 0.15692139, 840.0, 0.98709106, -613.0)),
            None,
        ),
        9 => (
            Some(129),
            m(0.95381165, 0.28936768, 758.0, 0.95381165, -129.0),
            Some(m(0.9520111, 0.30551147, 916.0, 0.9520111, -465.0)),
            None,
        ),
        10 => (
            Some(130),
            m(0.9799957, 0.17843628, 853.0, 0.9799957, -81.0),
            Some(m(0.97987366, 0.19631958, 1046.0, 0.97987366, -399.0)),
            None,
        ),
        11 => (
            Some(131),
            m(0.9927063, 0.07800293, 912.0, 0.9927063, -85.0),
            Some(m(0.99583435, 0.08792114, 1143.0, 0.99583435, -379.0)),
            None,
        ),
        12 => (
            None,
            m(0.9927063, 0.07800293, 912.0, 0.9927063, -85.0),
            None,
            None,
        ),
        13 => (
            Some(132),
            m(0.9976349, -0.021469116, -10.0, 0.9976349, -81.0),
            Some(m(0.9989166, -0.017349243, 235.0, 0.9989166, -360.0)),
            Some(133),
        ),
        14 => (
            Some(134),
            m(0.9923706, -0.10852051, 0.0, 0.9923706, 0.0),
            Some(m(0.9931183, -0.11276245, 279.0, 0.9931183, -245.0)),
            Some(135),
        ),
        _ => (None, I, None, None),
    };
    RunningFrame {
        pose_shape: shape,
        colour,
        pose: I,
        hat,
        extra_shape,
        helper_shape: if frame == 1 { Some(56) } else { None },
        helper: I,
        outline: frame == 1,
    }
}
/// Sprite54's running-instance handler explicitly selects hats 0..4. Other
/// values, including hat 5, leave the timeline at its default frame 1.
pub fn selected_hat_frame(hat: u8, _inside_chick_ancestor: bool) -> Option<usize> {
    Some(match hat {
        0..=4 => usize::from(hat) + 1,
        _ => 1,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_running_pose_uses_exact_frame_symbols_and_placeobject_matrices() {
        let f = frame(2);
        assert_eq!(f.pose_shape, Some(122));
        assert_eq!(
            f.colour,
            Matrix {
                a: 0.9923706,
                b: -0.10852051,
                c: 0.10852051,
                d: 0.9923706,
                tx: -3.0,
                ty: -93.0
            }
        );
        assert_eq!(f.pose, I);
        assert_eq!(
            f.hat,
            Some(Matrix {
                a: 0.9931183,
                b: -0.11276245,
                c: 0.11276245,
                d: 0.9931183,
                tx: 276.0,
                ty: -338.0
            })
        );
        assert_eq!(frame(11).pose_shape, Some(131));
        assert_eq!(frame(12).pose_shape, None);
        assert_eq!(frame(12).extra_shape, None);
        assert!(frame(12).hat.is_none());
        assert_eq!(frame(13).pose_shape, Some(132));
        assert_eq!(frame(13).extra_shape, Some(133));
        assert_eq!(frame(14).pose_shape, Some(134));
        assert_eq!(frame(14).extra_shape, Some(135));
    }
    #[test]
    fn running_colour_layer_uses_the_source_sprite120_frame_matrix() {
        assert_eq!(
            frame(2).colour,
            Matrix {
                a: 0.9923706,
                b: -0.10852051,
                c: 0.10852051,
                d: 0.9923706,
                tx: -3.0,
                ty: -93.0,
            }
        );
    }

    #[test]
    fn running_tail_frames_keep_the_source_sprite288_currentframe_numbers() {
        assert_eq!(frame(12).pose_shape, None);
        assert_eq!(frame(12).extra_shape, None);
        assert_eq!(frame(13).pose_shape, Some(132));
        assert_eq!(frame(13).extra_shape, Some(133));
        assert_eq!(frame(14).pose_shape, Some(134));
        assert_eq!(frame(14).extra_shape, Some(135));
    }

    #[test]
    fn running_frame12_has_no_sprite54_instance() {
        assert!(frame(12).hat.is_none());
    }

    #[test]
    fn running_frame_one_composes_the_sprite57_shape56_helper_at_net_identity() {
        let f = frame(1);
        assert_eq!(f.helper_shape, Some(56));
        assert_eq!(f.helper, I);
        assert_eq!(frame(2).helper_shape, None);
    }

    #[test]
    fn running_sprite54_handler_selects_hats_zero_through_four_and_defaults_hat_five() {
        for hat in 0..=4 {
            assert_eq!(selected_hat_frame(hat, true), Some(usize::from(hat) + 1));
        }
        assert_eq!(selected_hat_frame(5, true), Some(1));
        assert_eq!(selected_hat_frame(5, false), Some(1));
    }
}
