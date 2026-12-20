use std::borrow::Borrow;
use std::collections::BTreeMap;

use crate::{GameLength, Outcome, Player, Recording, shown};

#[derive(Clone, Debug, PartialEq)]
pub struct Chosen {
    pub profile_id: u32,
    pub name: String,
    pub mean_apm: Option<f64>,
    pub win_rate: Option<f64>,
    pub wins: usize,
    pub decided: usize,
}

impl Chosen {
    pub fn win_rate_shown(&self) -> String {
        let (wins, decided) = (self.wins, self.decided);
        shown(self.win_rate.map(|rate| format!("{:.0}% ({wins}/{decided})", rate * 100.0)))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Averages {
    pub mean_length: GameLength,
    pub chosen: Vec<Chosen>,
    pub pooled_apm: Option<f64>,
}

fn mean(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

fn humans(recording: &Recording) -> impl Iterator<Item = (u32, &Player)> {
    recording.players.iter().filter(|player| !player.ai).filter_map(|player| Some((player.profile_id?, player)))
}

fn appearances(recordings: &[&Recording]) -> BTreeMap<u32, (String, usize)> {
    let mut seen: BTreeMap<u32, (String, usize)> = BTreeMap::new();
    for (profile, player) in recordings.iter().flat_map(|recording| humans(recording)) {
        seen.entry(profile).or_insert_with(|| (player.name.clone(), 0)).1 += 1;
    }
    seen
}

pub fn pickable<R: Borrow<Recording>>(recordings: &[R]) -> Vec<(u32, String)> {
    let recordings: Vec<&Recording> = recordings.iter().map(Borrow::borrow).collect();
    let seen = appearances(&recordings).into_iter().filter(|(_, (_, count))| *count > 1);
    seen.map(|(profile, (name, _))| (profile, name)).collect()
}

fn chosen(recordings: &[&Recording], profile_id: u32, name: String) -> Chosen {
    let games: Vec<(&Recording, &Player)> = recordings
        .iter()
        .filter_map(|recording| Some((*recording, humans(recording).find(|(p, _)| *p == profile_id)?.1)))
        .collect();
    let apms: Vec<f64> = games.iter().filter_map(|(recording, player)| recording.apm(player)).collect();
    let recorded = games.iter().filter(|(recording, _)| recording.has_winner());
    let decided: Vec<bool> = recorded.filter_map(|(_, player)| player.outcome).map(|o| o == Outcome::Won).collect();
    let rates: Vec<f64> = decided.iter().map(|won| f64::from(u8::from(*won))).collect();
    let wins = decided.iter().filter(|won| **won).count();
    Chosen { profile_id, name, mean_apm: mean(&apms), win_rate: mean(&rates), wins, decided: decided.len() }
}

pub fn averages<R: Borrow<Recording>>(recordings: &[R], picked: &[u32]) -> Option<Averages> {
    let recordings: Vec<&Recording> = recordings.iter().map(Borrow::borrow).collect();
    if recordings.len() < 2 {
        return None;
    }
    let total: u64 = recordings.iter().map(|recording| recording.length.millis()).sum();
    let mean_length = GameLength::from_millis(total / recordings.len() as u64);
    let everywhere = appearances(&recordings).into_iter();
    let chosen: Vec<Chosen> = everywhere
        .filter(|(profile, (_, count))| *count == recordings.len() || picked.contains(profile))
        .map(|(profile, (name, _))| chosen(&recordings, profile, name))
        .collect();
    let every_apm: Vec<f64> =
        recordings.iter().flat_map(|r| humans(r).filter_map(move |(_, player)| r.apm(player))).collect();
    let pooled_apm = if chosen.is_empty() { mean(&every_apm) } else { None };
    Some(Averages { mean_length, chosen, pooled_apm })
}
