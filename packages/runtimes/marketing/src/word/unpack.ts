/** What the file says of one mesh: how many points it has, and how many corners its triangles have. */
interface Part {
  readonly points: number;
  readonly indices: number;
}

interface Head {
  /** Steps in one unit of the model. */
  readonly scale: number;
  readonly meshes: readonly Part[];
}

export interface Solid {
  readonly places: Float32Array<ArrayBuffer>;
  readonly normals: Float32Array<ArrayBuffer>;
  readonly corners: Uint16Array<ArrayBuffer>;
}

const isCount = (value: unknown): value is number => typeof value === "number" && Number.isInteger(value) && value > 0;

const isPart = (value: unknown): value is Part =>
  typeof value === "object" &&
  value !== null &&
  "points" in value &&
  isCount(value.points) &&
  "indices" in value &&
  isCount(value.indices);

const isHead = (value: unknown): value is Head =>
  typeof value === "object" &&
  value !== null &&
  "scale" in value &&
  isCount(value.scale) &&
  "meshes" in value &&
  Array.isArray(value.meshes) &&
  value.meshes.every(isPart);

/** Reads through the bytes from front to back. */
class Reader {
  readonly #bytes: Uint8Array;
  #at: number;

  constructor(bytes: Uint8Array, at: number) {
    this.#bytes = bytes;
    this.#at = at;
  }

  take(count: number): Uint8Array {
    this.#at += count;
    return this.#bytes.subarray(this.#at - count, this.#at);
  }

  /** Numbers of two bytes: all the low bytes first, then all the high ones, because that packs better. */
  pairs(count: number): (index: number) => number {
    const [low, high] = [this.take(count), this.take(count)];
    return (index) => (low[index] ?? 0) + (high[index] ?? 0) * 256;
  }
}

/** How many steps a normal has in one unit. */
const FINE = 8191;

/** A column at a time, as steps from the value before. A step is folded so that small ones either way are small numbers. */
function readColumns(from: Reader, points: number, scale: number): Float32Array<ArrayBuffer> {
  const steps = from.pairs(points * 3);
  const columns = new Float32Array(points * 3);
  for (const side of [0, 1, 2]) {
    let value = 0;
    for (let point = 0; point < points; point += 1) {
      const step = steps(side * points + point);
      value += step % 2 === 0 ? step / 2 : -(step + 1) / 2;
      columns[point * 3 + side] = value / scale;
    }
  }
  return columns;
}

/** A corner is told by how far it is below the next new point. */
function readCorners(from: Reader, count: number): Uint16Array<ArrayBuffer> {
  const steps = from.pairs(count);
  const corners = new Uint16Array(count);
  let top = 0;
  for (let index = 0; index < count; index += 1) {
    const corner = top + 1 - steps(index);
    corners[index] = corner;
    top = Math.max(top, corner);
  }
  return corners;
}

/** Reads the meshes that `word.bin` holds, once it is out of its gzip. */
export function unpack(bytes: Uint8Array): readonly Solid[] {
  const end = bytes.indexOf(10);
  const head: unknown = JSON.parse(new TextDecoder().decode(bytes.subarray(0, end)));
  if (!isHead(head)) {
    throw new Error("The model of the word does not say what it holds");
  }
  const from = new Reader(bytes, end + 1);
  return head.meshes.map(({ points, indices }) => {
    const places = readColumns(from, points, head.scale);
    const normals = readColumns(from, points, FINE);
    return { places, normals, corners: readCorners(from, indices) };
  });
}
