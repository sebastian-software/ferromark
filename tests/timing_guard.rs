#[path = "support/timing.rs"]
mod timing;

use std::time::Duration;

use timing::{CONFIRMED_ROUNDS, MAX_ROUNDS, ROUNDS, TimingEstimate};

/// Compares recorded rounds of (all small runs, large run), in microseconds.
/// The last round repeats for as long as the comparison asks for more. Returns
/// the number of rounds it took as well.
fn replay(small_runs: u32, rounds: &[(u64, u64)]) -> (TimingEstimate, usize) {
    let sample = |index: usize| rounds[index.min(rounds.len() - 1)];
    let (mut small_taken, mut large_taken) = (0, 0);
    let estimate = timing::compare(
        8.0,
        small_runs,
        |runs| {
            assert_eq!(runs, small_runs);
            small_taken += 1;
            Duration::from_micros(sample(small_taken - 1).0)
        },
        || {
            large_taken += 1;
            Duration::from_micros(sample(large_taken - 1).1)
        },
    );
    assert_eq!(small_taken, large_taken);
    (estimate, large_taken)
}

#[test]
fn undisturbed_linear_work_takes_the_regular_rounds() {
    let (estimate, rounds) = replay(4, &[(40, 40)]);
    assert!((estimate.ratio - 4.0).abs() < 1e-9);
    assert_eq!(estimate.small, Duration::from_micros(10));
    assert_eq!(estimate.large, Duration::from_micros(40));
    assert!(estimate.is_within_bound());
    assert_eq!(rounds, ROUNDS);
}

#[test]
fn a_loaded_runner_does_not_fail_linear_work() {
    // Recorded on macOS runners. The median of the paired ratios, which used to
    // decide, was x10.4, x8.6 and x8.0 for these linear shapes.
    for recorded in [
        [
            (5_492, 62_365),
            (15_036, 34_718),
            (9_246, 25_030),
            (4_424, 46_143),
            (4_730, 48_997),
        ],
        [
            (3_032, 28_995),
            (1_955, 30_756),
            (4_212, 10_494),
            (2_619, 22_439),
            (3_477, 11_389),
        ],
        [
            (5_656, 22_254),
            (5_547, 22_393),
            (5_521, 54_240),
            (5_792, 48_753),
            (5_580, 44_799),
        ],
    ] {
        let (estimate, rounds) = replay(1, &recorded);
        assert!(estimate.is_within_bound(), "{estimate}");
        assert!(rounds <= CONFIRMED_ROUNDS, "{estimate}");
    }
}

#[test]
fn a_disturbed_comparison_goes_on_until_one_undisturbed_round() {
    let mut recorded = vec![(40, 90); CONFIRMED_ROUNDS + 3];
    recorded.push((40, 40));
    let (estimate, rounds) = replay(4, &recorded);
    assert!(estimate.is_within_bound(), "{estimate}");
    assert_eq!(rounds, CONFIRMED_ROUNDS + 4);
}

#[test]
fn quadratic_work_stays_out_of_bounds() {
    let (estimate, rounds) = replay(4, &[(40, 160)]);
    assert!((estimate.ratio - 16.0).abs() < 1e-9);
    assert!(!estimate.is_within_bound());
    assert_eq!(rounds, MAX_ROUNDS);

    // Load on either side, in any round, does not hide it.
    let (estimate, _) = replay(4, &[(90, 160), (40, 400), (70, 170), (45, 300), (200, 900)]);
    assert!(!estimate.is_within_bound(), "{estimate}");
}

#[test]
fn a_ratio_that_the_median_round_contradicts_is_measured_again() {
    // Quadratic work whose small side was slowed in every regular round, while
    // the large side ran undisturbed once: x7.1 by the fastest times so far.
    let (estimate, rounds) = replay(4, &[(90, 360), (90, 360), (90, 160), (40, 160)]);
    assert!((estimate.ratio - 16.0).abs() < 1e-9);
    assert!(!estimate.is_within_bound());
    assert_eq!(rounds, MAX_ROUNDS);

    // Linear work whose large side was slowed passes, but not before the small
    // side had those additional rounds as well.
    let (estimate, rounds) = replay(4, &[(40, 90), (40, 90), (40, 40), (40, 90)]);
    assert!(estimate.is_within_bound(), "{estimate}");
    assert_eq!(rounds, CONFIRMED_ROUNDS);
}

#[test]
fn the_diagnostic_keeps_rounds_in_measurement_order() {
    let (estimate, _) = replay(4, &[(48, 48), (40, 400), (52, 52)]);
    assert_eq!(
        estimate.to_string(),
        "ratio x4.8 of the fastest runs, bound x8.0 (small 10µs, large 48µs); \
         3 rounds (small x4, large), measured small first then alternating: \
         [(48µs, 48µs), (40µs, 400µs), (52µs, 52µs)]"
    );
}
