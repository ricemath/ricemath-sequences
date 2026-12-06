import assert from "node:assert/strict";
import { test } from "node:test";
import * as functions from "../src/functions.ts";

await test("Given arithmetic bindings, when loaded, then all 17 new custom functions exist", (): void => {
  for (const name of [
    "omega",
    "big_omega",
    "berlekamp_massey",
    "binomial",
    "catalan",
    "bell",
    "stirling2",
    "stirling1",
    "factorial",
    "double_factorial",
    "subfactorial",
    "polygonal",
    "pyramidal",
    "polygonal_index",
    "euler_transform",
    "inverse_euler_transform",
    "fibonacci",
  ]) {
    assert.equal(typeof Reflect.get(functions, name), "function", name);
  }
});
