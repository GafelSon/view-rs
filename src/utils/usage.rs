//! What this process costs, and the processor it runs on. Known on macOS only.

use std::time::Duration;

/// Processor time used since the start, on all cores together.
#[cfg(target_os = "macos")]
pub fn cpu_time() -> Option<Duration> {
    let mut used = std::mem::MaybeUninit::<libc::rusage>::zeroed();
    // SAFETY: the call only writes into the struct.
    let status = unsafe { libc::getrusage(libc::RUSAGE_SELF, used.as_mut_ptr()) };
    // SAFETY: zeroed is a valid value for this plain struct of integers.
    let used = unsafe { used.assume_init() };
    let time = |t: libc::timeval| Duration::new(t.tv_sec as u64, t.tv_usec as u32 * 1000);
    (status == 0).then(|| time(used.ru_utime) + time(used.ru_stime))
}

/// The "Memory" figure of Activity Monitor, in bytes.
#[cfg(target_os = "macos")]
pub fn memory() -> Option<u64> {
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

/// The memory of the computer, in bytes.
#[cfg(target_os = "macos")]
pub fn total_memory() -> Option<u64> {
    let mut total = 0u64;
    let mut length = size_of::<u64>();
    // SAFETY: the name ends in a zero, and `length` is the room in `total`.
    let status = unsafe {
        libc::sysctlbyname(
            c"hw.memsize".as_ptr(),
            (&raw mut total).cast(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    (status == 0).then_some(total)
}

/// The processor's name.
#[cfg(target_os = "macos")]
pub fn chip() -> Option<String> {
    let mut name = [0u8; 128];
    let mut length = name.len();
    // SAFETY: the name ends in a zero, and `length` is the room in `name`.
    let status = unsafe {
        libc::sysctlbyname(
            c"machdep.cpu.brand_string".as_ptr(),
            name.as_mut_ptr().cast(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    let name = std::ffi::CStr::from_bytes_until_nul(&name).ok()?;
    (status == 0).then(|| name.to_string_lossy().into_owned())
}

#[cfg(not(target_os = "macos"))]
pub fn cpu_time() -> Option<Duration> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn memory() -> Option<u64> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn chip() -> Option<String> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn total_memory() -> Option<u64> {
    None
}
