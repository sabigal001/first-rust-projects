import type { Metadata, Viewport } from "next";
import { Inter } from "next/font/google";
import "./globals.css";

const inter = Inter({ subsets: ["latin"] });
const SITE_URL = "https://web-ebon-kappa-16.vercel.app";

export const metadata: Metadata = {
  metadataBase: new URL(SITE_URL),
  title: {
    default: "PulseCheck — Live HTTPS Endpoint Benchmarker & Health Matrix",
    template: "%s | PulseCheck",
  },
  description:
    "Benchmark and monitor live HTTPS APIs with concurrent workers, real p50/p95 latency charts, throughput metrics, and a one-click multi-app health matrix. Zero CORS blocks.",
  applicationName: "PulseCheck",
  category: "developer",
  keywords: [
    "HTTP benchmarker",
    "HTTPS latency tester",
    "API load testing online",
    "p95 latency monitor",
    "endpoint health matrix",
    "Rust HTTP CLI",
    "PulseCheck",
  ],
  authors: [{ name: "sabigal001" }],
  alternates: { canonical: "/" },
  icons: {
    icon: [{ url: "/icon.svg", type: "image/svg+xml" }],
    shortcut: ["/icon.svg"],
    apple: ["/icon.svg"],
  },
  openGraph: {
    type: "website",
    locale: "en_US",
    url: SITE_URL,
    siteName: "PulseCheck",
    title: "PulseCheck — Benchmark Live APIs in Seconds",
    description:
      "Concurrent HTTPS probes, p50/p95 latency bars, throughput metrics, and one-click health checks powered by Rust + Next.js.",
  },
  twitter: {
    card: "summary_large_image",
    title: "PulseCheck — HTTPS Endpoint Benchmarker & Health Matrix",
    description:
      "Measure real latency, throughput, and uptime across your live HTTPS APIs straight from the browser.",
  },
  robots: {
    index: true,
    follow: true,
    googleBot: { index: true, follow: true, "max-snippet": -1, "max-image-preview": "large" },
  },
};

export const viewport: Viewport = {
  themeColor: "#07070a",
  width: "device-width",
  initialScale: 1,
};

const jsonLd = {
  "@context": "https://schema.org",
  "@type": "WebApplication",
  name: "PulseCheck",
  url: SITE_URL,
  applicationCategory: "DeveloperApplication",
  operatingSystem: "Web, Windows, Linux, macOS",
  description:
    "HTTPS endpoint latency benchmarker, concurrent load runner, and health matrix built with Rust and Next.js.",
  offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <head>
        <script
          type="application/ld+json"
          dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd) }}
        />
      </head>
      <body className={`${inter.className} antialiased`}>{children}</body>
    </html>
  );
}
