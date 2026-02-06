use sysinfo::System;
use std::collections::HashMap;

pub struct SysinfoCollector {
    system: System,
    first_refresh_done: bool,
}

pub struct ProcessInfo {
    pub name: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
}

impl SysinfoCollector {
    pub fn new() -> Self {
        let mut system = System::new();
        // First refresh returns garbage CPU values — do it now and discard
        system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        Self {
            system,
            first_refresh_done: false,
        }
    }

    pub fn refresh(&mut self) -> HashMap<u32, ProcessInfo> {
        self.system
            .refresh_processes(sysinfo::ProcessesToUpdate::All, true);

        if !self.first_refresh_done {
            // Second call is needed for accurate CPU deltas
            self.first_refresh_done = true;
            // Return empty — the next tick will give real data
            return HashMap::new();
        }

        let mut result = HashMap::new();
        for (pid, process) in self.system.processes() {
            let pid_u32 = pid.as_u32();
            result.insert(
                pid_u32,
                ProcessInfo {
                    name: process.name().to_string_lossy().into_owned(),
                    cpu_percent: process.cpu_usage(),
                    memory_bytes: process.memory(),
                },
            );
        }
        result
    }
}
