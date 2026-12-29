// Reads lines aloud with Kokoro, a model that runs on this computer. `voice.rs` writes this file beside the model and starts it.
// It gets a list of lines on standard input, and writes each one as plain 32-bit numbers, 24000 a second.
import { readFileSync, renameSync, writeFileSync } from "node:fs";
import { KokoroTTS } from "kokoro-js";

const MODEL = "onnx-community/Kokoro-82M-v1.0-ONNX";
/** What counts as silence before and after a line. */
const QUIET = 0.01;
const RATE = 24000;

/** Without the silence round it, but for a breath of a few hundredths. */
const trimmed = (samples) => {
  const first = samples.findIndex((one) => Math.abs(one) > QUIET);
  const last = samples.findLastIndex((one) => Math.abs(one) > QUIET);
  return first < 0 ? samples : samples.slice(Math.max(0, first - 480), last + 1200);
};

const readLine = async (model, { text, voice, pitch, seconds, file }) => {
  const read = async (speed) => trimmed((await model.generate(text, { voice, speed })).audio);
  // A higher voice is played faster afterwards, so it is read slower here.
  const plain = 1 / pitch;
  let samples = await read(plain);
  const share = samples.length / RATE / pitch / seconds;
  if (share > 1.02 || share < 0.75) samples = await read(plain * Math.min(1.35, Math.max(0.85, share)));
  // A line that is only half written must not be taken for a whole one.
  const half = `${file}.half`;
  writeFileSync(half, new Uint8Array(samples.buffer, samples.byteOffset, samples.byteLength));
  renameSync(half, file);
};

/** One line after the other: a single one already keeps the whole computer busy. */
const readAll = async () => {
  const lines = JSON.parse(readFileSync(0, "utf8"));
  const model = await KokoroTTS.from_pretrained(MODEL, { dtype: "q8", device: "cpu" });
  await Array.fromAsync(lines, readLine.bind(undefined, model));
};

try {
  await readAll();
  // The model keeps threads of its own.
  process.exit(0);
} catch (error) {
  console.error(
    `Error: ${error.message}${error.cause !== undefined && error.cause !== null ? ` (${error.cause.message ?? error.cause.code})` : ""}`,
  );
  process.exit(1);
}
