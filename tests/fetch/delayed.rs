use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use aoe2_rec_parser::{AutoRetry, Failure, Gate, Request, RequestDelay};

type Answer = Result<Vec<u8>, Failure>;

fn gate(auto: bool, delay: u64) -> Gate {
    let gate = Gate::default();
    gate.set(AutoRetry(auto), delay);
    gate
}

fn too_many() -> Answer {
    Err(Failure::TooMany(None))
}

fn get() -> Request {
    Request::get(String::new())
}

fn sent(gate: &Gate, mut answers: Vec<Answer>) -> usize {
    let mut sent = 0;
    let send = |_: &Request| {
        sent += 1;
        answers.remove(0)
    };
    gate.gated(send, |_| true)(&get()).ok();
    sent
}

fn tenths_before_second(gate: &Gate, between: impl Fn()) -> u128 {
    let (mut napped, started) = (Duration::ZERO, Instant::now());
    let nap = |length| {
        napped += length;
        true
    };
    let mut ask = gate.gated(|_: &Request| Ok(Vec::new()), nap);
    ask(&get()).unwrap();
    between();
    ask(&get()).unwrap();
    drop(ask);
    (napped + started.elapsed()).as_millis() / 100
}

#[test]
fn test_125_the_request_delay_is_at_least_1_second() {
    assert_eq!(RequestDelay::new(0).get(), 1);
}

#[test]
fn test_126_the_request_delay_is_at_most_5_seconds() {
    assert_eq!(RequestDelay::new(6).get(), 5);
}

#[test]
fn test_127_the_request_delay_is_1_second_when_none_was_saved() {
    assert_eq!(RequestDelay::default().get(), 1);
}

#[test]
fn test_128_a_request_waits_the_request_delay_since_the_answer_before_it() {
    assert_eq!(tenths_before_second(&gate(true, 2), || {}), 20);
}

#[test]
fn test_283_a_request_answered_with_429_is_made_again_after_the_wait() {
    assert_eq!(sent(&gate(true, 0), vec![too_many(), Ok(Vec::new())]), 2);
}

#[test]
fn test_284_a_request_answered_with_429_again_after_the_wait_is_not_made_a_third_time() {
    assert_eq!(sent(&gate(true, 0), vec![too_many(), too_many(), Ok(Vec::new())]), 2);
}

#[test]
fn test_285_no_other_request_is_sent_during_the_wait_after_a_429() {
    let (gate, other_sent, during_wait) = (gate(true, 0), AtomicBool::new(false), AtomicBool::new(false));
    let (waiting, waited) = channel();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let mut answers = vec![too_many(), Ok(Vec::new())];
            let nap = |_| {
                waiting.send(()).ok();
                std::thread::sleep(Duration::from_millis(2));
                during_wait.fetch_or(other_sent.load(Ordering::Relaxed), Ordering::Relaxed);
                true
            };
            gate.gated(|_: &Request| answers.remove(0), nap)(&get()).unwrap();
        });
        waited.recv().unwrap();
        let send = |_: &Request| {
            other_sent.store(true, Ordering::Relaxed);
            Ok(Vec::new())
        };
        gate.gated(send, |_| true)(&get()).unwrap();
    });
    assert!(!during_wait.load(Ordering::Relaxed));
}

#[test]
fn test_286_a_change_of_the_request_delay_holds_from_the_next_request() {
    let gate = gate(true, 2);
    assert_eq!(tenths_before_second(&gate, || gate.set(AutoRetry(true), 0)), 0);
}

#[test]
fn test_287_a_change_of_the_retry_checkbox_holds_from_the_next_request() {
    let gate = gate(false, 0);
    sent(&gate, vec![too_many()]);
    gate.set(AutoRetry(true), 0);
    assert_eq!(sent(&gate, vec![too_many(), Ok(Vec::new())]), 2);
}
