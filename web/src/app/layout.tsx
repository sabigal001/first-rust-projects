import type { Metadata } from "next";
import { Inter } from "next/font/google";
import "./globals.css";

const inter = Inter({ subsets: ["latin"] });

export const metadata: Metadata = {
  title: "PulseCheck — Live HTTPS Endpoint Benchmarker & Monitor",
  description:
    "Benchmark and monitor live HTTPS APIs like lambda.pythonanywhere.com, muiz.pythonanywhere.com, and Vercel deployments.",
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body className={`${inter.className} antialiased`}>{children}</body>
    </html>
  );
}
