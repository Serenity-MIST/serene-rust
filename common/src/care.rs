//! What makes this PC slow or fills its disk: measured, weighed, and the part of it that can be put right without asking about files.
//! The page "PC care" of Settings shows it. `findings` holds the rules and needs no Windows call.
use crate::{calm, eco, files, health, launch, power_mode, startup, storage};
use std::{collections::{BTreeMap, HashSet}, path::PathBuf, thread, time::{Duration, Instant}};
use windows_sys::Win32::{
    Foundation::CloseHandle,
    Storage::FileSystem::GetDiskFreeSpaceExW,
    System::{SystemInformation::{GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX}, Threading::{BELOW_NORMAL_PRIORITY_CLASS, IDLE_PRIORITY_CLASS, GetPriorityClass, SetPriorityClass}},
};

const GB: u64 = 1 << 30;
/// A program that takes this share of the whole processor, in percent, is felt.
const BUSY: u32 = 12;
/// Files that lie in Downloads this long are likely forgotten.
const OLD: Duration = Duration::from_secs(90 * 86_400);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Program {
    /// As its exe is written, without ".exe".
    pub name: String,
    /// Percent of the whole processor.
    pub cpu: u32,
    pub memory: u64,
    /// A part of Windows, of Serene, or one that keeps sound and calls smooth: never slowed.
    pub keep: bool,
    /// It has a window: somebody may be waiting for it.
    pub window: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub programs: Vec<Program>,
    /// Percent of the memory in use.
    pub memory: u32,
    pub startup: usize,
    pub days: u64,
    /// Windows runs in "best power efficiency" though the PC is on mains.
    pub saving: bool,
    pub hard_disk: bool,
    pub free: u64,
    pub total: u64,
    pub temp: u64,
    pub downloads: u64,
    pub old_windows: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Finding {
    /// `calm`: it works in the background and can be slowed.
    Busy { name: String, percent: u32, calm: bool },
    Memory { percent: u32, most: Vec<(String, u64)> },
    Startup(usize),
    Days(u64),
    Saving,
    HardDisk,
    Full { free: u64, total: u64 },
    Temp(u64),
    Downloads(u64),
    OldWindows,
}

impl Finding {
    /// Something `fix` does.
    pub fn fixable(&self) -> bool { matches!(self, Finding::Busy { calm: true, .. } | Finding::Saving | Finding::Temp(_)) }
    pub fn about_disk(&self) -> bool { matches!(self, Finding::Full { .. } | Finding::Temp(_) | Finding::Downloads(_) | Finding::OldWindows) }
}

/// What of the facts is worth saying, the worst of each kind first.
pub fn findings(f: &Facts) -> Vec<Finding> {
    let mut out = vec![];
    let mut busy: Vec<&Program> = f.programs.iter().filter(|p| p.cpu >= BUSY).collect();
    busy.sort_by_key(|p| std::cmp::Reverse(p.cpu));
    out.extend(busy.into_iter().take(3).map(|p| Finding::Busy { name: p.name.clone(), percent: p.cpu, calm: !p.keep && !p.window }));
    if f.memory >= 85 {
        let mut most: Vec<&Program> = f.programs.iter().filter(|p| !p.keep).collect();
        most.sort_by_key(|p| std::cmp::Reverse(p.memory));
        out.push(Finding::Memory { percent: f.memory, most: most.into_iter().take(3).map(|p| (p.name.clone(), p.memory)).collect() });
    }
    if f.saving { out.push(Finding::Saving); }
    if f.startup >= 8 { out.push(Finding::Startup(f.startup)); }
    if f.days >= 14 { out.push(Finding::Days(f.days)); }
    if f.hard_disk { out.push(Finding::HardDisk); }
    let low = f.total > 0 && (f.free < 15 * GB || f.free < f.total / 10);
    if low { out.push(Finding::Full { free: f.free, total: f.total }); }
    if f.temp >= if low { GB / 10 } else { GB } { out.push(Finding::Temp(f.temp)); }
    if f.downloads >= if low { GB / 2 } else { 5 * GB } { out.push(Finding::Downloads(f.downloads)); }
    if f.old_windows { out.push(Finding::OldWindows); }
    out
}

/// Parts of Windows beside those `eco` leaves alone.
const WINDOWS: &[&str] = &["memory compression", "secure system", "system interrupts", "explorer.exe", "searchindexer.exe", "tiworker.exe", "trustedinstaller.exe", "wmiprvse.exe",
    "mpdefendercoreservice.exe", "nissrv.exe", "sihost.exe", "ctfmon.exe", "taskhostw.exe", "runtimebroker.exe", "spoolsv.exe", "vmmem", "vmmemwsl", "ntoskrnl.exe", "conhost.exe", "startmenuexperiencehost.exe", "textinputhost.exe"];

fn keeps(name: &str) -> bool {
    let n = name.to_lowercase();
    n.starts_with("serene") || eco::KEEP.contains(&n.as_str()) || WINDOWS.contains(&n.as_str())
}

/// The processes at two moments, as programs: a browser is many processes. `whole`: the time all cores had between them, in 100 ns.
fn programs(before: &[health::Process], now: &[health::Process], windows: &HashSet<u32>, whole: u64) -> Vec<Program> {
    let mut all: BTreeMap<String, (Program, u64)> = BTreeMap::new();
    for p in now.iter().filter(|p| p.pid != 0) {
        let used = before.iter().find(|b| b.pid == p.pid && b.name == p.name).map_or(0, |b| p.cpu.saturating_sub(b.cpu));
        let (one, cpu) = all.entry(p.name.to_lowercase()).or_insert_with(|| {
            let bare = if p.name.to_lowercase().ends_with(".exe") { &p.name[..p.name.len() - 4] } else { &p.name };
            (Program { name: bare.into(), keep: keeps(&p.name), ..Default::default() }, 0)
        });
        *cpu += used;
        one.memory += p.memory;
        one.window |= windows.contains(&p.pid);
    }
    all.into_values().map(|(p, cpu)| Program { cpu: (cpu * 100 / whole.max(1)).min(100) as u32, ..p }).collect()
}

fn system_drive() -> char { launch::windows_dir().chars().next().unwrap_or('C') }

/// Measures; takes a few seconds, more when the folders are large: from a thread. `quick` is called with what is known before those.
pub fn look(quick: impl FnOnce(&Facts)) -> Facts {
    let (before, at) = (health::processes(), Instant::now());
    thread::sleep(Duration::from_secs(3));
    let now = health::processes();
    let cores = thread::available_parallelism().map_or(1, |n| n.get()) as u64;
    let whole = at.elapsed().as_nanos() as u64 / 100 * cores;
    let windows: HashSet<u32> = calm::windows().into_keys().collect();
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    let memory = if unsafe { GlobalMemoryStatusEx(&mut m) } != 0 { m.dwMemoryLoad } else { 0 };
    let drive = system_drive();
    let (mut free, mut total) = (0, 0);
    let root: Vec<u16> = format!("{drive}:\\").encode_utf16().chain([0]).collect();
    unsafe { GetDiskFreeSpaceExW(root.as_ptr(), &mut free, &mut total, std::ptr::null_mut()) };
    let mut f = Facts {
        programs: programs(&before, &now, &windows, whole), memory, startup: startup::count(), days: unsafe { GetTickCount64() } / 86_400_000,
        saving: on_mains() && power_mode::chosen() == Some(power_mode::Mode::Efficiency),
        hard_disk: storage::probe_volume(drive).is_ok_and(|p| p.media == storage::MediaKind::Hdd),
        free, total, old_windows: PathBuf::from(format!("{drive}:\\Windows.old")).is_dir(), ..Default::default()
    };
    quick(&f);
    f.temp = files::dir_bytes(&std::env::temp_dir(), files::TEMP_AGE);
    let downloads = launch::downloads_dir();
    if !downloads.is_empty() { f.downloads = files::dir_bytes(&PathBuf::from(downloads), OLD); }
    f
}

fn on_mains() -> bool {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    unsafe { GetSystemPowerStatus(&mut s) != 0 && s.ACLineStatus == 1 }
}

/// What `fix` did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fixed { pub freed: u64, pub calmed: usize, pub power: bool }

/// Does what no one has to be asked for: old temporary files go, busy background programs step back until they are started again,
/// and the power mode is Balanced instead of saving. Files of the user's own are never touched.
pub fn fix(found: &[Finding]) -> Fixed {
    let mut done = Fixed::default();
    let busy: HashSet<String> = found.iter().filter_map(|f| if let Finding::Busy { name, calm: true, .. } = f { Some(name.to_lowercase()) } else { None }).collect();
    if !busy.is_empty() {
        let windows = calm::windows();
        let all: Vec<(u32, String)> = health::processes().into_iter().map(|p| (p.pid, p.name.to_lowercase())).collect();
        for name in &busy {
            let of: Vec<u32> = all.iter().filter(|(_, n)| n.trim_end_matches(".exe") == name).map(|p| p.0).collect();
            // somebody opened its window since
            if keeps(name) || of.iter().any(|p| windows.contains_key(p)) { continue; }
            done.calmed += usize::from(of.into_iter().filter(|&p| step_back(p)).count() > 0);
        }
    }
    if found.contains(&Finding::Saving) { done.power = power_mode::set(power_mode::Mode::Balanced); }
    if found.iter().any(|f| matches!(f, Finding::Temp(_))) { done.freed = files::clean_dir(&std::env::temp_dir(), files::TEMP_AGE).0; }
    done
}

fn step_back(pid: u32) -> bool {
    let Some(h) = eco::open(pid) else { return false };
    eco::throttle(h, true);
    // below the others, not the last of all: what it does still ends
    let ok = unsafe { GetPriorityClass(h) == IDLE_PRIORITY_CLASS || SetPriorityClass(h, BELOW_NORMAL_PRIORITY_CLASS) != 0 };
    unsafe { CloseHandle(h) };
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    fn healthy() -> Facts { Facts { memory: 50, startup: 4, days: 2, free: 200 * GB, total: 500 * GB, ..Default::default() } }
    fn program(name: &str, cpu: u32) -> Program { Program { name: name.into(), cpu, ..Default::default() } }

    #[test]
    fn a_healthy_pc_has_nothing_to_say() {
        assert_eq!(findings(&healthy()), []);
        assert_eq!(findings(&Facts { programs: vec![program("quiet", BUSY - 1)], ..healthy() }), []);
        assert_eq!(findings(&Facts::default()), [], "a disk that could not be read is not a full one");
    }

    #[test]
    fn only_background_programs_are_calmed() {
        let mut p = vec![program("updater", 30), program("editor", 60), program("MsMpEng", 20)];
        (p[1].window, p[2].keep) = (true, true);
        let found = findings(&Facts { programs: p, ..healthy() });
        let busy = |name: &str, percent, calm| Finding::Busy { name: name.into(), percent, calm };
        assert_eq!(found, [busy("editor", 60, false), busy("updater", 30, true), busy("MsMpEng", 20, false)]);
        assert_eq!(found.iter().map(Finding::fixable).collect::<Vec<_>>(), [false, true, false]);
    }

    #[test]
    fn a_full_disk_makes_small_things_worth_saying() {
        let some = Facts { temp: GB / 2, downloads: GB, ..healthy() };
        assert_eq!(findings(&some), []);
        let full = findings(&Facts { free: 5 * GB, ..some });
        assert_eq!(full, [Finding::Full { free: 5 * GB, total: 500 * GB }, Finding::Temp(GB / 2), Finding::Downloads(GB)]);
        assert!(full.iter().all(Finding::about_disk));
    }

    #[test]
    fn the_processes_of_a_program_count_together() {
        let p = |pid, name: &str, cpu, memory| health::Process { pid, name: name.into(), cpu, memory };
        let before = [p(1, "Browser.exe", 0, 1), p(2, "browser.exe", 100, 1), p(9, "gone.exe", 5, 5)];
        let now = [p(0, "", 900, 0), p(1, "Browser.exe", 100, 10), p(2, "browser.exe", 200, 20), p(3, "browser.exe", 700, 30), p(4, "svchost.exe", 0, 1)];
        let all = programs(&before, &now, &HashSet::from([2]), 1000);
        assert_eq!(all.len(), 2);
        assert_eq!(all[0], Program { name: "Browser".into(), cpu: 20, memory: 60, keep: false, window: true }, "what a new process used before is not of this moment");
        assert!(all[1].keep);
    }
}
