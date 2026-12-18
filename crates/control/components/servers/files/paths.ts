/** The address of a folder of a server's files; the root has no query. */
export function folderHref(serverId: string, path: string): string {
  const base = `/servers/${serverId}/files`;
  return path ? `${base}?path=${encodeURIComponent(path)}` : base;
}

/** `folder` and `name` joined with `/`; the root is the empty path. */
export function joinPath(folder: string, name: string): string {
  return folder ? `${folder}/${name}` : name;
}

/** The folder that holds `path`; the root for a top-level entry. */
export function parentPath(path: string): string {
  const cut = path.lastIndexOf("/");
  return cut < 0 ? "" : path.slice(0, cut);
}

/** The message of a failed action: the first field error, else the error's text. */
export function actionMessage(error: unknown, field?: string): string | undefined {
  if (!(error instanceof Error)) return undefined;
  const fields = (error as Error & { fieldErrors?: Record<string, string[]> }).fieldErrors;
  return (field && fields?.[field]?.[0]) || Object.values(fields ?? {})[0]?.[0] || error.message;
}
