#[path = "server.rs"]
mod server;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;

use aoe2_rec_parser::{Arrived, Collection, Column, FetchCount, FetchKind, Held, Mode, Selected, Told, fetch, load_held};
use server::{PROFILE, Server, downloads, listed};
use synthetic::{Game, recording, sync};

fn wanted() -> (FetchCount, FetchKind) {
    (FetchCount::default(), FetchKind::Ranked1v1)
}

fn two() -> Server {
    Server::with(vec![listed(1, "rm_1v1"), listed(2, "rm_1v1")])
}

fn fetched_into(held: &mut Collection, server: &mut Server, folder: &str, at_arrival: &mut dyn FnMut(&Collection)) {
    held.start_fetch(Mode::Replace);
    let mut tell = |told| {
        if let Told::Fetched(arrived) = told {
            held.arrive(*arrived);
            at_arrival(held);
        }
    };
    let batch = fetch(PROFILE, wanted(), &downloads(folder), &mut |request| server.ask(request), &mut tell).unwrap();
    held.take(batch, Mode::Replace);
}

fn holding_match_9(folder: &str) -> Collection {
    let mut held = Collection::default();
    fetched_into(&mut held, &mut Server::with(vec![listed(9, "rm_1v1")]), folder, &mut |_| {});
    held
}

fn lasting(folder: &str, millis: u32) -> Held {
    let path = downloads(folder).join(format!("lasting_{millis}.aoe2record"));
    fs::create_dir_all(downloads(folder)).unwrap();
    fs::write(&path, recording(&Game::default(), &[sync(millis)])).unwrap();
    load_held(&path).unwrap()
}

#[test]
fn test_123_replace_removes_the_recordings_held_before_when_the_first_recording_is_shown() {
    let (mut held, mut counts) = (holding_match_9("replaced_before"), Vec::new());
    fetched_into(&mut held, &mut two(), "replaced", &mut |held| counts.push(held.recordings.len()));
    counts.push(held.recordings.len());
    assert_eq!(counts, vec![1, 2, 2]);
}

#[test]
fn test_124_a_recording_shown_during_a_fetch_stands_where_the_sort_puts_it() {
    let mut held = Collection::default();
    held.accept(vec![Ok(lasting("sorted_in", 3000))], Mode::Replace);
    held.sort(Column::Length);
    held.start_fetch(Mode::Add);
    let player = Selected { name: None, profile_id: Some(PROFILE) };
    held.arrive(Arrived { held: lasting("sorted_in", 1000), player, unlimited: false });
    assert_eq!(held.recordings[0].file, "lasting_1000.aoe2record");
}
