//! Larp Universal Rain Fix as a DLL mod. Put `rain-fix.dll` in a larp fork's `bin\mods`: the fork
//! loads it into the game, and it mends the weather in memory while you play. Nothing on disk changes.
//! Game build 1.0.2.1 (the Xbox title under larp).
//!
//! 1. Rainy weather that doesn't rain: each weather type (0x38 bytes, the table's pointer at
//!    0x14AB45EB8, its count at 0x14AB45E80) names its kind at +0x30 (a pointer to the kind's hash)
//!    and its precipitation preset at +0x28, whose f32 at +0x18 is how much it rains. The regional
//!    copies (17 on) of rain, heavy rain, shower, drizzle, thunderstorm and tropical storm point at
//!    dry presets; each gets its base type's rainy preset (7, 8, 10, 11, 12).
//! 2. Thunder that never rains: thunder and thunder-and-lightning also have no rain particles (the
//!    hash at +0x0C every dry kind has, 0x03ab85b6). They get the thunderstorm's preset (base 10)
//!    and particles (0x753496ae) and rain hard under their own lightning (+0x1C, left alone).
//!
//! The season, the day plans and held weather stay the game's (and the fork's own weather fix's).
//! The game is found by the first bytes of its force-weather function (0x142370DB0), wherever the
//! fork maps it. Memory is copied through Read/WriteProcessMemory on this process, so a pointer not
//! set yet fails a read and never faults. `LARP_RAIN_FIX=0` leaves it out. Events go to
//! `rain-fix.log` beside the DLL.

use std::io::Write;
use std::sync::OnceLock;
use std::time::Duration;
use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
use windows_sys::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows_sys::Win32::System::Memory::{VirtualQuery, MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_GUARD};
use windows_sys::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

const SIG: [u8; 20] = [0x89, 0x0D, 0x32, 0x54, 0x7D, 0x08, 0x89, 0x15, 0x30, 0x54, 0x7D, 0x08, 0xC5, 0xFA, 0x11, 0x15, 0x2C, 0x54, 0x7D, 0x08];
const SIG_AT: u64 = 0x1_4237_0DB0;
const TYPES_COUNT: u64 = 0x1_4AB4_5E80;
const TYPES: u64 = 0x1_4AB4_5EB8;
const TYPE_SIZE: u64 = 0x38;
const FIRST_REGIONAL: u64 = 17;
const NO_PARTICLES: u32 = 0x03ab_85b6;
const STORM_PARTICLES: u32 = 0x7534_96ae;

/// A rainy kind's base type, whose preset rains like it.
fn rainy_base(kind: u32) -> Option<u64> {
    Some(match kind {
        0x54a6_9840 => 8,  // rain
        0x7d71_0bf6 => 10, // heavy rain
        0xe726_79d5 => 12, // shower
        0x995c_7f44 => 7,  // drizzle
        0x7c1c_4a13 => 10, // thunderstorm
        0x6515_d1fa => 11, // tropical storm
        0xb677_829f => 10, // thunder
        0x606d_fa69 => 10, // thunder and lightning
        _ => return None,
    })
}

/// The rain particles a type of `kind` with `now` gets: the thunderstorm's for a thunder kind
/// without any, else none to write.
fn particles(kind: u32, now: u32) -> Option<u32> {
    (matches!(kind, 0xb677_829f | 0x606d_fa69) && now == NO_PARTICLES).then_some(STORM_PARTICLES)
}

/// The preset writes that give every dry rainy type its base type's preset: (type index, preset).
/// `None` when a base preset does not rain (not this build's layout: change nothing).
fn plan(n: u64, kind: impl Fn(u64) -> Option<u32>, preset: impl Fn(u64) -> u64, rain: impl Fn(u64) -> f32) -> Option<Vec<(u64, u64)>> {
    let mut out = vec![];
    for i in FIRST_REGIONAL..n.min(1024) {
        let Some(base) = kind(i).and_then(rainy_base) else { continue };
        if rain(preset(i)) > 0.0 {
            continue;
        }
        let want = preset(base);
        if rain(want) <= 0.0 {
            return None;
        }
        out.push((i, want));
    }
    Some(out)
}

fn read<const N: usize>(at: u64) -> Option<[u8; N]> {
    if at < 0x1_0000 || (at >> 47) != 0 {
        return None;
    }
    let mut buf = [0u8; N];
    let mut done = 0usize;
    // SAFETY: a copy of this process's memory into our buffer; a missing page fails the call.
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), at as _, buf.as_mut_ptr().cast(), N, &mut done) };
    (ok != 0 && done == N).then_some(buf)
}
fn write(at: u64, b: &[u8]) -> bool {
    let mut done = 0usize;
    // SAFETY: as `read`, the other way: a page that can't be written fails the call.
    unsafe { WriteProcessMemory(GetCurrentProcess(), at as _, b.as_ptr().cast(), b.len(), &mut done) != 0 && done == b.len() }
}
fn u64_at(at: u64) -> Option<u64> {
    read::<8>(at).map(u64::from_le_bytes)
}
fn u32_at(at: u64) -> Option<u32> {
    read::<4>(at).map(u32::from_le_bytes)
}
fn rain_of(preset: u64) -> f32 {
    read::<4>(preset.wrapping_add(0x18)).map_or(-1.0, f32::from_le_bytes)
}

/// Where the game's code is moved from its own addresses (0x140000000 on): the signature's place
/// less where the game has it, if it is anywhere in this process's executable memory.
fn find_game() -> Option<u64> {
    if read::<20>(SIG_AT) == Some(SIG) {
        return Some(0);
    }
    let mut a: u64 = 0x1_0000;
    loop {
        let mut m: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: a query about an address, into a sized struct.
        if unsafe { VirtualQuery(a as _, &mut m, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) } == 0 {
            return None;
        }
        let (base, size) = (m.BaseAddress as u64, m.RegionSize as u64);
        if size == 0 {
            return None;
        }
        // Committed, executable (any PAGE_EXECUTE_*), not a guard page: the game's code, not our own
        // copy of the signature (in our read-only data).
        if m.State == MEM_COMMIT && m.Protect & 0xF0 != 0 && m.Protect & PAGE_GUARD == 0 {
            let mut o = 0;
            while o < size {
                let n = (0x40_0000 + SIG.len() as u64).min(size - o) as usize;
                let mut buf = vec![0u8; n];
                let mut done = 0usize;
                // SAFETY: as `read`.
                let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), (base + o) as _, buf.as_mut_ptr().cast(), n, &mut done) };
                if ok != 0 {
                    if let Some(i) = buf[..done].windows(SIG.len()).position(|w| w == SIG) {
                        return Some((base + o + i as u64).wrapping_sub(SIG_AT));
                    }
                }
                o += 0x40_0000;
            }
        }
        a = base + size;
    }
}

/// One pass over the loaded weather table (the game moved by `d`): how many fields it changed, or
/// `None` (a layout it doesn't know).
fn repair(d: u64) -> Option<usize> {
    let n = u32_at(TYPES_COUNT.wrapping_add(d))? as i32;
    let t = u64_at(TYPES.wrapping_add(d)).filter(|t| *t != 0)?;
    if n <= FIRST_REGIONAL as i32 {
        return Some(0);
    }
    let slot = |i: u64| t + i * TYPE_SIZE;
    let kind = |i: u64| u64_at(slot(i) + 0x30).and_then(u32_at);
    let writes = plan(n as u64, kind, |i| u64_at(slot(i) + 0x28).unwrap_or(0), rain_of)?;
    let mut changed = 0;
    for (i, preset) in writes {
        changed += write(slot(i) + 0x28, &preset.to_le_bytes()) as usize;
    }
    for i in FIRST_REGIONAL..(n as u64).min(1024) {
        let (Some(k), Some(now)) = (kind(i), u32_at(slot(i) + 0x0C)) else { continue };
        if let Some(want) = particles(k, now) {
            changed += write(slot(i) + 0x0C, &want.to_le_bytes()) as usize;
        }
    }
    Some(changed)
}

static LOG: OnceLock<Option<std::sync::Mutex<std::fs::File>>> = OnceLock::new();
static MODULE: OnceLock<usize> = OnceLock::new();

fn say(t: &str) {
    let log = LOG.get_or_init(|| {
        let module = *MODULE.get()? as HMODULE;
        let mut buf = [0u16; 1024];
        // SAFETY: our own module's path into a sized buffer.
        let len = unsafe { GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32) } as usize;
        let path = std::path::PathBuf::from(String::from_utf16_lossy(&buf[..len])).with_file_name("rain-fix.log");
        std::fs::File::create(path).ok().map(std::sync::Mutex::new)
    });
    if let Some(f) = log {
        let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let _ = writeln!(f.lock().unwrap(), "[{:02}:{:02}:{:02} UTC] {t}", s / 3600 % 24, s / 60 % 60, s % 60);
    }
}

fn run() {
    say(concat!("rain fix ", env!("CARGO_PKG_VERSION"), " loaded"));
    if matches!(std::env::var("LARP_RAIN_FIX").as_deref().map(str::trim), Ok("0" | "off" | "false")) {
        say("left out: LARP_RAIN_FIX=0");
        return;
    }
    // The fork may load mods before the game is mapped: look for it for up to 5 minutes.
    let mut d = None;
    for _ in 0..150 {
        d = find_game();
        if d.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    let Some(d) = d else {
        say("the game (build 1.0.2.1) was not found in this process; nothing changed");
        return;
    };
    say(&format!("found the game (moved by {d:#x}); waiting for its weather"));
    // A half-loaded table looks like another layout for a moment: warn only if it stays so.
    let mut odd = 0;
    loop {
        match repair(d) {
            Some(n) => {
                odd = 0;
                if n > 0 {
                    say(&format!("{n} weather fields mended: rainy types rain, thunder rains"));
                }
            }
            None => {
                odd += 1;
                if odd == 30 {
                    say("a base rainy preset does not rain: not build 1.0.2.1's layout, nothing changed");
                }
            }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

#[no_mangle]
#[allow(non_snake_case)]
extern "system" fn DllMain(module: HMODULE, reason: u32, _: *mut core::ffi::c_void) -> i32 {
    if reason == DLL_PROCESS_ATTACH {
        let _ = MODULE.set(module as usize);
        // Nothing more under the loader lock: the work is on its own thread.
        let _ = std::thread::Builder::new().name("rain-fix".into()).spawn(run);
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dry_rainy_types_take_their_base_preset_once() {
        let kind = |i: u64| Some(match i { 8 | 17 | 19 => 0x54a6_9840, 18 => 0x36a8_3d84, _ => 0 });
        let preset = |i: u64| i * 100;
        let rain = |p: u64| match p { 800 | 1900 => 0.6, _ => 0.0 };
        assert_eq!(plan(20, kind, preset, rain), Some(vec![(17, 800)]));
        let after = |p: u64| if p == 1700 { 0.6 } else { rain(p) };
        assert_eq!(plan(20, kind, |i| if i == 17 { 800 } else { preset(i) }, after), Some(vec![]));
    }

    #[test]
    fn a_dry_base_preset_changes_nothing() {
        assert_eq!(plan(20, |i| (i == 17).then_some(0x54a6_9840), |i| i * 100, |_| 0.0), None);
    }

    #[test]
    fn thunder_rains_like_the_thunderstorm() {
        assert_eq!(rainy_base(0xb677_829f), Some(10));
        assert_eq!(rainy_base(0x606d_fa69), Some(10));
        assert_eq!(rainy_base(0x320d_0951), None); // hurricane: rains already
        assert_eq!(particles(0x606d_fa69, NO_PARTICLES), Some(STORM_PARTICLES));
        assert_eq!(particles(0xb677_829f, 0x2f81_3006), None); // has a shower's particles
        assert_eq!(particles(0x54a6_9840, NO_PARTICLES), None);
    }

    #[test]
    fn no_game_here_and_bad_addresses_dont_fault() {
        assert_eq!(read::<8>(0x10), None);
        assert_eq!(find_game(), None); // the test binary is not the game
        assert_eq!(repair(0), None);
    }
}
