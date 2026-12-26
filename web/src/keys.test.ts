import { expect, test } from "vitest";
import { gameKey } from "./keys";

test("keys as DOS reports them", () => {
  expect(["a", "Q", "=", " ", "Enter", "ArrowLeft", "F1"].map(gameKey)).toEqual([97, 81, 61, 32, 13, 331, 315]);
  expect(["Shift", "ü", "Dead", "F11"].map(gameKey)).toEqual([undefined, undefined, undefined, undefined]);
});
