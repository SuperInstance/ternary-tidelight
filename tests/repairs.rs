use ternary_tidelight::*;
use Ternary::{Negative as N, Positive as P};

#[test]
fn sparse_observations_do_not_invent_period_one() {
    let mut t = TidePredictor::new();
    t.observe("r", 0, P);
    t.observe("r", 10, N);
    assert_eq!(t.predict("r", 10), Some(N));
    assert_eq!(t.predict("r", 11), Some(N)); // no pattern: the last value
}

#[test]
fn repeating_patterns_are_predicted_from_gappy_data() {
    let mut state = 5u64;
    let mut rand = move |n: u64| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 33) % n
    };
    for _ in 0..200 {
        let period = 2 + rand(5);
        let pattern: Vec<Ternary> = (0..period).map(|i| if i == 0 { P } else { N }).collect();
        let mut t = TidePredictor::new();
        // Three periods, one of them with a gap, fed out of order.
        for tick in (0..period * 3).rev().filter(|&x| x != period + 1) {
            t.observe("r", tick + 7, pattern[(tick % period) as usize]);
        }
        for tick in 0..period * 5 {
            assert_eq!(
                t.predict("r", tick + 7),
                Some(pattern[(tick % period) as usize])
            );
        }
    }
}

#[test]
fn zero_and_huge_values_do_not_panic() {
    assert_eq!(LightCycle::new(0, 0, 0).cycle_length, 1);
    let mut c = TideClock::new(0);
    c.advance();
    assert!(!c.is_sync_tick());
    c.advance_by(u64::MAX);
    assert_eq!(Phase::new(i64::MAX, u64::MAX).effective_offset(u64::MAX), {
        ((u64::MAX as i128 + i64::MAX as i128) % u64::MAX as i128) as i64
    });
    let mut p = TidePool::new("p", 10);
    p.add_room("a", 9);
    p.in_phase_rooms(u64::MAX);
    assert_eq!(SlackTide::new(50, 1, 10).duration(), 3);
}
