#!/usr/bin/env node
/**
 * AZAZEL MCP Server (stdio JSON-RPC 2.0, zero external dependencies)
 * Connects Google Antigravity directly to:
 *  - Live AZAZEL Cloudflare Workers AI endpoint (/api/chat, /api/health)
 *  - Local multi-account rotation pool (~/.config/azazel/accounts.json, masked only)
 *  - Active env exporter (~/.config/azazel/active.env, chmod 0600)
 */
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import readline from "node:readline";

const WORKER_URL = process.env.AZAZEL_WORKER_URL || "https://azazel-preview.gbetokuon.workers.dev";
const CFG_DIR = path.join(os.homedir(), ".config", "azazel");
const ACC_PATH = path.join(CFG_DIR, "accounts.json");
const ENV_PATH = path.join(CFG_DIR, "active.env");

function maskKey(k) {
  if (!k) return "oauth-profile";
  if (k.length < 10) return "••••••••";
  return `${k.slice(0, 6)}••••${k.slice(-4)}`;
}

function readState() {
  try {
    return JSON.parse(fs.readFileSync(ACC_PATH, "utf8"));
  } catch {
    return null;
  }
}

function writeActiveEnv(state) {
  const a = (state.accounts || []).find((x) => x.id === state.activeId) || (state.accounts || [])[0];
  if (!a) return;
  fs.mkdirSync(CFG_DIR, { recursive: true, mode: 0o700 });
  const pdir = path.join(CFG_DIR, "profiles", a.id);
  const lines = [
    `# AZAZEL Auto-Rotated Active Profile (${new Date().toISOString()})`,
    `export AZAZEL_ACTIVE_ID="${a.id}"`,
    `export AZAZEL_PROVIDER="${a.provider}"`,
    `export AZAZEL_ACCOUNT="${a.label}"`,
  ];
  if (a.provider === "antigravity") {
    lines.push(`export AGY_HOME="${pdir}"`);
    if (a.apiKey) lines.push(`export GEMINI_API_KEY="${a.apiKey}"`);
  } else if (a.provider === "claude") {
    lines.push(`export CLAUDE_CONFIG_DIR="${pdir}"`);
    if (a.apiKey) lines.push(`export ANTHROPIC_API_KEY="${a.apiKey}"`);
  } else if (a.provider === "codex") {
    lines.push(`export CODEX_HOME="${pdir}"`);
    if (a.apiKey) lines.push(`export OPENAI_API_KEY="${a.apiKey}"`);
  } else if (a.provider === "gemini") {
    if (a.apiKey) lines.push(`export GEMINI_API_KEY="${a.apiKey}"`);
  } else if (a.apiKey) {
    lines.push(`export OPENAI_API_KEY="${a.apiKey}"`);
  }
  fs.writeFileSync(ENV_PATH, lines.join("\n") + "\n", { mode: 0o600 });
}

const TOOLS = [
  {
    name: "azazel_status",
    description:
      "Check live health of the AZAZEL Cloudflare Worker (Workers AI binding, debugId, colo) and summarize the local multi-account pool and token-saving preset.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
  },
  {
    name: "azazel_chat",
    description:
      "Send a prompt to AZAZEL's live Cloudflare Workers AI model (free tier Llama 3.3 70B or Llama 3.2 11B) and return the reply plus token/speed telemetry.",
    inputSchema: {
      type: "object",
      properties: {
        prompt: { type: "string", description: "User message to send to AZAZEL Workers AI." },
        model: {
          type: "string",
          enum: [
            "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
            "@cf/meta/llama-3.2-11b-vision-instruct",
          ],
          description: "Optional Workers AI model ID.",
        },
      },
      required: ["prompt"],
      additionalProperties: false,
    },
  },
  {
    name: "azazel_list_accounts",
    description:
      "List accounts in the local AZAZEL rotation pool (~/.config/azazel/accounts.json) with masked key previews, quota usage percentages, and auto-rotation settings.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
  },
  {
    name: "azazel_rotate",
    description:
      "Rotate the active account in the local AZAZEL pool to the next healthy account below the quota threshold and refresh ~/.config/azazel/active.env.",
    inputSchema: {
      type: "object",
      properties: {
        reason: { type: "string", description: "Optional reason for rotation log." },
      },
      additionalProperties: false,
    },
  },
];

async function handleTool(name, args = {}) {
  if (name === "azazel_status") {
    let remote = null;
    try {
      const r = await fetch(`${WORKER_URL}/api/health?debugId=agy-mcp-status`);
      remote = await r.json();
    } catch (e) {
      remote = { ok: false, error: e.message };
    }
    const state = readState();
    const localSummary = state
      ? {
          activeId: state.activeId,
          accountCount: (state.accounts || []).length,
          autoRotate: Boolean(state.autoRotate),
          strategy: state.strategy,
          threshold: state.threshold,
          preset: state.tokenConfig?.preset || "default",
        }
      : { note: "No ~/.config/azazel/accounts.json yet — open azazel-gui to initialize." };
    return { workerUrl: WORKER_URL, remote, localPool: localSummary };
  }

  if (name === "azazel_chat") {
    const prompt = String(args.prompt || "").trim();
    if (!prompt) throw new Error("prompt is required");
    const t0 = Date.now();
    const debugId = `agy-mcp-${t0.toString(36)}`;
    const r = await fetch(`${WORKER_URL}/api/chat`, {
      method: "POST",
      headers: { "content-type": "application/json", "x-debug-id": debugId },
      body: JSON.stringify({
        model: args.model || "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
        messages: [{ role: "user", content: prompt }],
      }),
    });
    const d = await r.json();
    const durMs = Math.max(1, Date.now() - t0);
    if (!r.ok || !d.ok) throw new Error(d.error || `HTTP ${r.status}`);
    const tps = Number((((d.outputTokens || 0) / durMs) * 1000).toFixed(1));
    return {
      model: d.model,
      reply: d.reply,
      inputTokens: d.inputTokens,
      outputTokens: d.outputTokens,
      durationMs: durMs,
      tokPerSec: tps,
      debugId,
    };
  }

  if (name === "azazel_list_accounts") {
    const state = readState();
    if (!state) {
      return { accounts: [], note: "No local pool saved yet at ~/.config/azazel/accounts.json" };
    }
    return {
      activeId: state.activeId,
      autoRotate: Boolean(state.autoRotate),
      strategy: state.strategy,
      threshold: state.threshold,
      accounts: (state.accounts || []).map((a) => ({
        id: a.id,
        provider: a.provider,
        label: a.label,
        auth: a.auth,
        keyPreview: maskKey(a.apiKey),
        used: a.used,
        limit: a.limit,
        usedPct: a.limit > 0 ? Math.min(100, Math.round((a.used / a.limit) * 100)) : 100,
        active: a.id === state.activeId,
      })),
    };
  }

  if (name === "azazel_rotate") {
    const state = readState();
    if (!state || !Array.isArray(state.accounts) || state.accounts.length === 0) {
      throw new Error("No accounts in ~/.config/azazel/accounts.json. Open azazel-gui to add accounts.");
    }
    const threshold = Number(state.threshold || 95);
    const pct = (a) => (a.limit > 0 ? Math.min(100, Math.round((a.used / a.limit) * 100)) : 100);
    const idx = state.accounts.findIndex((a) => a.id === state.activeId);
    const prev = idx >= 0 ? state.accounts[idx] : null;
    const candidates = state.accounts.filter((a) => a.id !== state.activeId && pct(a) < threshold);
    if (candidates.length === 0) {
      throw new Error(`No healthy account below threshold (${threshold}%).`);
    }
    let next = candidates[0];
    if (state.strategy === "highest-quota") {
      next = [...candidates].sort((a, b) => b.limit - b.used - (a.limit - a.used))[0];
    } else if (state.strategy === "lru") {
      next = [...candidates].sort((a, b) => (a.lastUsed || 0) - (b.lastUsed || 0))[0];
    } else {
      for (let i = 1; i <= state.accounts.length; i++) {
        const c = state.accounts[(idx + i) % state.accounts.length];
        if (c.id !== state.activeId && pct(c) < threshold) {
          next = c;
          break;
        }
      }
    }
    state.activeId = next.id;
    next.lastUsed = Date.now();
    state.events = state.events || [];
    state.events.unshift(
      `[${new Date().toTimeString().slice(0, 8)}] [mcp-rotate] (${args.reason || "antigravity"}) ${prev?.label || "none"} -> ${next.label} (${pct(next)}% used)`,
    );
    state.events = state.events.slice(0, 40);
    fs.writeFileSync(ACC_PATH, JSON.stringify(state, null, 2), { mode: 0o600 });
    writeActiveEnv(state);
    return {
      rotatedFrom: prev?.label || null,
      rotatedTo: next.label,
      provider: next.provider,
      usedPct: pct(next),
      envFile: ENV_PATH,
    };
  }

  throw new Error(`Unknown tool: ${name}`);
}

function send(obj) {
  process.stdout.write(JSON.stringify(obj) + "\n");
}

const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });
rl.on("line", async (line) => {
  if (!line.trim()) return;
  let req;
  try {
    req = JSON.parse(line);
  } catch {
    return;
  }
  const { id, method, params } = req;
  try {
    if (method === "initialize") {
      send({
        jsonrpc: "2.0",
        id,
        result: {
          protocolVersion: "2024-11-05",
          capabilities: { tools: {} },
          serverInfo: { name: "azazel-mcp", version: "1.0.0" },
        },
      });
    } else if (method === "notifications/initialized") {
      // no response required
    } else if (method === "tools/list") {
      send({ jsonrpc: "2.0", id, result: { tools: TOOLS } });
    } else if (method === "tools/call") {
      const result = await handleTool(params?.name, params?.arguments || {});
      send({
        jsonrpc: "2.0",
        id,
        result: { content: [{ type: "text", text: JSON.stringify(result, null, 2) }] },
      });
    } else if (id !== undefined) {
      send({ jsonrpc: "2.0", id, error: { code: -32601, message: `Method not found: ${method}` } });
    }
  } catch (err) {
    if (id !== undefined) {
      send({
        jsonrpc: "2.0",
        id,
        result: {
          isError: true,
          content: [{ type: "text", text: err instanceof Error ? err.message : String(err) }],
        },
      });
    }
  }
});
