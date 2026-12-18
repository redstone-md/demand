import { updateMember, type MemberView, type ServerOption } from "@volt/api";
import { Loader2 } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useServerText } from "@/lib/i18n/server-text";

import { errorText, fieldsOf, type RightsValue } from "./rights";
import { RightsPicker } from "./rights-picker";

interface MemberEditorProps {
  member: MemberView;
  servers: ServerOption[];
  canGrantOwnership: boolean;
  open: boolean;
  onClose: () => void;
}

/** Changes what a member may reach; the change applies to their next request. */
export function MemberEditor({ member, servers, canGrantOwnership, open, onClose }: MemberEditorProps) {
  const t = useTranslations("team");
  const router = useRouter();
  const [rights, setRights] = useState<RightsValue>(() => fieldsOf(member.rights));
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();
  const text = useServerText();

  const save = async () => {
    setPending(true);
    setError(undefined);
    try {
      await updateMember({ id: member.grantId, rights });
      onClose();
      router.refresh();
    } catch (failure) {
      setError(text(errorText(failure)));
    } finally {
      setPending(false);
    }
  };

  return (
    <Dialog open={open} onOpenChange={(next) => !next && !pending && onClose()}>
      <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-xl" closeLabel={t("members.close")}>
        <DialogHeader>
          <DialogTitle>{t("members.editTitle", { name: member.name })}</DialogTitle>
          <DialogDescription>{member.email}</DialogDescription>
        </DialogHeader>
        <RightsPicker value={rights} onChange={setRights} servers={servers} canGrantOwnership={canGrantOwnership} />
        {error && (
          <p role="alert" className="text-sm text-danger">
            {error}
          </p>
        )}
        <DialogFooter>
          <Button variant="outline" onClick={onClose} disabled={pending}>
            {t("members.cancel")}
          </Button>
          <Button onClick={save} disabled={pending}>
            {pending && <Loader2 className="animate-spin motion-reduce:animate-none" aria-hidden="true" />}
            {t("members.save")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
