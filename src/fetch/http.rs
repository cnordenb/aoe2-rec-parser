use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ureq::Agent;

use super::fetching::{Failure, Request, RetryAt};
use crate::PlayedAt;
use crate::format::unix_seconds;

const USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"));
const LIMIT: u64 = 64 * 1024 * 1024;
const WAIT_WITHOUT_HEADER: u64 = 60;
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AutoRetry(pub bool);

impl Default for AutoRetry {
    fn default() -> Self {
        Self(true)
    }
}

pub fn retrying<'a>(
    auto: AutoRetry,
    mut ask: impl FnMut(&Request) -> Result<Vec<u8>, Failure> + 'a,
    mut wait: impl FnMut(u64) -> bool + 'a,
) -> impl FnMut(&Request) -> Result<Vec<u8>, Failure> + 'a {
    move |request| match ask(request) {
        Err(Failure::TooMany(retry)) if auto.0 => {
            let seconds = retry.map_or(WAIT_WITHOUT_HEADER, |retry| retry.wait);
            if wait(seconds) { ask(request) } else { Err(Failure::Cancelled) }
        }
        answer => answer,
    }
}

#[derive(Default)]
pub struct Pacing {
    retried: Cell<bool>,
}

impl Pacing {
    pub fn noting<'a>(&'a self, mut wait: impl FnMut(u64) -> bool + 'a) -> impl FnMut(u64) -> bool + 'a {
        move |seconds| {
            self.retried.set(true);
            wait(seconds)
        }
    }

    pub fn delay(&self, index: usize, seconds: u64) -> u64 {
        if self.retried.replace(false) || index == 0 { 0 } else { seconds }
    }
}

pub fn cancellable<'a>(
    mut ask: impl FnMut(&Request) -> Result<Vec<u8>, Failure> + 'a,
    cancel: &'a AtomicBool,
) -> impl FnMut(&Request) -> Result<Vec<u8>, Failure> + 'a {
    move |request| if cancel.load(Ordering::Relaxed) { Err(Failure::Cancelled) } else { ask(request) }
}

fn http_date(text: &str) -> Option<i64> {
    let [_, day, month, year, clock, "GMT"] = text.split_whitespace().collect::<Vec<_>>()[..] else { return None };
    let month = MONTHS.iter().position(|name| *name == month)? as i64 + 1;
    let clock: Vec<i64> = clock.split(':').map(str::parse).collect::<Result<_, _>>().ok()?;
    let clock: [i64; 3] = clock.try_into().ok()?;
    Some(unix_seconds(year.parse().ok()?, month, day.parse().ok()?, clock))
}

fn retry_at(header: &str, now: u32) -> Option<RetryAt> {
    let header = header.trim();
    let at = match header.parse::<u32>() {
        Ok(seconds) => now.checked_add(seconds)?,
        Err(_) => u32::try_from(http_date(header)?).ok()?,
    };
    Some(RetryAt { at: PlayedAt::from_unix(at), wait: u64::from(at.saturating_sub(now)) })
}

pub fn status_failure(status: u16, retry_after: Option<&str>, now: u32) -> Option<Failure> {
    match status {
        204 => Some(Failure::NoContent),
        404 => Some(Failure::NotFound),
        429 => Some(Failure::TooMany(retry_after.and_then(|header| retry_at(header, now)))),
        _ => None,
    }
}

fn failure(error: ureq::Error) -> Failure {
    Failure::Other(error.to_string())
}

fn now() -> u32 {
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    u32::try_from(seconds).unwrap_or(u32::MAX)
}

fn checked(status: u16, retry_after: Option<&str>) -> Result<(), Failure> {
    let unknown = (status >= 400).then(|| failure(ureq::Error::StatusCode(status)));
    status_failure(status, retry_after, now()).or(unknown).map_or(Ok(()), Err)
}

fn answer(agent: &Agent, request: &Request) -> Result<ureq::http::Response<ureq::Body>, ureq::Error> {
    if let Some(body) = &request.body {
        agent.post(&request.url).header("Content-Type", "application/json").send(body)
    } else {
        agent.get(&request.url).call()
    }
}

fn send(agent: &Agent, request: &Request) -> Result<Vec<u8>, Failure> {
    answer(agent, request).map_err(failure).and_then(read)
}

fn read(mut response: ureq::http::Response<ureq::Body>) -> Result<Vec<u8>, Failure> {
    let retry_after = response.headers().get("Retry-After").and_then(|value| value.to_str().ok());
    checked(response.status().as_u16(), retry_after)?;
    response.body_mut().with_config().limit(LIMIT).read_to_vec().map_err(failure)
}

pub fn getter() -> impl FnMut(&Request) -> Result<Vec<u8>, Failure> {
    let config = Agent::config_builder().http_status_as_error(false).user_agent(USER_AGENT);
    let config = config.timeout_global(Some(Duration::from_secs(120)));
    let agent: Agent = config.build().into();
    move |request| send(&agent, request)
}
