use super::match_result::Query;
use crate::fetch::fetching::{Ask, Failure, Tell, Told};
use crate::{Progress, Stage};

fn stopped(left: usize, why: &Failure) -> Option<String> {
    let message = format!("Fetching match data stopped, as {why}. Recordings not asked about: {left}.");
    matches!(why, Failure::TooMany(_)).then_some(message)
}

pub fn fetch_match_data(queries: &[Query], ask: Ask, tell: Tell) -> Option<String> {
    let total = queries.len();
    for (done, query) in queries.iter().enumerate() {
        match query.ask(ask) {
            Ok(verdict) => tell(Told::Answered(query.path.clone(), verdict)),
            Err(why) => return stopped(total - done, &why),
        }
        tell(Told::Progress(Progress { stage: Stage::MatchData, done: done + 1, total }));
    }
    None
}
