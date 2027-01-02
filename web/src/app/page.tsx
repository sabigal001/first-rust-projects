"use client";

import React, { useEffect, useState } from "react";
import {
  Activity,
  ArrowUpRight,
  BarChart3,
  Check,
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  Copy,
  Gauge,
  Globe,
  Play,
  RefreshCw,
  ShieldCheck,
  UserCircle2,
  XCircle,
  Zap,
} from "lucide-react";
import { OnboardingGate, PulseProfile } from "@/components/OnboardingGate";
import { SpeedTestPanel } from "@/components/SpeedTestPanel";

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
  { label: "Lambda Questions", url: "https://lambda.pythonanywhere.com/api/v2/questions/" },
  { label: "Lambda Web", url: "https://lambda-wheat.vercel.app/" },
  { label: "FleetLog Backend", url: "https://muiz.pythonanywhere.com/api/health/" },
  { label: "REPLOG Web", url: "https://replog-lemon.vercel.app/" },
];

const PROFILE_KEY = "pulsecheck_profile_v1";

type TabKey = "speed" | "probe" | "matrix";

export default function PulseCheckDashboard() {
  const [profile, setProfile] = useState<PulseProfile | null>(null);
  const [hydrated, setHydrated] = useState(false);
  const [tab, setTab] = useState<TabKey>("speed");
  const [autoStartSpeed, setAutoStartSpeed] = useState(false);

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

  useEffect(() => {
    try {
      const saved = localStorage.getItem(PROFILE_KEY);
      if (saved) setProfile(JSON.parse(saved));
    } catch {
      // ignore storage errors
    }
    setHydrated(true);
  }, []);

  const handleEnter = (next: PulseProfile, startSpeed = false) => {
    setProfile(next);
    if (startSpeed) {
      setTab("speed");
      setAutoStartSpeed(true);
    }
    try {
      localStorage.setItem(PROFILE_KEY, JSON.stringify(next));
    } catch {
      // ignore
    }
  };

  const handleSwitchProfile = () => {
    setProfile(null);
    try {
      localStorage.removeItem(PROFILE_KEY);
    } catch {
      // ignore
    }
  };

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
    setTab("matrix");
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

  if (!hydrated) {
    return <div className="min-h-screen bg-[#101014]" />;
  }

  if (!profile) {
    return <OnboardingGate onEnter={handleEnter} />;
  }

  const maxLatency = result ? Math.max(...result.latencies, 1) : 1;

  return (
    <div className="min-h-screen bg-[#101014] text-[#F1F1F4] flex flex-col">
      {/* Compact Violet Issue Header */}
      <header className="sticky top-0 z-40 border-b border-[#2C2C3A] bg-[#101014]/90 backdrop-blur-md">
        <div className="max-w-6xl mx-auto px-4 sm:px-6 h-14 flex items-center justify-between gap-4">
          <div className="flex items-center gap-3 min-w-0">
            <div className="w-7 h-7 rounded-md bg-[#5E6AD2] flex items-center justify-center shrink-0">
              <Activity className="w-4 h-4 text-white" />
            </div>
            <div className="min-w-0">
              <span className="font-semibold text-sm tracking-tight block leading-none truncate">
                PulseCheck
              </span>
              <span className="text-[11px] text-[#8A8F98] truncate block mt-0.5">
                {profile.workspace}
              </span>
            </div>
          </div>

          <div className="flex items-center gap-2 shrink-0">
            <button
              onClick={handleSwitchProfile}
              title="Edit name or workspace"
              className="hidden sm:inline-flex items-center gap-1.5 h-8 px-2.5 rounded-md border border-[#2C2C3A] bg-[#1B1B25] hover:border-[#8A8F98] text-xs text-[#F1F1F4] transition-colors"
            >
              <UserCircle2 className="w-3.5 h-3.5 text-[#8A8F98]" />
              {profile.name}
            </button>
            <a
              href="https://github.com/sabigal001/first-rust-projects"
              target="_blank"
              rel="noreferrer"
              className="hidden md:inline-flex items-center gap-1 h-8 px-2.5 rounded-md border border-[#2C2C3A] bg-[#1B1B25] hover:border-[#8A8F98] text-xs text-[#8A8F98] hover:text-[#F1F1F4] transition-colors"
            >
              Rust CLI
              <ArrowUpRight className="w-3 h-3" />
            </a>
            <button
              onClick={() => void runMatrix()}
              disabled={matrixLoading}
              className="inline-flex items-center gap-1.5 h-8 px-3 rounded-md bg-[#5E6AD2] hover:bg-[#4E5BBF] text-white text-xs font-medium transition-colors disabled:opacity-60"
            >
              <RefreshCw className={`w-3.5 h-3.5 ${matrixLoading ? "animate-spin" : ""}`} />
              {matrixLoading ? "Checking..." : "Check All"}
            </button>
          </div>
        </div>
      </header>

      <main className="flex-1 max-w-6xl w-full mx-auto px-4 sm:px-6 py-7 space-y-6">
        {/* Welcome + Navigation Tabs */}
        <div className="flex flex-col sm:flex-row sm:items-end justify-between gap-4">
          <div>
            <h1 className="text-xl sm:text-2xl font-semibold tracking-[-0.02em] text-[#F1F1F4]">
              Welcome back, {profile.name}
            </h1>
            <p className="text-xs text-[#8A8F98] mt-1">
              Test your internet speed, benchmark live HTTPS endpoints, or monitor deployed apps.
            </p>
          </div>

          <nav className="inline-flex p-1 rounded-lg border border-[#2C2C3A] bg-[#1B1B25] self-start">
            {[
              { id: "speed" as TabKey, label: "Speed Test", icon: Gauge },
              { id: "probe" as TabKey, label: "API Probe", icon: Zap },
              { id: "matrix" as TabKey, label: "App Matrix", icon: ShieldCheck },
            ].map((item) => {
              const Icon = item.icon;
              const active = tab === item.id;
              return (
                <button
                  key={item.id}
                  onClick={() => setTab(item.id)}
                  className={`inline-flex items-center gap-1.5 h-8 px-3 rounded-md text-xs font-medium transition-colors ${
                    active
                      ? "bg-[#5E6AD2]/20 text-[#F1F1F4] border border-[#5E6AD2]/40"
                      : "text-[#8A8F98] hover:text-[#F1F1F4]"
                  }`}
                >
                  <Icon className="w-3.5 h-3.5" />
                  {item.label}
                </button>
              );
            })}
          </nav>
        </div>

        {/* TAB 1: Fast.com-style Speed Test */}
        {tab === "speed" && <SpeedTestPanel autoStart={autoStartSpeed} />}

        {/* TAB 2: HTTPS API Probe & Load Tester */}
        {tab === "probe" && (
          <section className="rounded-xl border border-[#2C2C3A] bg-[#1B1B25] p-5 sm:p-6 space-y-5">
            <div className="flex flex-wrap gap-2">
              {PRESETS.map((p) => (
                <button
                  key={p.url}
                  onClick={() => {
                    setUrl(p.url);
                    void runProbe(p.url);
                  }}
                  className={`px-2.5 py-1 rounded-md text-xs font-medium border transition-colors ${
                    url === p.url
                      ? "bg-[#5E6AD2]/20 border-[#5E6AD2]/50 text-[#F1F1F4]"
                      : "bg-[#101014] border-[#2C2C3A] hover:border-[#8A8F98] text-[#8A8F98]"
                  }`}
                >
                  {p.label}
                </button>
              ))}
            </div>

            <div className="flex flex-col md:flex-row gap-2.5">
              <select
                value={method}
                onChange={(e) => setMethod(e.target.value as "GET" | "HEAD")}
                className="h-9 px-3 rounded-md bg-[#101014] border border-[#2C2C3A] text-xs font-mono font-semibold text-[#6E79D6]"
              >
                <option value="GET">GET</option>
                <option value="HEAD">HEAD</option>
              </select>

              <div className="relative flex-1">
                <Globe className="w-4 h-4 text-[#8A8F98] absolute left-3 top-1/2 -translate-y-1/2" />
                <input
                  type="url"
                  value={url}
                  onChange={(e) => setUrl(e.target.value)}
                  placeholder="https://lambda.pythonanywhere.com/api/health/"
                  className="w-full h-9 pl-9 pr-3 rounded-md bg-[#101014] border border-[#2C2C3A] text-sm text-[#F1F1F4] focus:outline-none focus:border-[#5E6AD2]"
                />
              </div>

              <div className="flex gap-2">
                <label
                  title="Total requests to send (1-25)"
                  className="flex items-center gap-1.5 h-9 px-2.5 rounded-md bg-[#101014] border border-[#2C2C3A] text-xs text-[#8A8F98]"
                >
                  <span>Req</span>
                  <input
                    type="number"
                    min={1}
                    max={25}
                    value={requests}
                    onChange={(e) => setRequests(Number(e.target.value))}
                    className="w-9 bg-transparent font-mono text-[#F1F1F4] focus:outline-none"
                  />
                </label>
                <label
                  title="Parallel connections at once (1-10)"
                  className="flex items-center gap-1.5 h-9 px-2.5 rounded-md bg-[#101014] border border-[#2C2C3A] text-xs text-[#8A8F98]"
                >
                  <span>Par</span>
                  <input
                    type="number"
                    min={1}
                    max={10}
                    value={concurrency}
                    onChange={(e) => setConcurrency(Number(e.target.value))}
                    className="w-8 bg-transparent font-mono text-[#F1F1F4] focus:outline-none"
                  />
                </label>
              </div>

              <button
                onClick={() => void runProbe()}
                disabled={loading}
                className="inline-flex items-center justify-center gap-1.5 h-9 px-4 rounded-md bg-[#5E6AD2] hover:bg-[#4E5BBF] text-white text-xs font-medium disabled:opacity-60 shrink-0"
              >
                <Play className="w-3.5 h-3.5" />
                {loading ? "Probing..." : "Run Probe"}
              </button>
            </div>

            {error && (
              <div className="p-3 rounded-md bg-[#EB5757]/10 border border-[#EB5757]/30 text-xs text-[#EB5757]">
                {error}
              </div>
            )}

            {result && (
              <div className="space-y-4 pt-2">
                <div className="grid grid-cols-2 sm:grid-cols-5 gap-2.5">
                  {[
                    { label: "Throughput", val: `${result.rps} req/s` },
                    { label: "p50 Latency", val: `${result.latency_ms.p50} ms` },
                    { label: "p95 Latency", val: `${result.latency_ms.p95} ms` },
                    { label: "Min / Max", val: `${result.latency_ms.min} / ${result.latency_ms.max} ms` },
                    { label: "Success", val: `${result.succeeded} / ${result.total_requests}` },
                  ].map((stat) => (
                    <div
                      key={stat.label}
                      className="rounded-lg bg-[#101014] border border-[#2C2C3A] p-3.5"
                    >
                      <p className="text-[11px] text-[#8A8F98]">{stat.label}</p>
                      <p className="font-mono font-semibold text-sm sm:text-base mt-1 text-[#F1F1F4]">
                        {stat.val}
                      </p>
                    </div>
                  ))}
                </div>

                {result.latencies.length > 0 && (
                  <div className="rounded-lg bg-[#101014] border border-[#2C2C3A] p-4 space-y-3">
                    <div className="flex items-center justify-between text-xs">
                      <span className="font-medium text-[#F1F1F4] flex items-center gap-1.5">
                        <BarChart3 className="w-3.5 h-3.5 text-[#6E79D6]" />
                        Per-Request Latency Distribution
                      </span>
                      <span className="font-mono text-[#8A8F98]">
                        {Object.entries(result.statuses)
                          .map(([k, v]) => `HTTP ${k} (${v})`)
                          .join(", ")}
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
                              className="w-full rounded-t-sm bg-[#5E6AD2] opacity-85 group-hover:opacity-100 transition-opacity"
                            />
                            <span className="font-mono text-[9px] text-[#8A8F98]">
                              {Math.round(ms)}
                            </span>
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
                      className="inline-flex items-center gap-1.5 text-xs font-medium text-[#8A8F98] hover:text-[#F1F1F4]"
                    >
                      {showRaw ? <ChevronUp className="w-3.5 h-3.5" /> : <ChevronDown className="w-3.5 h-3.5" />}
                      {showRaw ? "Hide Raw JSON" : "Inspect Raw JSON"}
                    </button>
                    {showRaw && (
                      <button
                        onClick={() => {
                          void navigator.clipboard.writeText(JSON.stringify(result, null, 2));
                          setCopiedJson(true);
                          setTimeout(() => setCopiedJson(false), 1800);
                        }}
                        className="inline-flex items-center gap-1.5 h-7 px-2.5 rounded-md border border-[#2C2C3A] bg-[#1F1F2E] hover:border-[#8A8F98] text-xs text-[#F1F1F4] transition-colors"
                      >
                        {copiedJson ? (
                          <>
                            <Check className="w-3.5 h-3.5 text-[#3DD68C]" />
                            <span className="text-[#3DD68C]">Copied</span>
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
                    <pre className="mt-2 rounded-lg bg-[#101014] border border-[#2C2C3A] p-4 font-mono text-xs text-[#6E79D6] overflow-x-auto">
                      {JSON.stringify(result, null, 2)}
                    </pre>
                  )}
                </div>
              </div>
            )}
          </section>
        )}

        {/* TAB 3: Live App Health Matrix */}
        {tab === "matrix" && (
          <section className="rounded-xl border border-[#2C2C3A] bg-[#1B1B25] p-5 sm:p-6 space-y-4">
            <div className="flex items-center justify-between">
              <div>
                <h2 className="text-sm font-semibold text-[#F1F1F4]">Live App Health Matrix</h2>
                <p className="text-xs text-[#8A8F98]">
                  One-click uptime check across your deployed frontends &amp; APIs.
                </p>
              </div>
              <button
                onClick={() => void runMatrix()}
                disabled={matrixLoading}
                className="inline-flex items-center gap-1.5 h-8 px-3 rounded-md bg-[#5E6AD2] hover:bg-[#4E5BBF] text-white text-xs font-medium disabled:opacity-60"
              >
                <RefreshCw className={`w-3.5 h-3.5 ${matrixLoading ? "animate-spin" : ""}`} />
                {matrixLoading ? "Checking..." : "Run Matrix"}
              </button>
            </div>

            {matrixResults.length === 0 ? (
              <div className="py-12 text-center border border-dashed border-[#2C2C3A] rounded-lg space-y-2">
                <ShieldCheck className="w-7 h-7 text-[#8A8F98]/50 mx-auto" />
                <p className="text-xs text-[#8A8F98]">
                  {matrixLoading
                    ? "Pinging all endpoints..."
                    : 'Click "Run Matrix" to inspect all live apps in one pass.'}
                </p>
              </div>
            ) : (
              <div className="divide-y divide-[#2C2C3A]">
                {matrixResults.map((m) => (
                  <div
                    key={m.target}
                    className="py-3 flex flex-col sm:flex-row sm:items-center justify-between gap-2 text-xs"
                  >
                    <div className="flex items-center gap-2.5 min-w-0">
                      {m.failed === 0 ? (
                        <CheckCircle2 className="w-4 h-4 text-[#3DD68C] shrink-0" />
                      ) : (
                        <XCircle className="w-4 h-4 text-[#EB5757] shrink-0" />
                      )}
                      <span className="truncate font-mono text-[#F1F1F4]">{m.target}</span>
                    </div>
                    <div className="flex items-center gap-3 shrink-0">
                      <span className="font-mono text-[#8A8F98]">p50: {m.latency_ms.p50} ms</span>
                      <span
                        className={`px-2 py-0.5 rounded text-[11px] font-mono font-medium ${
                          m.failed === 0
                            ? "bg-[#3DD68C]/15 text-[#3DD68C]"
                            : "bg-[#EB5757]/15 text-[#EB5757]"
                        }`}
                      >
                        {Object.keys(m.statuses).map((k) => `HTTP ${k}`).join(", ") || "ERR"}
                      </span>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </section>
        )}
      </main>

      <footer className="border-t border-[#2C2C3A] py-5 px-4 sm:px-6 text-center text-xs text-[#8A8F98]">
        PulseCheck · Built with Rust + Next.js
      </footer>
    </div>
  );
}
