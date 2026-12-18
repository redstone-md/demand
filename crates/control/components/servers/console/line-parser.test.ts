import assert from "node:assert/strict";
import { test } from "node:test";

import { parseLine, settleLine } from "./line-parser.ts";

test("splits the log formats of Minecraft servers and proxies into time, level and message", () => {
  const cases: [string, ReturnType<typeof parseLine>][] = [
    [
      '[14:03:22] [Server thread/INFO]: Done (4.812s)! For help, type "help"',
      { time: "14:03:22", level: "INFO", message: 'Done (4.812s)! For help, type "help"' },
    ],
    ["[14:03:25] [Worker-Main-3/WARN]: Can't keep up!", { time: "14:03:25", level: "WARN", message: "Can't keep up!" }],
    ["[14:03:22 INFO]: Starting...", { time: "14:03:22", level: "INFO", message: "Starting..." }],
    [
      "[14:03:22] [Server thread/INFO] [minecraft/DedicatedServer]: Preparing level",
      { time: "14:03:22", level: "INFO", message: "Preparing level" },
    ],
    ["[2026-03-09 15:45:12:865 WARNING] Slow ping", { time: "15:45:12", level: "WARN", message: "Slow ping" }],
    ["2026-03-09 15:45:12,865 ERROR Lost backend", { time: "15:45:12", level: "ERROR", message: "Lost backend" }],
    ["\tat net.minecraft.server.Main.main(Main.java:42)", { message: "\tat net.minecraft.server.Main.main(Main.java:42)" }],
  ];
  for (const [line, parsed] of cases) assert.deepEqual(parseLine(line), parsed, line);
  assert.equal(settleLine("loading 10%\rloading 100%\r\n"), "loading 100%");
  assert.equal(settleLine("hx\bello  "), "hello");
});
