use std::time::{Duration, Instant};
const SAVE_DELAY: Duration = Duration::from_millis(250);
#[derive(Default)]
pub struct SaveQueue {
    pending: bool,
    last_edit: Option<Instant>,
    pub error: Option<String>,
}
impl SaveQueue {
    pub fn changed(&mut self, now: Instant) {
        self.pending = true;
        self.last_edit = Some(now);
        self.error = None;
    }
    pub fn pending(&self) -> bool {
        self.pending
    }
    pub fn due(&self, now: Instant, force: bool) -> bool {
        self.pending && self.error.is_none() && (force || self.remaining(now).is_zero())
    }
    pub fn remaining(&self, now: Instant) -> Duration {
        self.last_edit
            .map(|at| SAVE_DELAY.saturating_sub(now.saturating_duration_since(at)))
            .unwrap_or(Duration::ZERO)
    }
    pub fn saved(&mut self) {
        self.pending = false;
        self.last_edit = None;
        self.error = None;
    }
    pub fn failed(&mut self, error: String) {
        self.error = Some(error);
    }
    pub fn retry(&mut self) {
        self.error = None;
        self.last_edit = None;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coalesces_edits_flushes_on_close_and_does_not_retry_failed_writes_every_frame() {
        let mut queue = SaveQueue::default();
        let now = Instant::now();
        queue.changed(now);
        assert!(!queue.due(now, false));
        assert!(queue.due(now, true));
        queue.changed(now + Duration::from_millis(100));
        assert!(!queue.due(now + Duration::from_millis(300), false));
        assert!(queue.due(now + Duration::from_millis(350), false));
        queue.failed("disk error".into());
        assert!(!queue.due(now + Duration::from_secs(3), true));
        assert!(queue.pending());
        queue.retry();
        assert!(queue.due(now + Duration::from_secs(3), false));
        queue.saved();
        assert!(!queue.pending());
    }
}
