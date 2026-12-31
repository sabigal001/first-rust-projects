"use client";

import React, { useState } from "react";
import { Activity, CheckCircle2, Globe, Play, RefreshCw, XCircle, Zap } from "lucide-react";

interface ProbeResult {
  target: string;
  method: string;
  total_requests: number;
  concurrency: number;
  succeeded: number;
  failed: number;
  wall_ms: number;
  rps: number;
  total_bytes: number;
  latency_ms: {
    min: number;
    mean: number;
    p50: number;
    p95: number;
    max: number;
  };
  latencies: number[];
  statuses: Record<string, number>;
  errors: string[];
}

const PRESETS = [
  { label: "Lambda Health", url: "https://lambda.pythonanywhere.com/api/health/" },
  { label: "Lambda Questions (110)", url: "https://lambda.pythonanywhere.com/api/v2/questions/" },
  { label: "Lambda Web", url: "https://lambda-wheat.vercel.app/" },
  { label: "FleetLog Backend", url: "https://muiz.pythonanywhere.com/api/health/" },
  { label: "REPLOG Web", url: "https://replog-lemon.vercel.app/" },
];

export default function PulseCheckDashboard() {
  const [url, setUrl] = useState("https://lambda.pythonanywhere.com/api/health/");
  const [requests, setRequests] = useState(8);
  const [concurrency, setConcurrency] = useState(4);
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<ProbeResult | null>(null);
  const [matrixResults, setMatrixResults] = useState<ProbeResult[]>([]);
  const [matrixLoading, setMatrixLoading] = useState(false);
  const [error, setError] = useState("");

  const runProbe = async (targetUrl = url) => {
    setError("");
    setLoading(true);
    try {
      const res = await fetch("/api/probe", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ url: targetUrl, requests, concurrency }),
      });
      const data = await res.json();
      if (!res.ok) throw new Error(data.error || "Probe failed");
      setResult(data);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Unable to probe URL");
    } finally {
      setLoading(false);
    }
  };

  const runMatrix = async () => {
    setMatrixLoading(true);
    setMatrixResults([]);
    const out: ProbeResult[] = [];
    for (const preset of PRESETS) {
      try {
        const res = await fetch("/api/probe", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ url: preset.url, requests: 2, concurrency: 2 }),
        });
        const data = await res.json();
        if (res.ok) out.push(data);
      } catch {
        // ignore single failure
      }
    }
    setMatrixResults(out);
    setMatrixLoading(false);
  };

  return (
    <main className="min-h-screen max-w-5xl mx-auto px-4 sm:px-6 py-10 space-y-6">
      <header className="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-zinc-800 pb-6">
        <div>
          <div className="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-indigo-500/10 border border-indigo-500/30 text-indigo-300 text-xs font-semibold mb-2">
            <Activity className="w-3.5 h-3.5" />
            PulseCheck Live Monitor
          </div>
          <h1 className="text-2xl sm:text-3xl font-bold tracking-tight">
            HTTPS Endpoint Benchmarker & Matrix
          </h1>
          <p className="text-sm text-zinc-400 mt-1">
            Test latency, throughput, and uptime for <code className="text-indigo-300">https://lambda.pythonanywhere.com</code> and your live deployments.
          </p>
        </div>
        <button
          onClick={() => void runMatrix()}
          disabled={matrixLoading}
          className="inline-flex items-center gap-2 px-4 py-2.5 rounded-xl bg-zinc-900 hover:bg-zinc-800 border border-zinc-700 text-xs font-semibold shrink-0 disabled:opacity-60"
        >
          <RefreshCw className={`w-4 h-4 ${matrixLoading ? "animate-spin" : ""}`} />
          {matrixLoading ? "Checking all sites..." : "Check All My Live Apps"}
        </button>
      </header>

      {/* Presets */}
      <div className="flex flex-wrap gap-2">
        {PRESETS.map((p) => (
          <button
            key={p.url}
            onClick={() => {
              setUrl(p.url);
              void runProbe(p.url);
            }}
            className="px-3 py-1.5 rounded-lg text-xs font-medium bg-zinc-900 border border-zinc-800 hover:border-indigo-500 text-zinc-200 transition-colors"
          >
            {p.label}
          </button>
        ))}
      </div>

      {/* Benchmark Form */}
      <section className="rounded-2xl border border-zinc-800 bg-[#121216] p-5 space-y-4">
        <div className="flex flex-col sm:flex-row gap-3">
          <div className="relative flex-1">
            <Globe className="w-4 h-4 text-zinc-500 absolute left-3.5 top-1/2 -translate-y-1/2" />
            <input
              type="url"
              value={url}
              onChange={(e) => setUrl(e.target.value)}
              placeholder="https://lambda.pythonanywhere.com/api/health/"
              className="w-full pl-10 pr-3.5 py-2.5 rounded-xl bg-[#0a0a0c] border border-zinc-800 text-sm focus:outline-none focus:border-indigo-500"
            />
          </div>
          <input
            type="number"
            min={1}
            max={25}
            value={requests}
            onChange={(e) => setRequests(Number(e.target.value))}
            title="Total requests (1-25)"
            className="w-full sm:w-24 px-3 py-2.5 rounded-xl bg-[#0a0a0c] border border-zinc-800 text-sm"
          />
          <input
            type="number"
            min={1}
            max={10}
            value={concurrency}
            onChange={(e) => setConcurrency(Number(e.target.value))}
            title="Concurrency (1-10)"
            className="w-full sm:w-24 px-3 py-2.5 rounded-xl bg-[#0a0a0c] border border-zinc-800 text-sm"
          />
          <button
            onClick={() => void runProbe()}
            disabled={loading}
            className="inline-flex items-center justify-center gap-2 px-5 py-2.5 rounded-xl bg-indigo-600 hover:bg-indigo-700 text-white text-sm font-semibold disabled:opacity-60"
          >
            <Play className="w-4 h-4" />
            {loading ? "Probing..." : "Run Probe"}
          </button>
        </div>

        {error && (
          <div className="p-3 rounded-xl bg-rose-500/10 border border-rose-500/30 text-sm text-rose-300">
            {error}
          </div>
        )}

        {result && (
          <div className="space-y-4 pt-2">
            <div className="grid grid-cols-2 sm:grid-cols-5 gap-3">
              {[
                { label: "Throughput", val: `${result.rps} req/s` },
                { label: "p50 Latency", val: `${result.latency_ms.p50} ms` },
                { label: "p95 Latency", val: `${result.latency_ms.p95} ms` },
                { label: "Min / Max", val: `${result.latency_ms.min} / ${result.latency_ms.max} ms` },
                { label: "Success", val: `${result.succeeded} / ${result.total_requests}` },
              ].map((stat) => (
                <div key={stat.label} className="rounded-xl bg-[#0a0a0c] border border-zinc-800 p-3.5">
                  <p className="text-[11px] uppercase tracking-wider text-zinc-400">{stat.label}</p>
                  <p className="text-lg font-bold mt-1">{stat.val}</p>
                </div>
              ))}
            </div>

            <div className="rounded-xl bg-[#0a0a0c] border border-zinc-800 p-4">
              <p className="text-xs font-semibold text-zinc-400 mb-2 flex items-center gap-1.5">
                <Zap className="w-3.5 h-3.5 text-indigo-400" />
                Raw Probe JSON
              </p>
              <pre className="text-xs text-indigo-300 overflow-x-auto">
                {JSON.stringify(result, null, 2)}
              </pre>
            </div>
          </div>
        )}
      </section>

      {/* Matrix Results */}
      {matrixResults.length > 0 && (
        <section className="rounded-2xl border border-zinc-800 bg-[#121216] p-5 space-y-3">
          <h2 className="font-bold text-base">Live App Health Matrix</h2>
          <div className="divide-y divide-zinc-800">
            {matrixResults.map((m) => (
              <div key={m.target} className="py-3 flex items-center justify-between gap-4 text-sm">
                <div className="flex items-center gap-2.5 min-w-0">
                  {m.failed === 0 ? (
                    <CheckCircle2 className="w-4 h-4 text-emerald-500 shrink-0" />
                  ) : (
                    <XCircle className="w-4 h-4 text-rose-500 shrink-0" />
                  )}
                  <span className="truncate font-mono text-xs">{m.target}</span>
                </div>
                <div className="flex items-center gap-3 shrink-0 text-xs">
                  <span className="text-zinc-400">p50: {m.latency_ms.p50} ms</span>
                  <span className="px-2 py-0.5 rounded bg-emerald-500/15 text-emerald-300 font-semibold">
                    {Object.keys(m.statuses).join(", ") || "ERR"}
                  </span>
                </div>
              </div>
            ))}
          </div>
        </section>
      )}
    </main>
  );
}
