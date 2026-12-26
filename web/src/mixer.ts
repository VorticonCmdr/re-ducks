// The rules of the original for its sounds (src/sound.c, src/sb.c), and its mixer for 8 bit cards.

/** Samples mixed at once. A sound begins with the next block. */
export const BLOCK = 256;
const VOICES = 8;
const SAMPLES = 150;
const LOADED = 31;

/** What the game sends: a kind (see `sound_list` in crates/wasm) and up to three numbers */
export const enum Kind { Play, Loop, StopLoop, LoadAmbient, Ambient, Free, Rate }
export type Command = [kind: Kind, a: number, b: number, c: number];

interface Voice {
  sound: Int8Array;
  index: number;
  at: number;
  loop: boolean;
}

export class Mixer {
  rate = 11000;
  /** Samples as they are in the data files, by `key()` */
  readonly raw = new Map<number, Int8Array>();
  private loaded: Int8Array[] = [];
  private slots = new Map<number, number>();
  private ambient = 0;
  private voices: (Voice | undefined)[] = Array(VOICES).fill(undefined);

  static key(number: number, set: number): number {
    return set * 256 + number;
  }

  /** The first who asks for a sound decides how loud it is, until all are freed. */
  private load(number: number, volume: number, set: number): Int8Array | undefined {
    const slot = this.slots.get(number);
    if (slot !== undefined) return this.loaded[slot];
    const raw = this.raw.get(Mixer.key(number, set));
    if (!raw || this.loaded.length === LOADED) return undefined;
    // Kept in 8 bits: too loud would wrap around
    const sound = volume === 32 ? raw : raw.map((v) => (v * volume) >> 5);
    this.slots.set(number, this.loaded.length);
    this.loaded.push(sound);
    return sound;
  }

  private start(sound: Int8Array | undefined, index: number, loop: boolean): void {
    const free = this.voices.indexOf(undefined);
    if (sound?.length && free >= 0) this.voices[free] = { sound, index, at: 0, loop };
  }

  private stop(index: number): void {
    this.voices = this.voices.map((v) => (v?.index === index ? undefined : v));
  }

  command([kind, a, b, c]: Command): void {
    switch (kind) {
      case Kind.Play: {
        const sound = this.load(a, 32, 255);
        if (!sound || a >= SAMPLES) break;
        if (b !== 1) this.stop(b);
        this.start(sound, b, b === 4);
        break;
      }
      case Kind.Loop:
        this.start(this.load(a, b, c), 0, true);
        break;
      case Kind.StopLoop:
        this.stop(4);
        break;
      case Kind.LoadAmbient:
        this.load(a, b, c);
        this.ambient = this.loaded.length;
        break;
      case Kind.Ambient:
        // Any sound loaded before the last ambient one can be meant, as in the original
        if (this.ambient && !this.voices.some((v) => v?.index === 2)) this.start(this.loaded[a % this.ambient], 2, false);
        break;
      case Kind.Free:
        for (let i = 0; i < 5; i++) this.stop(i);
        this.loaded = [];
        this.slots.clear();
        this.ambient = 0;
        break;
      case Kind.Rate:
        this.rate = a;
    }
  }

  /** The next block, -1 to 1 */
  mix(out: Float32Array): void {
    out.fill(0, 0, BLOCK);
    this.voices.forEach((v, n) => {
      if (!v) return;
      if (v.at >= v.sound.length) {
        this.voices[n] = undefined;
        return;
      }
      for (let i = 0; i < BLOCK && v.at < v.sound.length; i++) {
        out[i]! += v.sound[v.at++]!;
        if (v.loop) v.at %= v.sound.length;
      }
    });
    for (let i = 0; i < BLOCK; i++) out[i] = Math.max(-128, Math.min(127, out[i]!)) / 128;
  }
}
