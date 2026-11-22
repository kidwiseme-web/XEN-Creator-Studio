import test from "node:test";
import assert from "node:assert/strict";
import { displayTime, parseTime } from "../src/studio-time.ts";

test("preserves integer microseconds in the visible Studio timeline", () => {
  for (const ticks of [0, 1, 41_708, 1_233_000, 3_599_999_999, 3_600_000_000]) {
    assert.equal(parseTime(displayTime(ticks)), ticks);
  }
  assert.equal(parseTime(" 1,234567 "), 1_234_567);
  assert.equal(parseTime("01:00:00.0"), 3_600_000_000);
});

test("rejects negative, malformed, and over-precision timestamps", () => {
  for (const value of ["", "-1", "0:63:00", "00:00:60", "4.0000001", "NaN", "1e-3"]) {
    assert.throws(() => parseTime(value), /Enter seconds/);
  }
});
