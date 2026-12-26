import { describe, expect, it } from "vitest";
import { Clock } from "./clock";

const run = (display: number, game: number, seconds: number): number => {
  const clock = new Clock();
  let n = 0;
  for (let i = 0; i <= display * seconds; i++) n += clock.tick(i / display, () => 1 / game);
  return n;
};

describe("Clock", () => {
  for (const display of [30, 59.94, 60, 75, 120, 144, 240])
    for (const game of [70.086, 59.98])
      it(`plays ${game} pictures a second on a ${display} Hz display`, () => {
        expect(Math.abs(run(display, game, 20) / 20 - game)).toBeLessThan(0.1);
      });

  it("does not rush after a stall", () => {
    const clock = new Clock();
    clock.tick(0, () => 0.014);
    expect(clock.tick(60, () => 0.014)).toBeLessThan(10);
  });
});
