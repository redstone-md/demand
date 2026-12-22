import { cn } from "@/lib/utils";

/** HTML an author wrote, already cleaned by the server, in the panel's own type and colours. */
export function RichText({ html, className }: { html: string; className?: string }) {
  return (
    <div
      className={cn(
        "min-w-0 text-sm leading-relaxed text-foreground/85",
        "[&_a]:text-link [&_a]:underline-offset-4 [&_a:hover]:underline [&_h1]:text-lg [&_h2]:text-base [&_:is(h1,h2,h3,h4,h5,h6)]:mt-5 [&_:is(h1,h2,h3,h4,h5,h6)]:mb-2 [&_:is(h1,h2,h3,h4,h5,h6)]:font-semibold [&_:is(h1,h2,h3,h4,h5,h6)]:text-foreground",
        "[&_:is(p,ul,ol,blockquote,pre,table)]:my-2.5 [&_ul]:list-disc [&_ol]:list-decimal [&_:is(ul,ol)]:pl-5 [&_li]:my-1 [&_hr]:my-5 [&_blockquote]:border-l-2 [&_blockquote]:pl-3.5 [&_blockquote]:text-muted-foreground",
        "[&_img]:inline [&_img]:h-auto [&_img]:max-w-full [&_img]:rounded-lg [&_code]:rounded [&_code]:bg-muted [&_code]:px-1 [&_code]:font-mono [&_code]:text-xs [&_pre]:overflow-x-auto [&_pre]:rounded-lg [&_pre]:bg-muted [&_pre]:p-3",
        "[&_table]:block [&_table]:overflow-x-auto [&_:is(td,th)]:border [&_:is(td,th)]:px-2.5 [&_:is(td,th)]:py-1.5 [&_:is(td,th):not(:has(img)):empty]:hidden [&>:first-child]:mt-0 [&>:last-child]:mb-0",
        className,
      )}
      dangerouslySetInnerHTML={{ __html: html }}
    />
  );
}
