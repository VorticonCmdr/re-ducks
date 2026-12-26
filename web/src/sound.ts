// The page's side of the sound: brings samples and commands to the speaker.
import speaker from "./speaker?worker&url";
import { Kind, Mixer, type Command } from "./mixer";
import type { Message } from "./speaker";

export class Sound {
  private context: AudioContext | undefined;
  private node: AudioWorkletNode | undefined;
  private sent = new Set<number>();
  private waiting: Message[] = [];

  /** @param sample the data of a sound, empty if there is none */
  constructor(private readonly sample: (number: number, set: number) => Int8Array) {}

  /** Browsers allow sound only after a click or a key, so this is called from one. */
  async start(): Promise<void> {
    if (this.context) {
      this.send({ pause: false });
      return this.context.resume();
    }
    try {
      const context = (this.context = new AudioContext({ latencyHint: "interactive" }));
      const resumed = context.resume();
      await context.audioWorklet.addModule(speaker);
      const node = new AudioWorkletNode(context, "speaker", { numberOfInputs: 0, outputChannelCount: [1] });
      node.connect(context.destination);
      this.node = node;
      for (const m of this.waiting.splice(0)) node.port.postMessage(m);
      await resumed;
    } catch (error) {
      console.warn("No sound:", error); // the game is playable without
      this.waiting = [];
    }
  }

  pause(): void {
    this.send({ pause: true });
  }

  /** The list of numbers from `sounds()` of the module, four for each command */
  play(list: Int32Array): void {
    if (!list.length) return;
    const commands: Command[] = [];
    const samples: Message["samples"] = [];
    for (let i = 0; i < list.length; i += 4) {
      const [kind, a, b, c] = list.subarray(i, i + 4) as unknown as Command;
      commands.push([kind, a, b, c]);
      const set = kind === Kind.Play ? 255 : kind === Kind.Loop || kind === Kind.LoadAmbient ? c : undefined;
      if (set === undefined) continue;
      const key = Mixer.key(a, set);
      if (this.sent.has(key)) continue;
      this.sent.add(key);
      const data = this.sample(a, set);
      if (data.length) samples.push([key, data]);
    }
    this.send({ commands, samples });
  }

  private send(m: Message): void {
    if (this.node) this.node.port.postMessage(m);
    else this.waiting.push(m);
  }

  close(): void {
    void this.context?.close();
  }
}
