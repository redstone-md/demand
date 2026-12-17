import type { ReactNode } from "react";
import { IntlProvider } from "use-intl";
import { useLocale } from "volt-rs/navigation";

import { messagesFor } from "@/lib/i18n/messages";

/**
 * Picks the catalogue for the URL's locale. Times render in UTC so server and browser agree
 * on hydration; components that show local times format them on the client.
 */
export function I18nProvider({ children }: { children: ReactNode }) {
  const locale = useLocale();
  return (
    <IntlProvider locale={locale} messages={messagesFor(locale)} timeZone="UTC">
      {children}
    </IntlProvider>
  );
}
