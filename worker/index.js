/**
 * AZAZEL Preview Worker
 * - Serves the full AZAZEL Hell-Goat Web Suite at GET /
 * - Provides real AI Chat via Cloudflare Workers AI at POST /api/chat
 * - Implements structured JSON logging + `debugId` correlation
 *   per Cloudflare Workers Previews test-and-debug.mdx
 */
import appHtml from "../gui/index.html?raw";

const ALLOWED_MODELS = new Set([
  "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
  "@cf/meta/llama-3.2-11b-vision-instruct",
]);

const DEFAULT_MODEL = "@cf/meta/llama-3.3-70b-instruct-fp8-fast";

const CORS_HEADERS = {
  "access-control-allow-origin": "*",
  "access-control-allow-methods": "GET, POST, OPTIONS",
  "access-control-allow-headers": "content-type, x-debug-id",
};

function logEvent(payload) {
  console.log(
    JSON.stringify({
      ts: new Date().toISOString(),
      service: "azazel-preview",
      ...payload,
    }),
  );
}

export default {
  async fetch(request, env, ctx) {
    const start = Date.now();
    const url = new URL(request.url);
    const debugId =
      url.searchParams.get("debugId") ||
      request.headers.get("x-debug-id") ||
      request.headers.get("cf-ray") ||
      crypto.randomUUID();
    const isPreview =
      url.hostname.includes("-azazel-preview.") || url.searchParams.has("preview");

    if (request.method === "OPTIONS") {
      return new Response(null, { status: 204, headers: { ...CORS_HEADERS, "x-debug-id": debugId } });
    }

    // Serve full AZAZEL GUI right at root /
    if ((request.method === "GET" || request.method === "HEAD") && (url.pathname === "/" || url.pathname === "/index.html")) {
      logEvent({
        level: "info",
        event: "serve_ui",
        method: request.method,
        path: url.pathname,
        status: 200,
        durationMs: Date.now() - start,
        isPreview,
        debugId,
      });
      return new Response(request.method === "HEAD" ? null : appHtml, {
        status: 200,
        headers: {
          "content-type": "text/html; charset=utf-8",
          "x-debug-id": debugId,
          "cache-control": "public, max-age=60",
        },
      });
    }

    let status = 200;
    let body;

    if (url.pathname === "/api/chat" && request.method === "POST") {
      try {
        const reqJson = await request.json();
        const model = ALLOWED_MODELS.has(reqJson?.model) ? reqJson.model : DEFAULT_MODEL;
        const rawMsgs = Array.isArray(reqJson?.messages) ? reqJson.messages : [];
        const messages = [
          {
            role: "system",
            content:
              "You are AZAZEL, a sharp, concise AI coding assistant running on Cloudflare Workers AI. Reply clearly in the user's language (Vietnamese if they write Vietnamese). Whenever you create or edit a file, ALWAYS wrap the complete file contents in a fenced code block with `file=<relative/path>` in the fence header, e.g. ```swift file=GameViewController.swift.",
          },
          ...rawMsgs
            .slice(-12)
            .filter((m) => m && typeof m.content === "string" && (m.role === "user" || m.role === "assistant"))
            .map((m) => ({ role: m.role, content: m.content.slice(0, 8000) })),
        ];

        const aiResult = await env.AI.run(model, { messages, max_tokens: 1024 });
        const reply =
          typeof aiResult?.response === "string"
            ? aiResult.response
            : aiResult?.choices?.[0]?.message?.content || JSON.stringify(aiResult);
        const inputTokens =
          aiResult?.usage?.prompt_tokens ||
          Math.max(8, Math.round(messages.map((m) => m.content.length).reduce((a, b) => a + b, 0) / 4));
        const outputTokens =
          aiResult?.usage?.completion_tokens || Math.max(8, Math.round(reply.length / 4));

        body = { ok: true, model, reply, inputTokens, outputTokens, debugId };
      } catch (err) {
        status = 500;
        body = { ok: false, error: err instanceof Error ? err.message : String(err), debugId };
      }
    } else if (url.pathname === "/api/health") {
      body = {
        ok: true,
        service: "azazel-preview",
        hasWorkersAI: Boolean(env?.AI),
        defaultModel: DEFAULT_MODEL,
        isPreview,
        debugId,
        ray: request.headers.get("cf-ray") || null,
        colo: request.cf?.colo || null,
        timestamp: new Date().toISOString(),
        endpoints: ["/", "/api/chat", "/api/health", "/api/debug?debugId=<id>"],
      };
    } else if (url.pathname === "/api/debug") {
      body = {
        ok: true,
        debugId,
        method: request.method,
        path: url.pathname,
        isPreview,
        hasWorkersAI: Boolean(env?.AI),
        hasDebugQuery: url.searchParams.has("debugId"),
        hasDebugHeader: request.headers.has("x-debug-id"),
        colo: request.cf?.colo || null,
        country: request.cf?.country || null,
        ray: request.headers.get("cf-ray") || null,
      };
    } else {
      status = 404;
      body = { ok: false, error: "not_found", path: url.pathname, debugId };
    }

    logEvent({
      level: status >= 400 ? "warn" : "info",
      event: "http_request",
      method: request.method,
      path: url.pathname,
      status,
      durationMs: Date.now() - start,
      isPreview,
      debugId,
      ray: request.headers.get("cf-ray") || null,
    });

    void ctx;
    return new Response(JSON.stringify(body, null, 2), {
      status,
      headers: {
        ...CORS_HEADERS,
        "content-type": "application/json; charset=utf-8",
        "x-debug-id": debugId,
      },
    });
  },
};
