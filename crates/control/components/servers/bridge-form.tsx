import { updateServerBridge, type BridgePanel, type MachineChoice, type PortLimits, type PublicAddress, type ServerView } from "@volt/api";
import { Waypoints } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";

import { CopyButton } from "@/components/app/copy-button";
import { ActionForm } from "@/components/forms/action-form";

interface BridgeFormProps {
  server: ServerView;
  panel: BridgePanel;
  /** The owner's machines; any of them can be a bridge while it is online. */
  machines: MachineChoice[];
  ports: PortLimits;
}

/** `host:port`, with brackets around an IPv6 address. */
export function joined(address: PublicAddress): string | null {
  if (!address.host) return null;
  const host = address.host.includes(":") && !address.host.startsWith("[") ? `[${address.host}]` : address.host;
  return `${host}:${address.port}`;
}

/** The Bridge section of a server's settings: off by default; the machine, port and upstream once on. */
export function BridgeSettingsForm({ server, panel, machines, ports }: BridgeFormProps) {
  const t = useTranslations("servers.bridge");
  const locale = useLocale();
  const { bridge, address } = panel;
  const shown = address ? joined(address) : null;
  return (
    <ActionForm
      action={updateServerBridge}
      hidden={{ id: server.id }}
      submit={t("save")}
      groups={[
        {
          id: "bridge",
          title: t("title"),
          description: t("text"),
          icon: Waypoints,
          columns: 2,
          fields: [
            {
              name: "machine",
              label: t("machine"),
              required: false,
              options: [
                { value: "", label: t("off") },
                ...machines.map((machine) => ({
                  value: machine.id,
                  label: machine.online ? machine.name : t("offline", { name: machine.name }),
                })),
              ],
              defaultValue: bridge?.machineId ?? "",
            },
            {
              name: "port",
              label: t("port"),
              type: "number",
              min: ports.min,
              max: 65535,
              required: false,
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
            {
              name: "links",
              label: t("links"),
              hint: t("linksHint", { port: panel.tunnelPort }),
              options: Array.from({ length: panel.maxLinks }, (_, index) => ({ value: String(index + 1), label: String(index + 1) })),
              defaultValue: String(bridge?.links ?? 2),
            },
            {
              name: "proxyProtocol",
              label: t("proxyProtocol"),
              hint: t("proxyHint"),
              required: false,
              options: [
                { value: "", label: t("proxyOff") },
                { value: "on", label: t("proxyOn") },
              ],
              defaultValue: bridge?.proxyProtocol ? "on" : "",
            },
            {
              name: "createMachine",
              label: t("createMachine"),
              hint: t("createHint"),
              required: false,
              options: [
                { value: "", label: t("createOff") },
                { value: "on", label: t("createOn") },
              ],
              defaultValue: bridge?.createMachine ? "on" : "",
            },
            {
              name: "publicHost",
              label: t("publicHost"),
              required: false,
              hint: t("publicHostHint"),
              defaultValue: bridge?.publicHost ?? "",
            },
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
          ],
        },
      ]}
    >
      {address && (
        <div className="flex flex-wrap items-center gap-3 rounded-xl border bg-muted/40 px-4 py-3">
          <dl className="min-w-0 flex-1 space-y-0.5">
            <dt className="text-xs text-muted-foreground">
              {t("address")} · {address.bridged ? t("viaBridge") : t("viaMachine")}
            </dt>
            <dd className="break-all font-mono text-sm">{shown ?? t("unknown")}</dd>
          </dl>
          {shown && <CopyButton text={shown} label={t("copy")} copiedLabel={t("copied")} failedLabel={t("copyFailed")} />}
        </div>
      )}
    </ActionForm>
  );
}
