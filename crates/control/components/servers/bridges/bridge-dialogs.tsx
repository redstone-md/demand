import { saveExtraBridge, updateServerBridge, type BridgeMachine, type BridgePanel, type ExtraBridgeView, type PortLimits, type ServerView } from "@volt/api";
import { useState, type ReactNode } from "react";
import { useLocale, useTranslations } from "use-intl";

import { CountryPicker } from "@/components/app/country-picker";
import { ActionForm } from "@/components/forms/action-form";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";

interface DialogProps {
  server: ServerView;
  panel: BridgePanel;
  onClose: () => void;
}

/** Machines that serve no other bridge of the server. Kept from the opening: the saved one leaves a fresh list, and
 * the form would go before it can close the dialog. */
function useFree(panel: BridgePanel, own?: string): BridgeMachine[] {
  const [free] = useState(() => {
    const used = new Set([panel.bridge?.machineId, ...panel.extras.map((extra) => extra.machineId)]);
    return panel.machines.filter((machine) => machine.id === own || !used.has(machine.id));
  });
  return free;
}

/** The machine field both kinds of bridge start with. */
function useMachineField() {
  const t = useTranslations("servers.bridge");
  return (machines: BridgeMachine[], current?: string) => ({
    name: "machine",
    label: t("machine"),
    wide: true,
    options: machines.map(({ id, name, owner, online }) => {
      const named = owner ? `${name} · ${owner}` : name;
      return { value: id, label: online ? named : t("offline", { name: named }) };
    }),
    defaultValue: current ?? machines[0]?.id,
  });
}

function Frame({ title, text, onClose, children }: { title: string; text: string; onClose: () => void; children: ReactNode }) {
  return (
    <Dialog open onOpenChange={(next) => !next && onClose()}>
      <DialogContent className="max-h-[calc(100dvh-2rem)] overflow-y-auto">
        <DialogHeader>
          <DialogTitle>{title}</DialogTitle>
          <DialogDescription>{text}</DialogDescription>
        </DialogHeader>
        {children}
      </DialogContent>
    </Dialog>
  );
}

/** The first bridge: its machine, port and protocol, with what few games need folded away. */
export function MainBridgeDialog({ server, panel, ports, onClose }: DialogProps & { ports: PortLimits }) {
  const t = useTranslations("servers.bridge");
  const locale = useLocale();
  const machineField = useMachineField();
  const { bridge } = panel;
  const free = useFree(panel, bridge?.machineId);
  return (
    <Frame title={t(bridge ? "changeTitle" : "newTitle")} text={free.length ? t("dialogText", { port: panel.tunnelPort }) : t("noMachine")} onClose={onClose}>
      {free.length > 0 && (
        <ActionForm
          action={updateServerBridge}
          onDone={onClose}
          hidden={{ id: server.id }}
          submit={t("save")}
          columns={2}
          fields={[
            machineField(free, bridge?.machineId),
            {
              name: "port",
              label: t("port"),
              type: "number",
              min: ports.min,
              max: 65535,
              hint: t("portHint", { min: ports.min }),
              defaultValue: String(bridge?.port ?? server.port),
            },
            {
              name: "transport",
              label: t("transport"),
              options: [
                { value: "tcp", label: t("tcp") },
                { value: "udp", label: t("udp") },
                { value: "tcp_udp", label: t("tcpUdp") },
              ],
              defaultValue: bridge?.transport ?? "tcp",
            },
          ]}
          more={{
            label: t("more"),
            fields: [
              { name: "publicHost", wide: true, label: t("publicHost"), required: false, hint: t("publicHostHint"), defaultValue: bridge?.publicHost ?? "" },
              {
                name: "language",
                label: t("language"),
                hint: t("languageHint"),
                // Names of languages stay in their own language.
                options: [
                  { value: "en", label: "English" },
                  { value: "ru", label: "Русский" },
                ],
                defaultValue: bridge?.language ?? locale,
              },
              {
                name: "links",
                label: t("links"),
                hint: t("linksHint", { port: panel.tunnelPort }),
                options: Array.from({ length: panel.maxLinks }, (_, index) => ({ value: String(index + 1), label: String(index + 1) })),
                defaultValue: String(bridge?.links ?? 2),
              },
              {
                name: "proxyProtocol",
                wide: true,
                label: t("proxyProtocol"),
                hint: t("proxyHint"),
                required: false,
                options: [
                  { value: "", label: t("proxyOff") },
                  { value: "on", label: t("proxyOn") },
                ],
                defaultValue: bridge?.proxyProtocol ? "on" : "",
              },
            ],
          }}
        />
      )}
    </Frame>
  );
}

/** A further bridge, for players who cannot reach the first; `current` is `null` for a new one. */
export function ExtraBridgeDialog({ server, panel, current, onClose }: DialogProps & { current: ExtraBridgeView | null }) {
  const t = useTranslations("servers.bridge");
  const machineField = useMachineField();
  const free = useFree(panel, current?.machineId);
  return (
    <Frame title={t(current ? "changeTitle" : "newTitle")} text={free.length ? t("dialogText", { port: panel.tunnelPort }) : t("noMachine")} onClose={onClose}>
      {free.length > 0 && (
        <ActionForm
          action={saveExtraBridge}
          onDone={onClose}
          hidden={{ id: server.id, bridge: current?.id ?? "", links: String(current?.links ?? "") }}
          submit={t("save")}
          columns={2}
          fields={[
            machineField(free, current?.machineId),
            { name: "port", wide: true, label: t("port"), type: "number", min: 1024, max: 65535, hint: t("portSame"), defaultValue: String(current?.port ?? panel.bridge?.port ?? server.port) },
          ]}
          more={{
            label: t("more"),
            fields: [{ name: "publicHost", wide: true, label: t("publicHost"), required: false, hint: t("publicHostHint"), defaultValue: current?.publicHost ?? "" }],
          }}
        >
          <CountryPicker name="countries" label={t("countries")} hint={t("countriesHint")} defaultValue={current?.countries} />
        </ActionForm>
      )}
    </Frame>
  );
}
