// The page around the game: start page, pictures, input, pause.
import init, { Program, describe } from "../pkg/ducks.js";
import { Clock } from "./clock";
import { gameKey } from "./keys";
import { Sound } from "./sound";
import { eggFiles, files, isGameFile, type EggFile } from "./store";

const find = <T extends HTMLElement = HTMLElement>(id: string): T => document.getElementById(id) as T;
const canvas = find<HTMLCanvasElement>("screen");
const context = canvas.getContext("2d", { alpha: false })!;
const stage = find("stage");
const chooser = find<HTMLInputElement>("file");

/** The data files, the primary one first */
let eggs: (EggFile & { title: string; primary: boolean })[] = [];
let program: Program | undefined;
let sound: Sound | undefined;
let running = false;
const clock = new Clock();
/** Movement of the mouse that was less than a pixel of the game */
const rest = { x: 0, y: 0 };

/** Seconds of the day, for the game's chance */
const seconds = (): number => Math.floor(Date.now() / 1000) % 86400;
const textOf = (error: unknown): string => (error instanceof Error ? error.message : String(error));

function notice(text: string): void {
  find("notice").textContent = text;
  find("notice").hidden = !text;
}

/** After an error the module cannot be used any more, so the only way on is a new page. */
function fail(text: string): void {
  running = false;
  sound?.pause();
  document.exitPointerLock?.();
  if (document.fullscreenElement) void document.exitFullscreen();
  find("reason").textContent = text;
  find("error").hidden = false;
}

Object.assign(globalThis, { ducksError: fail });
const { memory } = await init().catch((error: unknown) => {
  fail(`The game could not be loaded: ${textOf(error)}`);
  throw error;
});

// -- the start page

function know(name: string, data: Uint8Array): void {
  const [title, , primary] = describe(name, data);
  const egg = { name, data, title: title!, primary: primary === "1" };
  // The game takes one primary file only
  eggs = eggs.filter((e) => e.name !== name && !(egg.primary && e.primary));
  if (egg.primary) eggs.unshift(egg);
  else eggs.push(egg);
}

async function add(list: Iterable<File>): Promise<void> {
  const problems: string[] = [];
  for (const file of list) {
    const data = new Uint8Array(await file.arrayBuffer());
    if (isGameFile(file.name)) {
      if (!files.write(file.name.toUpperCase(), data)) problems.push(`${file.name}: this browser does not keep files.`);
      continue;
    }
    try {
      const before = eggs;
      know(file.name, data);
      for (const old of before) if (!eggs.includes(old) && old.name !== file.name) await eggFiles.remove(old.name);
      await eggFiles.write({ name: file.name, data });
    } catch (error) {
      // Without storage the file is still good for this visit
      if (!eggs.some((e) => e.data === data)) problems.push(textOf(error));
    }
  }
  notice(problems.join(" "));
  show();
}

function save(name: string, data: Uint8Array): void {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([data as Uint8Array<ArrayBuffer>]));
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 60_000);
}

function row(text: string, actions: Record<string, () => void>): HTMLLIElement {
  const item = document.createElement("li");
  const label = document.createElement("span");
  label.textContent = text;
  item.append(label);
  for (const [name, act] of Object.entries(actions)) {
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = name;
    button.setAttribute("aria-label", `${name} ${text}`);
    button.addEventListener("click", act);
    item.append(button);
  }
  return item;
}

function show(): void {
  const ready = eggs[0]?.primary === true;
  find("missing").hidden = ready;
  find("ready").hidden = !ready;
  find("files").replaceChildren(
    ...eggs.map((egg) =>
      row(`${egg.name}: ${egg.title}`, {
        Remove: () => {
          eggs = eggs.filter((e) => e !== egg);
          eggFiles.remove(egg.name).catch(console.warn);
          show();
        },
      }),
    ),
    ...files.names().map((name) =>
      row(name, {
        Export: () => save(name, files.read(name) ?? new Uint8Array()),
        Delete: () => {
          if (!confirm(`Delete ${name}? This cannot be undone.`)) return;
          files.remove(name);
          show();
        },
      }),
    ),
  );
}

// -- the game

function draw(p: Program): void {
  const pointer = p.pixels();
  const [width, height] = [p.width(), p.height()];
  if (canvas.width !== width || canvas.height !== height) Object.assign(canvas, { width, height });
  // The memory can move when it grows, so the view is made anew each time.
  const pixels = new Uint8ClampedArray(memory.buffer as ArrayBuffer, pointer, width * height * 4);
  context.putImageData(new ImageData(pixels, width, height), 0, 0);
}

function keep(p: Program): void {
  for (const name of p.written()) {
    const data = p.file(name);
    if (data) files.write(name, data);
  }
}

function tick(time: number): void {
  const p = program;
  if (!running || !p) return;
  let ended = false;
  const drawn = clock.tick(time / 1000, () => {
    const stays = p.frame(seconds());
    ended ||= stays < 0;
    return ended ? 1 : stays;
  });
  if (drawn) {
    sound?.play(p.sounds());
    keep(p);
    draw(p);
  }
  if (ended) leave();
  else requestAnimationFrame(tick);
}

function start(): void {
  const p = new Program();
  try {
    for (const egg of eggs) p.add_egg(egg.name.toUpperCase(), egg.data);
  } catch (error) {
    return notice(textOf(error));
  }
  for (const name of files.names()) p.add_file(name, files.read(name) ?? new Uint8Array());
  p.start(seconds());
  program = p;
  sound = new Sound((number, set) => p.sample(number, set));
  find("start").hidden = true;
  stage.hidden = false;
  resume();
}

/** Without a captured mouse (not every browser has it) the pointer follows as long as it is over the game. */
function capture(): void {
  // Safari's returns nothing, the others a promise
  (canvas.requestPointerLock() as Promise<void> | undefined)?.catch(() => undefined);
}

function resume(): void {
  if (!program || running) return;
  capture();
  void sound?.start();
  find("pause").hidden = true;
  running = true;
  clock.reset();
  requestAnimationFrame(tick);
}

function pause(): void {
  if (!running || !program) return;
  for (const n of [0, 1, 2]) program.button(n, false);
  running = false;
  sound?.pause();
  if (document.pointerLockElement) document.exitPointerLock();
  find("pause").hidden = false;
  find("resume").focus();
}

/** The game has ended, or is left like a computer that is switched off */
function leave(): void {
  running = false;
  if (document.pointerLockElement) document.exitPointerLock();
  if (document.fullscreenElement) void document.exitFullscreen();
  sound?.close();
  sound = undefined;
  program?.free();
  program = undefined;
  stage.hidden = true;
  find("pause").hidden = true;
  find("start").hidden = false;
  show();
  find("play").focus();
}

/** The original gives up the level. Here Esc also frees the mouse, so a level pauses instead. */
function escape(): void {
  if (program?.in_level()) pause();
  else program?.key(27);
}

async function fullScreen(): Promise<void> {
  if (document.fullscreenElement) return document.exitFullscreen();
  try {
    await stage.requestFullscreen();
    // Where this exists, the game gets Esc, and holding it leaves the full screen
    await (navigator as { keyboard?: { lock(keys: string[]): Promise<void> } }).keyboard?.lock(["Escape"]);
  } catch (error) {
    console.warn("Full screen:", error);
  }
}

// -- events

find("choose").addEventListener("click", () => chooser.click());
find("add").addEventListener("click", () => chooser.click());
chooser.addEventListener("change", async () => {
  await add([...(chooser.files ?? [])]);
  chooser.value = "";
});
window.addEventListener("dragover", (event) => event.preventDefault());
window.addEventListener("drop", (event) => {
  event.preventDefault();
  if (!program && event.dataTransfer) void add([...event.dataTransfer.files]);
});

find("play").addEventListener("click", start);
find("resume").addEventListener("click", resume);
find("leave").addEventListener("click", leave);
find("full").addEventListener("click", async () => {
  await fullScreen();
  resume();
});
find("again").addEventListener("click", () => location.reload());

document.addEventListener("pointerlockchange", () => {
  if (document.pointerLockElement) return;
  // Esc, or another window? The browser tells only that the mouse is free.
  setTimeout(() => {
    if (running && !document.pointerLockElement && document.hasFocus()) escape();
  }, 100);
});
document.addEventListener("visibilitychange", () => {
  if (document.hidden) pause();
});
window.addEventListener("blur", pause);

canvas.addEventListener("mousemove", (event) => {
  if (!running) return;
  // One pixel of the game for each of its pixels on the screen; the rest counts next time.
  const box = canvas.getBoundingClientRect();
  rest.x += (event.movementX * canvas.width) / box.width;
  rest.y += (event.movementY * canvas.height) / box.height;
  const [dx, dy] = [Math.trunc(rest.x), Math.trunc(rest.y)];
  rest.x -= dx;
  rest.y -= dy;
  program?.mouse(dx, dy);
});
/** The browser counts left, middle, right; the game left, right, middle. */
const button = (event: MouseEvent, down: boolean): void => {
  const number = [0, 2, 1][event.button];
  if (running && number !== undefined) program?.button(number, down);
};
canvas.addEventListener("mousedown", (event) => {
  event.preventDefault();
  if (running && !document.pointerLockElement) capture();
  button(event, true);
});
window.addEventListener("mouseup", (event) => button(event, false));
canvas.addEventListener("contextmenu", (event) => event.preventDefault());
window.addEventListener("keydown", (event) => {
  if (!running || event.ctrlKey || event.metaKey || event.altKey) return;
  const key = gameKey(event.key);
  if (key === undefined) return;
  event.preventDefault();
  // While the mouse is captured, Esc comes as `pointerlockchange`, except where the game may have the key
  if (key !== 27) program?.key(key);
  else if (!event.repeat) escape();
});

for (const egg of await eggFiles.all().catch(() => [])) {
  try {
    know(egg.name, egg.data);
  } catch (error) {
    console.warn(egg.name, error);
  }
}
if (import.meta.env.DEV && !eggs.length) {
  const answer = await fetch("/Main.egg");
  if (answer.ok) know("Main.egg", new Uint8Array(await answer.arrayBuffer()));
}
show();
