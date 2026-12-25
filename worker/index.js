/**
 * AZAZEL Preview Worker
 * Implements structured JSON logging + `debugId` correlation
 * per Cloudflare Workers Previews test-and-debug.mdx.
 */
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

    let status = 200;
    let body;

    if (url.pathname === "/api/health" || url.pathname === "/") {
      body = {
        ok: true,
        service: "azazel-preview",
        isPreview,
        debugId,
        ray: request.headers.get("cf-ray") || null,
        colo: request.cf?.colo || null,
        timestamp: new Date().toISOString(),
        endpoints: ["/api/health", "/api/debug?debugId=<id>"],
      };
    } else if (url.pathname === "/api/debug") {
      body = {
        ok: true,
        debugId,
        method: request.method,
        path: url.pathname,
        isPreview,
        hasDebugQuery: url.searchParams.has("debugId"),
        hasDebugHeader: request.headers.has("x-debug-id"),
        colo: request.cf?.colo || null,
        country: request.cf?.country || null,
        ray: request.headers.get("cf-ray") || null,
      };
    } else {
      status = 404;
      body = {
        ok: false,
        error: "not_found",
        path: url.pathname,
        debugId,
      };
    }

    const durationMs = Date.now() - start;
    logEvent({
      level: status >= 400 ? "warn" : "info",
      event: "http_request",
      method: request.method,
      path: url.pathname,
      status,
      durationMs,
      isPreview,
      debugId,
      ray: request.headers.get("cf-ray") || null,
    });

    const headers = {
      "content-type": "application/json; charset=utf-8",
      "x-debug-id": debugId,
    };

    void env;
    void ctx;
    return new Response(JSON.stringify(body, null, 2), { status, headers });
  },
};
