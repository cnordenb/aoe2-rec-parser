#[path = "server.rs"]
mod server;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use aoe2_rec_parser::{
    Ask, AutoRetry, FetchCount, FetchDelay, FetchKind, Pacing, Request, Tell, Told, fetch, fetch_streak, retrying,
};
use server::{PROFILE, Server, downloads, listed, on_streak};

fn delays(server: &mut Server, fetching: &dyn Fn(Ask, Tell)) -> Vec<u64> {
    let (pacing, mut delays) = (Pacing::default(), Vec::new());
    let mut ask = retrying(AutoRetry(true), |request: &Request| server.ask(request), pacing.noting(|_| true));
    let mut tell = |told| {
        if let Told::Before(index) = told {
            delays.push(pacing.delay(index, 2));
        }
    };
    fetching(&mut ask, &mut tell);
    delays
}

fn delays_of_three(server: &mut Server, folder: &str) -> Vec<u64> {
    let wanted = (FetchCount::default(), FetchKind::Ranked1v1);
    delays(server, &|ask, tell| drop(fetch(PROFILE, wanted, &downloads(folder), ask, tell)))
}

fn three() -> Server {
    Server::with((1..=3).map(|id| listed(id, "rm_1v1")).collect())
}

#[test]
fn test_260_the_match_fetch_delay_is_at_least_1_second() {
    assert_eq!(FetchDelay::new(0).get(), 1);
}

#[test]
fn test_261_the_match_fetch_delay_is_at_most_5_seconds() {
    assert_eq!(FetchDelay::new(6).get(), 5);
}

#[test]
fn test_262_the_match_fetch_delay_is_1_second_when_none_was_saved() {
    assert_eq!(FetchDelay::default().get(), 1);
}

#[test]
fn test_263_the_match_fetch_delay_is_waited_between_one_match_and_the_next() {
    assert_eq!(delays_of_three(&mut three(), "delay_between"), vec![0, 2, 2]);
}

#[test]
fn test_264_a_win_streak_fetch_waits_the_match_fetch_delay_between_its_matches() {
    let fetching = |ask: Ask, tell: Tell| drop(fetch_streak(PROFILE, &downloads("delay_streak"), ask, tell));
    assert_eq!(delays(&mut on_streak(2, false), &fetching), vec![0, 2, 2]);
}

#[test]
fn test_265_no_match_fetch_delay_is_waited_after_a_match_that_had_a_retry_wait() {
    let mut server = three();
    (server.too_many, server.too_many_left) = (Some(2), 1);
    assert_eq!(delays_of_three(&mut server, "delay_retried"), vec![0, 2, 0]);
}
