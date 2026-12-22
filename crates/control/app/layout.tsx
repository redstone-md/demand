import type { LayoutProps, Metadata, Viewport } from "volt-rs";
import { useLocale } from "volt-rs/navigation";
import { JetBrains_Mono, Onest } from "next/font/google";

import { Pwa } from "@/components/pwa/pwa";
import { TooltipProvider } from "@/components/ui/tooltip";
import { I18nProvider } from "@/lib/i18n/provider";

import "./globals.css";

const sans = Onest({ subsets: ["latin", "cyrillic"], weight: ["400", "500", "600", "700"], variable: "--font-theme-sans" });
const mono = JetBrains_Mono({ subsets: ["latin", "cyrillic"], weight: ["400", "500"], variable: "--font-theme-mono" });

export const metadata: Metadata = {
  title: { default: "Demand", template: "%s · Demand" },
  description: "On-demand game servers on your own cloud credits, rented capacity or home hardware.",
  applicationName: "Demand",
  icons: { icon: "/favicon.svg", apple: "/icons/apple-touch-icon.png" },
  openGraph: { type: "website", siteName: "Demand" },
  // iOS reads these instead of the manifest.
  other: { "apple-mobile-web-app-capable": "yes", "apple-mobile-web-app-title": "Demand", "apple-mobile-web-app-status-bar-style": "black" },
};

export const viewport: Viewport = { width: "device-width", initialScale: 1, viewportFit: "cover", themeColor: "#121212", colorScheme: "dark" };

export default function RootLayout({ children }: LayoutProps) {
  const locale = useLocale();
  return (
    <html lang={locale} className={`dark ${sans.variable} ${mono.variable}`}>
      <body className="min-h-dvh">
        {/* One per language, so the installed app opens in the language it was installed from. */}
        <link rel="manifest" href={`/app.${locale}.webmanifest`} />
        <I18nProvider>
          <TooltipProvider>{children}</TooltipProvider>
          <Pwa />
        </I18nProvider>
      </body>
    </html>
  );
}
