use crate::data::{
    probe_agents, scan_git_worktrees, DetectedAgent, WorktreeEntry, AZAZEL_IPC_DOMAINS,
    AZAZEL_SKILL_GROUPS,
};
use crate::goat::{ThemePalette, THEMES};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Overview = 0,
    Worktrees = 1,
    Agents = 2,
    Skills = 3,
    Console = 4,
}

impl Tab {
    pub const ALL: [Tab; 5] = [
        Tab::Overview,
        Tab::Worktrees,
        Tab::Agents,
        Tab::Skills,
        Tab::Console,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Tab::Overview => "1 Overview",
            Tab::Worktrees => "2 Worktrees",
            Tab::Agents => "3 Agents/IPC",
            Tab::Skills => "4 Skills",
            Tab::Console => "5 Console",
        }
    }

    pub fn next(&self) -> Tab {
        match self {
            Tab::Overview => Tab::Worktrees,
            Tab::Worktrees => Tab::Agents,
            Tab::Agents => Tab::Skills,
            Tab::Skills => Tab::Console,
            Tab::Console => Tab::Overview,
        }
    }

    pub fn prev(&self) -> Tab {
        match self {
            Tab::Overview => Tab::Console,
            Tab::Worktrees => Tab::Overview,
            Tab::Agents => Tab::Worktrees,
            Tab::Skills => Tab::Agents,
            Tab::Console => Tab::Skills,
        }
    }
}

pub struct App {
    pub tab: Tab,
    pub theme_idx: usize,
    pub start: Instant,
    pub frame_count: u64,
    pub fps: f64,
    last_fps_check: Instant,
    frames_since_check: u64,
    pub should_quit: bool,

    pub agents: Vec<DetectedAgent>,
    pub worktrees: Vec<WorktreeEntry>,
    pub selected_idx: usize,

    pub input_mode: bool,
    pub input: String,
    pub logs: Vec<String>,
    pub ipc_filter: String,
    pub session_id: String,
    pub cwd: String,
}

impl App {
    pub fn new() -> Self {
        let now = Instant::now();
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let session_id = format!("AZZ_{:08X}_CORE", ts & 0xFFFF_FFFF);
        let cwd = std::env::current_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| ".".into());

        let agents = probe_agents();
        let installed = agents.iter().filter(|a| a.installed).count();
        let worktrees = scan_git_worktrees();

        let logs = vec![
            "[core] AZAZEL v1.0.0 initialized (native Rust + Ratatui engine)".into(),
            "[core] Loaded 1,171 IPC channels across 102 domains & 45 CLI groups".into(),
            format!("[sys ] Probed {} system tools ({} installed)", agents.len(), installed),
            format!("[git ] Discovered {} worktree entries in {}", worktrees.len(), cwd),
            "[ui  ] Hell-Goat Braille Engine running @ 60 FPS target".into(),
            "Type /help for commands, Tab or 1-5 to switch views, t for theme.".into(),
        ];

        Self {
            tab: Tab::Overview,
            theme_idx: 0,
            start: now,
            frame_count: 0,
            fps: 60.0,
            last_fps_check: now,
            frames_since_check: 0,
            should_quit: false,
            agents,
            worktrees,
            selected_idx: 0,
            input_mode: false,
            input: String::new(),
            logs,
            ipc_filter: String::new(),
            session_id,
            cwd,
        }
    }

    pub fn theme(&self) -> &'static ThemePalette {
        &THEMES[self.theme_idx % THEMES.len()]
    }

    pub fn elapsed(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }

    pub fn tick_frame(&mut self) {
        self.frame_count += 1;
        self.frames_since_check += 1;
        let dt = self.last_fps_check.elapsed().as_secs_f64();
        if dt >= 0.4 {
            self.fps = self.frames_since_check as f64 / dt;
            self.frames_since_check = 0;
            self.last_fps_check = Instant::now();
        }
    }

    pub fn cycle_theme(&mut self) {
        self.theme_idx = (self.theme_idx + 1) % THEMES.len();
        self.logs
            .push(format!("[ui  ] Switched theme -> {}", self.theme().name));
    }

    pub fn move_selection(&mut self, delta: isize) {
        let len = match self.tab {
            Tab::Worktrees => self.worktrees.len(),
            Tab::Agents => self.filtered_ipc_count(),
            Tab::Skills => AZAZEL_SKILL_GROUPS.len(),
            _ => 0,
        };
        if len == 0 {
            self.selected_idx = 0;
            return;
        }
        let next = (self.selected_idx as isize + delta).rem_euclid(len as isize);
        self.selected_idx = next as usize;
    }

    pub fn filtered_ipc_count(&self) -> usize {
        if self.ipc_filter.is_empty() {
            return AZAZEL_IPC_DOMAINS.len();
        }
        let q = self.ipc_filter.to_lowercase();
        AZAZEL_IPC_DOMAINS
            .iter()
            .filter(|d| {
                d.name.to_lowercase().contains(&q) || d.summary.to_lowercase().contains(&q)
            })
            .count()
    }

    pub fn execute_command(&mut self) {
        let raw = self.input.trim().to_string();
        self.input.clear();
        self.input_mode = false;
        if raw.is_empty() {
            return;
        }
        self.logs.push(format!("> {}", raw));

        let mut parts = raw.splitn(2, ' ');
        let cmd = parts.next().unwrap_or("");
        let arg = parts.next().unwrap_or("").trim();

        match cmd {
            "/help" | "help" => {
                self.logs.push("Commands: /help  /scan  /theme  /ipc <q>  /agents  /worktrees  /skills  /clear  /quit".into());
                self.tab = Tab::Console;
            }
            "/quit" | "/exit" | "quit" | "exit" => self.should_quit = true,
            "/theme" | "theme" => self.cycle_theme(),
            "/scan" | "scan" => {
                self.agents = probe_agents();
                self.worktrees = scan_git_worktrees();
                let installed = self.agents.iter().filter(|a| a.installed).count();
                self.logs.push(format!(
                    "[scan] Refreshed: {} agents installed, {} worktrees found",
                    installed,
                    self.worktrees.len()
                ));
            }
            "/ipc" => {
                self.ipc_filter = arg.to_string();
                self.selected_idx = 0;
                self.tab = Tab::Agents;
                self.logs.push(format!(
                    "[ipc ] Filter '{}' -> {} matching domains",
                    if arg.is_empty() { "*" } else { arg },
                    self.filtered_ipc_count()
                ));
            }
            "/agents" => {
                self.tab = Tab::Agents;
                self.selected_idx = 0;
            }
            "/worktrees" | "/wt" => {
                self.tab = Tab::Worktrees;
                self.selected_idx = 0;
            }
            "/skills" => {
                self.tab = Tab::Skills;
                self.selected_idx = 0;
            }
            "/home" | "/overview" => self.tab = Tab::Overview,
            "/clear" | "clear" => {
                self.logs.clear();
                self.logs.push("[ui  ] Console cleared.".into());
            }
            _ => {
                self.logs.push(format!("[?   ] Unknown command '{}'. Try /help.", cmd));
                self.tab = Tab::Console;
            }
        }
    }
}
