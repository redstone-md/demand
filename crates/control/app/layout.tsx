import type { LayoutProps, Metadata } from "volt-rs";
import { useLocale } from "volt-rs/navigation";
import { JetBrains_Mono, Onest } from "next/font/google";

import { TooltipProvider } from "@/components/ui/tooltip";
import { I18nProvider } from "@/lib/i18n/provider";

import "./globals.css";

const sans = Onest({ subsets: ["latin", "cyrillic"], weight: ["400", "500", "600", "700"], variable: "--font-theme-sans" });
const mono = JetBrains_Mono({ subsets: ["latin", "cyrillic"], weight: ["400", "500"], variable: "--font-theme-mono" });

export const metadata: Metadata = {
  title: { default: "Demand", template: "%s · Demand" },
  description: "On-demand game servers on your own cloud credits, rented capacity or home hardware.",
  icons: "/favicon.svg",
  openGraph: { type: "website", siteName: "Demand" },
};

export default function RootLayout({ children }: LayoutProps) {
  return (
    <html lang={useLocale()} className={`dark ${sans.variable} ${mono.variable}`}>
      <body className="min-h-screen">
        <I18nProvider>
          <TooltipProvider>{children}</TooltipProvider>
        </I18nProvider>
      </body>
    </html>
  );
}
