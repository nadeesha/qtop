use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::event::AppEvent;

/// Parse a nettop CSV line: "process_name.pid,bytes_in,bytes_out,"
/// The PID is after the last '.' in the first field.
fn parse_nettop_line(line: &str) -> Option<(u32, u64, u64)> {
    let fields: Vec<&str> = line.split(',').collect();
    if fields.len() < 3 {
        return None;
    }
    let name_pid = fields[0];
    let dot_pos = name_pid.rfind('.')?;
    let pid_str = &name_pid[dot_pos + 1..];
    let pid: u32 = pid_str.parse().ok()?;
    let bytes_in: u64 = fields[1].trim().parse().ok()?;
    let bytes_out: u64 = fields[2].trim().parse().ok()?;
    Some((pid, bytes_in, bytes_out))
}

pub fn run_nettop_loop(tx: mpsc::Sender<AppEvent>) {
    loop {
        if run_nettop_once(&tx).is_err() {
            // nettop failed or unavailable — wait before retrying
            thread::sleep(Duration::from_secs(5));
        }
    }
}

fn run_nettop_once(tx: &mpsc::Sender<AppEvent>) -> anyhow::Result<()> {
    let mut child = Command::new("nettop")
        .args(["-P", "-L", "999999", "-J", "bytes_in,bytes_out", "-t", "external", "-n", "-x", "-d", "-s", "1"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| anyhow::anyhow!("no stdout"))?;
    let reader = BufReader::new(stdout);

    let mut first_block = true;
    let mut current_block: HashMap<u32, (u64, u64)> = HashMap::new();

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };

        let trimmed = line.trim();

        // Header line signals start of a new block — flush the previous one
        if trimmed.contains("bytes_in") {
            if !current_block.is_empty() {
                if first_block {
                    first_block = false;
                } else if tx.send(AppEvent::NettopData(current_block.clone())).is_err() {
                    let _ = child.kill();
                    return Ok(());
                }
                current_block.clear();
            }
            continue;
        }

        if trimmed.is_empty() {
            continue;
        }

        // Try to parse as data line
        if let Some((pid, bytes_in, bytes_out)) = parse_nettop_line(trimmed) {
            let entry = current_block.entry(pid).or_insert((0, 0));
            entry.0 += bytes_in;
            entry.1 += bytes_out;
        }
    }

    let _ = child.kill();
    let _ = child.wait();
    Ok(())
}
