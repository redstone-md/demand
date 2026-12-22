//! Keeps the panel polite: Mojang refuses an address that asks too often, and an unreachable Mojang must not
//! be waited for by every head of a page.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use voltrs::log;

/// Mojang allows 600 lookups in ten minutes; a full bucket covers one long list at once.
const BURST: f64 = 120.0;
const PER_SECOND: f64 = 0.8;
const PAUSE: Duration = Duration::from_secs(60);

struct State {
    left: f64,
    counted: Instant,
    closed_until: Option<Instant>,
}

pub struct Gate(Mutex<State>);

impl Default for Gate {
    fn default() -> Self {
        Self(Mutex::new(State { left: BURST, counted: Instant::now(), closed_until: None }))
    }
}

impl Gate {
    /// Runs one request to Mojang; `None` when it failed or none may be sent now. A failure closes the gate
    /// for a while.
    pub async fn pass<T>(&self, request: impl Future<Output = Result<T, String>>) -> Option<T> {
        if !self.take() {
            return None;
        }
        match request.await {
            Ok(answer) => Some(answer),
            Err(error) => {
                log::warn(&format!("no player skins from Mojang for {} s: {error}", PAUSE.as_secs()));
                self.state().closed_until = Some(Instant::now() + PAUSE);
                None
            }
        }
    }

    fn take(&self) -> bool {
        let mut state = self.state();
        let now = Instant::now();
        if state.closed_until.is_some_and(|until| now < until) {
            return false;
        }
        state.left = (state.left + now.duration_since(state.counted).as_secs_f64() * PER_SECOND).min(BURST);
        state.counted = now;
        let free = state.left >= 1.0;
        if free {
            state.left -= 1.0;
        }
        free
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|broken| broken.into_inner())
    }
}
