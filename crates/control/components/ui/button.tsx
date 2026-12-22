import * as React from "react";
import { Slot } from "@radix-ui/react-slot";
import { cva, type VariantProps } from "class-variance-authority";

import { useFormPending } from "volt-rs/form";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { cn } from "@/lib/utils";

const buttonVariants = cva(
  "inline-flex items-center justify-center gap-2 max-w-full rounded-md text-sm font-medium transition-all duration-150 active:scale-[0.97] motion-reduce:active:scale-100 disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4 shrink-0 [&_svg]:shrink-0 outline-none focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px]",
  {
    variants: {
      variant: {
        default: "bg-primary text-primary-foreground shadow-xs hover:bg-primary/90",
        destructive: "bg-destructive text-white shadow-xs hover:bg-destructive/90",
        outline: "border bg-background shadow-xs hover:bg-accent hover:text-accent-foreground",
        secondary: "bg-secondary text-secondary-foreground shadow-xs hover:bg-secondary/80",
        ghost: "hover:bg-accent hover:text-accent-foreground",
        link: "text-primary underline-offset-4 hover:underline",
      },
      size: {
        default: "min-h-9 px-4 py-1.5 has-[>svg]:px-3",
        sm: "min-h-8 rounded-md gap-1.5 px-3 py-1 has-[>svg]:px-2.5",
        lg: "min-h-10 rounded-md px-6 py-2 has-[>svg]:px-4",
        icon: "size-9",
      },
    },
    defaultVariants: {
      variant: "default",
      size: "default",
    },
  },
);

function Button({
  className,
  variant,
  size,
  asChild = false,
  pending = false,
  disabled,
  children,
  ...props
}: React.ComponentProps<"button"> &
  VariantProps<typeof buttonVariants> & {
    asChild?: boolean;
    /** What the button started still runs. A submit button knows this of its form by itself. */
    pending?: boolean;
  }) {
  const submitting = useFormPending();
  const classes = cn(buttonVariants({ variant, size, className }));
  if (asChild) {
    return (
      <Slot data-slot="button" className={classes} {...props}>
        {children}
      </Slot>
    );
  }
  const busy = pending || (props.type === "submit" && submitting);
  return (
    <button data-slot="button" className={cn(classes, busy && "[&>svg]:hidden")} disabled={disabled || busy} aria-busy={busy || undefined} {...props}>
      {busy && <CubeSpinner />}
      {children}
    </button>
  );
}

export { Button, buttonVariants };
