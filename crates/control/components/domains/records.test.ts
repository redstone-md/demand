import assert from "node:assert/strict";
import { test } from "node:test";

import { previewRecords } from "./records.ts";

test("lists an address record and the game's SRV records under the chosen name", () => {
  assert.deepEqual(previewRecords(" SMP ", "example.com", "203.0.113.7", 25566, ["_minecraft._tcp"]), [
    { type: "A", name: "smp.example.com", value: "203.0.113.7" },
    { type: "SRV", name: "_minecraft._tcp.smp.example.com", value: "0 5 25566 smp.example.com" },
  ]);
  assert.deepEqual(previewRecords("valheim", "example.com", "2001:db8::1", 2456, []), [
    { type: "AAAA", name: "valheim.example.com", value: "2001:db8::1" },
  ]);
  assert.deepEqual(previewRecords("smp", "example.com", null, 25565, []), [{ type: "A/AAAA", name: "smp.example.com", value: null }]);
});
