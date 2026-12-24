import { discardSaveUpload, uploadSavePart } from "@volt/api";

import { usePartUpload } from "@/components/forms/use-part-upload";

/** Sends an archive of a save to the server's machine. */
export const useSaveUpload = (serverId: string, maxPart: number) =>
  usePartUpload({
    maxPart,
    part: (part) => uploadSavePart({ id: serverId, ...part }),
    discard: (upload) => discardSaveUpload({ id: serverId, upload }),
  });
