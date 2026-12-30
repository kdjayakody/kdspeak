export type WasmBuild = "relaxed" | "simd" | "basic";

export interface KDSpeakEngine {
  readonly sampleRate: number;
  speed: number;
  volume: number;
  pitch: number;
  expressiveness: number;
  singlish: boolean;
  spellUnknown: boolean;
  synthesize(text: string): Float32Array;
  sentenceCount(text: string): number;
  speakSentence(text: string, index: number): Float32Array;
  sentencePause(text: string, index: number): number;
  sentenceText(text: string, index: number): string;
  phonemes(text: string): string;
  skippedWords(text: string): string[];
  addWord(word: string, sinhala: string): void;
  removeWord(word: string): void;
  lexiconJson(): string;
  loadLexicon(json: string): number;
  addPhonemes(word: string, ipa: string): void;
  removePhonemes(word: string): void;
  phonemesJson(): string;
  loadPhonemes(json: string): number;
  subtitles(text: string, format: "srt" | "vtt"): string;
  wordTimings(text: string, index: number, durationMs: number): string;
  free(): void;
}

export interface LoadOptions {
  model: BufferSource;
  config: string;
  wasmBase?: string;
}

export interface SpeakOptions {
  id?: number;
  speed?: number;
  volume?: number;
  pitch?: number;
  expressiveness?: number;
  singlish?: boolean;
  spellUnknown?: boolean;
  onChunk?: (audio: Float32Array, pauseMs: number) => void;
}

export declare function pickBuild(): WasmBuild;
export declare function createEngine(options: LoadOptions): Promise<KDSpeakEngine>;
export declare function createWorkerClient(workerUrl?: string): {
  readonly sampleRate: number;
  load(model: BufferSource | string, config: string): void;
  speak(text: string, options?: SpeakOptions): number;
  synthesize(text: string, options?: SpeakOptions): Promise<Float32Array>;
  addWord(word: string, sinhala: string): void;
  removeWord(word: string): void;
  setSinglish(on: boolean): void;
  setSpellUnknown(on: boolean): void;
  addPhonemes(word: string, ipa: string): void;
  stop(): void;
  terminate(): void;
  onMessage(handler: (message: unknown) => void): void;
};
