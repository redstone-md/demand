import assert from "node:assert/strict";
import { test } from "node:test";

import { matchMessage } from "./match.ts";

const templates = { linkSent: "We sent a new link to {email}.", wrong: "Wrong email or password" };

test("finds a fixed message whatever its case", () => {
  assert.deepEqual(matchMessage("wrong email or password", templates), { key: "wrong", values: {} });
});

test("captures the parts Rust fills in", () => {
  assert.deepEqual(matchMessage("We sent a new link to a@b.io.", templates), { key: "linkSent", values: { email: "a@b.io" } });
});

test("leaves unknown and partial messages alone", () => {
  assert.equal(matchMessage("Wrong email or password, twice", templates), null);
  assert.equal(matchMessage("disk full", templates), null);
});
