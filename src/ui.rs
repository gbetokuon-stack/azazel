use crate::app::{App, Tab};
use crate::banner::render_banner;
use crate::data::{AZAZEL_IPC_DOMAINS, AZAZEL_SKILL_GROUPS};
use crate::goat::render_goat_lines;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

const SPINNER: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

pub fn draw(f: &mut Frame, app: &App) {
    let area = f.area();
    let theme = app.theme();
    let elapsed = app.elapsed();

    f.render_widget(
        Block::default().style(Style::default().bg(Color::Rgb(0, 0, 0))),
        area,
    );

    let banner_h = if area.width >= 52 && area.height >= 26 {
        7
    } else {
        2
    };

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(banner_h),
            Constraint::Min(10),
            Constraint::Length(1),
        ])
        .split(area);

    let banner_lines = render_banner(elapsed, theme, area.width);
    f.render_widget(
        Paragraph::new(banner_lines).alignment(Alignment::Left),
        root[0],
    );

    let spin = SPINNER[(elapsed * 12.0) as usize % SPINNER.len()];
    let title_right = format!(" {} AZAZEL v1.0.0 ", spin);
    let main_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.primary))
        .title_top(
            Line::from(vec![Span::styled(
                title_right,
                Style::default()
                    .fg(theme.bright)
                    .add_modifier(Modifier::BOLD),
            )])
            .alignment(Alignment::Right),
        );

    let inner = main_block.inner(root[1]);
    f.render_widget(main_block, root[1]);

    let inner_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(6),
            Constraint::Length(2),
        ])
        .split(inner);

    let mut tab_spans = Vec::new();
    for t in Tab::ALL {
        let active = app.tab == t;
        let style = if active {
            Style::default()
                .fg(Color::Rgb(0, 0, 0))
                .bg(theme.primary)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.muted)
        };
        tab_spans.push(Span::styled(format!(" {} ", t.label()), style));
        tab_spans.push(Span::raw(" "));
    }
    tab_spans.push(Span::styled(
        format!("  · {} · {:>4.0} FPS", theme.name, app.fps),
        Style::default().fg(theme.dim),
    ));
    f.render_widget(Paragraph::new(Line::from(tab_spans)), inner_layout[0]);

    match app.tab {
        Tab::Overview => draw_overview(f, app, inner_layout[1]),
        Tab::Worktrees => draw_worktrees(f, app, inner_layout[1]),
        Tab::Agents => draw_agents_ipc(f, app, inner_layout[1]),
        Tab::Skills => draw_skills(f, app, inner_layout[1]),
        Tab::Console => draw_console(f, app, inner_layout[1]),
    }

    draw_bottom_bar(f, app, inner_layout[2]);

    let hint = Line::from(vec![
        Span::styled(" Tab/1-5", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
        Span::styled(" switch  ", Style::default().fg(theme.muted)),
        Span::styled("↑/↓", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
        Span::styled(" move  ", Style::default().fg(theme.muted)),
        Span::styled("t", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
        Span::styled(" theme  ", Style::default().fg(theme.muted)),
        Span::styled("/", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
        Span::styled(" command  ", Style::default().fg(theme.muted)),
        Span::styled("r", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
        Span::styled(" rescan  ", Style::default().fg(theme.muted)),
        Span::styled("q", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
        Span::styled(" quit", Style::default().fg(theme.muted)),
    ]);
    f.render_widget(Paragraph::new(hint), root[2]);
}

fn draw_overview(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme();
    let elapsed = app.elapsed();

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
        .split(area);

    let left_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(10), Constraint::Length(4)])
        .split(cols[0]);

    let avail_w = left_rows[0].width.saturating_sub(2) as usize;
    let avail_h = left_rows[0].height.saturating_sub(1) as usize;
    let target_h = avail_h.clamp(12, 19);
    let target_w = ((target_h as f64 * 2.25).round() as usize).min(avail_w);
    let goat_h = ((target_w as f64 / 2.25).round() as usize).clamp(10, target_h);
    let goat_w = target_w.max(24);
    let goat_data = render_goat_lines(goat_w, goat_h, elapsed, theme);

    let mut goat_lines: Vec<Line> = Vec::with_capacity(goat_data.len() + 1);
    goat_lines.push(Line::from(""));
    for (row_str, colors) in goat_data {
        let spans: Vec<Span> = row_str
            .chars()
            .zip(colors.into_iter())
            .map(|(ch, col)| {
                if ch == ' ' {
                    Span::raw(" ")
                } else {
                    Span::styled(ch.to_string(), Style::default().fg(col))
                }
            })
            .collect();
        goat_lines.push(Line::from(spans));
    }

    f.render_widget(
        Paragraph::new(goat_lines).alignment(Alignment::Center),
        left_rows[0],
    );

    let installed_count = app.agents.iter().filter(|a| a.installed).count();
    let meta_lines = vec![
        Line::from(vec![
            Span::styled(
                "azazel-core",
                Style::default()
                    .fg(theme.bright)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" · ", Style::default().fg(theme.muted)),
            Span::styled("60 FPS", Style::default().fg(theme.primary)),
            Span::styled(
                format!(" · {} agents", installed_count),
                Style::default().fg(theme.muted),
            ),
        ]),
        Line::from(Span::styled(
            truncate_str(&app.cwd, left_rows[1].width.saturating_sub(2) as usize),
            Style::default().fg(theme.dim),
        )),
        Line::from(Span::styled(
            format!("Session: {}", app.session_id),
            Style::default().fg(theme.muted),
        )),
    ];
    f.render_widget(
        Paragraph::new(meta_lines).alignment(Alignment::Center),
        left_rows[1],
    );

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(Span::styled(
        "Available Tools",
        Style::default()
            .fg(theme.bright)
            .add_modifier(Modifier::BOLD),
    )));

    let shown_tools = 9.min(AZAZEL_IPC_DOMAINS.len());
    for d in &AZAZEL_IPC_DOMAINS[..shown_tools] {
        lines.push(Line::from(vec![
            Span::styled(format!("{:<11}", d.name), Style::default().fg(theme.dim)),
            Span::styled(": ", Style::default().fg(theme.muted)),
            Span::styled(format!("[{:>2}] ", d.count), Style::default().fg(theme.accent)),
            Span::styled(d.summary, Style::default().fg(theme.text)),
        ]));
    }
    lines.push(Line::from(Span::styled(
        format!(
            "(and {} more IPC domains · 1,171 channels total...)",
            102usize.saturating_sub(shown_tools)
        ),
        Style::default().fg(theme.muted),
    )));
    lines.push(Line::from(""));

    lines.push(Line::from(Span::styled(
        "Available Skills",
        Style::default()
            .fg(theme.bright)
            .add_modifier(Modifier::BOLD),
    )));

    for s in AZAZEL_SKILL_GROUPS {
        lines.push(Line::from(vec![
            Span::styled(format!("{:<15}", s.name), Style::default().fg(theme.dim)),
            Span::styled(": ", Style::default().fg(theme.muted)),
            Span::styled(s.items, Style::default().fg(theme.text)),
        ]));
    }

    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), cols[1]);
}

fn draw_worktrees(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme();
    let mut lines = vec![
        Line::from(Span::styled(
            "Live Git Worktrees",
            Style::default()
                .fg(theme.bright)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "Scans `git worktree list --porcelain` in the current directory (press r to refresh).",
            Style::default().fg(theme.muted),
        )),
        Line::from(""),
    ];

    for (i, wt) in app.worktrees.iter().enumerate() {
        let sel = i == app.selected_idx;
        let prefix = if sel { "▸ " } else { "  " };
        let bg = if sel {
            Color::Rgb(34, 24, 6)
        } else {
            Color::Rgb(0, 0, 0)
        };
        lines.push(Line::from(vec![
            Span::styled(prefix, Style::default().fg(theme.accent).bg(bg)),
            Span::styled(
                format!("{:<14}", wt.branch),
                Style::default()
                    .fg(theme.primary)
                    .bg(bg)
                    .add_modifier(if sel { Modifier::BOLD } else { Modifier::empty() }),
            ),
            Span::styled(format!(" {}  ", wt.commit), Style::default().fg(theme.dim).bg(bg)),
            Span::styled(wt.path.clone(), Style::default().fg(theme.text).bg(bg)),
        ]));
    }

    f.render_widget(Paragraph::new(lines), area);
}

fn draw_agents_ipc(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme();
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
        .split(area);

    let mut agent_lines = vec![
        Line::from(Span::styled(
            "Detected System Agents & Runtimes",
            Style::default()
                .fg(theme.bright)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];
    for a in &app.agents {
        let (dot, dot_col) = if a.installed {
            ("●", theme.primary)
        } else {
            ("○", theme.muted)
        };
        agent_lines.push(Line::from(vec![
            Span::styled(format!(" {} ", dot), Style::default().fg(dot_col)),
            Span::styled(
                format!("{:<9}", a.name),
                Style::default().fg(if a.installed { theme.bright } else { theme.muted }),
            ),
            Span::styled(format!(" {}", a.version), Style::default().fg(theme.text)),
        ]));
        agent_lines.push(Line::from(Span::styled(
            format!("            {}", a.role),
            Style::default().fg(theme.dim),
        )));
    }
    f.render_widget(Paragraph::new(agent_lines), cols[0]);

    let filter_label = if app.ipc_filter.is_empty() {
        "all".to_string()
    } else {
        app.ipc_filter.clone()
    };
    let mut ipc_lines = vec![
        Line::from(Span::styled(
            format!("AZAZEL IPC Domains (filter: {}) — use /ipc <query>", filter_label),
            Style::default()
                .fg(theme.bright)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];
    let q = app.ipc_filter.to_lowercase();
    let filtered: Vec<_> = AZAZEL_IPC_DOMAINS
        .iter()
        .filter(|d| {
            q.is_empty()
                || d.name.to_lowercase().contains(&q)
                || d.summary.to_lowercase().contains(&q)
        })
        .collect();

    for (i, d) in filtered.iter().enumerate() {
        let sel = i == app.selected_idx;
        let bg = if sel {
            Color::Rgb(34, 24, 6)
        } else {
            Color::Rgb(0, 0, 0)
        };
        ipc_lines.push(Line::from(vec![
            Span::styled(
                if sel { "▸ " } else { "  " },
                Style::default().fg(theme.accent).bg(bg),
            ),
            Span::styled(
                format!("{:<12}", d.name),
                Style::default().fg(theme.primary).bg(bg),
            ),
            Span::styled(
                format!("{:>3} ch  ", d.count),
                Style::default().fg(theme.accent).bg(bg),
            ),
            Span::styled(d.summary, Style::default().fg(theme.text).bg(bg)),
        ]));
    }
    f.render_widget(Paragraph::new(ipc_lines), cols[1]);
}

fn draw_skills(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme();
    let mut lines = vec![
        Line::from(Span::styled(
            "AZAZEL CLI & Skill Modules (45 groups)",
            Style::default()
                .fg(theme.bright)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];

    for (i, s) in AZAZEL_SKILL_GROUPS.iter().enumerate() {
        let sel = i == app.selected_idx;
        let bg = if sel {
            Color::Rgb(34, 24, 6)
        } else {
            Color::Rgb(0, 0, 0)
        };
        lines.push(Line::from(vec![
            Span::styled(
                if sel { "▸ " } else { "  " },
                Style::default().fg(theme.accent).bg(bg),
            ),
            Span::styled(
                format!("{:<16}", s.name),
                Style::default()
                    .fg(theme.primary)
                    .bg(bg)
                    .add_modifier(if sel { Modifier::BOLD } else { Modifier::empty() }),
            ),
            Span::styled(s.items, Style::default().fg(theme.text).bg(bg)),
        ]));
    }

    f.render_widget(Paragraph::new(lines), area);
}

fn draw_console(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme();
    let max_lines = area.height.saturating_sub(2) as usize;
    let start = app.logs.len().saturating_sub(max_lines);
    let mut lines = vec![
        Line::from(Span::styled(
            "Interactive Console & Event Log",
            Style::default()
                .fg(theme.bright)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];
    for entry in &app.logs[start..] {
        let col = if entry.starts_with('>') {
            theme.bright
        } else if entry.starts_with("[core]") {
            theme.primary
        } else if entry.starts_with("[?   ]") {
            theme.accent
        } else {
            theme.text
        };
        lines.push(Line::from(Span::styled(entry.clone(), Style::default().fg(col))));
    }
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn draw_bottom_bar(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme();
    let elapsed = app.elapsed();
    let pulse = if (elapsed * 2.5).sin() > 0.0 { "▲" } else { "△" };

    let line1 = if app.input_mode {
        Line::from(vec![
            Span::styled("  > ", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled(app.input.clone(), Style::default().fg(theme.bright)),
            Span::styled("█", Style::default().fg(theme.primary)),
        ])
    } else {
        Line::from(vec![Span::styled(
            format!(
                "  102 IPC domains · 45 CLI groups · {} worktrees · /help for commands",
                app.worktrees.len()
            ),
            Style::default().fg(theme.dim),
        )])
    };

    let line2 = Line::from(vec![
        Span::styled(format!("  {} ", pulse), Style::default().fg(theme.accent)),
        Span::styled("AZAZEL Native Engine", Style::default().fg(theme.primary)),
        Span::styled(
            format!(" — frame #{} · elapsed {:.1}s", app.frame_count, elapsed),
            Style::default().fg(theme.muted),
        ),
    ]);

    f.render_widget(Paragraph::new(vec![line1, line2]), area);
}

fn truncate_str(s: &str, max: usize) -> String {
    if s.chars().count() <= max || max < 4 {
        return s.to_string();
    }
    let tail: String = s
        .chars()
        .rev()
        .take(max - 3)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("...{}", tail)
}
