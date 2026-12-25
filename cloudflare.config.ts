import { bindings, defineConfig } from "cf/config";
import * as entrypoint from "./worker/index.js" with { type: "cf-worker" };

export default defineConfig((ctx) => ({
  worker: {
    name: "azazel-preview",
    entrypoint,
    compatibilityDate: "2026-12-25",
    workersDev: true,
    previewUrls: true,
    env: {
      AI: bindings.ai(),
    },
    // Independent observability config per test-and-debug.mdx:
    // Full sampling on Previews without inflating production telemetry.
    observability: ctx.isPreview
      ? {
          enabled: true,
          headSamplingRate: 1,
          logs: {
            enabled: true,
            invocationLogs: true,
            headSamplingRate: 1,
            persist: true,
          },
          traces: {
            enabled: true,
            headSamplingRate: 1,
            persist: true,
          },
        }
      : {
          enabled: true,
          headSamplingRate: 1,
          logs: {
            enabled: true,
            invocationLogs: true,
            headSamplingRate: 1,
            persist: true,
          },
          traces: {
            enabled: true,
            headSamplingRate: 0.25,
            persist: true,
          },
        },
  },
}));
