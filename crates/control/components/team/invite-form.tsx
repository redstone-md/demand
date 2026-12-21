import { inviteMember, type InviteLink, type ServerOption } from "@volt/api";
import { Loader2 } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useServerText } from "@/lib/i18n/server-text";

import { InviteLinkBox } from "./invite-link";
import { DEFAULT_RIGHTS, errorText, type RightsValue } from "./rights";
import { RightsPicker } from "./rights-picker";

interface InviteFormProps {
  owner: string;
  servers: ServerOption[];
  canGrantOwnership: boolean;
}

/** Email and access of a new invite; shows the link to copy once it is made. */
export function InviteForm({ owner, servers, canGrantOwnership }: InviteFormProps) {
  const t = useTranslations("team");
  const router = useRouter();
  const [email, setEmail] = useState("");
  const [rights, setRights] = useState<RightsValue>(DEFAULT_RIGHTS);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string>();
  const text = useServerText();
  const [link, setLink] = useState<InviteLink>();

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setPending(true);
    setError(undefined);
    try {
      setLink(await inviteMember({ owner, email, rights }));
      setEmail("");
      router.refresh();
    } catch (failure) {
      setError(text(errorText(failure)));
    } finally {
      setPending(false);
    }
  };

  return (
    <form onSubmit={submit} className="grid grid-cols-[minmax(0,1fr)] gap-5">
      <div className="grid gap-2">
        <Label htmlFor="invite-email">{t("invite.email")}</Label>
        <Input
          id="invite-email"
          type="email"
          required
          autoComplete="off"
          value={email}
          onChange={(event) => setEmail(event.target.value)}
        />
      </div>
      <RightsPicker value={rights} onChange={setRights} servers={servers} canGrantOwnership={canGrantOwnership} />
      {error && (
        <p role="alert" className="text-sm text-danger">
          {error}
        </p>
      )}
      <Button type="submit" disabled={pending} className="justify-self-start">
        {pending && <Loader2 className="animate-spin motion-reduce:animate-none" aria-hidden="true" />}
        {t("invite.submit")}
      </Button>
      {link && <InviteLinkBox link={link} />}
    </form>
  );
}
