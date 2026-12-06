use std::time::Duration;

use ureq::Agent;

use super::fetching::{Failure, Request};

const USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"));
const LIMIT: u64 = 64 * 1024 * 1024;

pub fn status_failure(status: u16) -> Option<Failure> {
    match status {
        404 => Some(Failure::NotFound),
        429 => Some(Failure::TooMany),
        _ => None,
    }
}

fn failure(error: ureq::Error) -> Failure {
    let known = if let ureq::Error::StatusCode(status) = error { status_failure(status) } else { None };
    known.unwrap_or_else(|| Failure::Other(error.to_string()))
}

fn send(agent: &Agent, request: &Request) -> Result<Vec<u8>, Failure> {
    let answer = match &request.body {
        Some(body) => agent.post(&request.url).header("Content-Type", "application/json").send(body),
        None => agent.get(&request.url).call(),
    };
    let mut response = answer.map_err(failure)?;
    response.body_mut().with_config().limit(LIMIT).read_to_vec().map_err(failure)
}

pub fn getter() -> impl FnMut(&Request) -> Result<Vec<u8>, Failure> {
    let config = Agent::config_builder().user_agent(USER_AGENT).timeout_global(Some(Duration::from_secs(120)));
    let agent: Agent = config.build().into();
    move |request| send(&agent, request)
}
