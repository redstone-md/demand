import { useTranslations } from "use-intl";

import { TextSetting } from "../controls/text-setting";
import { Tile } from "../controls/tile";
import { ToggleTile } from "../controls/toggle-tile";
import { useSetting } from "../editor-context";

/** Ports, the services beside the game, and the pack players download. */
export function NetworkSection() {
  const t = useTranslations("properties");
  const port = useSetting("server-port");
  const query = useSetting("enable-query");
  const rcon = useSetting("enable-rcon");
  const queryPort = useSetting("query.port");
  const rconPort = useSetting("rcon.port");
  const low = !port.locked && port.number < 1024 ? t("warnings.lowPort") : undefined;
  return (
    <div className="grid gap-3.5">
      <Tile title={t("network.connection")} text={t("network.portNote")}>
        <div className="grid gap-x-8 gap-y-4 @2xl:grid-cols-2">
          <TextSetting name="server-port" warning={low} />
          <TextSetting name="network-compression-threshold" />
        </div>
      </Tile>
      <Tile title={t("network.services")}>
        <div className="grid gap-x-8 gap-y-4 @2xl:grid-cols-2">
          <div className="grid content-start gap-3">
            <ToggleTile name="enable-query" />
            {/* A port changed in this draft stays in sight, since it may be what a save refuses. */}
            {(query.on || queryPort.changed) && <TextSetting name="query.port" className="animate-in fade-in slide-in-from-top-1" />}
          </div>
          <div className="grid content-start gap-3">
            <ToggleTile name="enable-rcon" tone="warning" />
            {(rcon.on || rconPort.changed) && (
              <div className="grid animate-in gap-3 fade-in slide-in-from-top-1">
                <TextSetting name="rcon.port" />
                {rcon.on && <TextSetting name="rcon.password" />}
              </div>
            )}
          </div>
        </div>
      </Tile>
      <Tile title={t("network.pack")} text={t("network.packText")}>
        <div className="grid gap-x-5 gap-y-4 @2xl:grid-cols-[minmax(0,4fr)_minmax(0,3fr)_minmax(0,3fr)]">
          <TextSetting name="resource-pack" placeholder="https://" />
          <TextSetting name="resource-pack-sha1" />
          <ToggleTile name="require-resource-pack" />
        </div>
      </Tile>
    </div>
  );
}
