import { ImageResponse } from "next/og";

export const runtime = "edge";
export const alt = "PulseCheck — HTTPS Endpoint Benchmarker & Health Matrix";
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default function OpenGraphImage() {
  return new ImageResponse(
    (
      <div
        style={{
          width: "100%",
          height: "100%",
          display: "flex",
          flexDirection: "column",
          justifyContent: "space-between",
          padding: "64px",
          backgroundColor: "#07070a",
          backgroundImage:
            "linear-gradient(135deg, #07070a 0%, #1e1b4b 55%, #0f172a 100%)",
          color: "#f8fafc",
          fontFamily: "sans-serif",
          border: "1px solid #27272a",
        }}
      >
        <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
          <div style={{ display: "flex", alignItems: "center", gap: "16px" }}>
            <div
              style={{
                width: "56px",
                height: "56px",
                borderRadius: "16px",
                backgroundImage: "linear-gradient(135deg, #6366f1 0%, #8b5cf6 100%)",
                color: "#ffffff",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                fontSize: "26px",
                fontWeight: 900,
              }}
            >
              PC
            </div>
            <div style={{ display: "flex", flexDirection: "column" }}>
              <span style={{ fontSize: "32px", fontWeight: 800, letterSpacing: "-0.03em" }}>
                PulseCheck
              </span>
              <span style={{ fontSize: "14px", color: "#94a3b8", letterSpacing: "0.08em" }}>
                HTTPS BENCHMARKER &amp; HEALTH MATRIX
              </span>
            </div>
          </div>

          <div
            style={{
              display: "flex",
              padding: "10px 18px",
              borderRadius: "999px",
              backgroundColor: "rgba(99, 102, 241, 0.16)",
              border: "1px solid rgba(99, 102, 241, 0.4)",
              color: "#c7d2fe",
              fontSize: "16px",
              fontWeight: 700,
            }}
          >
            Rust + Next.js
          </div>
        </div>

        <div style={{ display: "flex", flexDirection: "column", gap: "18px", maxWidth: "940px" }}>
          <div
            style={{
              fontSize: "60px",
              fontWeight: 800,
              lineHeight: 1.06,
              letterSpacing: "-0.03em",
            }}
          >
            Benchmark live APIs in seconds.
          </div>
          <div style={{ fontSize: "26px", color: "#cbd5e1", lineHeight: 1.35 }}>
            Concurrent HTTPS probes, p50/p95 latency charts, throughput metrics, and one-click multi-app health checks — zero CORS blocks.
          </div>
        </div>

        <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
          <div style={{ display: "flex", gap: "22px", fontSize: "19px", color: "#818cf8", fontWeight: 700 }}>
            <span>p50 / p95 Latency</span>
            <span>•</span>
            <span>Parallel Workers</span>
            <span>•</span>
            <span>Live Health Matrix</span>
          </div>
          <div style={{ fontSize: "18px", color: "#94a3b8", fontWeight: 600 }}>
            web-ebon-kappa-16.vercel.app
          </div>
        </div>
      </div>
    ),
    size
  );
}
