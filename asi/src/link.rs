use crate::game::*;
use crate::{log, songs};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
use windows_sys::Win32::System::Threading::WaitForSingleObject;

static STOP: AtomicBool = AtomicBool::new(false);
/// Continuity window for brief gaps between game audio callbacks.
const GRACE: Duration = Duration::from_secs(5);
static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

pub fn start(settings: String, custom_icon_ready: bool) {
    let mut t = match THREAD.lock() { Ok(t) => t, Err(_) => return };
    if t.is_some() { return; }
    STOP.store(false, Ordering::SeqCst);
    match std::thread::Builder::new().name("vi_radio link".into()).spawn(move || run(settings, custom_icon_ready)) {
        Ok(h) => { *t = Some(h); log("link: thread started"); }
        Err(e) => log(&format!("link: thread spawn failed: {e}")),
    }
}

/// Stop the DLL's threads before an unload: the start-up thread (it may still be waiting for the game, see
/// lib.rs wait_ready), the beat thread (beat.rs) and the link thread; waits up to 10 s / 5 s. 0 = both gone, 1 = something still runs (do not
/// unload then).
#[no_mangle]
pub unsafe extern "system" fn vi_link_stop(_: *const u64) -> u32 {
    crate::QUIT.store(true, Ordering::SeqCst);
    let t0 = Instant::now();
    while crate::RUNNING.load(Ordering::SeqCst) {
        if t0.elapsed() > Duration::from_secs(10) { log("link: start-up thread did not stop within 10 s"); return 1; }
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_millis(100)); // its last instructions after clearing RUNNING
    if !crate::pad::stop() { return 1; }
    if !crate::beat::stop() { return 1; }
    STOP.store(true, Ordering::SeqCst);
    // The link thread can start the pad thread before it exits. A timed-out thread is
    // handed back and still runs: then no unload. Checked after the link thread is gone, here and on a retry
    let h = match THREAD.lock() { Ok(mut t) => t.take(), Err(_) => return 1 };
    let Some(h) = h else { return if crate::pad::stop() { 0 } else { 1 } };
    use std::os::windows::io::AsRawHandle;
    if WaitForSingleObject(h.as_raw_handle() as _, 5000) != WAIT_OBJECT_0 {
        log("link: thread did not stop within 5 s");
        if let Ok(mut t) = THREAD.lock() { *t = Some(h); }
        return 1;
    }
    let _ = h.join();
    log("link: thread stopped");
    if crate::pad::stop() { 0 } else { 1 }
}

/// DllMain detach: by now the thread must be gone (inject.py unload calls vi_link_stop first).
pub fn on_detach() {
    STOP.store(true, Ordering::SeqCst);
    if let Ok(t) = THREAD.try_lock() {
        if t.is_some() { log("link: WARNING: unloading while the link thread runs (vi_link_stop was not called)"); }
    }
}

/// The game ran wave players of our station this long ago at most: some receiver is playing it.
const GAME_PLAYS_WINDOW_MS: u64 = 600;
static HITS_SEEN: AtomicU64 = AtomicU64::new(0);
static HITS_AT_MS: AtomicU64 = AtomicU64::new(0); // 0 = never
static GAME_PLAYS: AtomicBool = AtomicBool::new(false);
/// soundcloud_radio.toml `world_radios` (default false): the game playing our station anywhere counts too, not only the
/// player's own radio. Off, a radio elsewhere (a shop, another car) plays silence: SoundCloud does not run on unheard for
/// it (a mission's 21 s of such plays, each 38 s or more after the player's car had stopped playing the station, moved a
/// song on by 36 s, 2026-12-12).
static WORLD_RADIOS: AtomicBool = AtomicBool::new(false);
/// uptime_ms when the game's playing of our station last counted as the player's own radio (0 = never): set while the
/// player's radio plays it, then kept up for as long as the game goes on playing it with no break over OWN_GAP_MS (the
/// car the player got out of, still running; a cutscene). Out of the car the radio flag is 0 and, in the first tick, the
/// station is no longer current while the flag is still 1 (log 95789, 96544, 96963), so the player's radio alone can't
/// tell. Once the game has stopped for longer, a radio it plays later is not the player's. Written by tick() only.
static OWN_AT_MS: AtomicU64 = AtomicU64::new(0);
/// The longest break in the game's playing that still continues the player's own radio: GRACE (past it, SoundCloud has
/// been paused anyway).
const OWN_GAP_MS: u64 = GRACE.as_millis() as u64;

/// uptime_ms of the last tick(): the time since then was not looked at.
static TICK_AT_MS: AtomicU64 = AtomicU64::new(0);

/// The own-radio time (OWN_AT_MS) after this check: now while the player's radio plays our station, or while the game
/// plays it and the own radio has not run out. Not while the player's radio is on another station (`other`): the wheel
/// passing ours plays it too, and must not keep the own radio going; a moment of it (a car exit's first tick) can't end
/// it either, only OWN_GAP_MS of it. Pure: tick() stores it, want_now() only uses it.
fn own_credit(by_radio: bool, other: bool, plays: bool, at_ms: u64, prev_ms: u64, now_ms: u64) -> u64 {
    if by_radio || (plays && !other && own_alive(at_ms, prev_ms, now_ms)) { now_ms } else { at_ms }
}
/// Within OWN_GAP_MS, or kept up at the last tick (prev_ms): a tick held up by SoundCloud (its accessibility tree, the
/// media session) is no break in the game's playing.
fn own_alive(at_ms: u64, prev_ms: u64, now_ms: u64) -> bool {
    at_ms != 0 && (at_ms == prev_ms || now_ms.saturating_sub(at_ms) <= OWN_GAP_MS)
}
/// The game playing our station counts: it is the player's own radio, or world_radios lets any radio count.
fn game_counts(plays: bool, own: bool, world: bool) -> bool { plays && (own || world) }

fn uptime_ms() -> u64 {
    static T0: OnceLock<Instant> = OnceLock::new();
    T0.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1
}

/// The game is running wave players of our station (inject.rs counts one hit for each, every mixer tick), so some
/// receiver is playing it: the player's car radio, the headphones or a world radio, wherever the player is. The game
/// creates the station's streams only for a receiver that is tuned to it, powered and within hearing, and the count
/// stood still while nothing played it (soundcloud_radio.log of a session that tuned away: the same hits 45 s apart). The
/// radio object's current station (+0xF60) is only the player's own radio: a world radio never sets it. Called from the
/// link thread only.
fn game_plays_us() -> bool {
    let hits = crate::inject::HITS.load(Ordering::Relaxed);
    let now = uptime_ms();
    if HITS_SEEN.swap(hits, Ordering::Relaxed) != hits { HITS_AT_MS.store(now, Ordering::Relaxed); }
    let at = HITS_AT_MS.load(Ordering::Relaxed);
    let plays = at != 0 && now - at < GAME_PLAYS_WINDOW_MS;
    if GAME_PLAYS.swap(plays, Ordering::Relaxed) != plays {
        log(&format!("link: the game {} our station (wave player hits {hits})", if plays { "plays" } else { "stopped playing" }));
    }
    plays
}


/// Return whether to play audio and whether the player's own radio is tuned to us.
fn station_state() -> (bool, bool) {
    let image = crate::image_base();
    let r = if image != 0 { radio_object(image) } else { 0 };
    let clone = crate::setup::CLONE.load(Ordering::Relaxed);
    // The player's car radio, driver or passenger (current_station alone is 0 for a passenger).
    let (cur, on) = if r != 0 { (unsafe { player_station(image, r) }, radio_on(r)) } else { (0, false) };
    let by_radio = clone != 0 && cur == clone && on;
    let plays = clone != 0 && game_plays_us();
    let other = on && cur != 0 && cur != clone;
    let (now, prev) = (uptime_ms(), TICK_AT_MS.load(Ordering::Relaxed));
    let own_at = own_credit(by_radio, other, plays, OWN_AT_MS.load(Ordering::Relaxed), prev, now);
    OWN_AT_MS.store(own_at, Ordering::Relaxed);
    TICK_AT_MS.store(now, Ordering::Relaxed);
    let own = plays && own_alive(own_at, prev, now);
    let by_game = game_counts(plays, own, WORLD_RADIOS.load(Ordering::Relaxed));
    (by_radio || by_game, by_radio)
}
/// `key = true` / `key = false` (any spacing and case, `#` comments) in soundcloud_radio.toml; None = not set.
pub(crate) fn toml_bool(toml: &str, key: &str) -> Option<bool> {
    match toml_value(toml, key)?.as_str() { "true" => Some(true), "false" => Some(false), _ => None }
}

/// A number setting (`volume_db = -5`); last line wins.
fn toml_num(toml: &str, key: &str) -> Option<f64> {
    toml_value(toml, key)?.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// The value of `key = value` (comments and whitespace dropped, lowercase; the last line with the key wins).
fn toml_value(toml: &str, key: &str) -> Option<String> {
    toml.lines().rev().find_map(|l| {
        let l: String = l.split('#').next().unwrap_or("").chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_lowercase();
        l.strip_prefix(&format!("{}=", key.to_ascii_lowercase())).map(str::to_string)
    })
}

use std::io::{self, Read, Write};
use std::process::{Command, Stdio, ChildStdout};
use std::os::windows::io::AsRawHandle;
use std::sync::atomic::AtomicU32;
use windows_sys::Win32::System::Pipes::PeekNamedPipe;
use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
use windows_sys::Win32::Foundation::CloseHandle;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

static ROOT: AtomicU32 = AtomicU32::new(0);
pub fn player_root() -> Option<u32> {
    let pid = ROOT.load(Ordering::Acquire);
    (pid != 0).then_some(pid)
}

fn family(root: u32, table: &[(u32,u32)]) -> Vec<u32> {
    let mut ids = vec![root];
    loop {
        let before = ids.len();
        for &(id,parent) in table {
            if id != 0 && ids.contains(&parent) && !ids.contains(&id) { ids.push(id); }
        }
        if ids.len() == before { return ids; }
    }
}

pub fn player_pids() -> Vec<u32> {
    let Some(pid) = player_root() else { return vec![]; };
    let mut table = vec![];
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap as isize == -1 { return vec![]; }
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snap,&mut e);
        while more != 0 {
            table.push((e.th32ProcessID,e.th32ParentProcessID));
            more = Process32NextW(snap,&mut e);
        }
        CloseHandle(snap);
    }
    family(pid, &table)
}

fn label(s: &str) -> String {
    s.chars().filter(|c| !c.is_control() && *c != '~').take(180).collect::<String>().trim().to_owned()
}

struct Info {
    playing: bool,
    artwork: bool,
    track: String,
    pending: Vec<u8>,
}
const MAX_PLAYER_EVENT: usize = crate::art::HEX_LEN + 4096;

impl Info {
    fn event(&mut self, line: &[u8]) {
        let Ok(obj) = serde_json::from_slice::<serde_json::Value>(line) else { return; };
        let field = |key: &str| obj.get(key).and_then(serde_json::Value::as_str).unwrap_or("");
        match field("kind") {
            // Written by the native host, never forwarded from web messages.
            "engine" => {
                if let Some(pid) = obj["pid"].as_u64().and_then(|v| u32::try_from(v).ok()) {
                    if pid > 0 && pid != std::process::id() {
                        ROOT.store(pid,Ordering::Release);
                        log(&format!("player: WebView2 pid {pid}"));
                    }
                }
            }
            "state" => self.playing = obj["playing"].as_bool().unwrap_or(false),
            "track" => {
                let t = label(field("title"));
                let a = label(field("artist"));
                self.track = field("id").to_owned();
                unsafe { songs::set_song(if t.is_empty() { "SoundCloud" } else { &t }, &a); }
                crate::icon::show_art(None);
            }
            "cover_rgba" if self.artwork && !self.track.is_empty() && field("id") == self.track.as_str() => {
                if let Some(pixels) = crate::art::cover_pixels(field("hex")) {
                    crate::icon::show_art(Some((crate::art::hash(&pixels), pixels)));
                }
            }
            "error" => log(&format!("player: {}",label(field("message")))),
            "ready" => log("player: widget ready"),
            _ => {}
        }
    }
    // Read only data already in the pipe. A stalled or offline web player
    // must not stall station selection or controller handling.
    fn read_events(&mut self, pipe: &mut ChildStdout) -> io::Result<()> {
        let mut buf = [0u8;8192];
        for _ in 0..48 {
            let mut have = 0u32;
            let ok = unsafe { PeekNamedPipe(pipe.as_raw_handle() as _, std::ptr::null_mut(),
                0, std::ptr::null_mut(), &mut have, std::ptr::null_mut()) };
            if ok == 0 { return Err(io::Error::last_os_error()); }
            if have == 0 { break; }
            let n = (have as usize).min(buf.len());
            let got = pipe.read(&mut buf[..n])?;
            if got == 0 { break; }
            for part in buf[..got].split_inclusive(|&byte| byte == b'\n') {
                if self.pending.len() + part.len() > MAX_PLAYER_EVENT {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "oversize player event"));
                }
                self.pending.extend_from_slice(part);
                if part.last() == Some(&b'\n') {
                    let mut line = std::mem::take(&mut self.pending);
                    self.event(&line);
                    line.clear();
                    self.pending = line;
                }
            }
        }
        Ok(())
    }
}

fn run(toml: String, custom_icon_ready: bool) {
    let initialized = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    if initialized.is_err() { log("player: COM failed"); return; }
    let _ = crate::inject::TRIM.set(toml_num(&toml, "volume_db").unwrap_or(-5.0).clamp(-25.0,3.0) as f32);
    WORLD_RADIOS.store(toml_bool(&toml,"world_radios").unwrap_or(false), Ordering::Relaxed);
    crate::pad::start(
        toml_bool(&toml, "controller_skip").unwrap_or(true),
        toml_bool(&toml, "keyboard_skip").unwrap_or(true),
    );
    if let Err(e) = session(custom_icon_ready && toml_bool(&toml,"album_art").unwrap_or(true)) {
        log(&format!("CloudPlayer connection: {e}"));
    }
    ROOT.store(0,Ordering::Release);
    crate::dance::MUSIC.store(false,Ordering::Relaxed);
    crate::pad::stop();
    unsafe { CoUninitialize(); }
}

fn session(artwork: bool) -> io::Result<()> {
    let dir = crate::our_dir().join("CloudPlayer");
    let mut child = Command::new(dir.join("CloudPlayer.exe")).current_dir(dir)
        .arg("--radio").arg(std::process::id().to_string())
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;

    log(&format!("player: started pid {}",child.id()));
    let mut input = child.stdin.take().unwrap();
    let mut output = child.stdout.take().unwrap();
    let mut info = Info { playing:false,artwork,track:String::new(),pending:vec![] };
    let mut mixer = crate::inject::Output::default();
    let mut next = Instant::now();
    let mut ready = false;
    let mut sent = "";
    let mut since = Instant::now();
    let result = (|| -> io::Result<()> {
        if artwork { writeln!(input,"art")?; }
        while !STOP.load(Ordering::Acquire) {
            if let Some(rc) = child.try_wait()? {
                log(&format!("player exited: {rc}")); break;
            }
            info.read_events(&mut output)?;
            let (want, player_tuned) = station_state();
            let available = crate::inject::installed() && crate::beat::available();
            if want && available && Instant::now() >= next {
                ready = mixer.prepare();
                next = Instant::now()+Duration::from_millis(if ready { 850 } else { 190 });
            }
            if !want || !available { ready = false; next = Instant::now(); }
            let state = if !want { "off" } else if ready { "live" } else { "arm" };
            if state != sent {
                log(&format!("player: {state}"));
                crate::inject::route(ready);
                writeln!(input,"{state}")?;
                sent = state;
                since = Instant::now();
            }
            if sent == "arm" && since.elapsed().as_secs() >= 10 {
                log(&format!("waiting for audio: hook={} loopback={} (check mixer mute and widget)",
                    crate::inject::installed(),crate::beat::available()));
                since = Instant::now();
            }
            crate::dance::MUSIC.store(ready && info.playing,Ordering::Relaxed);
            crate::pad::set_keyboard_live(ready && player_tuned);
            for action in crate::pad::take(ready, player_tuned) {
                let command = match action {
                    crate::pad::Skip::Next => "next",
                    crate::pad::Skip::Previous => "prev",
                };
                writeln!(input, "{command}")?;
            }
            std::thread::sleep(Duration::from_millis(70));
        }
        Ok(())
    })();
    crate::pad::set_keyboard_live(false);
    crate::inject::route(false);
    ROOT.store(0,Ordering::Release);
    let _ = writeln!(input,"off");
    std::thread::sleep(Duration::from_millis(300));
    drop(mixer);
    let _ = writeln!(input,"quit");
    drop(input);
    drop(output);
    result
}

#[cfg(test)]
mod cloud_tests {
    use super::*;
    #[test] fn tree_is_scoped() {
        assert_eq!(family(24,&[(50,40),(40,24),(41,2),(24,3),(18,41)]),[24,40,50]);
    }
    #[test] fn labels_are_single_lines() {
        assert_eq!(label(" ~g~\0Муз\nыка "),"gМузыка");
    }
    #[test] fn world_is_opt_in() {
        assert!(!game_counts(true,false,false));
        assert!(game_counts(true,false,true));
        assert!(!game_counts(false,true,true));
    }
}
