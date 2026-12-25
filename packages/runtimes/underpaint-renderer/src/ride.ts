type Point = readonly [number, number, number];

/** The film camera: where it is, and which way it looks. */
export interface Rig {
  eye: Point;
  ahead: Point;
}

/** A viewer and what they look at, seen from the film camera: how far ahead of it, to its left, and above it. */
export interface Seat {
  eye: Point;
  target: Point;
}

/** Behind the camera, a little to one side and above, so that the camera itself is in sight and what it films. */
export const seatFor = (far: number): Seat => {
  const back = Math.min(2.6, Math.max(0.7, far * 0.55));
  return { eye: [-back, back * 0.42, back * 0.5], target: [Math.max(1, far * 0.8), 0, -0.1] };
};

/** The way of the camera over the ground. It may look straight down, and then it keeps to one side of the world. */
const turnOf = ([x, y]: Point): readonly [number, number] => {
  const long = Math.hypot(x, y);
  return long < 0.05 ? [1, 0] : [x / long, y / long];
};

const out = ({ eye, ahead }: Rig, [far, left, up]: Point): Point => {
  const [x, y] = turnOf(ahead);
  return [eye[0] + x * far - y * left, eye[1] + y * far + x * left, eye[2] + up];
};

const back = ({ eye, ahead }: Rig, at: Point): Point => {
  const [x, y] = turnOf(ahead);
  const [dx, dy] = [at[0] - eye[0], at[1] - eye[1]];
  return [dx * x + dy * y, dy * x - dx * y, at[2] - eye[2]];
};

/** Where the viewer is when they keep their seat and the camera is here. They turn with it, and never tilt. */
export const seated = (rig: Rig, seat: Seat): Seat => ({ eye: out(rig, seat.eye), target: out(rig, seat.target) });

/** The seat of a viewer who has moved. */
export const seatOf = (rig: Rig, stand: Seat): Seat => ({ eye: back(rig, stand.eye), target: back(rig, stand.target) });
