import type { KDSpeakEngine } from "./index.js";

export interface NodeEngineOptions {
  modelPath: string;
  configPath: string;
  wasmBase?: string;
}

export interface KDSpeakNodeEngine extends KDSpeakEngine {
  synthesizeWav(text: string): Uint8Array;
}

export declare function wavBytes(sampleRate: number, samples: Float32Array): Uint8Array;
export declare function createNodeEngine(options: NodeEngineOptions): Promise<KDSpeakNodeEngine>;
