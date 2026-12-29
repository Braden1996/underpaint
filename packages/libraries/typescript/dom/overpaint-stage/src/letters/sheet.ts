import { CLOTH_COLS, CLOTH_ROWS } from "./cloth.ts";
import type { LetterGpu, VertexStream } from "./gpu.ts";
import { addAt, clamp, mix, readNumber, smooth } from "./math.ts";

const FLOATS_PER_VERTEX = 7;

const ALTERNATING_DIAGONAL_TRIANGLE_INDICES: readonly number[] = Array.from(
  { length: (CLOTH_ROWS - 1) * (CLOTH_COLS - 1) },
  (_, cellIndex) => {
    const [col, row] = [cellIndex % (CLOTH_COLS - 1), Math.floor(cellIndex / (CLOTH_COLS - 1))];
    const topLeft = row * CLOTH_COLS + col;
    const [topRight, bottomLeft, bottomRight] = [topLeft + 1, topLeft + CLOTH_COLS, topLeft + CLOTH_COLS + 1];
    return (col + row) % 2 !== 0
      ? [topLeft, bottomLeft, topRight, topRight, bottomLeft, bottomRight]
      : [topLeft, bottomLeft, bottomRight, topLeft, bottomRight, topRight];
  },
).flat();

const vectorLengthAt = (values: Float32Array, offset: number): number =>
  Math.hypot(readNumber(values, offset), readNumber(values, offset + 1), readNumber(values, offset + 2));

export class LitSheetMesh {
  readonly vertexCount: number = ALTERNATING_DIAGONAL_TRIANGLE_INDICES.length;
  readonly streams: Readonly<Record<string, VertexStream>>;
  readonly #gpu: LetterGpu;
  readonly #dynamicVertexBuffer: WebGLBuffer;

  constructor(gpu: LetterGpu) {
    this.#gpu = gpu;
    this.#dynamicVertexBuffer = gpu.createBuffer();
    const pageUvCoords = Float32Array.from(
      ALTERNATING_DIAGONAL_TRIANGLE_INDICES.flatMap((vertexIndex) => [
        (vertexIndex % CLOTH_COLS) / (CLOTH_COLS - 1),
        Math.floor(vertexIndex / CLOTH_COLS) / (CLOTH_ROWS - 1),
      ]),
    );
    const dynamicStream = (size: number, offset: number): VertexStream => ({
      buffer: this.#dynamicVertexBuffer,
      size,
      stride: FLOATS_PER_VERTEX,
      offset,
    });
    this.streams = {
      aPoint: dynamicStream(3, 0),
      aNormal: dynamicStream(3, 3),
      aDeep: dynamicStream(1, 6),
      aPage: { buffer: gpu.createBuffer(pageUvCoords), size: 2, stride: 2, offset: 0 },
    };
  }

  uploadLitVertices(positions: Float32Array, hardCreaseFacetBlend: number): void {
    const smoothVertexNormals = new Float32Array(positions.length);
    const flatTriangleNormals = new Float32Array(ALTERNATING_DIAGONAL_TRIANGLE_INDICES.length);
    for (let triOffset = 0; triOffset < ALTERNATING_DIAGONAL_TRIANGLE_INDICES.length; triOffset += 3) {
      const [offsetA, offsetB, offsetC] = [
        readNumber(ALTERNATING_DIAGONAL_TRIANGLE_INDICES, triOffset) * 3,
        readNumber(ALTERNATING_DIAGONAL_TRIANGLE_INDICES, triOffset + 1) * 3,
        readNumber(ALTERNATING_DIAGONAL_TRIANGLE_INDICES, triOffset + 2) * 3,
      ];
      const edge = (targetOffset: number, axis: number): number =>
        readNumber(positions, targetOffset + axis) - readNumber(positions, offsetA + axis);
      const faceNormal = [0, 1, 2].map((axis) => {
        const [u, v] = [(axis + 1) % 3, (axis + 2) % 3];
        return edge(offsetB, u) * edge(offsetC, v) - edge(offsetB, v) * edge(offsetC, u);
      });
      const normalLengthValue = Math.hypot(...faceNormal);
      const normalLength = normalLengthValue === 0 ? 1 : normalLengthValue;
      for (const [axis, component] of faceNormal.entries()) {
        for (const cornerOffset of [offsetA, offsetB, offsetC])
          addAt(smoothVertexNormals, cornerOffset + axis, component);
        flatTriangleNormals[triOffset + axis] = component / normalLength;
      }
    }
    let outerBallRadius = 0;
    for (let offset = 0; offset < positions.length; offset += 3) {
      outerBallRadius = Math.max(outerBallRadius, vectorLengthAt(positions, offset));
    }
    const interleaved = new Float32Array(ALTERNATING_DIAGONAL_TRIANGLE_INDICES.length * FLOATS_PER_VERTEX);
    for (const [vertexSlot, vertexIndex] of ALTERNATING_DIAGONAL_TRIANGLE_INDICES.entries()) {
      const positionOffset = vertexIndex * 3;
      const smoothNormalLengthValue = vectorLengthAt(smoothVertexNormals, positionOffset);
      const smoothNormalLength = smoothNormalLengthValue === 0 ? 1 : smoothNormalLengthValue;
      const triangleStartOffset = vertexSlot - (vertexSlot % 3);
      for (let axis = 0; axis < 3; axis++) {
        interleaved[vertexSlot * FLOATS_PER_VERTEX + axis] = readNumber(positions, positionOffset + axis);
        interleaved[vertexSlot * FLOATS_PER_VERTEX + 3 + axis] = mix(
          readNumber(smoothVertexNormals, positionOffset + axis) / smoothNormalLength,
          readNumber(flatTriangleNormals, triangleStartOffset + axis),
          hardCreaseFacetBlend,
        );
      }
      const innerBallSelfOcclusion =
        clamp(1.15 - (vectorLengthAt(positions, positionOffset) / outerBallRadius) * 1.05) *
        smooth(hardCreaseFacetBlend * 2);
      interleaved[vertexSlot * FLOATS_PER_VERTEX + 6] = innerBallSelfOcclusion;
    }
    this.#gpu.uploadBuffer(this.#dynamicVertexBuffer, interleaved);
  }
}
