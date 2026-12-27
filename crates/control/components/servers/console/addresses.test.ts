import assert from "node:assert/strict";
import { test } from "node:test";

import { splitAddresses } from "./addresses.ts";

const links = (...texts: string[]) => splitAddresses(texts.map((text) => ({ text }))).filter((part) => part.href);

test("a link ends before the punctuation around it, and keeps brackets of its own", () => {
  const cases = [
    ["Please visit https://example.com/a?b=1.", "https://example.com/a?b=1"],
    ["(see https://example.com/a)", "https://example.com/a"],
    ["https://example.com/wiki/Example_(game)", "https://example.com/wiki/Example_(game)"],
    ["Listening on http://[::1]", "http://[::1]"],
  ];
  for (const [line, href] of cases) assert.deepEqual(links(line), [{ text: href, href }]);
});

test("a link that changes its style half way leads to the whole address", () => {
  const href = "https://example.com/?code=ABCD";
  const parts = splitAddresses([{ text: "Go to https://example.com/?code=" }, { text: "ABCD now" }]);
  assert.deepEqual(parts, [
    { text: "Go to " },
    { text: "https://example.com/?code=", href },
    { text: "ABCD", href },
    { text: " now" },
  ]);
});
