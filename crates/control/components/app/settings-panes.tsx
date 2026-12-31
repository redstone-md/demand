import type { LucideIcon } from "lucide-react";
import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";

import { useSwipe } from "@/lib/gestures/use-swipe";
import { gsap, motionAllowed, useGSAP } from "@/lib/motion/gsap";
import { useGlide } from "@/lib/motion/use-glide";
import { cn } from "@/lib/utils";

export interface PaneMark {
  id: string;
  label: string;
  icon: LucideIcon;
  /** Names of sections this one took in, so links to them still open it. */
  also?: string[];
  /** Marks a section that deletes things. */
  danger?: boolean;
  /** Unsaved changes in the section. */
  changes?: number;
}

interface SettingsPanesProps {
  label: string;
  /** Names the list for its gliding mark; unique on the page. */
  name: string;
  panes: PaneMark[];
  /** Above the list, such as a search over all sections. */
  tools?: ReactNode;
  /** No frame around the open section, for sections made of cards of their own. */
  bare?: boolean;
  /** A section was chosen, also the one that is open already. */
  onOpen?: () => void;
  /** The content for the open section. All sections must stay mounted, so nothing typed is lost. */
  children: (open: string, onOpen: (id: string) => void) => ReactNode;
}

/** Settings as a list of sections with one of them open beside it, instead of one long page. `#id` opens a section. */
export function SettingsPanes({ label, name, panes, tools, bare, onOpen, children }: SettingsPanesProps) {
  const [chosen, setOpen] = useState(panes[0].id);
  // A saved change can take the open section away.
  const open = panes.some((pane) => pane.id === chosen) ? chosen : panes[0].id;
  const list = useRef<HTMLElement>(null);
  const body = useRef<HTMLDivElement>(null);
  const before = useRef(0);
  const marker = useGlide(list, name, open);
  useEffect(() => {
    if (open === chosen) return;
    setOpen(open);
    window.history.replaceState(window.history.state, "", `#${open}`);
  }, [open, chosen]);
  const index = panes.findIndex((pane) => pane.id === open);

  const show = useCallback((id: string) => {
    setOpen(id);
    onOpen?.();
    window.history.replaceState(window.history.state, "", `#${id}`);
  }, [onOpen]);
  // On a phone the list is one line that scrolls: the open section stays in sight.
  useEffect(() => {
    const row = list.current;
    const link = row?.querySelector<HTMLElement>("[aria-current=page]");
    if (row && link) row.scrollTo({ left: link.offsetLeft - (row.clientWidth - link.offsetWidth) / 2 });
  }, [open]);
  useSwipe(body, {
    has: (step) => panes[index + step] !== undefined,
    onSwipe: (step) => show(panes[index + step].id),
  });
  const known = panes.flatMap(({ id, also = [] }) => [id, ...also].map((name) => `${name}=${id}`)).join(" ");
  useEffect(() => {
    const follow = () => {
      const id = window.location.hash.slice(1);
      const pane = known.split(" ").find((name) => name.startsWith(`${id}=`));
      if (id && pane) setOpen(pane.slice(id.length + 1));
    };
    follow();
    window.addEventListener("hashchange", follow);
    return () => window.removeEventListener("hashchange", follow);
  }, [known]);

  useGSAP(
    () => {
      const way = index >= before.current ? 1 : -1;
      if (before.current === index) return;
      before.current = index;
      if (motionAllowed()) gsap.fromTo(body.current, { y: 28 * way, autoAlpha: 0 }, { y: 0, autoAlpha: 1, duration: 0.4, ease: "expo.out", clearProps: "all" });
    },
    { dependencies: [index] },
  );

  return (
    <div className="grid min-h-0 flex-1 gap-3.5 tall:min-h-[22rem] @max-4xl:grid-rows-[auto_minmax(0,1fr)] @4xl:grid-cols-[14rem_minmax(0,1fr)]">
      <div className="grid min-w-0 content-start gap-2.5">
        {tools}
        <nav ref={list} aria-label={label} className="relative flex min-w-0 gap-1 overflow-x-auto rounded-2xl border bg-card p-2 [scrollbar-width:none] @4xl:flex-col">
          <span ref={marker} aria-hidden="true" className="invisible absolute top-0 left-0 rounded-lg bg-accent" />
          {panes.map(({ id, label: text, icon: Icon, danger, changes }) => (
            <button
              key={id}
              type="button"
              aria-current={id === open ? "page" : undefined}
              onClick={() => show(id)}
              className={cn(
                "relative flex shrink-0 items-center gap-2.5 rounded-lg px-3 py-2 text-left text-sm font-medium transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50",
                id === open ? "text-foreground" : "text-muted-foreground hover:text-foreground",
                danger && "text-danger hover:text-danger",
              )}
            >
              <Icon className={cn("size-4 shrink-0", id === open && !danger && "text-link")} aria-hidden="true" />
              {text}
              {changes ? (
                <span className="ml-auto grid h-5 min-w-5 animate-in place-items-center rounded-full bg-primary px-1.5 text-[0.6875rem] text-primary-foreground tabular-nums duration-300 zoom-in-50">{changes}</span>
              ) : null}
            </button>
          ))}
        </nav>
      </div>
      <div className={cn("flex min-h-0 min-w-0 flex-col", !bare && "overflow-hidden rounded-2xl border bg-card")}>
        <div ref={body} className="@container flex min-h-0 flex-1 flex-col">
          {children(open, show)}
        </div>
      </div>
    </div>
  );
}

/** One section's body: hidden, not removed, while another one is open. Scrolls only if it cannot fit. */
export function Pane({ open, bare, children }: { open: boolean; bare?: boolean; children: ReactNode }) {
  return (
    <div hidden={!open} className={cn("min-h-0 flex-1 overflow-y-auto overscroll-contain", bare ? "-mr-2 pr-2" : "p-5 @xl:p-6")}>
      {children}
    </div>
  );
}
