// Finds people in pictures with YOLOX, a model that runs on this computer. `people.rs` writes this file beside the model and starts it.
// It gets one line of JSON on standard input, then the pictures, three bytes for each pixel. It answers with rectangles for each
// picture: left, top, right and bottom as shares of the picture, and how sure the model is.
import { createHash } from "node:crypto";
import { existsSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { InferenceSession, Tensor } from "onnxruntime-node";

const MODEL = "https://github.com/Megvii-BaseDetection/YOLOX/releases/download/0.1.1rc0/yolox_m.onnx";
const SUM = "21ff6cfdeb53b013bac2249599e55f00bff3cfdfdab37ed7a4620818c1d15b3f";
const FILE = "yolox_m.onnx";
/** The model looks at squares of this many pixels. */
const SIDE = 640;
/** What the model expects where there is no picture. */
const EMPTY = 114;
/** Numbers for each place that it looks at: a rectangle, whether anything is there, and 80 kinds of things. A person is the first kind. */
const EACH = 85;
/** Below this it is only guessing. */
const LEAST = 0.3;

const fetchModel = async () => {
  if (existsSync(FILE) === true) return;
  const answer = await fetch(MODEL);
  if (!answer.ok) throw new Error(`the model could not be fetched, ${answer.status}`);
  const bytes = new Uint8Array(await answer.arrayBuffer());
  if (createHash("sha256").update(bytes).digest("hex") !== SUM)
    throw new Error("the model that came is not the one we know");
  writeFileSync(`${FILE}.half`, bytes);
  renameSync(`${FILE}.half`, FILE);
};

/** The picture made to fit the square, blue before green before red, one colour after the other. */
const squared = (rgb, width, height) => {
  const scale = SIDE / Math.max(width, height);
  const [wide, high] = [Math.floor(width * scale), Math.floor(height * scale)];
  const square = new Float32Array(3 * SIDE * SIDE).fill(EMPTY);
  for (let row = 0; row < high; row += 1) {
    const y = Math.min(height - 1, Math.max(0, (row + 0.5) / scale - 0.5));
    const [up, down] = [Math.floor(y), Math.min(height - 1, Math.floor(y) + 1)];
    for (let column = 0; column < wide; column += 1) {
      const x = Math.min(width - 1, Math.max(0, (column + 0.5) / scale - 0.5));
      const [left, right] = [Math.floor(x), Math.min(width - 1, Math.floor(x) + 1)];
      for (let band = 0; band < 3; band += 1) {
        const at = (line, place) => rgb[(line * width + place) * 3 + 2 - band];
        const over = at(up, left) * (1 - x + left) + at(up, right) * (x - left);
        const under = at(down, left) * (1 - x + left) + at(down, right) * (x - left);
        square[(band * SIDE + row) * SIDE + column] = over * (1 - y + up) + under * (y - up);
      }
    }
  }
  return { square, scale };
};

/** Every place that the model looked at: three grids, one finer than the other. */
const cells = [8, 16, 32].flatMap((step) => {
  const count = SIDE / step;
  return Array.from({ length: count * count }, (_, at) => [at % count, Math.floor(at / count), step]);
});

const within = (value) => Math.min(1, Math.max(0, value));

const people = async (model, rgb, width, height) => {
  const { square, scale } = squared(rgb, width, height);
  const answer = await model.run({ [model.inputNames[0]]: new Tensor("float32", square, [1, 3, SIDE, SIDE]) });
  const out = answer[model.outputNames[0]].data;
  return cells.flatMap(([column, row, step], at) => {
    const [x, y, wide, high, there, person] = out.subarray(at * EACH, at * EACH + 6);
    const sure = there * person;
    if (sure < LEAST) return [];
    const [across, down] = [(x + column) * step, (y + row) * step];
    const [half, tall] = [(Math.exp(wide) * step) / 2, (Math.exp(high) * step) / 2];
    return [
      [
        within((across - half) / scale / width),
        within((down - tall) / scale / height),
        within((across + half) / scale / width),
        within((down + tall) / scale / height),
        sure,
      ],
    ];
  });
};

try {
  const input = readFileSync(0);
  const line = input.indexOf(10);
  const { width, height, count } = JSON.parse(input.subarray(0, line).toString("utf8"));
  await fetchModel();
  const model = await InferenceSession.create(FILE);
  const size = width * height * 3;
  const picture = (index) => input.subarray(line + 1 + index * size, line + 1 + (index + 1) * size);
  const looked = async (before, index) => [...(await before), await people(model, picture(index), width, height)];
  const found = await Array.from({ length: count }, (_, index) => index).reduce(looked, Promise.resolve([]));
  process.stdout.write(JSON.stringify(found), () => process.exit(0));
} catch (error) {
  console.error(
    `Error: ${error.message}${error.cause !== undefined && error.cause !== null ? ` (${error.cause.message ?? error.cause.code})` : ""}`,
  );
  process.exit(1);
}
