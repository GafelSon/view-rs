//! How much memory this process holds.

/// The "Memory" figure of Activity Monitor, which counts less than resident size.
#[cfg(target_os = "macos")]
pub fn footprint() -> Option<u64> {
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
pub fn footprint() -> Option<u64> {
    None
}
