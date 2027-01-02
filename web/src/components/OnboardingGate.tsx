"use client";

import React, { useState } from "react";
import { Activity, ArrowRight, Gauge, ShieldCheck, Zap } from "lucide-react";

export interface PulseProfile {
  name: string;
  workspace: string;
}

interface OnboardingGateProps {
  onEnter: (profile: PulseProfile, startSpeed?: boolean) => void;
}

export function OnboardingGate({ onEnter }: OnboardingGateProps) {
  const [name, setName] = useState("");
  const [workspace, setWorkspace] = useState("My Live Apps");

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    onEnter({
      name: name.trim() || "Builder",
      workspace: workspace.trim() || "My Live Apps",
    });
  };

  const handleQuickSpeed = () => {
    onEnter(
      {
        name: name.trim() || "Guest",
        workspace: workspace.trim() || "My Live Apps",
      },
      true
    );
  };

  return (
    <div className="min-h-screen bg-[#101014] text-[#F1F1F4] flex flex-col">
      {/* Top Bar with Instant Speed Test Shortcut */}
      <header className="max-w-6xl w-full mx-auto px-5 h-14 flex items-center justify-between gap-3">
        <div className="flex items-center gap-2.5">
          <div className="w-7 h-7 rounded-md bg-[#5E6AD2] flex items-center justify-center">
            <Activity className="w-4 h-4 text-white" />
          </div>
          <span className="font-semibold tracking-tight text-sm">PulseCheck</span>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={handleQuickSpeed}
            className="inline-flex items-center gap-1.5 h-8 px-3 rounded-md bg-[#5E6AD2] hover:bg-[#4E5BBF] text-white text-xs font-medium transition-colors"
          >
            <Gauge className="w-3.5 h-3.5" />
            Speed Test
          </button>
          <a
            href="https://github.com/sabigal001/first-rust-projects"
            target="_blank"
            rel="noreferrer"
            className="hidden sm:inline-flex items-center h-8 px-2.5 rounded-md border border-[#2C2C3A] text-xs text-[#8A8F98] hover:text-[#F1F1F4] transition-colors"
          >
            GitHub ↗
          </a>
        </div>
      </header>

      <main className="flex-1 max-w-6xl w-full mx-auto px-5 py-8 sm:py-14 space-y-10">
        {/* Priority #1 Above the Fold: Clear Value + Instant Action */}
        <section className="grid lg:grid-cols-12 gap-8 lg:gap-10 items-center">
          <div className="lg:col-span-7 space-y-5">
            <h1 className="text-3xl sm:text-5xl font-semibold tracking-[-0.03em] leading-[1.08] text-[#F1F1F4]">
              Check your internet speed and live APIs in one place.
            </h1>

            <p className="text-sm sm:text-base text-[#8A8F98] max-w-xl leading-relaxed">
              Run a real Fast.com-style speed test in one click, benchmark HTTPS endpoints with p50/p95 latency, or check all your deployed apps at once.
            </p>

            {/* Primary Immediate Action Buttons */}
            <div className="flex flex-wrap items-center gap-3 pt-1">
              <button
                type="button"
                onClick={handleQuickSpeed}
                className="inline-flex items-center gap-2 h-11 px-5 rounded-md bg-[#5E6AD2] hover:bg-[#4E5BBF] text-white text-sm font-medium transition-colors"
              >
                <Gauge className="w-4 h-4" />
                Run Speed Test Now
              </button>
              <button
                type="button"
                onClick={() => onEnter({ name: name.trim() || "Guest", workspace: workspace.trim() || "My Live Apps" })}
                className="inline-flex items-center gap-2 h-11 px-5 rounded-md border border-[#2C2C3A] bg-[#1B1B25] hover:border-[#8A8F98] text-[#F1F1F4] text-sm font-medium transition-colors"
              >
                Open Full Dashboard
                <ArrowRight className="w-4 h-4" />
              </button>
            </div>
          </div>

          {/* Secondary: Optional Name / Workspace Card */}
          <form
            onSubmit={handleSubmit}
            className="lg:col-span-5 rounded-xl border border-[#2C2C3A] bg-[#1B1B25] p-5 sm:p-6 space-y-4"
          >
            <div className="space-y-1">
              <h2 className="text-sm font-semibold text-[#F1F1F4]">Personalize your workspace</h2>
              <p className="text-xs text-[#8A8F98]">Optional — saved locally in your browser.</p>
            </div>

            <div className="space-y-3">
              <label className="block space-y-1">
                <span className="text-xs font-medium text-[#F1F1F4]">Your name</span>
                <input
                  type="text"
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  placeholder="e.g. Muiz"
                  className="w-full h-9 px-3 rounded-md bg-[#101014] border border-[#2C2C3A] text-sm text-[#F1F1F4] placeholder:text-[#8A8F98]/70 focus:outline-none focus:border-[#5E6AD2]"
                />
              </label>

              <label className="block space-y-1">
                <span className="text-xs font-medium text-[#F1F1F4]">Workspace label</span>
                <input
                  type="text"
                  value={workspace}
                  onChange={(e) => setWorkspace(e.target.value)}
                  placeholder="e.g. Production APIs"
                  className="w-full h-9 px-3 rounded-md bg-[#101014] border border-[#2C2C3A] text-sm text-[#F1F1F4] placeholder:text-[#8A8F98]/70 focus:outline-none focus:border-[#5E6AD2]"
                />
              </label>
            </div>

            <button
              type="submit"
              className="w-full h-9 rounded-md bg-[#1F1F2E] border border-[#2C2C3A] hover:border-[#5E6AD2] text-[#F1F1F4] text-xs font-medium flex items-center justify-center gap-2 transition-colors"
            >
              Save &amp; Enter Dashboard
              <ArrowRight className="w-3.5 h-3.5" />
            </button>
          </form>
        </section>

        {/* Priority #2: Clear 3-Tool Overview */}
        <section className="grid sm:grid-cols-3 gap-3 border-t border-[#2C2C3A] pt-8">
          {[
            {
              icon: Gauge,
              title: "Speed Test",
              desc: "Measure download, upload, unloaded & loaded ping, and jitter with live Mbps updates.",
            },
            {
              icon: Zap,
              title: "API Probe",
              desc: "Send parallel HTTPS requests to any endpoint and inspect p50/p95 latency & JSON.",
            },
            {
              icon: ShieldCheck,
              title: "App Health Matrix",
              desc: "Check uptime and response times across all your deployed backends in one click.",
            },
          ].map((item) => {
            const Icon = item.icon;
            return (
              <div
                key={item.title}
                className="rounded-lg border border-[#2C2C3A] bg-[#1B1B25] p-4 space-y-2"
              >
                <Icon className="w-4 h-4 text-[#6E79D6]" />
                <p className="text-sm font-medium text-[#F1F1F4]">{item.title}</p>
                <p className="text-xs text-[#8A8F98] leading-relaxed">{item.desc}</p>
              </div>
            );
          })}
        </section>
      </main>
    </div>
  );
}
