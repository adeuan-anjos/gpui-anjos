// Added by gpui-anjos; see the README at the repository root.
// The scroll curve is ported from Chromium: Copyright The Chromium Authors,
// BSD-3-Clause; full text in THIRD_PARTY_NOTICES.md.
//! Animated mouse-wheel scrolling, ported from Chromium's
//! `cc/animation/scroll_offset_animation_curve.cc`.
//!
//! Chromium (with "smooth scrolling" on, the default) does not jump on a wheel
//! notch: it animates to the new target with an ease-in-out curve whose
//! duration shrinks as the distance grows (`DurationBehavior::kInverseDelta`:
//! 12 frames at 60 Hz up to 120 px, 6 frames from 480 px). A notch that
//! arrives mid-animation retargets the curve from the current position,
//! keeping the current velocity (`UpdateTarget`), so a run of notches glides
//! instead of stuttering. Precise (touchpad) deltas are not animated, as in
//! Chromium. Keyboard scrolls use the same curve with a constant 9-frame
//! (150 ms) segment (`DurationBehavior::kConstant`).

use gpui_scheduler::Instant;

use crate::{Pixels, Point, point, px};

/// Pixels per wheel "line" in Chromium on Windows: a notch with the default
/// three lines scrolls 100 CSS pixels.
pub(crate) const WHEEL_LINE: Pixels = px(100. / 3.);

const EASE_IN_OUT: (f64, f64, f64, f64) = (0.42, 0., 0.58, 1.);
const RAMP_START_PX: f64 = 120.;
const RAMP_END_PX: f64 = 480.;
const MIN_FRAMES: f64 = 6.;
const MAX_FRAMES: f64 = 12.;
const FRAMES_PER_SECOND: f64 = 60.;
const CONSTANT_FRAMES: f64 = 9.;

/// What started the animation; it picks the segment duration, as
/// `GetDurationBehaviorFromScrollType` does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollAnimationKind {
    /// Mouse wheel: shorter for longer distances (100–200 ms).
    Wheel,
    /// Keyboard (arrows, Page Up/Down, Space, Home/End): 150 ms.
    Keyboard,
}
const EPSILON: f64 = 0.01;

/// The signed component with the larger magnitude (`MaximumDimension`).
fn max_dimension(delta: Point<Pixels>) -> f64 {
    let (x, y) = (f64::from(f32::from(delta.x)), f64::from(f32::from(delta.y)));
    if x.abs() > y.abs() { x } else { y }
}

fn segment_duration(kind: ScrollAnimationKind, delta: Point<Pixels>) -> f64 {
    if kind == ScrollAnimationKind::Keyboard {
        return CONSTANT_FRAMES / FRAMES_PER_SECOND;
    }
    let slope = (MIN_FRAMES - MAX_FRAMES) / (RAMP_END_PX - RAMP_START_PX);
    let offset = MAX_FRAMES - RAMP_START_PX * slope;
    (offset + max_dimension(delta).abs() * slope).clamp(MIN_FRAMES, MAX_FRAMES) / FRAMES_PER_SECOND
}

/// CSS `cubic-bezier(x1, y1, x2, y2)`.
#[derive(Clone, Copy, Debug)]
struct CubicBezier {
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
}

impl CubicBezier {
    fn component(p1: f64, p2: f64, s: f64) -> f64 {
        let inv = 1. - s;
        3. * inv * inv * s * p1 + 3. * inv * s * s * p2 + s * s * s
    }

    fn derivative(p1: f64, p2: f64, s: f64) -> f64 {
        let inv = 1. - s;
        3. * inv * inv * p1 + 6. * inv * s * (p2 - p1) + 3. * s * s * (1. - p2)
    }

    /// The curve parameter whose x is `t`.
    fn solve(&self, t: f64) -> f64 {
        let mut s = t;
        for _ in 0..8 {
            let error = Self::component(self.x1, self.x2, s) - t;
            if error.abs() < 1e-7 {
                return s;
            }
            let slope = Self::derivative(self.x1, self.x2, s);
            if slope.abs() < 1e-6 {
                break;
            }
            s -= error / slope;
        }
        let (mut low, mut high) = (0., 1.);
        s = t;
        for _ in 0..40 {
            let x = Self::component(self.x1, self.x2, s);
            if (x - t).abs() < 1e-7 {
                break;
            }
            if x < t {
                low = s;
            } else {
                high = s;
            }
            s = (low + high) / 2.;
        }
        s
    }

    fn value(&self, t: f64) -> f64 {
        Self::component(self.y1, self.y2, self.solve(t.clamp(0., 1.)))
    }

    /// dy/dx at `t`.
    fn velocity(&self, t: f64) -> f64 {
        let s = self.solve(t.clamp(0., 1.));
        let dx = Self::derivative(self.x1, self.x2, s);
        if dx.abs() < 1e-9 {
            return 0.;
        }
        Self::derivative(self.y1, self.y2, s) / dx
    }
}

/// One wheel animation of a scroll container's offset (GPUI offsets are the
/// negated scroll position; the curve is linear, so it works on them as is).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SmoothScroll {
    from: Point<Pixels>,
    target: Point<Pixels>,
    start: Instant,
    duration: f64,
    curve: CubicBezier,
    kind: ScrollAnimationKind,
    /// The offset this animation last wrote. Anything else moving the
    /// container (keyboard, scrollbar, `set_offset`) cancels the animation.
    written: Point<Pixels>,
}

impl SmoothScroll {
    pub(crate) fn new(
        kind: ScrollAnimationKind,
        from: Point<Pixels>,
        target: Point<Pixels>,
        now: Instant,
    ) -> Self {
        let (x1, y1, x2, y2) = EASE_IN_OUT;
        Self {
            from,
            target,
            start: now,
            duration: segment_duration(kind, target - from),
            curve: CubicBezier { x1, y1, x2, y2 },
            kind,
            written: from,
        }
    }

    pub(crate) fn target(&self) -> Point<Pixels> {
        self.target
    }

    /// Whether the container is still where this animation left it.
    pub(crate) fn owns(&self, offset: Point<Pixels>) -> bool {
        offset == self.written
    }

    fn progress(&self, now: Instant) -> f64 {
        if self.duration <= 0. {
            return 1.;
        }
        (now.saturating_duration_since(self.start).as_secs_f64() / self.duration).min(1.)
    }

    fn position(&self, now: Instant) -> Point<Pixels> {
        let t = self.progress(now);
        if t >= 1. {
            return self.target;
        }
        let p = self.curve.value(t) as f32;
        point(
            self.from.x + (self.target.x - self.from.x) * p,
            self.from.y + (self.target.y - self.from.y) * p,
        )
    }

    /// Velocity along the dominant axis, in pixels per second.
    fn velocity(&self, now: Instant) -> f64 {
        if self.duration <= 0. {
            return 0.;
        }
        self.curve.velocity(self.progress(now)) * max_dimension(self.target - self.from)
            / self.duration
    }

    /// A new notch while animating (`UpdateTarget`): continue from the
    /// current position toward `target`, starting at the current velocity.
    pub(crate) fn retarget(&mut self, target: Point<Pixels>, now: Instant) {
        if max_dimension(self.target - target).abs() < EPSILON {
            self.target = target;
            return;
        }
        let current = self.position(now);
        let delta = target - current;
        let distance = max_dimension(delta);
        if distance.abs() < EPSILON {
            let written = self.written;
            *self = Self::new(self.kind, current, target, now);
            self.duration = 0.;
            self.written = written;
            return;
        }
        let velocity = self.velocity(now);
        // At the present speed, with some room for the ease out; the
        // shortest of the two keeps a fast glide from bouncing.
        let bound = if velocity.abs() < EPSILON {
            f64::INFINITY
        } else {
            let bound = distance / velocity * 2.5;
            if bound < 0. { f64::INFINITY } else { bound }
        };
        let duration = segment_duration(self.kind, delta).min(bound);
        let (x1, _, x2, y2) = EASE_IN_OUT;
        let slope = if duration < EPSILON {
            0.
        } else {
            (velocity * duration / distance).clamp(-1000., 1000.)
        };
        self.from = current;
        self.target = target;
        self.start = now;
        self.duration = if duration < EPSILON { 0. } else { duration };
        self.curve = CubicBezier {
            x1,
            y1: x1 * slope,
            x2,
            y2,
        };
        // `written` stays: the container still shows the last frame, and the
        // next tick moves on from there.
    }

    /// Advances to `now`: the offset to show and whether to keep animating.
    pub(crate) fn tick(&mut self, now: Instant) -> (Point<Pixels>, bool) {
        let position = self.position(now);
        self.written = position;
        (position, self.progress(now) < 1.)
    }

    /// Keeps the animation in step after the container clamped the offset.
    pub(crate) fn clamped(&mut self, offset: Point<Pixels>) {
        self.written = offset;
    }
}

/// How long an animation started now would take for `delta` (tests).
#[cfg(test)]
pub(crate) fn duration_for(delta: Point<Pixels>) -> std::time::Duration {
    std::time::Duration::from_secs_f64(segment_duration(ScrollAnimationKind::Wheel, delta))
}

#[cfg(test)]
mod tests {
    use super::{CubicBezier, ScrollAnimationKind, SmoothScroll, duration_for};
    use crate::{point, px};
    use gpui_scheduler::Instant;
    use std::time::Duration;

    #[test]
    fn notch_takes_chromium_duration() {
        assert_eq!(duration_for(point(px(0.), px(100.))).as_millis(), 200);
        assert_eq!(duration_for(point(px(0.), px(480.))).as_millis(), 100);
        assert_eq!(duration_for(point(px(0.), px(300.))).as_millis(), 150);
    }

    #[test]
    fn ease_in_out_is_symmetric() {
        let curve = CubicBezier {
            x1: 0.42,
            y1: 0.,
            x2: 0.58,
            y2: 1.,
        };
        assert!((curve.value(0.5) - 0.5).abs() < 1e-4);
        assert!((curve.value(0.25) + curve.value(0.75) - 1.).abs() < 1e-4);
    }

    #[test]
    fn retarget_keeps_moving_forward() {
        let start = Instant::now();
        let mut scroll = SmoothScroll::new(
            ScrollAnimationKind::Wheel,
            point(px(0.), px(0.)),
            point(px(0.), px(-100.)),
            start,
        );
        let mid = start + Duration::from_millis(100);
        let (before, _) = scroll.tick(mid);
        scroll.retarget(point(px(0.), px(-200.)), mid);
        let (after, running) = scroll.tick(mid + Duration::from_millis(16));
        assert!(running);
        assert!(after.y < before.y, "{after:?} vs {before:?}");
        let (end, running) = scroll.tick(mid + Duration::from_millis(400));
        assert!(!running);
        assert_eq!(end.y, px(-200.));
    }
}
