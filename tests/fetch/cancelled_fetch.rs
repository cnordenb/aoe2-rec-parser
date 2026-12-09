#[path = "server.rs"]
mod server;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::sync::atomic::{AtomicBool, Ordering};

use aoe2_rec_parser::{Batch, FetchCount, FetchKind, Request, cancellable, fetch};
use server::{PROFILE, Server, downloads, fetched_ids, listed};

fn cancelled_after_match_1(server: &mut Server, folder: &str) -> Batch {
    let cancel = AtomicBool::new(false);
    let answering = |request: &Request| {
        let answer = server.ask(request);
        if request.url.contains("gameId=1&") {
            cancel.store(true, Ordering::Relaxed);
        }
        answer
    };
    let mut ask = cancellable(answering, &cancel);
    let wanted = (FetchCount::default(), FetchKind::Ranked1v1);
    fetch(PROFILE, wanted, &downloads(folder), &mut ask, &mut |_| {}).unwrap()
}

fn three() -> Server {
    Server::with((1..=3).map(|id| listed(id, "rm_1v1")).collect())
}

#[test]
fn test_231_a_cancelled_fetch_keeps_the_recordings_fetched_before_the_cancel() {
    assert_eq!(fetched_ids(&cancelled_after_match_1(&mut three(), "cancel_kept")), vec![1]);
}

#[test]
fn test_232_a_cancelled_fetch_asks_for_no_more_recordings() {
    let mut server = three();
    cancelled_after_match_1(&mut server, "cancel_stops");
    assert!(!server.asked.iter().any(|request| request.url.contains("gameId=2&")));
}
