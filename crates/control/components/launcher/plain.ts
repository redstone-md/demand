/** The words of a post without its Markdown marks, for places that show a line or two. */
export const plain = (markdown: string) => markdown.replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/^[#>\s-]+|[*_`~]{1,3}/gm, "");
