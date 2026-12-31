import { NextRequest, NextResponse } from "next/server";

export const runtime = "nodejs";

export async function POST(req: NextRequest) {
  try {
    const body = await req.json();
    const rawUrl = String(body.url || "").trim();
    const method = String(body.method || "GET").toUpperCase();
    const count = Math.min(25, Math.max(1, Number(body.requests || 5)));
    const concurrency = Math.min(count, Math.max(1, Number(body.concurrency || 3)));

    if (!rawUrl.startsWith("https://") && !rawUrl.startsWith("http://")) {
      return NextResponse.json(
        { error: "URL must start with https:// or http://" },
        { status: 400 }
      );
    }

    const latencies: number[] = [];
    const statuses: Record<string, number> = {};
    const errors: string[] = [];
    let totalBytes = 0;
    let nextIdx = 0;
    const wallStart = Date.now();

    async function worker() {
      while (true) {
        const idx = nextIdx++;
        if (idx >= count) break;
        const start = performance.now();
        try {
          const controller = new AbortController();
          const timer = setTimeout(() => controller.abort(), 8000);
          const res = await fetch(rawUrl, {
            method,
            signal: controller.signal,
            cache: "no-store",
          });
          clearTimeout(timer);
          const text = await res.text();
          totalBytes += text.length;
          latencies.push(Number((performance.now() - start).toFixed(2)));
          const key = String(res.status);
          statuses[key] = (statuses[key] || 0) + 1;
        } catch (err) {
          if (errors.length < 3) {
            errors.push(err instanceof Error ? err.message : "Request failed");
          }
        }
      }
    }

    await Promise.all(Array.from({ length: concurrency }, () => worker()));
    const wallMs = Math.max(1, Date.now() - wallStart);

    const sorted = [...latencies].sort((a, b) => a - b);
    const pct = (p: number) =>
      sorted.length === 0
        ? 0
        : sorted[Math.min(sorted.length - 1, Math.round((sorted.length - 1) * p))];
    const mean =
      sorted.length === 0
        ? 0
        : Number((sorted.reduce((a, b) => a + b, 0) / sorted.length).toFixed(2));

    return NextResponse.json({
      target: rawUrl,
      method,
      total_requests: count,
      concurrency,
      succeeded: sorted.length,
      failed: count - sorted.length,
      wall_ms: wallMs,
      rps: Number(((count / wallMs) * 1000).toFixed(2)),
      total_bytes: totalBytes,
      latency_ms: {
        min: sorted[0] ?? 0,
        mean,
        p50: pct(0.5),
        p95: pct(0.95),
        max: sorted[sorted.length - 1] ?? 0,
      },
      latencies,
      statuses,
      errors,
    });
  } catch (err) {
    return NextResponse.json(
      { error: err instanceof Error ? err.message : "Invalid probe request" },
      { status: 400 }
    );
  }
}
