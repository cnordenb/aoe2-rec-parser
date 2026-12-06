use std::fmt;

use serde::Deserialize;

use super::fetching::{Ask, Request};
use super::sources::profile_url;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SteamId {
    Looking,
    Found(u64),
    Missing,
}

impl fmt::Display for SteamId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Looking => write!(f, "looking up..."),
            Self::Found(id) => write!(f, "{id}"),
            Self::Missing => write!(f, "N/A"),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Profile {
    steam_id: Option<String>,
}

fn read(json: &[u8]) -> Option<u64> {
    serde_json::from_slice::<Profile>(json).ok()?.steam_id?.parse().ok()
}

pub fn steam_id(profile: u32, ask: Ask) -> SteamId {
    ask(&Request::get(profile_url(profile))).ok().and_then(|json| read(&json)).map_or(SteamId::Missing, SteamId::Found)
}
