import { createContext, useCallback, useContext, useMemo, useState, type ReactNode } from "react";
import { useTranslations } from "use-intl";

import { Toast, ToastClose, ToastDescription, ToastProvider, ToastTitle, ToastViewport } from "@/components/ui/toast";

export interface Notice {
  /** A notice with the id of a shown one replaces it, so progress updates one toast. */
  id?: string;
  title: string;
  description?: string;
  variant?: "default" | "destructive";
  /** Milliseconds; progress toasts stay until replaced. */
  duration?: number;
}

type Shown = Notice & { key: string; open: boolean };

const NoticeContext = createContext<(notice: Notice) => void>(() => {});

/** Shows a toast in the tab wrapped in `Toasts`. */
export function useNotify() {
  return useContext(NoticeContext);
}

/** Holds the tab's toasts and renders them in a corner viewport. */
export function Toasts({ children }: { children: ReactNode }) {
  const t = useTranslations("plugins.jobs");
  const [shown, setShown] = useState<Shown[]>([]);
  const notify = useCallback((notice: Notice) => {
    setShown((current) => {
      const key = notice.id ?? `${Date.now()}-${Math.random()}`;
      const rest = current.filter((toast) => toast.key !== key);
      return [...rest.slice(-3), { ...notice, key, open: true }];
    });
  }, []);
  const close = (key: string) => setShown((current) => current.filter((toast) => toast.key !== key));
  const value = useMemo(() => notify, [notify]);
  return (
    <NoticeContext.Provider value={value}>
      <ToastProvider swipeDirection="right">
        {children}
        {shown.map((toast) => (
          <Toast
            key={toast.key}
            open={toast.open}
            variant={toast.variant}
            duration={toast.duration ?? 5000}
            onOpenChange={(open) => !open && close(toast.key)}
          >
            <div className="grid gap-1">
              <ToastTitle>{toast.title}</ToastTitle>
              {toast.description && <ToastDescription>{toast.description}</ToastDescription>}
            </div>
            <ToastClose aria-label={t("close")} />
          </Toast>
        ))}
        <ToastViewport />
      </ToastProvider>
    </NoticeContext.Provider>
  );
}
