use std::collections::VecDeque;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Pid,
    Name,
    Cpu,
    Mem,
    NetIn,
    NetOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Ascending,
    Descending,
}

impl SortDirection {
    pub fn toggle(&mut self) {
        *self = match self {
            SortDirection::Ascending => SortDirection::Descending,
            SortDirection::Descending => SortDirection::Ascending,
        };
    }

    pub fn indicator(&self) -> &'static str {
        match self {
            SortDirection::Ascending => " ▲",
            SortDirection::Descending => " ▼",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProcessSample {
    pub timestamp: Instant,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub net_in_bytes_per_sec: u64,
    pub net_out_bytes_per_sec: u64,
}

const WINDOW_DURATION_SECS: u64 = 20;

#[derive(Debug, Clone)]
pub struct SlidingWindow {
    samples: VecDeque<ProcessSample>,
}

impl SlidingWindow {
    pub fn new() -> Self {
        Self {
            samples: VecDeque::new(),
        }
    }

    pub fn push(&mut self, sample: ProcessSample) {
        let cutoff = sample
            .timestamp
            .checked_sub(std::time::Duration::from_secs(WINDOW_DURATION_SECS))
            .unwrap_or(sample.timestamp);
        while self
            .samples
            .front()
            .is_some_and(|s| s.timestamp < cutoff)
        {
            self.samples.pop_front();
        }
        self.samples.push_back(sample);
    }

    pub fn latest(&self) -> Option<&ProcessSample> {
        self.samples.back()
    }

    pub fn averages(&self) -> SortAverages {
        if self.samples.is_empty() {
            return SortAverages::default();
        }
        let n = self.samples.len() as f64;
        let mut cpu_sum: f64 = 0.0;
        let mut mem_sum: f64 = 0.0;
        let mut net_in_sum: f64 = 0.0;
        let mut net_out_sum: f64 = 0.0;
        for s in &self.samples {
            cpu_sum += s.cpu_percent as f64;
            mem_sum += s.memory_bytes as f64;
            net_in_sum += s.net_in_bytes_per_sec as f64;
            net_out_sum += s.net_out_bytes_per_sec as f64;
        }
        SortAverages {
            cpu: cpu_sum / n,
            mem: mem_sum / n,
            net_in: net_in_sum / n,
            net_out: net_out_sum / n,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SortAverages {
    pub cpu: f64,
    pub mem: f64,
    pub net_in: f64,
    pub net_out: f64,
}

#[derive(Debug, Clone)]
pub struct ProcessRow {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub net_in_bytes_per_sec: u64,
    pub net_out_bytes_per_sec: u64,
    pub sort_averages: SortAverages,
}
