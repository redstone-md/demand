import { cn } from "@/lib/utils";

/** A block that tumbles, for a button or a line of text; as large as an icon there. Decorative: the words beside it say what runs. */
export function CubeSpinner({ className }: { className?: string }) {
  return (
    <span aria-hidden="true" data-slot="cube" className={cn("cube-stage inline-grid size-4 shrink-0 place-items-center", className)}>
      <Cube className="cube-tumble" />
    </span>
  );
}

/** Four blocks that take turns to move around, for a page or a panel that loads. Motion after Box Loader by Jatin Yadav on 21st.dev. */
export function CubeLoader({ label, className }: { label?: string; className?: string }) {
  return (
    <div role="status" className={cn("grid justify-items-center gap-5 text-sm text-muted-foreground", className)}>
      <span aria-hidden="true" className="cube-floor">
        {[1, 2, 3, 4].map((turn) => (
          <Cube key={turn} className={`cube-walk-${turn}`} />
        ))}
      </span>
      {label}
    </div>
  );
}

function Cube({ className }: { className: string }) {
  return (
    <span className={cn("cube", className)}>
      <i />
      <i />
      <i />
      <i />
      <i />
      <i />
    </span>
  );
}
