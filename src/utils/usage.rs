//! Reports what this process costs, every few seconds.

use std::time::Duration;

use gpui::{Context, Task};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

use super::footprint::footprint;

/// Measuring and showing it costs something too, so it is not done more often.
const PAUSE: Duration = Duration::from_secs(5);

/// Calls `show` after a second, then every `PAUSE`, until the returned task is dropped.
pub fn watch<T: 'static>(
    cx: &mut Context<T>,
    show: impl Fn(&mut T, String, &mut Context<T>) + 'static,
) -> Task<()> {
    cx.spawn(async move |view, cx| {
        let pid = Pid::from_u32(std::process::id());
        let Ok(mut system) = System::new() else {
            // Fails only if the window is already gone.
            let _ = view.update(cx, |view, cx| show(view, "Usage unavailable".into(), cx));
            return;
        };
        system.refresh_memory();
        let total = system.total_memory();
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
        let mut sample = move || {
            system.refresh_processes_specifics(
                ProcessesToUpdate::Some(&[pid]),
                true,
                ProcessRefreshKind::nothing().with_cpu().with_memory(),
            );
            system.process(pid).map(|p| {
                let bytes = footprint().unwrap_or(p.memory());
                describe(p.cpu_usage(), cores, bytes, total)
            })
        };
        // Processor use is measured between two samples; this is the first.
        sample();

        let mut pause = Duration::from_secs(1);
        loop {
            cx.background_executor().timer(pause).await;
            pause = PAUSE;
            let line = sample().unwrap_or_else(|| "Usage unavailable".into());
            if view.update(cx, |view, cx| show(view, line, cx)).is_err() {
                break; // the window is gone
            }
        }
    })
}

/// Shares of the whole computer. `cpu` is a percentage of one core, as `top` shows it.
pub(crate) fn describe(cpu: f32, cores: usize, bytes: u64, total: u64) -> String {
    let cpu = cpu / cores as f32;
    let memory = bytes as f64 * 100.0 / total.max(1) as f64;
    let megabytes = bytes as f64 / (1024.0 * 1024.0);
    format!("CPU {cpu:.1}%  ·  Memory {memory:.1}% ({megabytes:.0} MB)")
}
