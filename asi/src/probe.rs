//! Readable-memory checks and hex dumps into soundcloud_radio.log (icon.rs uses them); with the `dev` feature also research
//! exports, called from tools/inject.py `call`: read-only dumps. Nothing here writes game
//! memory; the only game code it runs is the asset-registry lookup (image+0x4f66960: u64 key -> slot address or 0).
use crate::game::*;
use crate::log;
use std::fmt::Write as _;
use windows_sys::Win32::System::Memory::{VirtualQuery, MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_GUARD, PAGE_NOACCESS};

pub const FN_LOOKUP: usize = 0x4f66960;

pub unsafe fn readable(a: usize, n: usize) -> bool {
    let mut m: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
    a > 0x10000 && VirtualQuery(a as *const _, &mut m, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) != 0 && m.State == MEM_COMMIT
        && (m.Protect & (PAGE_NOACCESS | PAGE_GUARD)) == 0 && (m.BaseAddress as usize + m.RegionSize) >= a + n
}
fn ann(image: usize, v: usize) -> String {
    if v >= image && v < image + 0x10000000 { format!("image+{:#x}", v - image) } else { format!("{v:#x}") }
}
pub unsafe fn dump(image: usize, a: usize, n: usize, tag: &str) {
    if !readable(a, n) { log(&format!("{tag}: {a:#x} not readable")); return; }
    log(&format!("{tag}: {a:#x} ({n:#x} bytes)"));
    for off in (0..n).step_by(0x10) {
        let mut s = String::new();
        let _ = write!(s, "  {:#x}:", a + off);
        for k in 0..16 { let _ = write!(s, " {:02x}", rb(a + off + k)); }
        let _ = write!(s, "   {} {}", ann(image, rq(a + off)), ann(image, rq(a + off + 8)));
        log(&s);
    }
}
