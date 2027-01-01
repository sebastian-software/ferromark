//! Timing for tests that pin a shape to a relative cost.
//!
//! Each guard compares two inputs whose expected relative costs are known: for
//! a four-times-larger input, linear work stays near x4 and quadratic work near
//! x16. Load on a shared runner only ever adds time, so three rules keep it out
//! of the ratio:
//!
//! - **Equal work on both sides.** The longer a measurement runs, the more
//!   likely the scheduler interrupts it. One small parse often fits between two
//!   interruptions while the large one never does, which doubles the ratio in
//!   every round. The small input therefore runs several times in a row, so
//!   linear work takes as long on both sides.
//! - **The fastest measurement of each side.** It is the closest one to the
//!   real cost, whatever the others met.
//! - **More rounds while the ratio is out of bounds.** Linear work settles near
//!   its own ratio as soon as both sides were measured undisturbed once.
//!   Quadratic work stays out of bounds however often it is measured.

use std::fmt::{self, Display, Formatter};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Rounds that every comparison takes.
pub const ROUNDS: usize = 3;

/// Rounds that a comparison takes at most before it stays out of bounds.
pub const MAX_ROUNDS: usize = 25;

/// No further round starts after this long, so a real regression, whose large
/// input is slow, still fails soon.
const EXTRA_ROUNDS_WITHIN: Duration = Duration::from_secs(30);

/// The harness runs a binary's tests in parallel, and a measurement that
/// shares the cores with another one measures the scheduler.
static MEASURING: Mutex<()> = Mutex::new(());

/// Holds off every other measurement in this test binary while it lives.
pub fn measuring() -> MutexGuard<'static, ()> {
    MEASURING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Compares the cost of one large input with that of one small input.
///
/// `small` receives the number of times to run its input in a row, which is
/// `small_runs`, and returns the time for all of them. Choose it so that both
/// closures take about equally long when the cost is as expected. `large` runs
/// its input once. The order of the two alternates from round to round.
pub fn compare(
    bound: f64,
    small_runs: u32,
    mut small: impl FnMut(u32) -> Duration,
    mut large: impl FnMut() -> Duration,
) -> TimingEstimate {
    assert!(small_runs > 0, "the small input has to run at least once");

    let _measuring = measuring();
    let started = Instant::now();
    let mut estimate = TimingEstimate {
        small: Duration::MAX,
        large: Duration::MAX,
        ratio: f64::INFINITY,
        bound,
        small_runs,
        rounds: Vec::with_capacity(ROUNDS),
    };
    while estimate.rounds.len() < ROUNDS
        || (!estimate.is_within_bound()
            && estimate.rounds.len() < MAX_ROUNDS
            && started.elapsed() < EXTRA_ROUNDS_WITHIN)
    {
        let round = if estimate.rounds.len().is_multiple_of(2) {
            let small = small(small_runs);
            (small, large())
        } else {
            let large = large();
            (small(small_runs), large)
        };
        estimate.add(round);
    }
    estimate
}

/// The fastest time of one run per input, and the rounds that produced them.
#[derive(Debug)]
pub struct TimingEstimate {
    pub small: Duration,
    pub large: Duration,
    pub ratio: f64,
    bound: f64,
    small_runs: u32,
    /// The time of all small runs together, and of the large run.
    rounds: Vec<(Duration, Duration)>,
}

impl TimingEstimate {
    pub fn is_within_bound(&self) -> bool {
        self.ratio < self.bound
    }

    fn add(&mut self, round: (Duration, Duration)) {
        self.small = self.small.min(round.0 / self.small_runs);
        self.large = self.large.min(round.1);
        self.ratio = self.large.as_secs_f64() / self.small.as_secs_f64().max(1e-9);
        self.rounds.push(round);
    }
}

impl Display for TimingEstimate {
    fn fmt(&self, output: &mut Formatter<'_>) -> fmt::Result {
        write!(
            output,
            "ratio x{:.1} of the fastest runs, bound x{:.1} (small {:?}, large {:?}); \
             {} rounds (small x{}, large), measured small first then alternating: {:?}",
            self.ratio,
            self.bound,
            self.small,
            self.large,
            self.rounds.len(),
            self.small_runs,
            self.rounds,
        )
    }
}
