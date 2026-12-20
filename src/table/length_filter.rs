use crate::format::GameLength;

const LONGEST: u64 = 360_000;
const CURVE: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LengthFilter {
    min: u64,
    max: u64,
}

impl Default for LengthFilter {
    fn default() -> Self {
        Self { min: 0, max: LONGEST }
    }
}

fn shown(seconds: u64) -> String {
    GameLength::from_millis(seconds * 1000).to_string()
}

fn seconds(text: &str) -> Option<u64> {
    let parts: Vec<u64> = text.trim().split(':').map(|part| part.parse().ok()).collect::<Option<_>>()?;
    let [hours, minutes, seconds] = parts[..] else { return None };
    (minutes < 60 && seconds < 60).then_some(hours.saturating_mul(3600) + minutes * 60 + seconds)
}

impl LengthFilter {
    pub fn seconds_at(fraction: f32) -> u64 {
        (LONGEST as f64 * f64::from(fraction.clamp(0.0, 1.0)).powi(CURVE)).round() as u64
    }

    fn fraction(seconds: u64) -> f32 {
        (seconds as f64 / LONGEST as f64).powf(f64::from(CURVE).recip()) as f32
    }

    pub fn fractions(&self) -> [f32; 2] {
        [Self::fraction(self.min), Self::fraction(self.max)]
    }

    pub fn set_min(&mut self, seconds: u64) {
        self.min = seconds.min(LONGEST);
        self.max = self.max.max(self.min);
    }

    pub fn set_max(&mut self, seconds: u64) {
        self.max = seconds.min(LONGEST);
        self.min = self.min.min(self.max);
    }

    pub fn type_min(&mut self, text: &str) {
        seconds(text).into_iter().for_each(|seconds| self.set_min(seconds));
    }

    pub fn type_max(&mut self, text: &str) {
        seconds(text).into_iter().for_each(|seconds| self.set_max(seconds));
    }

    pub fn min_shown(&self) -> String {
        shown(self.min)
    }

    pub fn max_shown(&self) -> String {
        shown(self.max)
    }

    pub fn keeps(&self, length: GameLength) -> bool {
        (self.min..=self.max).contains(&(length.millis() / 1000))
    }
}
