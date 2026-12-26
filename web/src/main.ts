import init, { Ducks } from "../pkg/ducks.js";
import { Clock } from "./clock";

const canvas = document.querySelector<HTMLCanvasElement>("#screen")!;
const context = canvas.getContext("2d", { alpha: false })!;

const { memory } = await init();
const game = new Ducks(new URLSearchParams(location.search).has("wide"));
const clock = new Clock();
let count = 0;

function show(): void {
  const width = game.width();
  const height = game.height();
  if (canvas.width !== width || canvas.height !== height) {
    canvas.width = width;
    canvas.height = height;
  }
  // The memory can move when it grows, so the view is made anew each time.
  const pixels = new Uint8ClampedArray(memory.buffer as ArrayBuffer, game.pixels(), width * height * 4);
  context.putImageData(new ImageData(pixels, width, height), 0, 0);
}

function step(time: number): void {
  const due = clock.tick(time / 1000, () => {
    game.frame();
    return game.duration();
  });
  if (due) show();
  count += due;
  canvas.dataset.pictures = String(count);
  requestAnimationFrame(step);
}

document.addEventListener("visibilitychange", () => clock.reset());
requestAnimationFrame(step);
