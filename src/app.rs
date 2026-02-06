use std::collections::HashMap;
use std::time::Instant;

use crate::collector::sysinfo_collector::{ProcessInfo, SysinfoCollector};
use crate::data::{ProcessRow, ProcessSample, SlidingWindow, SortColumn, SortDirection};

pub struct App {
    pub sort_column: SortColumn,
    pub sort_direction: SortDirection,
    pub scroll_offset: usize,
    pub selected: Option<usize>,
    pub should_quit: bool,
    pub confirm_kill_all: Option<ConfirmKillAll>,
    pub search_mode: bool,
    pub search_query: String,
    collector: SysinfoCollector,
    windows: HashMap<u32, (String, SlidingWindow)>,
    net_data: HashMap<u32, (u64, u64)>,
    pinned_pid: Option<u32>,
    cached_rows: Vec<ProcessRow>,
}

pub struct ConfirmKillAll {
    pub label: String,
    pub count: usize,
    pub pids: Vec<u32>,
}

impl App {
    pub fn new() -> Self {
        Self {
            sort_column: SortColumn::Cpu,
            sort_direction: SortDirection::Descending,
            scroll_offset: 0,
            selected: None,
            should_quit: false,
            confirm_kill_all: None,
            search_mode: false,
            search_query: String::new(),
            collector: SysinfoCollector::new(),
            windows: HashMap::new(),
            net_data: HashMap::new(),
            pinned_pid: None,
            cached_rows: Vec::new(),
        }
    }

    pub fn tick(&mut self) {
        let processes = self.collector.refresh();
        self.merge_sysinfo(processes);
        self.recompute_rows();
    }

    pub fn rows(&self) -> &[ProcessRow] {
        &self.cached_rows
    }

    fn merge_sysinfo(&mut self, processes: HashMap<u32, ProcessInfo>) {
        let now = Instant::now();

        let alive_pids: std::collections::HashSet<u32> =
            processes.keys().copied().collect();

        self.windows.retain(|pid, _| alive_pids.contains(pid));

        for (pid, info) in processes {
            let (net_in, net_out) = self.net_data.get(&pid).copied().unwrap_or((0, 0));
            let sample = ProcessSample {
                timestamp: now,
                cpu_percent: info.cpu_percent,
                memory_bytes: info.memory_bytes,
                net_in_bytes_per_sec: net_in,
                net_out_bytes_per_sec: net_out,
            };

            let entry = self
                .windows
                .entry(pid)
                .or_insert_with(|| (info.name.clone(), SlidingWindow::new()));
            entry.0 = info.name;
            entry.1.push(sample);
        }
    }

    fn recompute_rows(&mut self) {
        let mut rows: Vec<ProcessRow> = self
            .windows
            .iter()
            .filter_map(|(pid, (name, window))| {
                let latest = window.latest()?;
                let avgs = window.averages();
                Some(ProcessRow {
                    pid: *pid,
                    name: name.clone(),
                    cpu_percent: latest.cpu_percent,
                    memory_bytes: latest.memory_bytes,
                    net_in_bytes_per_sec: latest.net_in_bytes_per_sec,
                    net_out_bytes_per_sec: latest.net_out_bytes_per_sec,
                    sort_averages: avgs,
                })
            })
            .collect();

        rows.sort_by(|a, b| {
            let cmp = match self.sort_column {
                SortColumn::Pid => a.pid.cmp(&b.pid),
                SortColumn::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                SortColumn::Cpu => a
                    .sort_averages
                    .cpu
                    .partial_cmp(&b.sort_averages.cpu)
                    .unwrap_or(std::cmp::Ordering::Equal),
                SortColumn::Mem => a
                    .sort_averages
                    .mem
                    .partial_cmp(&b.sort_averages.mem)
                    .unwrap_or(std::cmp::Ordering::Equal),
                SortColumn::NetIn => a
                    .sort_averages
                    .net_in
                    .partial_cmp(&b.sort_averages.net_in)
                    .unwrap_or(std::cmp::Ordering::Equal),
                SortColumn::NetOut => a
                    .sort_averages
                    .net_out
                    .partial_cmp(&b.sort_averages.net_out)
                    .unwrap_or(std::cmp::Ordering::Equal),
            };
            match self.sort_direction {
                SortDirection::Ascending => cmp,
                SortDirection::Descending => cmp.reverse(),
            }
        });

        // Filter by search query
        if !self.search_query.is_empty() {
            let query = self.search_query.to_lowercase();
            rows.retain(|r| r.name.to_lowercase().contains(&query));
        }

        // Pin selected process at its visual position
        if let (Some(sel_idx), Some(pid)) = (self.selected, self.pinned_pid) {
            if let Some(current_pos) = rows.iter().position(|r| r.pid == pid) {
                if sel_idx < rows.len() && current_pos != sel_idx {
                    let row = rows.remove(current_pos);
                    let insert_at = sel_idx.min(rows.len());
                    rows.insert(insert_at, row);
                }
            } else {
                // Process died — deselect
                self.selected = None;
                self.pinned_pid = None;
            }
        }

        // Clamp selection if rows shrunk
        if let Some(sel) = self.selected {
            if sel >= rows.len() {
                if rows.is_empty() {
                    self.selected = None;
                    self.pinned_pid = None;
                } else {
                    self.selected = Some(rows.len() - 1);
                    self.pinned_pid = rows.last().map(|r| r.pid);
                }
            }
        }

        self.cached_rows = rows;
    }

    pub fn update_net_data(&mut self, data: HashMap<u32, (u64, u64)>) {
        self.net_data = data;
    }

    pub fn cycle_sort(&mut self, column: SortColumn) {
        if self.sort_column == column {
            self.sort_direction.toggle();
        } else {
            self.sort_column = column;
            self.sort_direction = SortDirection::Descending;
        }
        self.recompute_rows();
    }

    pub fn select_up(&mut self) {
        let total = self.cached_rows.len();
        if total == 0 {
            return;
        }
        match self.selected {
            None => {
                self.selected = Some(0);
            }
            Some(i) if i > 0 => {
                self.selected = Some(i - 1);
                if i - 1 < self.scroll_offset {
                    self.scroll_offset = i - 1;
                }
            }
            _ => {}
        }
        self.sync_pinned_pid();
    }

    pub fn select_down(&mut self, visible_rows: usize) {
        let total = self.cached_rows.len();
        if total == 0 {
            return;
        }
        match self.selected {
            None => {
                self.selected = Some(0);
            }
            Some(i) if i + 1 < total => {
                self.selected = Some(i + 1);
                if i + 1 >= self.scroll_offset + visible_rows {
                    self.scroll_offset = i + 2 - visible_rows;
                }
            }
            _ => {}
        }
        self.sync_pinned_pid();
    }

    fn sync_pinned_pid(&mut self) {
        self.pinned_pid = self
            .selected
            .and_then(|i| self.cached_rows.get(i))
            .map(|r| r.pid);
    }

    pub fn deselect(&mut self) {
        self.selected = None;
        self.pinned_pid = None;
        self.recompute_rows();
    }

    pub fn kill_selected(&mut self) {
        if let Some(pid) = self.pinned_pid {
            let _ = std::process::Command::new("kill")
                .arg(pid.to_string())
                .output();
            self.selected = None;
            self.pinned_pid = None;
        }
    }

    pub fn request_kill_all_by_name(&mut self) {
        let name = self
            .selected
            .and_then(|i| self.cached_rows.get(i))
            .map(|r| r.name.clone());
        if let Some(name) = name {
            let pids: Vec<u32> = self
                .cached_rows
                .iter()
                .filter(|r| r.name == name)
                .map(|r| r.pid)
                .collect();
            let count = pids.len();
            self.confirm_kill_all = Some(ConfirmKillAll {
                label: format!("named '{}'", name),
                count,
                pids,
            });
        }
    }

    pub fn request_kill_all_filtered(&mut self) {
        if self.search_query.is_empty() || self.cached_rows.is_empty() {
            return;
        }
        let pids: Vec<u32> = self.cached_rows.iter().map(|r| r.pid).collect();
        let count = pids.len();
        self.confirm_kill_all = Some(ConfirmKillAll {
            label: format!("matching '{}'", self.search_query),
            count,
            pids,
        });
    }

    pub fn confirm_kill_all(&mut self) {
        if let Some(confirm) = self.confirm_kill_all.take() {
            for pid in &confirm.pids {
                let _ = std::process::Command::new("kill")
                    .arg(pid.to_string())
                    .output();
            }
        }
        self.selected = None;
        self.pinned_pid = None;
    }

    pub fn cancel_kill_all(&mut self) {
        self.confirm_kill_all = None;
    }

    pub fn enter_search(&mut self) {
        self.search_mode = true;
    }

    pub fn search_push(&mut self, ch: char) {
        self.search_query.push(ch);
        self.selected = None;
        self.pinned_pid = None;
        self.scroll_offset = 0;
        self.recompute_rows();
    }

    pub fn search_pop(&mut self) {
        self.search_query.pop();
        self.selected = None;
        self.pinned_pid = None;
        self.scroll_offset = 0;
        self.recompute_rows();
    }

    pub fn search_confirm(&mut self) {
        self.search_mode = false;
    }

    pub fn search_cancel(&mut self) {
        self.search_mode = false;
        self.search_query.clear();
        self.selected = None;
        self.pinned_pid = None;
        self.scroll_offset = 0;
        self.recompute_rows();
    }
}
