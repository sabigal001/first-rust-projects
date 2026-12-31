"use client";

import React, { useState } from "react";
import {
  Activity,
  ArrowUpRight,
  BarChart3,
  Check,
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  Copy,
  Globe,
  Play,
  RefreshCw,
  ShieldCheck,
  Terminal,
  XCircle,
  Zap,
} from "lucide-react";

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
  const [method, setMethod] = useState<"GET" | "HEAD">("GET");
  const [requests, setRequests] = useState(8);
  const [concurrency, setConcurrency] = useState(4);
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<ProbeResult | null>(null);
  const [matrixResults, setMatrixResults] = useState<ProbeResult[]>([]);
  const [matrixLoading, setMatrixLoading] = useState(false);
  const [showRaw, setShowRaw] = useState(false);
  const [copiedJson, setCopiedJson] = useState(false);
  const [error, setError] = useState("");

  const runProbe = async (targetUrl = url) => {
    setError("");
    setLoading(true);
    try {
      const res = await fetch("/api/probe", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ url: targetUrl, method, requests, concurrency }),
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
          body: JSON.stringify({ url: preset.url, method: "GET", requests: 2, concurrency: 2 }),
        });
        const data = await res.json();
        if (res.ok) out.push(data);
      } catch {
        // continue remaining targets
      }
    }
    setMatrixResults(out);
    setMatrixLoading(false);
  };

  const maxLatency = result ? Math.max(...result.latencies, 1) : 1;

  return (
    <div className="min-h-screen bg-[#07070a] text-slate-100 flex flex-col">
      {/* Floating Glass Header */}
      <div className="sticky top-3 z-40 px-4 sm:px-6">
        <header className="max-w-6xl mx-auto h-16 px-4 sm:px-5 rounded-2xl border border-zinc-800/90 bg-[#111116]/80 backdrop-blur-xl flex items-center justify-between gap-4 shadow-2xl">
          <div className="flex items-center gap-3">
            <div className="w-9 h-9 rounded-xl bg-gradient-to-br from-indigo-500 to-violet-600 flex items-center justify-center shadow-lg shadow-indigo-600/25">
              <Activity className="w-5 h-5 text-white" />
            </div>
            <div>
              <span className="font-bold text-base tracking-tight block leading-none">
                PulseCheck
              </span>
              <span className="text-[10px] uppercase tracking-wider text-zinc-400">
                HTTPS Latency & Uptime
              </span>
            </div>
          </div>

          <div className="flex items-center gap-2.5">
            <a
              href="https://github.com/sabigal001/first-rust-projects"
              target="_blank"
              rel="noreferrer"
              className="hidden sm:inline-flex items-center gap-1.5 px-3.5 py-2 rounded-xl border border-zinc-800 bg-zinc-900/70 hover:border-zinc-700 text-xs font-medium text-zinc-300"
            >
              Rust CLI + Repo
              <ArrowUpRight className="w-3.5 h-3.5" />
            </a>
            <button
              onClick={() => void runMatrix()}
              disabled={matrixLoading}
              className="inline-flex items-center gap-2 px-4 py-2 rounded-xl bg-indigo-600 hover:bg-indigo-700 text-white text-xs font-semibold transition-colors disabled:opacity-60"
            >
              <RefreshCw className={`w-3.5 h-3.5 ${matrixLoading ? "animate-spin" : ""}`} />
              {matrixLoading ? "Checking..." : "Check All Live Apps"}
            </button>
          </div>
        </header>
      </div>

      <main className="flex-1 max-w-6xl w-full mx-auto px-4 sm:px-6 py-10 sm:py-14 space-y-10">
        {/* Hero */}
        <section className="grid lg:grid-cols-12 gap-8 items-center">
          <div className="lg:col-span-7 space-y-5">
            <div className="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-emerald-500/10 border border-emerald-500/25 text-emerald-300 text-xs font-semibold">
              <span className="w-2 h-2 rounded-full bg-emerald-400 animate-pulse" />
              Server-Side HTTPS Probe · Zero CORS Blocks
            </div>
            <h1 className="text-3xl sm:text-5xl font-bold tracking-tight leading-[1.08]">
              Benchmark live APIs in seconds, straight from the browser.
            </h1>
            <p className="text-sm sm:text-base text-zinc-400 max-w-xl leading-relaxed">
              Measure real p50/p95 response times, concurrent throughput, and uptime across your PythonAnywhere backends and Vercel apps — backed by our pure-Rust CLI engine for local terminal runs.
            </p>
            <div className="flex flex-wrap gap-2 pt-1">
              {PRESETS.map((p) => (
                <button
                  key={p.url}
                  onClick={() => {
                    setUrl(p.url);
                    void runProbe(p.url);
                  }}
                  className={`px-3 py-1.5 rounded-xl text-xs font-medium border transition-colors ${
                    url === p.url
                      ? "bg-indigo-600/20 border-indigo-500 text-indigo-200"
                      : "bg-zinc-900/80 border-zinc-800 hover:border-zinc-700 text-zinc-300"
                  }`}
                >
                  {p.label}
                </button>
              ))}
            </div>
          </div>

          {/* Feature mini-cards */}
          <div className="lg:col-span-5 grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-1 gap-3">
            {[
              {
                icon: Zap,
                title: "Concurrent Workers",
                desc: "Fire parallel HTTPS probes from Vercel edge/Node workers and inspect per-request timing.",
              },
              {
                icon: ShieldCheck,
                title: "Full Health Matrix",
                desc: "Check Lambda, FleetLog, and REPLOG endpoints in one click to spot slow or failing routes.",
              },
              {
                icon: Terminal,
                title: "Matching Rust CLI",
                desc: "Run the exact same benchmarks locally at native speed with cargo run -- bench.",
              },
            ].map((item) => {
              const Icon = item.icon;
              return (
                <div
                  key={item.title}
                  className="rounded-2xl border border-zinc-800/90 bg-[#111116] p-4 flex items-start gap-3.5"
                >
                  <div className="w-9 h-9 rounded-xl bg-indigo-500/15 text-indigo-400 flex items-center justify-center shrink-0">
                    <Icon className="w-4 h-4" />
                  </div>
                  <div>
                    <p className="font-semibold text-sm">{item.title}</p>
                    <p className="text-xs text-zinc-400 mt-0.5 leading-relaxed">{item.desc}</p>
                  </div>
                </div>
              );
            })}
          </div>
        </section>

        {/* Interactive Benchmarker Card */}
        <section className="rounded-3xl border border-zinc-800 bg-[#111116] p-5 sm:p-6 space-y-5 shadow-2xl">
          <div className="flex flex-col md:flex-row gap-3">
            <select
              value={method}
              onChange={(e) => setMethod(e.target.value as "GET" | "HEAD")}
              className="px-3 py-2.5 rounded-xl bg-[#07070a] border border-zinc-800 text-xs font-bold text-indigo-300"
            >
              <option value="GET">GET</option>
              <option value="HEAD">HEAD</option>
            </select>

            <div className="relative flex-1">
              <Globe className="w-4 h-4 text-zinc-500 absolute left-3.5 top-1/2 -translate-y-1/2" />
              <input
                type="url"
                value={url}
                onChange={(e) => setUrl(e.target.value)}
                placeholder="https://lambda.pythonanywhere.com/api/health/"
                className="w-full pl-10 pr-3.5 py-2.5 rounded-xl bg-[#07070a] border border-zinc-800 text-sm focus:outline-none focus:border-indigo-500"
              />
            </div>

            <div className="flex gap-2">
              <label
                title="Total number of requests to send (1-25)"
                className="flex items-center gap-1.5 px-3 rounded-xl bg-[#07070a] border border-zinc-800 text-xs text-zinc-400"
              >
                <span>Requests</span>
                <input
                  type="number"
                  min={1}
                  max={25}
                  value={requests}
                  onChange={(e) => setRequests(Number(e.target.value))}
                  className="w-11 bg-transparent text-white font-semibold focus:outline-none"
                />
              </label>
              <label
                title="How many parallel connections run at the same time (1-10)"
                className="flex items-center gap-1.5 px-3 rounded-xl bg-[#07070a] border border-zinc-800 text-xs text-zinc-400"
              >
                <span>Parallel</span>
                <input
                  type="number"
                  min={1}
                  max={10}
                  value={concurrency}
                  onChange={(e) => setConcurrency(Number(e.target.value))}
                  className="w-10 bg-transparent text-white font-semibold focus:outline-none"
                />
              </label>
            </div>

            <button
              onClick={() => void runProbe()}
              disabled={loading}
              className="inline-flex items-center justify-center gap-2 px-5 py-2.5 rounded-xl bg-indigo-600 hover:bg-indigo-700 text-white text-sm font-semibold disabled:opacity-60 shrink-0"
            >
              <Play className="w-4 h-4" />
              {loading ? "Probing..." : "Run Probe"}
            </button>
          </div>

          {error && (
            <div className="p-3.5 rounded-xl bg-rose-500/10 border border-rose-500/30 text-sm text-rose-300">
              {error}
            </div>
          )}

          {result && (
            <div className="space-y-5 pt-2">
              <div className="grid grid-cols-2 sm:grid-cols-5 gap-3">
                {[
                  { label: "Throughput", val: `${result.rps} req/s` },
                  { label: "p50 Latency", val: `${result.latency_ms.p50} ms` },
                  { label: "p95 Latency", val: `${result.latency_ms.p95} ms` },
                  { label: "Min / Max", val: `${result.latency_ms.min} / ${result.latency_ms.max} ms` },
                  { label: "Success Rate", val: `${result.succeeded} / ${result.total_requests}` },
                ].map((stat) => (
                  <div
                    key={stat.label}
                    className="rounded-2xl bg-[#07070a] border border-zinc-800/90 p-4"
                  >
                    <p className="text-[11px] uppercase tracking-wider text-zinc-400">{stat.label}</p>
                    <p className="text-lg font-bold mt-1">{stat.val}</p>
                  </div>
                ))}
              </div>

              {/* Per-request latency bars */}
              {result.latencies.length > 0 && (
                <div className="rounded-2xl bg-[#07070a] border border-zinc-800 p-4 space-y-3">
                  <div className="flex items-center justify-between text-xs">
                    <span className="font-semibold text-zinc-300 flex items-center gap-1.5">
                      <BarChart3 className="w-4 h-4 text-indigo-400" />
                      Per-Request Latency Distribution
                    </span>
                    <span className="text-zinc-500">
                      Status: {Object.entries(result.statuses).map(([k, v]) => `HTTP ${k} (${v})`).join(", ")}
                    </span>
                  </div>
                  <div className="flex items-end gap-1.5 h-24 pt-2">
                    {result.latencies.map((ms, i) => {
                      const heightPct = Math.max(12, Math.round((ms / maxLatency) * 100));
                      return (
                        <div key={i} className="flex-1 flex flex-col items-center gap-1 group">
                          <div
                            title={`Request #${i + 1}: ${ms} ms`}
                            style={{ height: `${heightPct}%` }}
                            className="w-full rounded-t-md bg-gradient-to-t from-indigo-600 to-violet-400 opacity-85 group-hover:opacity-100 transition-opacity"
                          />
                          <span className="text-[9px] text-zinc-500">{Math.round(ms)}</span>
                        </div>
                      );
                    })}
                  </div>
                </div>
              )}

              <div>
                <div className="flex items-center justify-between gap-2">
                  <button
                    onClick={() => setShowRaw((s) => !s)}
                    className="inline-flex items-center gap-1.5 text-xs font-semibold text-zinc-400 hover:text-white"
                  >
                    {showRaw ? <ChevronUp className="w-4 h-4" /> : <ChevronDown className="w-4 h-4" />}
                    {showRaw ? "Hide Raw JSON" : "Inspect Raw JSON"}
                  </button>
                  {showRaw && (
                    <button
                      onClick={() => {
                        void navigator.clipboard.writeText(JSON.stringify(result, null, 2));
                        setCopiedJson(true);
                        setTimeout(() => setCopiedJson(false), 1800);
                      }}
                      className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-zinc-700 bg-zinc-900 hover:border-indigo-500 text-xs font-semibold text-zinc-200 transition-colors"
                    >
                      {copiedJson ? (
                        <>
                          <Check className="w-3.5 h-3.5 text-emerald-400" />
                          <span className="text-emerald-300">Copied</span>
                        </>
                      ) : (
                        <>
                          <Copy className="w-3.5 h-3.5" />
                          <span>Copy JSON</span>
                        </>
                      )}
                    </button>
                  )}
                </div>
                {showRaw && (
                  <pre className="mt-2 rounded-2xl bg-[#07070a] border border-zinc-800 p-4 text-xs text-indigo-300 overflow-x-auto">
                    {JSON.stringify(result, null, 2)}
                  </pre>
                )}
              </div>
            </div>
          )}
        </section>

        {/* Matrix Results */}
        {matrixResults.length > 0 && (
          <section className="rounded-3xl border border-zinc-800 bg-[#111116] p-5 sm:p-6 space-y-4">
            <h2 className="font-bold text-lg">Live App Health Matrix</h2>
            <div className="divide-y divide-zinc-800/80">
              {matrixResults.map((m) => (
                <div
                  key={m.target}
                  className="py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-2 text-sm"
                >
                  <div className="flex items-center gap-2.5 min-w-0">
                    {m.failed === 0 ? (
                      <CheckCircle2 className="w-4 h-4 text-emerald-400 shrink-0" />
                    ) : (
                      <XCircle className="w-4 h-4 text-rose-400 shrink-0" />
                    )}
                    <span className="truncate font-mono text-xs text-zinc-200">{m.target}</span>
                  </div>
                  <div className="flex items-center gap-3 shrink-0 text-xs">
                    <span className="text-zinc-400">p50: {m.latency_ms.p50} ms</span>
                    <span className="px-2.5 py-0.5 rounded-full bg-emerald-500/15 text-emerald-300 font-semibold">
                      {Object.keys(m.statuses).map((k) => `HTTP ${k}`).join(", ") || "ERR"}
                    </span>
                  </div>
                </div>
              ))}
            </div>
          </section>
        )}
      </main>

      <footer className="border-t border-zinc-900 py-6 px-4 sm:px-6 text-center text-xs text-zinc-500">
        PulseCheck · Built with Rust + Next.js on Vercel
      </footer>
    </div>
  );
}
