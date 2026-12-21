import { ChevronDown, type LucideIcon } from "lucide-react";
import { useRef, useState, type ReactNode } from "react";

import { gsap, motionAllowed } from "@/lib/motion/gsap";
import { cn } from "@/lib/utils";

interface FormSectionProps {
  title: string;
  description?: string;
  icon?: LucideIcon;
  className?: string;
  /** Starts closed and opens on its title. Its fields stay in the form either way, so they are sent. */
  advanced?: boolean;
  children: ReactNode;
}

/** One category of a settings form: its title and meaning on the left, its fields on the right. */
export function FormSection({ advanced = false, className, children, ...heading }: FormSectionProps) {
  const [open, setOpen] = useState(!advanced);
  const body = useRef<HTMLDivElement>(null);
  const toggle = () => {
    setOpen(!open);
    const view = body.current;
    if (!view) return;
    gsap.killTweensOf(view);
    const height = open ? 0 : "auto";
    if (motionAllowed()) gsap.to(view, { height, autoAlpha: open ? 0 : 1, duration: 0.35, ease: "power3.inOut" });
    else gsap.set(view, { height, autoAlpha: open ? 0 : 1 });
  };
  const frame = "border-b py-6 first:pt-0 last:border-b-0 last:pb-0";
  if (!advanced) {
    return (
      <section className={cn("grid gap-x-10 gap-y-5 @3xl:grid-cols-[minmax(0,16rem)_minmax(0,1fr)]", frame, className)}>
        <Heading {...heading} />
        <div className="@container min-w-0">{children}</div>
      </section>
    );
  }
  return (
    <section className={cn(frame, "py-4", className)}>
      <button
        type="button"
        aria-expanded={open}
        onClick={toggle}
        className="group -mx-2 flex w-[calc(100%+1rem)] items-center gap-3 rounded-xl px-2 py-1 text-left transition-colors hover:bg-accent/40 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
      >
        <Heading {...heading} row />
        <ChevronDown
          className={cn("ml-auto size-4 shrink-0 text-muted-foreground transition-transform duration-300 motion-reduce:transition-none", open && "rotate-180")}
          aria-hidden="true"
        />
      </button>
      {/* A field the browser finds invalid in here must be seen before it can be corrected. */}
      <div ref={body} className="@container invisible h-0 min-w-0 overflow-hidden" onInvalidCapture={() => !open && toggle()}>
        <div className="px-1 pt-5 pb-1">{children}</div>
      </div>
    </section>
  );
}

function Heading({ title, description, icon: Icon, row = false }: Pick<FormSectionProps, "title" | "description" | "icon"> & { row?: boolean }) {
  return (
    <header className={cn("min-w-0", row ? "flex flex-1 items-center gap-3" : "flex flex-col gap-2")}>
      <div className={cn("flex items-center gap-3", row && "contents")}>
        {Icon && (
          <span className="grid size-9 shrink-0 place-items-center rounded-lg border bg-muted/60" aria-hidden="true">
            <Icon className="size-4" />
          </span>
        )}
        {!row && <h2 className="min-w-0 text-sm font-semibold">{title}</h2>}
      </div>
      {row ? (
        <span className="min-w-0 flex-1">
          <span className="block text-sm font-semibold">{title}</span>
          {description && <span className="line-clamp-1 text-sm text-muted-foreground">{description}</span>}
        </span>
      ) : (
        description && <p className="text-sm leading-relaxed text-muted-foreground">{description}</p>
      )}
    </header>
  );
}
