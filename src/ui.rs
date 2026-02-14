use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Tabs},
    Frame,
};
use crate::app::{AppState, LogLevel, Tab};

pub fn draw(f: &mut Frame, state: &AppState) {
    let size = f.size();
    
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Length(3), // Tabs
            Constraint::Min(10),   // Content
            Constraint::Length(1), // Footer
        ])
        .split(size); 

    draw_header(f, chunks[0], state);
    draw_tabs(f, chunks[1], state);

    match state.current_tab {
        Tab::Overview => draw_overview(f, chunks[2], state),
        Tab::Logs => draw_logs(f, chunks[2], state),
    }

    draw_footer(f, chunks[3]);
}

fn draw_header(f: &mut Frame, area: Rect, state: &AppState) {
    let status_color = if state.sync_status { Color::Green } else { Color::Yellow };
    let status_text = if state.sync_status { "SYNCED" } else { "SYNCING" };

    let header = Paragraph::new(Line::from(vec![
        Span::styled(" Orbit-TUI ", Style::default().add_modifier(Modifier::BOLD).fg(Color::Cyan)),
        Span::raw("v0.1.0 | Status: "),
        Span::styled(status_text, Style::default().fg(status_color)),
        Span::raw(format!(" | Last Update: {}", state.last_update.format("%H:%M:%S"))),
    ]))
    .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Gray)));

    f.render_widget(header, area);
}

fn draw_tabs(f: &mut Frame, area: Rect, state: &AppState) {
    let titles = vec![
        Line::from("[1] Overview"),
        Line::from("[2] Logs"),
    ];

    let tabs = Tabs::new(titles)
        .block(Block::default().borders(Borders::ALL))
        .select(match state.current_tab {
            Tab::Overview => 0,
            Tab::Logs => 1,
        })
        .style(Style::default().fg(Color::White))
        .highlight_style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD));

    f.render_widget(tabs, area);
}

fn draw_overview(f: &mut Frame, area: Rect, state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let left_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[0]);

    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[1]);

    // Block Height
    let block_height = Paragraph::new(format!("\n  #{}\n", state.block_height))
        .style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
        .block(Block::default().title(" Block Height ").borders(Borders::ALL));
    f.render_widget(block_height, left_chunks[0]);

    // Peer Count
    let peer_count = Paragraph::new(format!("\n  {} Peers\n", state.peer_count))
        .style(Style::default().fg(Color::Magenta))
        .block(Block::default().title(" Peer Count ").borders(Borders::ALL));
    f.render_widget(peer_count, right_chunks[0]);

    // Sync Status
    let sync_color = if state.sync_status { Color::Green } else { Color::Yellow };
    let sync_status = Paragraph::new(format!("\n  Node Sync: {}\n", if state.sync_status { "Active" } else { "Synchronizing" }))
        .style(Style::default().fg(sync_color))
        .block(Block::default().title(" Sync Status ").borders(Borders::ALL));
    f.render_widget(sync_status, left_chunks[1]);

    // --- YENİ BÖLÜM: Network Health (Latency, Gas, Block Time) ---
    
    // Latency Rengi: 100ms altı Yeşil, 500ms üstü Kırmızı
    let latency_color = if state.latency < 100 { Color::Green } 
                        else if state.latency < 500 { Color::Yellow } 
                        else { Color::Red };

    // Son bloktan bu yana geçen süre (Saniye)
    let seconds_since_block = state.last_block_time.elapsed().as_secs();
    let time_color = if seconds_since_block < 15 { Color::Green } else { Color::Red };

    let network_health = Paragraph::new(vec![
        Line::from(vec![
            Span::raw("\n  Latency:   "),
            Span::styled(format!("{} ms", state.latency), Style::default().fg(latency_color)),
        ]),
        Line::from(vec![
            Span::raw("  Gas Price: "),
            Span::styled(format!("{:.2} Gwei", state.gas_price), Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::raw("  Last Block: "),
            Span::styled(format!("{}s ago", seconds_since_block), Style::default().fg(time_color)),
        ]),
    ])
    .block(Block::default().title(" Network Health ").borders(Borders::ALL));
    
    f.render_widget(network_health, right_chunks[1]);
}

fn draw_logs(f: &mut Frame, area: Rect, state: &AppState) {
    let logs: Vec<ListItem> = state.logs.iter().rev().map(|log| {
        let style = match log.level {
            LogLevel::Info => Style::default().fg(Color::White),
            LogLevel::Warn => Style::default().fg(Color::Yellow),
            LogLevel::Error => Style::default().fg(Color::Red),
        };
        ListItem::new(format!("[{}] {}", log.timestamp.format("%H:%M:%S"), log.message)).style(style)
    }).collect();

    let list = List::new(logs)
        .block(Block::default().title(" Node Logs ").borders(Borders::ALL))
        .highlight_style(Style::default().add_modifier(Modifier::ITALIC))
        .highlight_symbol(">> ");

    f.render_widget(list, area);
}

fn draw_footer(f: &mut Frame, area: Rect) {
    let help_menu = Paragraph::new(" q: Quit | Tab: Switch Tab | 1: Overview | 2: Logs ")
        .style(Style::default().fg(Color::Gray));
    f.render_widget(help_menu, area);
}