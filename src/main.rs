mod app;
mod args;
mod network;
mod ui;

use anyhow::Result;
use clap::Parser;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{io, sync::Arc, time::Duration};
use tokio::sync::Mutex;

use crate::app::{AppState, Tab};
use crate::args::Args;

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    
    // Application state
    let state = Arc::new(Mutex::new(AppState::new()));

    // Start background network task
    let network_state = Arc::clone(&state);
    let network_args = Args::parse(); // Re-parse for the thread
    tokio::spawn(async move {
        network::run_network_task(network_args, network_state).await;
    });

    // Terminal setup
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Main loop
    let res = run_app(&mut terminal, state).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

async fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    state: Arc<Mutex<AppState>>,
) -> io::Result<()> {
    loop {
        {
            let app_state = state.lock().await;
            terminal.draw(|f| ui::draw(f, &app_state))?;
        }

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                let mut app_state = state.lock().await;
                match key.code {
                    KeyCode::Char('q') => {
                        app_state.running = false;
                        return Ok(());
                    }
                    KeyCode::Tab => app_state.next_tab(),
                    KeyCode::Char('1') => app_state.current_tab = Tab::Overview,
                    KeyCode::Char('2') => app_state.current_tab = Tab::Logs,
                    _ => {}
                }
            }
        }
    }
}
