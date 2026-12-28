// Copyright (C) 2026 the Serene Shell authors
// SPDX-License-Identifier: AGPL-3.0-only

//! What the computer is doing, read once a second away from the window's thread.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::time::Instant;

use sysinfo::{
    CpuRefreshKind, Disks, MemoryRefreshKind, Networks, ProcessRefreshKind, ProcessesToUpdate,
    RefreshKind, System, UpdateKind,
};

/// How many samples a graph shows: a minute.
pub const POINTS: usize = 60;

/// One running program.
#[derive(Clone, Debug, PartialEq)]
pub struct Proc {
    pub pid: u32,
    pub name: String,
    pub exe: Option<PathBuf>,
    /// Percent of the whole processor.
    pub cpu: f32,
    pub memory: u64,
    /// Bytes read and written a second.
    pub disk: u64,
}

/// The programs of one name, as the list shows them: a browser is one line, not thirty.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub name: String,
    pub cpu: f32,
    pub memory: u64,
    pub disk: u64,
    pub procs: Vec<Proc>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Name,
    Cpu,
    Memory,
    Disk,
}

/// One reading.
#[derive(Clone, Debug, Default)]
pub struct Sample {
    pub procs: Vec<Proc>,
    pub cpu: f32,
    pub cpu_name: String,
    pub cores: usize,
    pub threads: usize,
    pub mhz: u64,
    pub memory_used: u64,
    pub memory_total: u64,
    /// Bytes a second, over all drives.
    pub disk: u64,
    pub down: u64,
    pub up: u64,
    /// Name, used, total.
    pub drives: Vec<(String, u64, u64)>,
    pub uptime: u64,
}

pub struct Reader {
    system: System,
    networks: Networks,
    disks: Disks,
    last: Instant,
    turn: u32,
}

impl Reader {
    pub fn new() -> Self {
        Self {
            system: System::new_with_specifics(
                RefreshKind::new()
                    .with_cpu(CpuRefreshKind::everything())
                    .with_memory(MemoryRefreshKind::new().with_ram()),
            ),
            networks: Networks::new_with_refreshed_list(),
            disks: Disks::new_with_refreshed_list(),
            last: Instant::now(),
            turn: 0,
        }
    }

    pub fn read(&mut self) -> Sample {
        let seconds = self.last.elapsed().as_secs_f64().max(0.2);
        self.last = Instant::now();
        self.system.refresh_cpu_usage();
        self.system.refresh_memory_specifics(MemoryRefreshKind::new().with_ram());
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            ProcessRefreshKind::new()
                .with_cpu()
                .with_memory()
                .with_disk_usage()
                .with_exe(UpdateKind::OnlyIfNotSet),
        );
        self.networks.refresh();
        if self.turn.is_multiple_of(15) {
            self.disks.refresh();
        }
        self.turn = self.turn.wrapping_add(1);
        let threads = self.system.cpus().len().max(1);
        let rate = |bytes: u64| (bytes as f64 / seconds) as u64;
        let procs: Vec<Proc> = self
            .system
            .processes()
            .values()
            // On Linux a thread is listed too.
            .filter(|p| p.thread_kind().is_none() && p.pid().as_u32() != 0)
            .map(|p| {
                let io = p.disk_usage();
                Proc {
                    pid: p.pid().as_u32(),
                    name: p.name().to_string_lossy().into_owned(),
                    exe: p.exe().map(PathBuf::from),
                    cpu: p.cpu_usage() / threads as f32,
                    memory: p.memory(),
                    disk: rate(io.read_bytes + io.written_bytes),
                }
            })
            .collect();
        let (mut down, mut up) = (0, 0);
        for (_, net) in &self.networks {
            down += net.received();
            up += net.transmitted();
        }
        let first = self.system.cpus().first();
        Sample {
            disk: procs.iter().map(|p| p.disk).sum(),
            cpu: self.system.global_cpu_usage(),
            cpu_name: first.map(|c| c.brand().trim().to_owned()).unwrap_or_default(),
            cores: self.system.physical_core_count().unwrap_or(threads),
            threads,
            mhz: first.map_or(0, sysinfo::Cpu::frequency),
            memory_used: self.system.used_memory(),
            memory_total: self.system.total_memory(),
            down: rate(down),
            up: rate(up),
            drives: self
                .disks
                .iter()
                .map(|d| {
                    let name = d.mount_point().to_string_lossy().trim_end_matches('\\').to_owned();
                    (name, d.total_space() - d.available_space().min(d.total_space()), d.total_space())
                })
                .collect(),
            uptime: System::uptime(),
            procs,
        }
    }
}

/// The last minute of one value.
#[derive(Clone, Debug, Default)]
pub struct History(VecDeque<f32>);

impl History {
    pub fn push(&mut self, value: f32) {
        if self.0.len() == POINTS {
            self.0.pop_front();
        }
        self.0.push_back(value);
    }

    /// From 0 to 1 against `top`, or against the highest value when that is not given; the newest last.
    pub fn scaled(&self, top: Option<f32>) -> Vec<f32> {
        let top = top.unwrap_or_else(|| self.0.iter().copied().fold(1., f32::max));
        self.0.iter().map(|v| (v / top).clamp(0., 1.)).collect()
    }
}

/// The lines of the list: programs of one name together, those that match `filter`, sorted.
pub fn groups(procs: &[Proc], filter: &str, by: Column, descending: bool) -> Vec<Group> {
    let filter = filter.trim().to_lowercase();
    let mut found: HashMap<String, Group> = HashMap::new();
    for p in procs {
        let name = shown_name(&p.name);
        if !filter.is_empty()
            && !name.to_lowercase().contains(&filter)
            && p.pid.to_string() != filter
        {
            continue;
        }
        let group = found.entry(name.to_lowercase()).or_insert_with(|| Group {
            name: name.to_owned(),
            cpu: 0.,
            memory: 0,
            disk: 0,
            procs: vec![],
        });
        group.cpu += p.cpu;
        group.memory += p.memory;
        group.disk += p.disk;
        group.procs.push(p.clone());
    }
    let mut out: Vec<Group> = found.into_values().collect();
    for group in &mut out {
        group.procs.sort_by_key(|p| (std::cmp::Reverse(p.memory), p.pid));
    }
    out.sort_by(|a, b| {
        let names = || a.name.to_lowercase().cmp(&b.name.to_lowercase());
        let order = match by {
            Column::Name => names(),
            Column::Cpu => a.cpu.total_cmp(&b.cpu),
            Column::Memory => a.memory.cmp(&b.memory),
            Column::Disk => a.disk.cmp(&b.disk),
        };
        let order = if descending { order.reverse() } else { order };
        order.then_with(names)
    });
    out
}

/// "chrome.exe" is chrome to whoever reads the list.
pub fn shown_name(name: &str) -> &str {
    match name.len().checked_sub(4).and_then(|at| name.split_at_checked(at)) {
        Some((stem, ext)) if ext.eq_ignore_ascii_case(".exe") && !stem.is_empty() => stem,
        _ => name,
    }
}

pub fn bytes(n: u64) -> String {
    let n = n as f64;
    const K: f64 = 1024.;
    if n >= K * K * K {
        format!("{:.1} GB", n / K / K / K)
    } else if n >= K * K * 10. {
        format!("{:.0} MB", n / K / K)
    } else if n >= K * K {
        format!("{:.1} MB", n / K / K)
    } else {
        format!("{:.0} KB", n / K)
    }
}

pub fn per_second(n: u64) -> String {
    if n < 1024 { "0 KB/s".to_owned() } else { format!("{}/s", bytes(n)) }
}

pub fn uptime(seconds: u64) -> String {
    let (days, hours, minutes) = (seconds / 86400, seconds / 3600 % 24, seconds / 60 % 60);
    if days > 0 { format!("{days} d {hours} h {minutes} min") } else { format!("{hours} h {minutes} min") }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proc(pid: u32, name: &str, cpu: f32, memory: u64) -> Proc {
        Proc { pid, name: name.into(), exe: None, cpu, memory, disk: 0 }
    }

    #[test]
    fn programs_of_one_name_are_one_line_with_their_sum() {
        let procs = [proc(1, "chrome.exe", 2., 100), proc(2, "Chrome.EXE", 3., 50), proc(3, "game.exe", 40., 900)];
        let got = groups(&procs, "", Column::Memory, true);
        assert_eq!(got.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["game", "chrome"]);
        assert_eq!((got[1].cpu, got[1].memory, got[1].procs.len()), (5., 150, 2));
        assert_eq!(got[1].procs[0].pid, 1, "the biggest first");
    }

    #[test]
    fn the_filter_takes_part_of_a_name_or_a_pid() {
        let procs = [proc(71, "chrome.exe", 0., 0), proc(8, "game.exe", 0., 0)];
        assert_eq!(groups(&procs, " CHR ", Column::Name, false).len(), 1);
        assert_eq!(groups(&procs, "8", Column::Name, false)[0].name, "game");
        assert!(groups(&procs, "zzz", Column::Name, false).is_empty());
    }

    #[test]
    fn a_graph_keeps_a_minute_and_stays_in_its_frame() {
        let mut h = History::default();
        for i in 0..100 {
            h.push(i as f32);
        }
        let s = h.scaled(Some(50.));
        assert_eq!(s.len(), POINTS);
        assert!(s.iter().all(|v| (0. ..=1.).contains(v)));
        assert_eq!(h.scaled(None).last(), Some(&1.));
    }

    #[test]
    fn sizes_and_names_read_well() {
        assert_eq!(bytes(1536 * 1024 * 1024), "1.5 GB");
        assert_eq!(bytes(300 * 1024 * 1024), "300 MB");
        assert_eq!(per_second(10), "0 KB/s");
        assert_eq!(shown_name(".exe"), ".exe");
        assert_eq!(shown_name("é"), "é");
        assert_eq!(uptime(90_061), "1 d 1 h 1 min");
    }
}
