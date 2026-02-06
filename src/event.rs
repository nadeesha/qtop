use std::collections::HashMap;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crossterm::event::{self, Event as CrosstermEvent, KeyEvent};

use crate::collector::nettop;

pub enum AppEvent {
    Tick,
    Key(KeyEvent),
    NettopData(HashMap<u32, (u64, u64)>),
}

pub struct EventHandler {
    rx: mpsc::Receiver<AppEvent>,
    _input_thread: thread::JoinHandle<()>,
    _tick_thread: thread::JoinHandle<()>,
    _nettop_thread: Option<thread::JoinHandle<()>>,
}

impl EventHandler {
    pub fn new(tick_rate: Duration) -> Self {
        let (tx, rx) = mpsc::channel();

        let tx_input = tx.clone();
        let input_thread = thread::spawn(move || {
            loop {
                if event::poll(Duration::from_millis(100)).unwrap_or(false) {
                    if let Ok(CrosstermEvent::Key(key)) = event::read() {
                        if tx_input.send(AppEvent::Key(key)).is_err() {
                            break;
                        }
                    }
                }
            }
        });

        let tx_tick = tx.clone();
        let tick_thread = thread::spawn(move || loop {
            thread::sleep(tick_rate);
            if tx_tick.send(AppEvent::Tick).is_err() {
                break;
            }
        });

        let tx_nettop = tx;
        let nettop_thread = Some(thread::spawn(move || {
            nettop::run_nettop_loop(tx_nettop);
        }));

        Self {
            rx,
            _input_thread: input_thread,
            _tick_thread: tick_thread,
            _nettop_thread: nettop_thread,
        }
    }

    pub fn next(&self) -> anyhow::Result<AppEvent> {
        Ok(self.rx.recv()?)
    }
}

