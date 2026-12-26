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
        let mut sample = move || {
            system.refresh_processes_specifics(
                ProcessesToUpdate::Some(&[pid]),
                true,
                ProcessRefreshKind::nothing().with_cpu().with_memory(),
            );
            system
                .process(pid)
                .map(|p| describe(p.cpu_usage(), footprint().unwrap_or(p.memory())))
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

/// `cpu` is a percentage of one core, as `top` shows it.
fn describe(cpu: f32, bytes: u64) -> String {
    let megabytes = bytes as f64 / (1024.0 * 1024.0);
    format!("This app: CPU {cpu:.0}%  ·  Memory {megabytes:.0} MB")
}
