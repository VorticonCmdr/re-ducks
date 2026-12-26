// A page for development that shows the blocks of a data file: /blocks.html, not published
import init, { Viewer } from "../pkg/ducks.js";

const KINDS: Record<string, string> = {
  A: "After a bonus level", B: "Backgrounds", C: "Holes", D: "Hints", E: "Ends of episodes", F: "Font",
  G: "Actions", H: "Help and texts", J: "Level titles", L: "Levels", M: "Pictures", Q: "Solid objects",
  R: "Demos", S: "Sprites", T: "Tiles", W: "Episodes", X: "Sounds", Y: "Texts after a bonus level", Z: "Information",
};

const find = <T extends Element>(name: string): T => document.querySelector<T>(name)!;
const canvas = find<HTMLCanvasElement>("#screen");
const message = find<HTMLElement>("#message");
const list = find<HTMLElement>("#blocks");
const file = find<HTMLInputElement>("#file");

const say = (text: string): void => {
  message.textContent = text;
};
Object.assign(globalThis, { ducksError: say });

const { memory } = await init();
let audio: AudioContext | undefined;

function play(samples: Uint8Array): void {
  if (!samples.length) return;
  audio ??= new AudioContext();
  const buffer = audio.createBuffer(1, samples.length, 11000);
  buffer.getChannelData(0).set(Float32Array.from(new Int8Array(samples), (v) => v / 128)); // signed bytes
  const source = audio.createBufferSource();
  source.buffer = buffer;
  source.connect(audio.destination);
  source.start();
}

function show(viewer: Viewer, name: string): void {
  const [kind, number] = name.split(" ") as [string, string];
  say(`${KINDS[kind] ?? kind}, ${number}`);
  if (kind === "X") play(viewer.sound(Number(number)));
  const drawn = viewer.show(kind, Number(number));
  canvas.hidden = !drawn;
  if (!drawn) return;
  const [width, height] = [viewer.width(), viewer.height()];
  Object.assign(canvas, { width, height });
  // The memory can move when it grows, so the view is made anew each time.
  const pixels = new Uint8ClampedArray(memory.buffer as ArrayBuffer, viewer.pixels(), width * height * 4);
  canvas.getContext("2d", { alpha: false })!.putImageData(new ImageData(pixels, width, height), 0, 0);
}

function open(name: string, data: Uint8Array): void {
  let viewer: Viewer;
  try {
    viewer = new Viewer(name, data);
  } catch (error) {
    if (error instanceof Error && !(error instanceof WebAssembly.RuntimeError)) say(error.message);
    return;
  }
  list.replaceChildren();
  const kinds = new Map<string, HTMLElement>();
  for (const block of viewer.blocks()) {
    const [kind, number] = block.split(" ") as [string, string];
    let group = kinds.get(kind);
    if (!group) {
      const details = document.createElement("details");
      const summary = document.createElement("summary");
      summary.textContent = KINDS[kind] ?? kind;
      group = document.createElement("div");
      details.append(summary, group);
      list.append(details);
      kinds.set(kind, group);
    }
    const button = document.createElement("button");
    button.textContent = number;
    button.addEventListener("click", () => {
      location.hash = block.replace(" ", "");
    });
    group.append(button);
  }
  const follow = (): void => {
    const m = /^#([A-Z])(\d+)$/.exec(location.hash);
    if (m) show(viewer, `${m[1]} ${m[2]}`);
  };
  addEventListener("hashchange", follow);
  if (!location.hash) location.hash = "M1";
  follow();
}

file.addEventListener("change", async () => {
  const chosen = file.files?.[0];
  if (chosen) open(chosen.name, new Uint8Array(await chosen.arrayBuffer()));
});

// Only the development server has the file; the published page asks for it.
if (import.meta.env.DEV) {
  const answer = await fetch("/Main.egg");
  if (answer.ok) open("Main.egg", new Uint8Array(await answer.arrayBuffer()));
}
