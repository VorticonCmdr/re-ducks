import { existsSync, readFileSync } from "node:fs";
import { crc32, gunzipSync } from "node:zlib";
import { expect, test } from "vitest";
import { BLOCK, Kind, Mixer, type Command } from "./mixer";

const file = new URL("../../game/Eggs/Main.egg", import.meta.url);

/** The samples of a data file: a directory of 7 bytes for each block, then the blocks */
function samples(data: Buffer): Map<number, Int8Array> {
  const count = data.readUInt16BE(0);
  const found = new Map<number, Int8Array>();
  for (let i = 0; i < count; i++) {
    const entry = 2 + i * 7;
    if (data[entry] !== 88) continue;
    const at = data.readUInt32LE(entry + 3) + count * 7 + 2;
    const size = data.readUInt16BE(at);
    const sound = new Int8Array(data.subarray(at + 2, at + 2 + size));
    for (const set of [0, 255]) found.set(Mixer.key(data.readUInt16BE(entry + 1), set), sound);
  }
  return found;
}

/** See tools/soundtest.py */
test.skipIf(!existsSync(file))("mixes like the original", () => {
  const mixer = new Mixer();
  samples(readFileSync(file)).forEach((sound, key) => mixer.raw.set(key, sound));
  const out = new Float32Array(BLOCK);
  const lines = gunzipSync(readFileSync(new URL("../traces/sound.txt.gz", import.meta.url))).toString().trim().split("\n");
  let blocks = 0;
  lines.forEach((line, n) => {
    if (line[0] !== "=") return mixer.command(line.split(" ").map(Number) as Command);
    mixer.mix(out);
    const sum = crc32(Uint8Array.from(out, (v) => v * 128 + 128));
    expect(sum.toString(16).padStart(8, "0"), `line ${n + 1}`).toBe(line.slice(2));
    blocks++;
  });
  expect(blocks).toBeGreaterThan(2000);
});

test("speed belongs to the mixer, not to the sounds", () => {
  const mixer = new Mixer();
  mixer.command([Kind.Rate, 22000, 0, 0]);
  mixer.command([Kind.Free, 0, 0, 0]);
  expect(mixer.rate).toBe(22000);
});
