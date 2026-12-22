import * as React from "react"
import { cn } from "@/lib/utils"
import { Drawer as DrawerPrimitive } from "vaul"

import { useTouchScreen } from "@/hooks/use-touch-screen"
import { usePullFromTop } from "@/lib/gestures/use-pull-from-top"

const DrawerMode = React.createContext(false)

/** Whether the dialog, alert or sheet around this part is shown as a drawer. */
export function useDrawerMode() {
  return React.useContext(DrawerMode)
}

interface ModalRootProps {
  open?: boolean
  defaultOpen?: boolean
  modal?: boolean
  onOpenChange?: (open: boolean) => void
  children?: React.ReactNode
}

/** Vaul leaves a drawer where the finger dropped it, even if its owner refused to close it. */
function settle(event: React.PointerEvent<HTMLDivElement>, staysOpen: boolean) {
  if (staysOpen) return
  const drawer = (event.target as Element).closest<HTMLElement>("[data-vaul-drawer]")
  window.setTimeout(() => {
    if (drawer?.dataset.state !== "open") return
    drawer.style.transform = "translate3d(0, 0, 0)"
    document
      .querySelectorAll<HTMLElement>("[data-vaul-overlay][data-state=open]")
      .forEach((overlay) => (overlay.style.opacity = "1"))
  }, 50)
}

/** Shows `Root` with a mouse and a drawer on phones and tablets. An open one never changes its kind. */
export function ModalRoot<Props extends ModalRootProps>({
  root: Root,
  ...props
}: Props & { root: React.ComponentType<Props> }) {
  const touch = useTouchScreen()
  const [own, setOwn] = React.useState(props.defaultOpen ?? false)
  const [drawer, setDrawer] = React.useState(touch)
  if (!(props.open ?? own) && drawer !== touch) setDrawer(touch)
  const { open, defaultOpen, modal, children } = props
  const onOpenChange = (next: boolean) => {
    setOwn(next)
    props.onOpenChange?.(next)
  }
  return (
    <DrawerMode.Provider value={drawer}>
      {drawer ? (
        <DrawerPrimitive.Root
          open={open}
          defaultOpen={defaultOpen}
          modal={modal}
          onOpenChange={onOpenChange}
          onRelease={settle}
        >
          {children}
        </DrawerPrimitive.Root>
      ) : (
        <Root {...(props as unknown as Props)} onOpenChange={onOpenChange} />
      )}
    </DrawerMode.Provider>
  )
}

function DrawerOverlay({
  className,
  ...props
}: React.ComponentProps<typeof DrawerPrimitive.Overlay>) {
  return (
    <DrawerPrimitive.Overlay
      data-slot="drawer-overlay"
      className={cn("fixed inset-0 z-50 bg-black/50", className)}
      {...props}
    />
  )
}

/** shadcn/ui's drawer from the lower edge, as wide as the screen; `bodyClassName` lays out its content. */
function DrawerContent({
  className,
  bodyClassName,
  children,
  corner,
  ...props
}: React.ComponentProps<typeof DrawerPrimitive.Content> & {
  bodyClassName?: string
  /** Stays in place while the content scrolls, such as a close button. */
  corner?: React.ReactNode
}) {
  const body = usePullFromTop()
  return (
    <DrawerPrimitive.Portal>
      <DrawerOverlay />
      <DrawerPrimitive.Content
        data-slot="drawer-content"
        className={cn(
          "fixed inset-x-0 bottom-0 z-50 flex max-h-[92dvh] flex-col rounded-t-3xl border-t bg-background shadow-lg outline-none",
          className
        )}
        // Focus goes to the drawer itself: a focused field would bring up the keyboard.
        onOpenAutoFocus={(event) =>
          (event.currentTarget as HTMLElement).focus({ preventScroll: true })
        }
        {...props}
      >
        <div
          aria-hidden="true"
          className="mx-auto my-3 h-1.5 w-12 shrink-0 rounded-full bg-muted-foreground/40"
        />
        <div
          ref={body}
          className={cn(
            "mx-auto min-h-0 w-full overflow-y-auto overscroll-contain px-6 pt-2 pb-[calc(1.5rem+env(safe-area-inset-bottom))]",
            bodyClassName
          )}
        >
          {children}
        </div>
        {corner}
      </DrawerPrimitive.Content>
    </DrawerPrimitive.Portal>
  )
}

export { DrawerContent, DrawerOverlay, DrawerPrimitive }
