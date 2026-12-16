//! PdfCraft patch (13): Wayland scroll-phase policy, shared with the regression tests
//! (`tests/pointer_patches.rs`).

use wayland_client::protocol::wl_pointer::AxisSource;

use crate::event::TouchPhase;

pub(crate) fn phase(
    previous: TouchPhase,
    source: Option<AxisSource>,
    has_discrete_scroll: bool,
    stopped: bool,
) -> TouchPhase {
    // Wayland does not guarantee axis_stop for these sources. A pixel-only wheel must
    // not start a finger gesture: consumers would retain its modifiers indefinitely.
    // https://wayland.freedesktop.org/docs/html/apa.html#protocol-spec-wl_pointer-event-axis_source
    if stopped {
        TouchPhase::Ended
    } else if has_discrete_scroll
        || matches!(
            source,
            Some(AxisSource::Wheel | AxisSource::WheelTilt | AxisSource::Continuous)
        )
    {
        TouchPhase::Moved
    } else {
        match previous {
            TouchPhase::Started | TouchPhase::Moved => TouchPhase::Moved,
            _ => TouchPhase::Started,
        }
    }
}

/// Local patch (gr08): the lines a wheel turned on one axis in a frame.
///
/// A compositor serving wl_seat below version 8 cannot send a fraction of a wheel detent.
/// Hyprland with `emulate_discrete_scroll = 0` sends `axis_discrete` ±1 with every
/// high-resolution wheel event, however far the wheel turned: an eighth of a detent, or
/// several detents in one fast frame. Counting those as lines makes a slow turn eight times
/// too fast and loses the travel of a fast one. The continuous axis value keeps the real
/// travel in libinput's wheel degrees, 15 to a detent, so it is used when it is there; the
/// discrete count is the fallback.
pub(crate) fn wheel_lines(absolute: f64, discrete: i32) -> f32 {
    const DEGREES_PER_DETENT: f64 = 15.0;
    if absolute.is_finite() && absolute != 0.0 {
        (absolute / DEGREES_PER_DETENT) as f32
    } else {
        discrete as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wheel_turns_as_far_as_its_continuous_value_says() {
        // A plain wheel: one detent, 15 degrees, one discrete step.
        assert_eq!(wheel_lines(15.0, 1), 1.0);
        assert_eq!(wheel_lines(-15.0, -1), -1.0);
        // A high-resolution fraction that arrives as a whole discrete step.
        assert_eq!(wheel_lines(1.875, 1), 0.125);
        // A fast frame: five detents of travel behind a single discrete step.
        assert_eq!(wheel_lines(-75.0, -1), -5.0);
        // No continuous value: the discrete count stands.
        assert_eq!(wheel_lines(0.0, 3), 3.0);
        assert_eq!(wheel_lines(f64::NAN, -2), -2.0);
        assert_eq!(wheel_lines(0.0, 0), 0.0);
    }

    #[test]
    fn wheels_never_start_a_gesture() {
        for source in [AxisSource::Wheel, AxisSource::WheelTilt, AxisSource::Continuous] {
            for previous in [TouchPhase::Ended, TouchPhase::Started, TouchPhase::Moved] {
                assert_eq!(phase(previous, Some(source), false, false), TouchPhase::Moved);
            }
        }
        assert_eq!(
            phase(TouchPhase::Ended, Some(AxisSource::Wheel), true, false),
            TouchPhase::Moved
        );
    }

    #[test]
    fn finger_gestures_start_and_end() {
        let finger = Some(AxisSource::Finger);
        assert_eq!(phase(TouchPhase::Ended, finger, false, false), TouchPhase::Started);
        assert_eq!(phase(TouchPhase::Started, finger, false, false), TouchPhase::Moved);
        assert_eq!(phase(TouchPhase::Moved, finger, false, true), TouchPhase::Ended);
    }

    #[test]
    fn unknown_sources_keep_the_previous_policy() {
        assert_eq!(phase(TouchPhase::Ended, None, false, false), TouchPhase::Started);
        assert_eq!(phase(TouchPhase::Started, None, false, false), TouchPhase::Moved);
        assert_eq!(phase(TouchPhase::Ended, None, true, false), TouchPhase::Moved);
        assert_eq!(phase(TouchPhase::Moved, None, false, true), TouchPhase::Ended);
    }
}
