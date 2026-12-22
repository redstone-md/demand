import { Globe } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useTranslations } from "use-intl";

import { Footer } from "../footer";
import { Frame } from "../frame";
import { Option, Ready } from "../option";
import { AddressCard } from "../stage/cards";
import { DomainForm } from "./domain-form";
import type { StepProps } from "./step-props";

/** What makes it nicer and is not needed to play. A new extra is one more row here. */
export function ExtrasStep({ wizard, header, go }: StepProps) {
  const t = useTranslations("setup.extras");
  const [open, setOpen] = useState<"domain" | null>(null);
  const { zones, viewer } = wizard;
  const known = useRef(zones.length);
  useEffect(() => {
    if (zones.length > known.current) setOpen(null);
    known.current = zones.length;
  }, [zones.length]);
  const shared = {
    header,
    scene: { picture: "dusk" as const, state: "online" as const },
    stage: <AddressCard address={zones.length > 0 ? `play.${zones[0].name}` : "play.example.com"} />,
  };
  if (open === "domain") {
    return (
      <Frame {...shared} id="domain" title={t("domain.title")} text={t("domainNote")} footer={<Footer onBack={() => setOpen(null)} />}>
        <DomainForm owner={viewer.id} />
      </Frame>
    );
  }
  return (
    <Frame
      {...shared}
      id="extras"
      title={t("title")}
      text={t("text")}
      footer={<Footer onBack={() => go("backups")} onNext={() => go("server")} skips={zones.length === 0} />}
    >
      <div className="grid gap-3">
        <ul className="grid gap-3 empty:hidden">
          {zones.map((zone) => (
            <Ready key={zone.id} icon={<Globe className="text-link" />} title={zone.name} text={t("domain.done")} />
          ))}
        </ul>
        {zones.length === 0 && <Option icon={<Globe />} title={t("domain.title")} text={t("domain.text")} onClick={() => setOpen("domain")} />}
      </div>
    </Frame>
  );
}
