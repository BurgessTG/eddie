//! Platform and invocation helpers for the Rune window: headless-flag
//! detection, Wayland focus-attention rules, and process RSS reading.

/// Rune is rendering to a file or a script, not opening a native window.
pub fn headless_run() -> bool {
    const FLAGS: [&str; 14] = [
        "--snap",
        "--frames",
        "--first-pixels",
        "--tree",
        "--trace",
        "--strip",
        "--script",
        "--video",
        "--html",
        "--out",
        "--duration",
        "--desktop",
        "--list-scenes",
        "--list-windows",
    ];
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--native") {
        return false;
    }
    args.iter().any(|arg| FLAGS.contains(&arg.as_str()))
}

/// Whether Rune's `focus` only marks the window as wanting attention, which
/// it does on Wayland. On X11 it restores a minimized window and takes the
/// keyboard, and a finished export must not pull the user out of what they
/// are typing elsewhere; there the status bar alone reports it. The test is
/// winit's own choice of Wayland over X11.
pub(super) fn asks_for_attention_only() -> bool {
    let set = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    cfg!(target_os = "linux") && (set("WAYLAND_DISPLAY") || set("WAYLAND_SOCKET"))
}

/// Resident memory in MiB for the status bar; 0 where it cannot be read.
#[cfg(not(target_os = "macos"))]
pub(super) fn read_rss_mb() -> u64 {
    // `/proc/self/status` reports `VmRSS:` in KiB regardless of kernel page size.
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find_map(|line| line.strip_prefix("VmRSS:"))?
                .split_whitespace()
                .next()?
                .parse::<u64>()
                .ok()
        })
        .map_or(0, |kib| kib / 1024)
}

#[cfg(target_os = "macos")]
pub(super) fn read_rss_mb() -> u64 {
    unsafe extern "C" {
        fn proc_pid_rusage(pid: i32, flavor: i32, buffer: *mut u64) -> i32;
    }
    // `struct rusage_info_v0`: a 16-byte UUID, then ten 64-bit counts, of
    // which the seventh is `ri_resident_size`.
    let mut usage = [0u64; 12];
    // SAFETY: flavor 0 (RUSAGE_INFO_V0) fills exactly those 96 bytes.
    let read = unsafe { proc_pid_rusage(std::process::id() as i32, 0, usage.as_mut_ptr()) } == 0;
    if read { usage[8] >> 20 } else { 0 }
}
