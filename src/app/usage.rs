//! Watches what the app costs, while the extension that shows it is installed.

use std::time::{Duration, Instant};

use gpui::Task;
use ui::prelude::*;

use super::Viewer;
use crate::utils::usage;

/// Measuring and showing it costs something too, so it is not done more often.
const PAUSE: Duration = Duration::from_secs(2);

pub(crate) struct Usage {
    pub chip: Option<String>,
    pub cores: usize,
    /// A share of the whole computer, in percent. `None` until measured.
    pub cpu: Option<f32>,
    pub memory: Option<u64>,
    /// Of the whole computer.
    pub total: Option<u64>,
    /// Dropping it stops the watching.
    _watch: Task<()>,
}

impl Usage {
    pub(crate) fn watch(cx: &mut Context<Viewer>) -> Self {
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
        let watch = cx.spawn(async move |viewer, cx| {
            let mut last = (Instant::now(), usage::cpu_time());
            loop {
                cx.background_executor().timer(PAUSE).await;
                let now = (Instant::now(), usage::cpu_time());
                let cpu = now.1.zip(last.1).map(|(used, before)| {
                    let share = used.saturating_sub(before).as_secs_f32()
                        / now.0.duration_since(last.0).as_secs_f32().max(f32::EPSILON);
                    share * 100.0 / cores as f32
                });
                last = now;
                let shown = viewer.update(cx, |viewer, cx| {
                    if let Some(seen) = &mut viewer.usage {
                        seen.cpu = cpu;
                        seen.memory = usage::memory();
                        cx.notify();
                    }
                });
                if shown.is_err() {
                    break; // the window is gone
                }
            }
        });
        Self {
            chip: usage::chip(),
            cores,
            cpu: None,
            memory: usage::memory(),
            total: usage::total_memory(),
            _watch: watch,
        }
    }
}
