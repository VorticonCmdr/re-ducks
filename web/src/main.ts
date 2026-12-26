// Phase 3: one level after the other, without menus and sound.
import init, { Player, levels } from "../pkg/ducks.js";
import { Clock } from "./clock";
import { gameKey } from "./keys";

const find = <T extends Element>(name: string): T => document.querySelector<T>(name)!;
const canvas = find<HTMLCanvasElement>("#screen");
const message = find<HTMLButtonElement>("#message");
const file = find<HTMLInputElement>("#file");
const level = find<HTMLSelectElement>("#level");
const wide = find<HTMLInputElement>("#wide");
const context = canvas.getContext("2d", { alpha: false })!;

let data: { name: string; bytes: Uint8Array } | undefined;
let player: Player | undefined;
let running = false;
let failed = false;
const clock = new Clock();
const rest = { x: 0, y: 0 };

function say(text: string): void {
  message.textContent = text;
  message.hidden = false;
}

function pause(): void {
  if (!running) return;
  for (const n of [0, 1, 2]) player?.button(n, false);
  running = false;
  say("Paused. Click to go on.");
}

Object.assign(globalThis, {
  ducksError: (text: string) => {
    running = false;
    failed = true;
    say(text);
  },
});

const { memory } = await init();

function draw(p: Player): void {
  const pointer = p.pixels();
  const [width, height] = [p.width(), p.height()];
  if (canvas.width !== width || canvas.height !== height) Object.assign(canvas, { width, height });
  // The memory can move when it grows, so the view is made anew each time.
  const pixels = new Uint8ClampedArray(memory.buffer as ArrayBuffer, pointer, width * height * 4);
  context.putImageData(new ImageData(pixels, width, height), 0, 0);
  if (level.value !== String(p.level())) level.value = String(p.level());
}

function tick(time: number): void {
  const p = player;
  if (!running || !p) return;
  if (clock.tick(time / 1000, () => p.frame())) draw(p);
  requestAnimationFrame(tick);
}

/** Without a captured mouse (not every browser has it) the pointer follows as long as it is over the game. */
async function go(): Promise<void> {
  if (!player || failed || running) return;
  try {
    await canvas.requestPointerLock();
  } catch {
    // goes on without
  }
  if (running) return;
  message.hidden = true;
  running = true;
  clock.reset();
  requestAnimationFrame(tick);
}

function restart(): void {
  if (!data || failed) return;
  running = false;
  player?.free();
  const seed = crypto.getRandomValues(new Uint16Array(1))[0]!;
  player = new Player(data.name, data.bytes, Number(level.value), wide.checked, seed);
  player.frame();
  draw(player);
  say("Click to play.");
}

function open(name: string, bytes: Uint8Array): void {
  try {
    level.replaceChildren(...levels(name, bytes).map((n) => new Option(n, n.split(":", 1)[0])));
  } catch (error) {
    if (!failed) say(error instanceof Error ? error.message : String(error));
    return;
  }
  level.disabled = false;
  data = { name, bytes };
  const wanted = location.hash.slice(1);
  if ([...level.options].some((o) => o.value === wanted)) level.value = wanted;
  restart();
}

message.addEventListener("click", () => (data ? void go() : file.click()));
level.addEventListener("change", restart);
wide.addEventListener("change", restart);
file.addEventListener("change", async () => {
  const chosen = file.files?.[0];
  if (chosen) open(chosen.name, new Uint8Array(await chosen.arrayBuffer()));
});

document.addEventListener("pointerlockchange", () => {
  if (!document.pointerLockElement) pause();
});
document.addEventListener("visibilitychange", () => {
  if (document.hidden) pause();
});
window.addEventListener("blur", () => pause());

canvas.addEventListener("mousemove", (event) => {
  if (!running) return;
  // One pixel of the game for each of its pixels on the screen; the rest counts next time.
  const box = canvas.getBoundingClientRect();
  rest.x += (event.movementX * canvas.width) / box.width;
  rest.y += (event.movementY * canvas.height) / box.height;
  const [dx, dy] = [Math.trunc(rest.x), Math.trunc(rest.y)];
  rest.x -= dx;
  rest.y -= dy;
  player?.mouse(dx, dy);
});
/** The browser counts left, middle, right; the game left, right, middle. */
const button = (event: MouseEvent, down: boolean): void => {
  const number = [0, 2, 1][event.button];
  if (running && number !== undefined) player?.button(number, down);
};
canvas.addEventListener("mousedown", (event) => {
  event.preventDefault();
  button(event, true);
});
window.addEventListener("mouseup", (event) => button(event, false));
canvas.addEventListener("contextmenu", (event) => event.preventDefault());
window.addEventListener("keydown", (event) => {
  if (!running || event.ctrlKey || event.metaKey || event.altKey) return;
  if (event.key === "Escape") {
    if (document.pointerLockElement) document.exitPointerLock();
    else pause();
    return;
  }
  const key = gameKey(event.key);
  if (key === undefined) return;
  event.preventDefault();
  player?.key(key);
});

if (import.meta.env.DEV) {
  const answer = await fetch("/Main.egg");
  if (answer.ok) open("Main.egg", new Uint8Array(await answer.arrayBuffer()));
}
