import type { SpeakOptions } from "./index.js";

export interface UseKdspeakOptions {
  modelUrl: string;
  configUrl: string;
  workerUrl?: string;
}

export interface KdspeakHook {
  ready: boolean;
  speak(text: string, options?: SpeakOptions): Promise<Float32Array>;
  stop(): void;
  error: string | null;
}

export declare function useKdspeak(options: UseKdspeakOptions): KdspeakHook;

export interface SpeakButtonProps {
  kdspeak: KdspeakHook;
  text: string;
  children?: unknown;
  disabled?: boolean;
  onClick?: (event: { defaultPrevented: boolean }) => void;
  [key: string]: unknown;
}

export declare function SpeakButton(props: SpeakButtonProps): unknown;
