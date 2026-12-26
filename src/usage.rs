//! Reports what this process costs, once a second.

use std::time::Duration;

use gpui::{Context, Task};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

/// Calls `show` every second until the returned task is dropped.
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

        loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let line = sample().unwrap_or_else(|| "Usage unavailable".into());
            if view.update(cx, |view, cx| show(view, line, cx)).is_err() {
                break; // the window is gone
            }
        }
    })
}

/// The "Memory" figure of Activity Monitor, which counts less than resident size.
#[cfg(target_os = "macos")]
fn footprint() -> Option<u64> {
    let mut info = std::mem::MaybeUninit::<libc::rusage_info_v2>::zeroed();
    // SAFETY: the flavor matches the struct, which the call only writes into.
    let status = unsafe {
        libc::proc_pid_rusage(
            std::process::id() as libc::c_int,
            libc::RUSAGE_INFO_V2,
            info.as_mut_ptr().cast(),
        )
    };
    // SAFETY: zeroed is a valid value for this plain struct of integers.
    (status == 0).then(|| unsafe { info.assume_init() }.ri_phys_footprint)
}

#[cfg(not(target_os = "macos"))]
fn footprint() -> Option<u64> {
    None
}

/// Shares of the whole computer. `cpu` is a percentage of one core, as `top` shows it.
fn describe(cpu: f32, cores: usize, bytes: u64, total: u64) -> String {
    let cpu = cpu / cores as f32;
    let memory = bytes as f64 * 100.0 / total.max(1) as f64;
    let megabytes = bytes as f64 / (1024.0 * 1024.0);
    format!(
        "This app, share of this computer: CPU {cpu:.1}%  ·  Memory {memory:.1}% ({megabytes:.0} MB)"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_is_a_share_of_the_whole_computer() {
        // One core of ten fully busy, and 160 MB of 16 GB.
        let line = describe(100.0, 10, 160 << 20, 16 << 30);
        assert!(line.contains("CPU 10.0%"), "{line}");
        assert!(line.contains("Memory 1.0% (160 MB)"), "{line}");
    }
}
