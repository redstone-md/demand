import assert from "node:assert/strict";
import { test } from "node:test";

import type { SettingField } from "@volt/api";

import { keyLabel, matching, sections } from "./sections.ts";

const field = (path: string[], kind: SettingField["kind"], value = ""): SettingField => ({ path, kind, value });

test("a value after a nested group stays with its own parent", () => {
  const all = sections([
    field(["Chat"], "group"),
    field(["Chat", "Colours"], "group"),
    field(["Chat", "Colours", "Name"], "text", "red"),
    field(["Chat", "Prefix"], "text", "[Kits]"),
    field(["Enabled"], "switch", "true"),
  ]);
  assert.deepEqual(all.map(({ path, fields }) => [path.join("/"), fields.length]), [["Chat/Colours", 1], ["Chat", 1], ["", 1]]);
  assert.deepEqual(matching(all, "kits").map(({ path }) => path), [["Chat"]]);
});

test("keys read as words", () => {
  assert.deepEqual([keyLabel("0"), keyLabel("MaxPlayers"), keyLabel("Use UI (true/false)")], ["#1", "Max Players", "Use UI (true/false)"]);
});
