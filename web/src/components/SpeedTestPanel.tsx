"use client";

import React, { useCallback, useEffect, useState } from "react";
import {
  ArrowDown,
  ArrowUp,
  Check,
  ChevronDown,
  ChevronUp,
  Copy,
  Gauge,
  RefreshCw,
  Wifi,
} from "lucide-react";

type Phase = "idle" | "ping" | "download" | "upload" | "done" | "error";

interface SpeedResult {
  downloadMbps: number;
  uploadMbps: number;
  unloadedPingMs: number;
  loadedPingMs: number;
  jitterMs: number;
  bytesDownloaded: number;
  bytesUploaded: number;
  testedAt: string;
}

const DL_SIZES = [2_000_000, 5_000_000, 10_000_000];
const UL_SIZE = 2_000_000;

export function SpeedTestPanel({ autoStart = false }: { autoStart?: boolean }) {
  const [phase, setPhase] = useState<Phase>("idle");
  const [liveMbps, setLiveMbps] = useState<number>(0);
  const [result, setResult] = useState<SpeedResult | null>(null);
  const [showDetails, setShowDetails] = useState(false);
  const [copied, setCopied] = useState(false);
  const [errorMsg, setErrorMsg] = useState("");
  const [progress, setProgress] = useState(0);

  const measurePing = async (): Promise<{ avg: number; jitter: number }> => {
    const samples: number[] = [];
    for (let i = 0; i < 4; i++) {
      const t0 = performance.now();
      await fetch(`https://speed.cloudflare.com/__down?bytes=0&t=${Date.now()}_${i}`, {
        cache: "no-store",
      });
      samples.push(performance.now() - t0);
    }
    const avg = samples.reduce((a, b) => a + b, 0) / samples.length;
    let diffs = 0;
    for (let i = 1; i < samples.length; i++) {
      diffs += Math.abs(samples[i] - samples[i - 1]);
    }
    const jitter = samples.length > 1 ? diffs / (samples.length - 1) : 0;
    return { avg: Math.round(avg), jitter: Math.round(jitter) };
  };

  const runSpeedTest = useCallback(async () => {
    setErrorMsg("");
    setResult(null);
    setLiveMbps(0);
    setProgress(5);
    setPhase("ping");

    try {
      const ping = await measurePing();
      setProgress(18);

      // Download phase (streamed chunks for real-time Fast.com number updates)
      setPhase("download");
      let totalDlBytes = 0;
      const dlStart = performance.now();
      let loadedPingSamples: number[] = [];

      for (let i = 0; i < DL_SIZES.length; i++) {
        const size = DL_SIZES[i];
        const res = await fetch(
          `https://speed.cloudflare.com/__down?bytes=${size}&t=${Date.now()}_${i}`,
          { cache: "no-store" }
        );
        if (!res.ok) throw new Error(`Download probe failed (HTTP ${res.status})`);

        if (res.body) {
          const reader = res.body.getReader();
          while (true) {
            const { done, value } = await reader.read();
            if (done) break;
            totalDlBytes += value.byteLength;
            const elapsedSec = Math.max((performance.now() - dlStart) / 1000, 0.05);
            const mbps = (totalDlBytes * 8) / elapsedSec / 1_000_000;
            setLiveMbps(Number(mbps.toFixed(1)));
          }
        } else {
          const buf = await res.arrayBuffer();
          totalDlBytes += buf.byteLength;
          const elapsedSec = Math.max((performance.now() - dlStart) / 1000, 0.05);
          const mbps = (totalDlBytes * 8) / elapsedSec / 1_000_000;
          setLiveMbps(Number(mbps.toFixed(1)));
        }

        // Sample loaded latency between chunks
        const lp0 = performance.now();
        await fetch(`https://speed.cloudflare.com/__down?bytes=0&lp=${Date.now()}_${i}`, {
          cache: "no-store",
        });
        loadedPingSamples.push(performance.now() - lp0);

        setProgress(22 + Math.round(((i + 1) / DL_SIZES.length) * 48));
      }

      const dlElapsedSec = Math.max((performance.now() - dlStart) / 1000, 0.05);
      const downloadMbps = Number(((totalDlBytes * 8) / dlElapsedSec / 1_000_000).toFixed(1));
      const loadedPingMs = Math.round(
        loadedPingSamples.reduce((a, b) => a + b, 0) / Math.max(loadedPingSamples.length, 1)
      );

      // Upload phase
      setPhase("upload");
      setProgress(75);
      const payload = new Uint8Array(UL_SIZE);
      const ulStart = performance.now();
      const ulRes = await fetch(`https://speed.cloudflare.com/__up?t=${Date.now()}`, {
        method: "POST",
        body: payload,
        cache: "no-store",
      });
      if (!ulRes.ok) throw new Error(`Upload probe failed (HTTP ${ulRes.status})`);
      const ulElapsedSec = Math.max((performance.now() - ulStart) / 1000, 0.05);
      const uploadMbps = Number(((UL_SIZE * 8) / ulElapsedSec / 1_000_000).toFixed(1));

      setLiveMbps(downloadMbps);
      setProgress(100);
      setResult({
        downloadMbps,
        uploadMbps,
        unloadedPingMs: ping.avg,
        loadedPingMs,
        jitterMs: ping.jitter,
        bytesDownloaded: totalDlBytes,
        bytesUploaded: UL_SIZE,
        testedAt: new Date().toLocaleTimeString(),
      });
      setPhase("done");
    } catch (err) {
      setPhase("error");
      setErrorMsg(
        err instanceof Error
          ? `${err.message}. Check your internet connection or try disabling ad-blockers for speed.cloudflare.com.`
          : "Unable to complete speed test."
      );
    }
  }, []);

  useEffect(() => {
    if (autoStart) {
      void runSpeedTest();
    }
  }, [autoStart, runSpeedTest]);

  const handleCopy = async () => {
    if (!result) return;
    const text = `PulseCheck Speed Test (${result.testedAt})\nDownload: ${result.downloadMbps} Mbps\nUpload: ${result.uploadMbps} Mbps\nPing (Unloaded): ${result.unloadedPingMs} ms\nPing (Loaded): ${result.loadedPingMs} ms\nJitter: ${result.jitterMs} ms`;
    await navigator.clipboard.writeText(text);
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  const isRunning = phase === "ping" || phase === "download" || phase === "upload";
  const speedTier = !result
    ? null
    : result.downloadMbps >= 50
    ? { label: "Ultra Fast · 4K Ready", color: "text-[#3DD68C] bg-[#3DD68C]/10 border-[#3DD68C]/25" }
    : result.downloadMbps >= 15
    ? { label: "Fast · HD Streaming & Calls", color: "text-[#5E6AD2] bg-[#5E6AD2]/15 border-[#5E6AD2]/30" }
    : { label: "Basic · Browsing & Chat", color: "text-[#F0C000] bg-[#F0C000]/10 border-[#F0C000]/25" };

  return (
    <section className="rounded-xl border border-[#2C2C3A] bg-[#1B1B25] p-6 sm:p-10 space-y-8">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-2.5">
          <div className="w-8 h-8 rounded-lg bg-[#5E6AD2]/15 text-[#6E79D6] flex items-center justify-center">
            <Gauge className="w-4 h-4" />
          </div>
          <div>
            <h2 className="text-sm font-semibold text-[#F1F1F4]">Internet Speed Test</h2>
            <p className="text-xs text-[#8A8F98]">
              Fast.com-style live download, upload, ping & jitter measurement
            </p>
          </div>
        </div>

        <div className="flex items-center gap-2">
          {result && (
            <button
              onClick={() => void handleCopy()}
              className="inline-flex items-center gap-1.5 h-8 px-3 rounded-md border border-[#2C2C3A] bg-[#1F1F2E] hover:border-[#8A8F98] text-xs font-medium text-[#F1F1F4] transition-colors"
            >
              {copied ? <Check className="w-3.5 h-3.5 text-[#3DD68C]" /> : <Copy className="w-3.5 h-3.5" />}
              {copied ? "Copied" : "Copy"}
            </button>
          )}
          <button
            onClick={() => void runSpeedTest()}
            disabled={isRunning}
            className="inline-flex items-center gap-1.5 h-8 px-3.5 rounded-md bg-[#5E6AD2] hover:bg-[#4E5BBF] text-white text-xs font-medium transition-colors disabled:opacity-60"
          >
            <RefreshCw className={`w-3.5 h-3.5 ${isRunning ? "animate-spin" : ""}`} />
            {phase === "idle" ? "Start Test" : isRunning ? "Testing..." : "Restart Test"}
          </button>
        </div>
      </div>

      {/* Giant Fast.com Centered Number */}
      <div className="py-6 sm:py-10 flex flex-col items-center justify-center text-center space-y-4">
        <p className="text-[11px] font-mono uppercase tracking-[0.16em] text-[#8A8F98]">
          {phase === "idle" && "Ready to measure your connection"}
          {phase === "ping" && "Measuring latency..."}
          {phase === "download" && "Testing download speed..."}
          {phase === "upload" && "Testing upload speed..."}
          {phase === "done" && "Your internet speed is"}
          {phase === "error" && "Speed test interrupted"}
        </p>

        <div className="flex items-baseline justify-center gap-3">
          <span
            className={`font-mono font-bold tabular-nums text-[68px] sm:text-[108px] leading-none tracking-tight transition-colors ${
              phase === "done"
                ? "text-[#F1F1F4]"
                : isRunning
                ? "text-[#6E79D6]"
                : "text-[#F1F1F4]/80"
            }`}
          >
            {phase === "idle" ? "—" : liveMbps.toFixed(1)}
          </span>
          <span className="text-xl sm:text-2xl font-medium text-[#8A8F98]">Mbps</span>
        </div>

        {/* Progress Bar */}
        <div className="w-full max-w-md h-1.5 rounded-full bg-[#101014] overflow-hidden border border-[#2C2C3A]">
          <div
            className={`h-full transition-all duration-300 ${
              phase === "done" ? "bg-[#3DD68C]" : "bg-[#5E6AD2]"
            }`}
            style={{ width: `${progress}%` }}
          />
        </div>

        {speedTier && (
          <span className={`px-3 py-1 rounded-full text-xs font-medium border ${speedTier.color}`}>
            {speedTier.label}
          </span>
        )}

        {phase === "idle" && (
          <button
            onClick={() => void runSpeedTest()}
            className="mt-2 inline-flex items-center gap-2 h-11 px-7 rounded-lg bg-[#5E6AD2] hover:bg-[#4E5BBF] text-white text-sm font-semibold transition-all shadow-[0_0_24px_rgba(94,106,210,0.25)]"
          >
            <Wifi className="w-4 h-4" />
            Test My Internet Speed
          </button>
        )}

        {errorMsg && (
          <div className="max-w-lg p-3.5 rounded-lg bg-[#EB5757]/10 border border-[#EB5757]/30 text-xs text-[#EB5757]">
            {errorMsg}
          </div>
        )}
      </div>

      {/* Expandable Fast.com "Show more info" Details */}
      {result && (
        <div className="border-t border-[#2C2C3A] pt-5 space-y-4">
          <div className="flex justify-center">
            <button
              onClick={() => setShowDetails((s) => !s)}
              className="inline-flex items-center gap-1.5 text-xs font-medium text-[#8A8F98] hover:text-[#F1F1F4] transition-colors"
            >
              {showDetails ? "Hide details" : "Show more info"}
              {showDetails ? <ChevronUp className="w-3.5 h-3.5" /> : <ChevronDown className="w-3.5 h-3.5" />}
            </button>
          </div>

          <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
            <div className="rounded-lg border border-[#2C2C3A] bg-[#101014] p-4">
              <p className="text-[11px] text-[#8A8F98] flex items-center gap-1.5">
                <ArrowDown className="w-3.5 h-3.5 text-[#3DD68C]" />
                Download
              </p>
              <p className="font-mono font-bold text-lg text-[#F1F1F4] mt-1">
                {result.downloadMbps} <span className="text-xs font-normal text-[#8A8F98]">Mbps</span>
              </p>
            </div>
            <div className="rounded-lg border border-[#2C2C3A] bg-[#101014] p-4">
              <p className="text-[11px] text-[#8A8F98] flex items-center gap-1.5">
                <ArrowUp className="w-3.5 h-3.5 text-[#6E79D6]" />
                Upload
              </p>
              <p className="font-mono font-bold text-lg text-[#F1F1F4] mt-1">
                {result.uploadMbps} <span className="text-xs font-normal text-[#8A8F98]">Mbps</span>
              </p>
            </div>
            <div className="rounded-lg border border-[#2C2C3A] bg-[#101014] p-4">
              <p className="text-[11px] text-[#8A8F98]">Ping (Unloaded)</p>
              <p className="font-mono font-bold text-lg text-[#F1F1F4] mt-1">
                {result.unloadedPingMs} <span className="text-xs font-normal text-[#8A8F98]">ms</span>
              </p>
            </div>
            <div className="rounded-lg border border-[#2C2C3A] bg-[#101014] p-4">
              <p className="text-[11px] text-[#8A8F98]">Ping (Loaded)</p>
              <p className="font-mono font-bold text-lg text-[#F1F1F4] mt-1">
                {result.loadedPingMs} <span className="text-xs font-normal text-[#8A8F98]">ms</span>
              </p>
            </div>
          </div>

          {showDetails && (
            <div className="grid grid-cols-1 sm:grid-cols-3 gap-3 text-xs">
              <div className="rounded-lg border border-[#2C2C3A] bg-[#1F1F2E] px-4 py-3 flex justify-between">
                <span className="text-[#8A8F98]">Jitter</span>
                <span className="font-mono text-[#F1F1F4]">{result.jitterMs} ms</span>
              </div>
              <div className="rounded-lg border border-[#2C2C3A] bg-[#1F1F2E] px-4 py-3 flex justify-between">
                <span className="text-[#8A8F98]">Data Transferred</span>
                <span className="font-mono text-[#F1F1F4]">
                  {((result.bytesDownloaded + result.bytesUploaded) / 1_000_000).toFixed(1)} MB
                </span>
              </div>
              <div className="rounded-lg border border-[#2C2C3A] bg-[#1F1F2E] px-4 py-3 flex justify-between">
                <span className="text-[#8A8F98]">Measured At</span>
                <span className="font-mono text-[#F1F1F4]">{result.testedAt}</span>
              </div>
            </div>
          )}
        </div>
      )}
    </section>
  );
}
