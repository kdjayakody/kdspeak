// SHA-256 of the MIT voice files the demo downloads. Checked after the download.
export const VOICE_CHECKSUMS = {
  "https://huggingface.co/chaturadilan/dilu-tts/resolve/main/onnx/si_LK-dilu-medium.onnx":
    "04f56c9ed332e976ff8549b6420387d1b39f59b502a897ebc6b2ea6745502b9d",
  "https://huggingface.co/chaturadilan/dilu-tts/resolve/main/onnx/si_LK-dilu-medium.onnx.json":
    "c30fb4b53afe9249a45902d529f87b334c38fcd657f4762e3f5b72beff1749b7",
  "https://huggingface.co/chan4lk/piper-tts-sinhala/resolve/main/si_LK-sinhala-medium.onnx":
    "64265b84e6ea227070b0eed61838dd03463a17cf0c34a2cc64297cdbbee9b5d3",
  "https://huggingface.co/chan4lk/piper-tts-sinhala/resolve/main/si_LK-sinhala-medium.onnx.json":
    "ab55a924395e70c73819d20ea620860a08821a6f1776ccfbac4bbf9f42074598",
  "https://huggingface.co/unicef/piper-si_LK-ashoka-medium/resolve/main/si_LK-ashoka-medium.onnx":
    "7ad3e2fae1c8abbb389abb2cc7b17624b620082193e88407791ae68b9011a166",
  "https://huggingface.co/unicef/piper-si_LK-ashoka-medium/resolve/main/si_LK-ashoka-medium.onnx.json":
    "ff7910b0816934384fe5d7342b64a84596837fba513547062dada08844b2c184",
};

export async function sha256Hex(bytes) {
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return [...new Uint8Array(digest)].map((b) => b.toString(16).padStart(2, "0")).join("");
}

export async function assertChecksum(url, bytes) {
  const expected = VOICE_CHECKSUMS[url];
  if (!expected) return;
  const got = await sha256Hex(bytes);
  if (got !== expected) {
    throw new Error(`Voice checksum mismatch for ${url}. The file is truncated or is not the listed MIT voice.`);
  }
}
