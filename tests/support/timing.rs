//! Timing for tests that pin a shape to a relative cost.
//!
//! Each guard compares two inputs whose expected relative costs are known: for
//! a four-times-larger input, linear work stays near x4 and quadratic work near
//! x16. Load on a shared runner only ever adds time, so these rules keep it out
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
//! - **More rounds while the median round disagrees.** Quadratic work looks
//!   cheap for as long as load hit every small measurement but not every large
//!   one. The rounds themselves then still have a high ratio, so the comparison
//!   goes on until the small side had more chances to run undisturbed.
//!
//! No rule makes the answer certain on a machine that is never quiet. They make
//! both mistakes rare, and each CI run asks on several machines.

use std::fmt::{self, Display, Formatter};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Rounds that every comparison takes.
pub const ROUNDS: usize = 3;

/// Rounds after which a ratio within bounds counts even if the median round
/// disagrees.
pub const CONFIRMED_ROUNDS: usize = 9;

/// Rounds that a comparison takes at most before it stays out of bounds.
pub const MAX_ROUNDS: usize = 25;

/// After this long, no round beyond the regular ones starts, so a real
/// regression, whose large input is slow, fails without taking all of them. A
/// round that already runs still finishes.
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
        || (!estimate.is_settled() && started.elapsed() < EXTRA_ROUNDS_WITHIN)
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

    /// Whether the comparison has enough evidence to stop, or has used up its
    /// rounds.
    fn is_settled(&self) -> bool {
        if self.is_within_bound() {
            self.rounds.len() >= CONFIRMED_ROUNDS || self.median_round_ratio() < self.bound
        } else {
            self.rounds.len() >= MAX_ROUNDS
        }
    }

    fn median_round_ratio(&self) -> f64 {
        let mut ratios: Vec<_> = self
            .rounds
            .iter()
            .map(|(small, large)| ratio(*large, *small / self.small_runs))
            .collect();
        ratios.sort_unstable_by(f64::total_cmp);
        ratios[ratios.len() / 2]
    }

    fn add(&mut self, round: (Duration, Duration)) {
        self.small = self.small.min(round.0 / self.small_runs);
        self.large = self.large.min(round.1);
        self.ratio = ratio(self.large, self.small);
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

fn ratio(large: Duration, small: Duration) -> f64 {
    large.as_secs_f64() / small.as_secs_f64().max(1e-9)
}
