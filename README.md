# qtop

A tastefully designed process explorer and manager for MacOS.

## Features

- A sleek TUI that displays your running processes with live-updating metrics.
- Per-process network throughput monitoring (bytes in/out per second) via macOS `nettop`.
- Sort processes by CPU, memory, network in, network out, PID, or name.
- Search processes by pattern to filter the list.
- Kill a single selected process, or bulk kill (killall) all processes matching a name or search pattern.

## Installation

```sh
brew install nadeesha/tap/qtop
```

Or build from source (requires the Rust toolchain):

```sh
git clone https://github.com/nadeesha/qtop.git
cd qtop
cargo build --release
```

## Usage

Just run `qtop` — no arguments needed.

The interface displays all available keybindings and prompts directly on screen, so you can discover everything as you go. A few examples to give you a feel:

- `c` / `m` / `i` / `o` — sort by CPU, memory, data in, data out
- `/` — search processes by pattern
- `k` — kill the selected process
- `q` — quit

## AI Usage

The code here is mostly written with the help of Claude Opus. The README is written by hand.