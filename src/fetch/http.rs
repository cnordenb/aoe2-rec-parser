use std::time::Duration;

use ureq::Agent;

use super::fetching::Failure;

const USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"));
const LIMIT: u64 = 64 * 1024 * 1024;

fn failure(error: ureq::Error) -> Failure {
    if matches!(error, ureq::Error::StatusCode(404)) { Failure::NotFound } else { Failure::Other(error.to_string()) }
}

fn get(agent: &Agent, url: &str) -> Result<Vec<u8>, Failure> {
    let mut response = agent.get(url).call().map_err(failure)?;
    response.body_mut().with_config().limit(LIMIT).read_to_vec().map_err(failure)
}

pub fn getter() -> impl FnMut(&str) -> Result<Vec<u8>, Failure> {
    let config = Agent::config_builder().user_agent(USER_AGENT).timeout_global(Some(Duration::from_secs(120)));
    let agent: Agent = config.build().into();
    move |url| get(&agent, url)
}
