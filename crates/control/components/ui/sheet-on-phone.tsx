/** Turns a centred dialog into a sheet at the lower edge of a phone, within the thumb's reach. */
export const sheetOnPhone =
  "max-sm:top-auto max-sm:bottom-0 max-sm:left-0 max-sm:max-w-none max-sm:translate-x-0 max-sm:translate-y-0 max-sm:rounded-b-none max-sm:rounded-t-3xl max-sm:border-x-0 max-sm:border-b-0 max-sm:pt-9 max-sm:pb-[calc(1.5rem+env(safe-area-inset-bottom))] max-sm:duration-300 max-sm:data-[state=closed]:slide-out-to-bottom max-sm:data-[state=closed]:zoom-out-100 max-sm:data-[state=open]:slide-in-from-bottom max-sm:data-[state=open]:zoom-in-100";

/** The bar that says a sheet can be pulled down. */
export function SheetGrip() {
  return <span aria-hidden="true" className="absolute top-3 left-1/2 h-1 w-10 -translate-x-1/2 rounded-full bg-muted-foreground/40 sm:hidden" />;
}
