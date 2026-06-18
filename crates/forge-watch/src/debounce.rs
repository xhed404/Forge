use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct Debouncer {
    delay: Duration,
    last: Option<Instant>,
}

impl Debouncer {
    pub fn new(delay: Duration) -> Self {
        Self { delay, last: None }
    }

    pub fn ready(&mut self) -> bool {
        let now = Instant::now();
        let ready = self
            .last
            .map(|last| now.duration_since(last) >= self.delay)
            .unwrap_or(true);
        self.last = Some(now);
        ready
    }
}
