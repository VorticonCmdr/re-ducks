// Runs in the browser's thread for sound: the mixer, and from its rate to that of the browser.
import { BLOCK, Mixer, type Command } from "./mixer";

export interface Message {
  samples?: [key: number, data: Int8Array][];
  commands?: Command[];
  pause?: boolean;
}

declare const sampleRate: number;
declare function registerProcessor(name: string, processor: unknown): void;
declare class AudioWorkletProcessor {
  readonly port: MessagePort;
}

class Speaker extends AudioWorkletProcessor {
  private mixer = new Mixer();
  private block = new Float32Array(BLOCK);
  private at = BLOCK;
  private before = 0;
  private now = 0;
  private part = 1;
  private paused = false;

  constructor() {
    super();
    this.port.onmessage = ({ data }: MessageEvent<Message>) => {
      for (const [key, sound] of data.samples ?? []) this.mixer.raw.set(key, sound);
      data.commands?.forEach((c) => this.mixer.command(c));
      if (data.pause !== undefined) this.paused = data.pause;
    };
  }

  process(_: unknown, [output]: Float32Array[][]): boolean {
    const out = output![0]!;
    if (this.paused) return true; // the buffer is silent
    const step = this.mixer.rate / sampleRate;
    for (let i = 0; i < out.length; i++) {
      this.part += step;
      while (this.part >= 1) {
        this.part -= 1;
        if (this.at === BLOCK) {
          this.mixer.mix(this.block);
          this.at = 0;
        }
        this.before = this.now;
        this.now = this.block[this.at++]!;
      }
      out[i] = this.before + (this.now - this.before) * this.part;
    }
    for (const other of output!.slice(1)) other.set(out);
    return true;
  }
}

registerProcessor("speaker", Speaker);
