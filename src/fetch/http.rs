use std::num::NonZeroU64;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use ureq::Agent;

use super::fetching::{Ask, Failure, Request, RetryAt};
use crate::PlayedAt;
use crate::format::unix_seconds;

type Nap<'a> = &'a mut dyn FnMut(Duration) -> bool;

const USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"));
const LIMIT: u64 = 64 * 1024 * 1024;
const RETRY_WAIT: u64 = 60;
const TICK: Duration = Duration::from_millis(100);
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AutoRetry(pub bool);

impl Default for AutoRetry {
    fn default() -> Self {
        Self(true)
    }
}

#[derive(Default)]
pub struct Gate {
    auto: AtomicBool,
    delay: AtomicU64,
    retrying: AtomicU64,
    answered: Mutex<Option<Instant>>,
}

impl Gate {
    pub fn set(&self, auto: AutoRetry, delay: u64) {
        self.auto.store(auto.0, Ordering::Relaxed);
        self.delay.store(delay, Ordering::Relaxed);
    }

    pub fn retrying(&self) -> Option<String> {
        let left = NonZeroU64::new(self.retrying.load(Ordering::Relaxed));
        left.map(|left| format!("Retrying in {left} seconds..."))
    }

    fn delayed(&self, answered: Option<Instant>, nap: Nap) -> bool {
        let delay = Duration::from_secs(self.delay.load(Ordering::Relaxed));
        let left = answered.map_or(Duration::ZERO, |at| delay.saturating_sub(at.elapsed()));
        (0..left.as_millis().div_ceil(TICK.as_millis())).all(|_| nap(TICK))
    }

    fn waited(&self, nap: Nap) -> bool {
        let second = |left| {
            self.retrying.store(left, Ordering::Relaxed);
            nap(Duration::from_secs(1))
        };
        let waited = (1..=RETRY_WAIT).rev().all(second);
        self.retrying.store(0, Ordering::Relaxed);
        waited
    }

    fn pass(&self, request: &Request, send: Ask, nap: Nap) -> Result<Vec<u8>, Failure> {
        let mut answered = self.answered.lock().unwrap_or_else(PoisonError::into_inner);
        if !self.delayed(*answered, nap) {
            return Err(Failure::Cancelled);
        }
        let mut answer = send(request);
        if matches!(answer, Err(Failure::TooMany(_))) && self.auto.load(Ordering::Relaxed) {
            answer = if self.waited(nap) { send(request) } else { Err(Failure::Cancelled) };
        }
        *answered = Some(Instant::now());
        answer
    }

    pub fn gated<'a>(
        &'a self,
        mut send: impl FnMut(&Request) -> Result<Vec<u8>, Failure> + 'a,
        mut nap: impl FnMut(Duration) -> bool + 'a,
    ) -> impl FnMut(&Request) -> Result<Vec<u8>, Failure> + 'a {
        move |request| self.pass(request, &mut send, &mut nap)
    }
}

pub type Asks = Box<dyn FnMut(&Request) -> Result<Vec<u8>, Failure> + Send>;

#[derive(Clone)]
pub struct Net {
    pub gate: Arc<Gate>,
    pub make: fn() -> Asks,
    pub nap: fn(Duration),
}

impl Default for Net {
    fn default() -> Self {
        Self { gate: Arc::default(), make: || Box::new(getter()), nap: std::thread::sleep }
    }
}

impl Net {
    pub fn sending<'a>(
        &'a self,
        mut proceed: impl FnMut() -> bool + 'a,
    ) -> impl FnMut(&Request) -> Result<Vec<u8>, Failure> + 'a {
        let nap = self.nap;
        self.gate.gated((self.make)(), move |length| {
            proceed();
            nap(length);
            proceed()
        })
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
    Some(RetryAt { at: PlayedAt::from_unix(at) })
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
