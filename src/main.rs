mod app;
mod collector;
mod data;
mod event;
mod ui;

use std::io;
use std::time::Duration;

use crossterm::event::{KeyCode, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use app::App;
use data::SortColumn;
use event::{AppEvent, EventHandler};

fn main() -> anyhow::Result<()> {
    // Panic hook to restore terminal
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        original_hook(panic_info);
    }));

    // Terminal setup
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    let events = EventHandler::new(Duration::from_secs(1));

    // Main loop
    loop {
        terminal.draw(|frame| ui::render(frame, &app))?;

        match events.next()? {
            AppEvent::Tick => {
                app.tick();
            }
            AppEvent::Key(key) => {
                // Ctrl+C always quits
                if key.modifiers.contains(KeyModifiers::CONTROL)
                    && key.code == KeyCode::Char('c')
                {
                    app.should_quit = true;
                }

                // Modal input priority: confirm > search > normal
                if app.confirm_kill_all.is_some() {
                    match key.code {
                        KeyCode::Char('y') | KeyCode::Char('Y') => app.confirm_kill_all(),
                        _ => app.cancel_kill_all(),
                    }
                } else if app.search_mode {
                    match key.code {
                        KeyCode::Esc => app.search_cancel(),
                        KeyCode::Enter => app.search_confirm(),
                        KeyCode::Backspace => app.search_pop(),
                        KeyCode::Char(ch) => app.search_push(ch),
                        _ => {}
                    }
                } else {
                    match key.code {
                        KeyCode::Char('/') => app.enter_search(),
                        KeyCode::Char('q') | KeyCode::Char('Q') => {
                            if app.selected.is_some() {
                                app.kill_selected();
                            } else {
                                app.should_quit = true;
                            }
                        }
                        KeyCode::Char('k') | KeyCode::Char('K') => {
                            if app.selected.is_some() {
                                app.request_kill_all_by_name();
                            } else if !app.search_query.is_empty() {
                                app.request_kill_all_filtered();
                            }
                        }
                        KeyCode::Esc => {
                            if !app.search_query.is_empty() {
                                app.search_cancel();
                            } else {
                                app.deselect();
                            }
                        }
                        KeyCode::Char('p') => app.cycle_sort(SortColumn::Pid),
                        KeyCode::Char('n') => app.cycle_sort(SortColumn::Name),
                        KeyCode::Char('c') => app.cycle_sort(SortColumn::Cpu),
                        KeyCode::Char('m') => app.cycle_sort(SortColumn::Mem),
                        KeyCode::Char('i') => app.cycle_sort(SortColumn::NetIn),
                        KeyCode::Char('o') => app.cycle_sort(SortColumn::NetOut),
                        KeyCode::Up => app.select_up(),
                        KeyCode::Down => {
                            let visible = terminal.size()?.height as usize;
                            app.select_down(visible.saturating_sub(4));
                        }
                        _ => {}
                    }
                }
            }
            AppEvent::NettopData(data) => {
                app.update_net_data(data);
            }
        }

        if app.should_quit {
            break;
        }
    }

    // Terminal teardown
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
