"use client";

import React, { useState } from "react";
import { Activity, ArrowRight, Gauge, ShieldCheck, Zap } from "lucide-react";

export interface PulseProfile {
  name: string;
  workspace: string;
}

interface OnboardingGateProps {
  onEnter: (profile: PulseProfile) => void;
}

export function OnboardingGate({ onEnter }: OnboardingGateProps) {
  const [name, setName] = useState("");
  const [workspace, setWorkspace] = useState("My Live Apps");

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = name.trim() || "Builder";
    onEnter({
      name: trimmed,
      workspace: workspace.trim() || "My Live Apps",
    });
  };

  return (
    <div className="min-h-screen bg-[#101014] text-[#F1F1F4] flex flex-col">
      {/* Top Minimal Brand Bar */}
      <header className="max-w-6xl w-full mx-auto px-5 h-16 flex items-center justify-between">
        <div className="flex items-center gap-2.5">
          <div className="w-8 h-8 rounded-lg bg-[#5E6AD2] flex items-center justify-center shadow-[0_0_20px_rgba(94,106,210,0.3)]">
            <Activity className="w-4 h-4 text-white" />
          </div>
          <span className="font-semibold tracking-tight text-sm">PulseCheck</span>
        </div>
        <a
          href="https://github.com/sabigal001/first-rust-projects"
          target="_blank"
          rel="noreferrer"
          className="text-xs text-[#8A8F98] hover:text-[#F1F1F4] transition-colors"
        >
          GitHub ↗
        </a>
      </header>

      <main className="flex-1 max-w-6xl w-full mx-auto px-5 py-10 sm:py-16 grid lg:grid-cols-12 gap-10 lg:gap-12 items-center">
        {/* Left: Clear Explanation of PulseCheck */}
        <div className="lg:col-span-7 space-y-6">
          <span className="inline-flex items-center gap-2 px-3 py-1 rounded-full border border-[#2C2C3A] bg-[#1B1B25] text-[11px] font-mono uppercase tracking-wider text-[#6E79D6]">
            <span className="w-1.5 h-1.5 rounded-full bg-[#3DD68C]" />
            Fast.com + Postman Lite + Uptime Matrix
          </span>

          <h1 className="text-3xl sm:text-5xl font-semibold tracking-[-0.03em] leading-[1.08] text-[#F1F1F4]">
            Know how fast your internet and your live APIs really are.
          </h1>

          <p className="text-sm sm:text-base text-[#8A8F98] max-w-xl leading-relaxed">
            PulseCheck is one fast developer dashboard for checking your real internet speed (download, upload, ping &amp; jitter), stress-testing any live HTTPS endpoint, and verifying all your deployed apps stay healthy — no login required.
          </p>

          <div className="grid sm:grid-cols-3 gap-3 pt-2">
            {[
              {
                icon: Gauge,
                title: "Speed Test",
                desc: "Fast.com-style live Mbps, loaded & unloaded ping, and jitter.",
              },
              {
                icon: Zap,
                title: "API Probe",
                desc: "Send parallel HTTPS requests and read p50/p95 latency & JSON.",
              },
              {
                icon: ShieldCheck,
                title: "Health Matrix",
                desc: "Ping all your deployed backends & frontends in one click.",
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
          </div>
        </div>

        {/* Right: Quick Name + Workspace Entry Card */}
        <div className="lg:col-span-5">
          <form
            onSubmit={handleSubmit}
            className="rounded-xl border border-[#2C2C3A] bg-[#1B1B25] p-6 sm:p-7 space-y-5 shadow-[0_24px_48px_rgba(0,0,0,0.35)]"
          >
            <div className="space-y-1">
              <h2 className="text-lg font-semibold text-[#F1F1F4]">Enter your dashboard</h2>
              <p className="text-xs text-[#8A8F98]">
                Saved locally in your browser — no password or signup needed.
              </p>
            </div>

            <div className="space-y-3.5">
              <label className="block space-y-1.5">
                <span className="text-xs font-medium text-[#F1F1F4]">Your name</span>
                <input
                  type="text"
                  required
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  placeholder="e.g. Muiz"
                  className="w-full h-10 px-3 rounded-md bg-[#101014] border border-[#2C2C3A] text-sm text-[#F1F1F4] placeholder:text-[#8A8F98]/70 focus:outline-none focus:border-[#5E6AD2] focus:ring-2 focus:ring-[#5E6AD2]/20"
                />
              </label>

              <label className="block space-y-1.5">
                <span className="text-xs font-medium text-[#F1F1F4]">Workspace label</span>
                <input
                  type="text"
                  value={workspace}
                  onChange={(e) => setWorkspace(e.target.value)}
                  placeholder="e.g. Production APIs"
                  className="w-full h-10 px-3 rounded-md bg-[#101014] border border-[#2C2C3A] text-sm text-[#F1F1F4] placeholder:text-[#8A8F98]/70 focus:outline-none focus:border-[#5E6AD2] focus:ring-2 focus:ring-[#5E6AD2]/20"
                />
              </label>
            </div>

            <button
              type="submit"
              className="w-full h-10 rounded-md bg-[#5E6AD2] hover:bg-[#4E5BBF] text-white text-sm font-medium flex items-center justify-center gap-2 transition-colors shadow-[0_0_24px_rgba(94,106,210,0.2)]"
            >
              Launch PulseCheck
              <ArrowRight className="w-4 h-4" />
            </button>
          </form>
        </div>
      </main>
    </div>
  );
}
