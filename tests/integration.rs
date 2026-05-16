use std::time::Duration;
use tool_retry_policy::{Decision, Policy};

#[test]
fn gives_up_at_max_attempts() {
    let p = Policy {
        max_attempts: 3,
        base: Duration::from_millis(1),
        max: Duration::from_secs(1),
        jitter: false,
    };
    assert!(matches!(p.next(1), Decision::Retry(_)));
    assert!(matches!(p.next(2), Decision::Retry(_)));
    assert_eq!(p.next(3), Decision::GiveUp);
}

#[test]
fn exponential_without_jitter() {
    let p = Policy {
        max_attempts: 10,
        base: Duration::from_millis(100),
        max: Duration::from_secs(60),
        jitter: false,
    };
    assert_eq!(p.next(1), Decision::Retry(Duration::from_millis(100)));
    assert_eq!(p.next(2), Decision::Retry(Duration::from_millis(200)));
    assert_eq!(p.next(3), Decision::Retry(Duration::from_millis(400)));
}

#[test]
fn caps_at_max() {
    let p = Policy {
        max_attempts: 100,
        base: Duration::from_millis(100),
        max: Duration::from_secs(1),
        jitter: false,
    };
    // 100ms * 2^9 = 51.2s, but capped at 1s.
    assert_eq!(p.next(10), Decision::Retry(Duration::from_secs(1)));
}

#[test]
fn jitter_stays_within_25_percent() {
    let p = Policy {
        max_attempts: 10,
        base: Duration::from_millis(1000),
        max: Duration::from_secs(60),
        jitter: true,
    };
    if let Decision::Retry(d) = p.next(1) {
        let ms = d.as_millis();
        assert!(ms >= 750 && ms <= 1250, "jitter out of bounds: {ms}");
    } else {
        panic!("expected Retry");
    }
}

#[test]
fn jitter_is_deterministic_per_attempt() {
    let p = Policy {
        max_attempts: 10,
        base: Duration::from_millis(100),
        max: Duration::from_secs(60),
        jitter: true,
    };
    assert_eq!(p.next(1), p.next(1));
}
