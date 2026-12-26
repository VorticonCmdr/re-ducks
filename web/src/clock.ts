/** Longest time the game may catch up after a stall, in seconds */
const LIMIT = 0.1;

/**
 * Decides how many game pictures are due at each picture of the browser.
 * The two rates have nothing to do with each other.
 */
export class Clock {
  private last: number | undefined;
  private credit = 0;

  /** @param now seconds @param next runs one game picture and returns how long it stays */
  tick(now: number, next: () => number): number {
    if (this.last !== undefined) this.credit += Math.min(Math.max(now - this.last, 0), LIMIT);
    this.last = now;
    let count = 0;
    while (this.credit >= 0) {
      this.credit -= next();
      count++;
    }
    return count;
  }

  /** After a pause: go on without catching up */
  reset(): void {
    this.last = undefined;
  }
}
