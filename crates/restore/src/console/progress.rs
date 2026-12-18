//! rustic's progress drawn with indicatif on stderr; indicatif draws nothing when stderr is not a terminal.

use std::time::Duration;

use indicatif::{ProgressBar, ProgressStyle};
use rustic_core::{Progress, ProgressBars, ProgressType, RusticProgress};

const TICK: Duration = Duration::from_millis(120);

#[derive(Clone, Copy, Debug, Default)]
pub struct Bars;

impl ProgressBars for Bars {
    fn progress(&self, progress_type: ProgressType, prefix: &str) -> Progress {
        let (bar, template) = match progress_type {
            ProgressType::Bytes => {
                (ProgressBar::new(0), "{msg} [{wide_bar}] {bytes}/{total_bytes} {binary_bytes_per_sec} eta {eta}")
            }
            ProgressType::Counter => (ProgressBar::new(0), "{msg} [{wide_bar}] {pos}/{len}"),
            ProgressType::Spinner => (ProgressBar::new_spinner(), "{spinner} {msg} {elapsed}"),
        };
        if let Ok(style) = ProgressStyle::with_template(template) {
            bar.set_style(style.progress_chars("=> "));
        }
        bar.set_message(prefix.to_owned());
        bar.enable_steady_tick(TICK);
        Progress::new(Bar(bar))
    }
}

#[derive(Debug)]
struct Bar(ProgressBar);

impl RusticProgress for Bar {
    fn is_hidden(&self) -> bool {
        self.0.is_hidden()
    }

    fn set_length(&self, len: u64) {
        self.0.set_length(len);
    }

    fn set_title(&self, title: &str) {
        self.0.set_message(title.to_owned());
    }

    fn inc(&self, inc: u64) {
        self.0.inc(inc);
    }

    fn finish(&self) {
        self.0.finish_and_clear();
    }
}
