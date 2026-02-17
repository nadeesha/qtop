use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table};
use ratatui::Frame;

use crate::app::App;
use crate::data::{ProcessRow, SortColumn};

fn format_bytes_per_sec(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B/s".to_string();
    }
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;

    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} GB/s", b / GB)
    } else if b >= MB {
        format!("{:.1} MB/s", b / MB)
    } else if b >= KB {
        format!("{:.1} KB/s", b / KB)
    } else {
        format!("{} B/s", bytes)
    }
}

fn format_memory(bytes: u64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if mb >= 1024.0 {
        format!("{:.1} GB", mb / 1024.0)
    } else {
        format!("{:.1} MB", mb)
    }
}

fn header_cell(label: &str, col: SortColumn, app: &App) -> String {
    if app.sort_column == col {
        format!("{}{}", label, app.sort_direction.indicator())
    } else {
        label.to_string()
    }
}

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let chunks = Layout::vertical([
        Constraint::Length(1), // header
        Constraint::Min(0),   // table
        Constraint::Length(2), // footer
    ])
    .split(area);

    render_header(frame, chunks[0]);
    render_table(frame, chunks[1], app);
    render_footer(frame, chunks[2], app);
}

fn render_header(frame: &mut Frame, area: Rect) {
    let header = Paragraph::new(Line::from(vec![
        Span::styled("qtop", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" — macOS Process Monitor"),
    ]));
    frame.render_widget(header, area);
}

fn render_table(frame: &mut Frame, area: Rect, app: &App) {
    let rows_data = app.rows();
    let visible_rows = (area.height as usize).saturating_sub(1); // table header

    // Which visual row index (relative to viewport) is selected
    let selected_visual = app.selected.and_then(|s| {
        if s >= app.scroll_offset && s < app.scroll_offset + visible_rows {
            Some(s - app.scroll_offset)
        } else {
            None
        }
    });

    let header = Row::new(vec![
        Cell::from(header_cell("PID", SortColumn::Pid, app)),
        Cell::from(header_cell("Name", SortColumn::Name, app)),
        Cell::from(header_cell("CPU%", SortColumn::Cpu, app)),
        Cell::from(header_cell("MEM", SortColumn::Mem, app)),
        Cell::from(header_cell("Net In/s", SortColumn::NetIn, app)),
        Cell::from(header_cell("Net Out/s", SortColumn::NetOut, app)),
    ])
    .style(
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    );

    let display_rows: Vec<Row> = rows_data
        .iter()
        .skip(app.scroll_offset)
        .take(visible_rows)
        .enumerate()
        .map(|(i, r)| {
            let row = make_row(r);
            if Some(i) == selected_visual {
                row.style(Style::default().bg(Color::DarkGray).fg(Color::White))
            } else {
                row
            }
        })
        .collect();

    let widths = [
        Constraint::Length(8),
        Constraint::Min(20),
        Constraint::Length(8),
        Constraint::Length(10),
        Constraint::Length(12),
        Constraint::Length(12),
    ];

    let table = Table::new(display_rows, widths)
        .header(header)
        .block(Block::default().borders(Borders::NONE));

    frame.render_widget(table, area);
}

fn make_row(r: &ProcessRow) -> Row<'static> {
    Row::new(vec![
        Cell::from(format!("{}", r.pid)),
        Cell::from(r.name.clone()),
        Cell::from(format!("{:.1}", r.cpu_percent)),
        Cell::from(format_memory(r.memory_bytes)),
        Cell::from(format_bytes_per_sec(r.net_in_bytes_per_sec)),
        Cell::from(format_bytes_per_sec(r.net_out_bytes_per_sec)),
    ])
}

fn render_footer(frame: &mut Frame, area: Rect, app: &App) {
    if let Some(ref confirm) = app.confirm_kill_all {
        let line1 = Line::from(vec![
            Span::styled(
                format!(" Kill all {} processes {}? ", confirm.count, confirm.label),
                Style::default()
                    .fg(Color::White)
                    .bg(Color::Red)
                    .add_modifier(Modifier::BOLD),
            ),
        ]);
        let line2 = Line::from(vec![
            Span::raw(" "),
            Span::styled(" y ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw(" yes  "),
            Span::styled(" n ", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
            Span::raw(" no"),
        ]);
        let footer = Paragraph::new(vec![line1, line2]);
        frame.render_widget(footer, area);
        return;
    }

    if app.search_mode {
        let line1 = Line::from(vec![
            Span::styled(" /", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(&app.search_query),
            Span::styled("_", Style::default().fg(Color::Cyan)),
            Span::styled(
                format!("  {} matches", app.rows().len()),
                Style::default().fg(Color::DarkGray),
            ),
        ]);
        let line2 = Line::from(vec![
            Span::styled("  enter ", Style::default().fg(Color::DarkGray).add_modifier(Modifier::BOLD)),
            Span::styled("confirm  ", Style::default().fg(Color::DarkGray)),
            Span::styled("esc ", Style::default().fg(Color::DarkGray).add_modifier(Modifier::BOLD)),
            Span::styled("cancel", Style::default().fg(Color::DarkGray)),
        ]);
        let footer = Paragraph::new(vec![line1, line2]);
        frame.render_widget(footer, area);
        return;
    }

    let rows_data = app.rows();

    let mut info_spans = vec![
        Span::styled(
            " Sort: ",
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("p)id  n)ame  c)pu  m)em  i)n  o)ut"),
    ];

    if !app.search_query.is_empty() {
        info_spans.push(Span::styled(
            format!("  |  filter: '{}'", app.search_query),
            Style::default().fg(Color::Cyan),
        ));
    }

    info_spans.push(Span::styled(
        format!("  |  {} processes", rows_data.len()),
        Style::default().fg(Color::DarkGray),
    ));

    let line1 = Line::from(info_spans);

    let help_text = if app.selected.is_some() {
        " q kill  |  k kill all by name  |  esc deselect  |  ↑/↓ select"
    } else if !app.search_query.is_empty() {
        " k kill all  |  / search  |  esc clear  |  ↑/↓ select  |  q quit"
    } else {
        " / search  |  ↑/↓ select  |  q quit"
    };

    let line2 = Line::from(Span::styled(help_text, Style::default().fg(Color::DarkGray)));

    let footer = Paragraph::new(vec![line1, line2])
        .style(Style::default().fg(Color::Gray));
    frame.render_widget(footer, area);
}
