use std::process::Command;

#[derive(Clone)]
pub struct ToolDomain {
    pub name: &'static str,
    pub count: usize,
    pub summary: &'static str,
}

#[derive(Clone)]
pub struct SkillGroup {
    pub name: &'static str,
    pub items: &'static str,
}

#[derive(Clone)]
pub struct DetectedAgent {
    pub name: &'static str,
    pub installed: bool,
    pub version: String,
    pub role: &'static str,
}

#[derive(Clone)]
pub struct WorktreeEntry {
    pub path: String,
    pub branch: String,
    pub commit: String,
}

/// AZAZEL modular IPC domain registry (1,171 channels / 102 domains).
pub const AZAZEL_IPC_DOMAINS: &[ToolDomain] = &[
    ToolDomain { name: "browser", count: 80, summary: "navigate, click, screenshot, cdp, cookies" },
    ToolDomain { name: "github", count: 60, summary: "pr_list, pr_diff, issues, checks, reviews" },
    ToolDomain { name: "git", count: 51, summary: "status, diff, commit, branch, rebase, stash" },
    ToolDomain { name: "plugins", count: 47, summary: "load, transpile, permissions, hooks, state" },
    ToolDomain { name: "fs", count: 45, summary: "read, write, watch, tree, search, stat" },
    ToolDomain { name: "runtimeEnv", count: 43, summary: "ssh, docker, wsl, remote_store, env_vars" },
    ToolDomain { name: "pty", count: 42, summary: "spawn, resize, write, signal, scrollback" },
    ToolDomain { name: "ui", count: 38, summary: "layout, tabs, split, theme, notifications" },
    ToolDomain { name: "core", count: 37, summary: "identity, startup, keyboard, compile_cache" },
    ToolDomain { name: "worktrees", count: 30, summary: "create, list, stat, catalog, remove, sync" },
    ToolDomain { name: "gitlab", count: 28, summary: "mr_list, pipelines, issues, comments" },
    ToolDomain { name: "jira", count: 28, summary: "search, create_issue, transition, sprints" },
    ToolDomain { name: "skills", count: 25, summary: "install, catalog, invoke, validate" },
    ToolDomain { name: "ssh", count: 25, summary: "connect, targets, tunnel, sftp, trust" },
    ToolDomain { name: "linear", count: 24, summary: "issues, teams, cycles, projects, labels" },
    ToolDomain { name: "rateLimits", count: 21, summary: "claude, codex, quotas, reset_windows" },
    ToolDomain { name: "repos", count: 20, summary: "open, clone, index, metadata, remotes" },
    ToolDomain { name: "speech", count: 17, summary: "transcribe_cpp, vulkan, stt_worker" },
    ToolDomain { name: "vault", count: 13, summary: "list_sessions, search, handoff, resume" },
    ToolDomain { name: "agentState", count: 13, summary: "snapshot, verdicts, reconcile, interrupt" },
    ToolDomain { name: "mobile", count: 13, summary: "pair, mirror_pty, encrypt_nacl, push" },
    ToolDomain { name: "claudeAccts", count: 9, summary: "switch, fork_session, profile_setup" },
    ToolDomain { name: "codexAccts", count: 11, summary: "copies, disk_usage, project_trust" },
];

/// AZAZEL CLI & skill module catalog (45 groups).
pub const AZAZEL_SKILL_GROUPS: &[SkillGroup] = &[
    SkillGroup { name: "agents", items: "agent-launch, agent-hooks, agent-models, agent-send-wait, chat" },
    SkillGroup { name: "orchestration", items: "teams, tmux-shim, claude-teams, recovery, caller-identity" },
    SkillGroup { name: "automations", items: "bot-create, event-triggers, watch-pr, workflow-run, cron" },
    SkillGroup { name: "bots", items: "composio, connectors, reply-card, google-setup, work-items" },
    SkillGroup { name: "browser", items: "capture, extension-host, cookies, guest-preload, offscreen" },
    SkillGroup { name: "chat-apps", items: "slack, telegram, lark, imessage-worker, webhooks" },
    SkillGroup { name: "workspaces", items: "projects, worktrees, workspace-ports, tab-reference, profiles" },
    SkillGroup { name: "mcp", items: "agent-files, connect-bridge, tool-token, direct-mcp" },
    SkillGroup { name: "session-vault", items: "history, scanner-service, sqlite-reader, journal-sql" },
    SkillGroup { name: "trackers", items: "github, gitlab, jira, linear, specs" },
    SkillGroup { name: "runtime", items: "daemon, relay, ssh2, wsl-hosts, ephemeral-vm" },
    SkillGroup { name: "media-speech", items: "screenshots, stt-worker, transcribe-cpp, pdf-preview" },
    SkillGroup { name: "dev-tools", items: "files, emulator, sidecar, diagnostics, server" },
];

pub fn probe_agents() -> Vec<DetectedAgent> {
    let specs: &[(&str, &str, &str)] = &[
        ("claude", "--version", "Anthropic Claude Code CLI"),
        ("codex", "--version", "OpenAI Codex CLI agent"),
        ("gemini", "--version", "Google Gemini CLI agent"),
        ("git", "--version", "Git worktree & VCS engine"),
        ("rustc", "--version", "Rust native compiler"),
        ("cargo", "--version", "Rust build & package tool"),
        ("node", "--version", "Node.js runtime host"),
        ("python3", "--version", "Python 3 scripting runtime"),
        ("docker", "--version", "Containerized agent sandbox"),
    ];

    specs
        .iter()
        .map(|(cmd, arg, role)| {
            let out = Command::new(cmd).arg(arg).output();
            match out {
                Ok(o) if o.status.success() => {
                    let text = String::from_utf8_lossy(&o.stdout);
                    let first = text.lines().next().unwrap_or("ok").trim().to_string();
                    let short = if first.len() > 28 {
                        format!("{}...", &first[..25])
                    } else {
                        first
                    };
                    DetectedAgent {
                        name: cmd,
                        installed: true,
                        version: short,
                        role,
                    }
                }
                _ => DetectedAgent {
                    name: cmd,
                    installed: false,
                    version: "not found".to_string(),
                    role,
                },
            }
        })
        .collect()
}

pub fn scan_git_worktrees() -> Vec<WorktreeEntry> {
    let out = Command::new("git")
        .args(["worktree", "list", "--porcelain"])
        .output();
    if let Ok(o) = out {
        if o.status.success() {
            let text = String::from_utf8_lossy(&o.stdout);
            let mut entries = Vec::new();
            let mut path = String::new();
            let mut commit = String::new();
            let mut branch = String::new();
            for line in text.lines() {
                if let Some(p) = line.strip_prefix("worktree ") {
                    if !path.is_empty() {
                        entries.push(WorktreeEntry {
                            path: path.clone(),
                            branch: if branch.is_empty() { "detached".into() } else { branch.clone() },
                            commit: commit.clone(),
                        });
                    }
                    path = p.to_string();
                    commit.clear();
                    branch.clear();
                } else if let Some(h) = line.strip_prefix("HEAD ") {
                    commit = h.chars().take(8).collect();
                } else if let Some(b) = line.strip_prefix("branch refs/heads/") {
                    branch = b.to_string();
                }
            }
            if !path.is_empty() {
                entries.push(WorktreeEntry {
                    path,
                    branch: if branch.is_empty() { "detached".into() } else { branch },
                    commit,
                });
            }
            if !entries.is_empty() {
                return entries;
            }
        }
    }

    vec![
        WorktreeEntry {
            path: std::env::current_dir()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| ".".into()),
            branch: "no-git-repo".into(),
            commit: "--------".into(),
        },
        WorktreeEntry {
            path: "Tip: launch inside any git repo to inspect live worktrees".into(),
            branch: "info".into(),
            commit: "azazel".into(),
        },
    ]
}
