//! A list that goes with the finger, and that keeps going when it is let go, slower and slower.
use super::Shell;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// In this time it goes most of what is left: behind a finger, to where a key takes it, and by itself.
const WITH_FINGER: f32 = 0.012;
const WITH_KEYS: f32 = 0.055;
const ALONE: f32 = 0.3;
/// What the finger did before this does not count for how fast it was going.
const MEMORY: Duration = Duration::from_millis(80);
/// Rows in a second. Slower than the first, the finger was still.
const SLOWEST: f32 = 4.0;
const FASTEST: f32 = 150.0;
/// It would jump if it had to make up for the time that it was still, or for a slow device.
const LONGEST_STEP: Duration = Duration::from_millis(40);
/// Closer than this, in rows, it has arrived.
const NEAR: f32 = 0.02;
/// And with less than this left nobody sees it move.
const STILL: f32 = 0.5;

/// Everything is in rows of letters, and parts of them.
pub struct Scroll {
    shown: f32,
    wanted: f32,
    softness: f32,
    /// Where the finger and the list were when it was taken.
    held: Option<(f32, f32)>,
    /// Where the finger has just been.
    trail: VecDeque<(Instant, f32)>,
    stepped_at: Instant,
}

impl Scroll {
    pub fn new() -> Scroll {
        Scroll {
            shown: 0.0,
            wanted: 0.0,
            softness: WITH_KEYS,
            held: None,
            trail: VecDeque::new(),
            stepped_at: Instant::now(),
        }
    }

    /// The rows that are above what is seen.
    pub fn offset(&self) -> f32 {
        self.shown
    }

    pub fn is_moving(&self) -> bool {
        self.shown != self.wanted
    }

    /// Not only finishing to stop.
    pub fn is_going(&self) -> bool {
        (self.wanted - self.shown).abs() > STILL
    }

    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    /// Where it is going to stop.
    pub fn end(&self) -> f32 {
        self.wanted
    }

    pub fn go_to(&mut self, offset: f32) {
        self.softness = WITH_KEYS;
        self.wanted = offset;
    }

    /// Where it is now.
    pub fn stop(&mut self) {
        self.wanted = self.shown;
    }

    /// A finger that was here takes it.
    pub fn hold(&mut self, finger: f32) {
        self.held = Some((finger, self.shown));
    }

    pub fn follow(&mut self, finger: f32) {
        self.follow_at(finger, Instant::now());
    }

    fn follow_at(&mut self, finger: f32, now: Instant) {
        let (start, offset) = *self.held.get_or_insert((finger, self.shown));
        self.softness = WITH_FINGER;
        self.wanted = offset + start - finger;
        self.trail.push_back((now, finger));
        self.forget_before(now);
    }

    fn forget_before(&mut self, now: Instant) {
        while self.trail.front().is_some_and(|(at, _)| now.duration_since(*at) > MEMORY) {
            self.trail.pop_front();
        }
    }

    pub fn let_go(&mut self) {
        self.let_go_at(Instant::now());
    }

    fn let_go_at(&mut self, now: Instant) {
        if self.held.take().is_none() {
            return;
        }
        self.forget_before(now);
        let speed = self.speed();
        self.trail.clear();
        if speed.abs() >= SLOWEST {
            // it begins as fast as the finger was going
            self.softness = ALONE;
            self.wanted = self.shown + speed * ALONE;
        }
    }

    /// Of the list, against the finger.
    fn speed(&self) -> f32 {
        let (Some((from, first)), Some((to, last))) = (self.trail.front(), self.trail.back()) else {
            return 0.0;
        };
        let seconds = to.duration_since(*from).as_secs_f32().max(0.01);
        ((first - last) / seconds).clamp(-FASTEST, FASTEST)
    }

    /// True if it has moved. last: the farthest that it can go.
    fn step(&mut self, elapsed: Duration, last: f32) -> bool {
        self.wanted = self.wanted.clamp(0.0, last);
        let was_moving = self.is_moving();
        self.shown += (self.wanted - self.shown) * (1.0 - (-elapsed.as_secs_f32() / self.softness).exp());
        if (self.wanted - self.shown).abs() < NEAR {
            self.shown = self.wanted;
        }
        was_moving
    }
}

impl Shell {
    /// True if it has moved.
    pub(super) fn move_scroll(&mut self) -> bool {
        let last = self.cards().last_offset();
        let elapsed = self.scroll.stepped_at.elapsed().min(LONGEST_STEP);
        self.scroll.stepped_at = Instant::now();
        self.scroll.step(elapsed, last)
    }

    /// Without waiting for it.
    #[cfg(test)]
    pub(super) fn settle_scroll(&mut self) {
        let last = self.cards().last_offset();
        self.scroll.step(Duration::from_secs(60), last);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(16);

    /// Ten rows up, in a tenth of a second.
    fn dragged() -> (Scroll, Instant) {
        let mut scroll = Scroll::new();
        let start = Instant::now();
        for i in 0..=10u8 {
            scroll.follow_at(20.0 - f32::from(i), start + Duration::from_millis(10) * u32::from(i));
            scroll.step(FRAME, 100.0);
        }
        (scroll, start + Duration::from_millis(100))
    }

    #[test]
    fn it_goes_with_the_finger() {
        let (mut scroll, _) = dragged();
        scroll.step(FRAME * 9, 100.0);
        assert_eq!(scroll.offset(), 10.0);
    }

    #[test]
    fn it_goes_on_by_itself_slower_and_slower() {
        let (mut scroll, now) = dragged();
        scroll.let_go_at(now);
        let mut places = vec![scroll.offset()];
        while scroll.step(FRAME, 100.0) {
            places.push(scroll.offset());
        }
        assert!(scroll.offset() > 30.0 && !scroll.is_moving());
        let steps: Vec<f32> = places.windows(2).map(|pair| pair[1] - pair[0]).collect();
        // 100 rows in a second are 1.6 in a frame
        assert!(steps[0] > 1.2 && steps[0] < 1.8, "{}", steps[0]);
        assert!(steps[..steps.len() - 1].is_sorted_by(|a, b| a >= b));
    }

    #[test]
    fn a_finger_that_stops_leaves_it_there() {
        let (mut scroll, now) = dragged();
        scroll.let_go_at(now + Duration::from_secs(1));
        scroll.step(Duration::from_secs(9), 100.0);
        assert_eq!(scroll.offset(), 10.0);
    }

    #[test]
    fn it_has_an_end() {
        let (mut scroll, now) = dragged();
        scroll.let_go_at(now);
        scroll.step(Duration::from_secs(9), 4.5);
        assert_eq!(scroll.offset(), 4.5);
    }
}
