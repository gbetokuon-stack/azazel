mod app;
mod banner;
mod data;
mod goat;
mod ui;

use app::{App, Tab};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{
    io,
    time::{Duration, Instant},
};

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = run_app(&mut terminal);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("Error: {err}");
    }
    Ok(())
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
    let mut app = App::new();
    let frame_budget = Duration::from_micros(16_666);

    loop {
        let frame_start = Instant::now();
        terminal.draw(|f| ui::draw(f, &app))?;
        app.tick_frame();

        if app.should_quit {
            break;
        }

        let remaining = frame_budget.saturating_sub(frame_start.elapsed());
        if event::poll(remaining)? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if key.modifiers.contains(KeyModifiers::CONTROL)
                    && key.code == KeyCode::Char('c')
                {
                    break;
                }
                if app.input_mode {
                    match key.code {
                        KeyCode::Enter => app.execute_command(),
                        KeyCode::Esc => {
                            app.input_mode = false;
                            app.input.clear();
                        }
                        KeyCode::Backspace => {
                            app.input.pop();
                        }
                        KeyCode::Char(c) => app.input.push(c),
                        _ => {}
                    }
                    continue;
                }

                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
                    KeyCode::Tab => app.tab = app.tab.next(),
                    KeyCode::BackTab => app.tab = app.tab.prev(),
                    KeyCode::Char('1') => {
                        app.tab = Tab::Overview;
                        app.selected_idx = 0;
                    }
                    KeyCode::Char('2') => {
                        app.tab = Tab::Worktrees;
                        app.selected_idx = 0;
                    }
                    KeyCode::Char('3') => {
                        app.tab = Tab::Agents;
                        app.selected_idx = 0;
                    }
                    KeyCode::Char('4') => {
                        app.tab = Tab::Skills;
                        app.selected_idx = 0;
                    }
                    KeyCode::Char('5') => {
                        app.tab = Tab::Console;
                        app.selected_idx = 0;
                    }
                    KeyCode::Down | KeyCode::Char('j') => app.move_selection(1),
                    KeyCode::Up | KeyCode::Char('k') => app.move_selection(-1),
                    KeyCode::Char('t') => app.cycle_theme(),
                    KeyCode::Char('r') => {
                        app.agents = data::probe_agents();
                        app.worktrees = data::scan_git_worktrees();
                        app.logs.push("[scan] Refreshed agents & git worktrees.".into());
                    }
                    KeyCode::Char('/') => {
                        app.input_mode = true;
                        app.input = "/".to_string();
                    }
                    _ => {}
                }
            }
        }
    }

    Ok(())
}
