import {
  Box3,
  CameraHelper,
  Mesh,
  type Object3D,
  PerspectiveCamera,
  PlaneGeometry,
  Raycaster,
  Scene as Graph,
  Vector2,
  Vector3,
} from "three";

import { about, type Found } from "./about.ts";
import { Weather } from "./air.ts";
import { Around } from "./around.ts";
import { apart, type Coat, farOf, type Focus, type Member, plainCoat } from "./focus.ts";
import { blockOf, blurred, fades, veilsOf } from "./melt.ts";
import { css, type Frame, type Prop, type Dress, type Staged, type Take, type Track } from "./scene.ts";
import { usual } from "./forms.ts";
import type { Point, Subject } from "./framing.ts";
import type { Rig } from "./ride.ts";
import { undeveloped } from "./lens.ts";
import { Body } from "./people.ts";
import { StandIn } from "./standin.ts";
import { Surface } from "./surface.ts";
import { shadowed, type Thing, things } from "./things.ts";

/** The most people that a view of the stage is fitted round. */
const MANY = 9;
/** Metres in front of the film camera in which the shadows of lamps matter most. */
const FAR = 6;
/** What stands behind somebody or something that is shown alone. */
const STUDIO = "#3a3c42";
/** A block this large is part of the building. A wall between the viewer and the room is not drawn. */
const isWall = (prop: Prop): boolean => prop.size[2] > 1.4 && Math.max(prop.size[0], prop.size[1]) > 0.8;

/** A ceiling or a beam. It is not drawn for a viewer who looks down on it. */
const isRoof = (prop: Prop, base: number): boolean => base > 1.8 && Math.max(prop.size[0], prop.size[1]) > 0.8;

const three = (values: number[], at: number): Vector3 => new Vector3(values[at], values[at + 1], values[at + 2]);

/** How much a shot is about somebody: how large they are in the picture of the film, and how near its middle. */
const filmed = (lens: PerspectiveCamera, place: Vector3, crown: Vector3): number => {
  const [low, high] = [place.clone().project(lens), crown.clone().project(lens)];
  const isOut = [low, high].every(({ x, y, z }) => z > 1 || Math.abs(x) > 1 || Math.abs(y) > 1);
  if (isOut) return 0;
  const middle = Math.min(Math.abs(low.x), Math.abs(high.x));
  return Math.min(1, Math.abs(high.y - low.y) + 0.1) * (1.2 - Math.min(1, middle) * 0.7);
};

/** One scene in three dimensions, in the light of the film. It works nothing out itself: the tracks say it all. */
export class Set3D {
  readonly scene: Staged;
  readonly #graph = new Graph();
  readonly #around: Around;
  readonly #film: PerspectiveCamera;
  readonly #rig: CameraHelper;
  readonly #floor: Mesh<PlaneGeometry, Surface>;
  readonly #props: Thing[];
  readonly #people: Body[];
  readonly #standIns: readonly StandIn[];
  /** The parts that a stand-in covers in the guide film. */
  readonly #covered: ReadonlySet<string>;
  #dress: Dress = "animatic";
  readonly #weather: Weather;
  readonly #middle = new Vector3();
  #posed = false;
  /** What is shown alone, or nothing when everything is. */
  #only: ReadonlySet<string> | undefined;
  /** What somebody took off the stage. */
  #hidden: ReadonlySet<string> = new Set();

  constructor(scene: Staged, tracks: Track[]) {
    this.scene = scene;
    const [first] = tracks;
    const [wide, high] = scene.scene.picture;
    this.#around = new Around(scene.air);
    this.#props = things(scene.scene.props, this.#around);
    this.#people = this.#cast(first);
    const whole = scene.scene.props.flatMap((prop) => (prop.guide ? [{ prop, forms: prop.guide }] : []));
    this.#standIns = whole.map(({ prop, forms }) => new StandIn(prop, forms, this.#around));
    this.#covered = this.#belonging(...whole.map(({ prop }) => prop.id));
    this.#weather = new Weather(this.#graph, scene.air, this.#around);
    this.#film = new PerspectiveCamera(40, wide / high, 0.1, 0.62);
    this.#rig = new CameraHelper(this.#film);
    const [frame, rest] = [undeveloped("#e9b957"), undeveloped("#7a6431")];
    this.#rig.setColors(frame, rest, rest, rest, rest);
    this.#graph.add(this.#rig);
    this.#floor = this.#ground();
    for (const thing of this.#props) thing.addTo(this.#graph);
    for (const body of [...this.#people, ...this.#standIns]) body.addTo(this.#graph);
    this.#frame = first?.frames[0];
  }

  /** The shot that shows now. */
  shot = "";
  /** What shows now. */
  #frame: Frame | undefined;

  #cast(track: Track | undefined): Body[] {
    const frame = track?.frames[0];
    return this.scene.scene.cast.map((person, index) => {
      const { top, guide } = this.scene.people[index] ?? { top: "#999999", guide: [0.6, 0.6, 0.6] as const };
      const paint = { top, guide: css([...guide]), around: this.#around };
      return new Body(person, track?.parts[index] ?? [], frame?.people[index] ?? [], frame?.skirts[index] ?? [], paint);
    });
  }

  #ground(): Mesh<PlaneGeometry, Surface> {
    const { ground } = this.scene.scene;
    const material = new Surface(this.#around, {
      material: ground?.material ?? "earth",
      shape: "ground",
      color: usual(ground?.material ?? "earth", ground?.colour),
    });
    const floor = new Mesh(new PlaneGeometry(400, 400), material);
    floor.receiveShadow = true;
    this.#graph.add(floor);
    return floor;
  }

  /**
   * What a viewer of the stage has to see now: whom the film camera films, and that camera. With an id it is only this
   * person or thing.
   */
  subject(only?: string): Subject | undefined {
    const [frame, lens] = [this.#frame, this.lens()];
    if (!frame) return undefined;
    this.#graph.updateMatrixWorld();
    const [eye, ahead] = [three(frame.camera, 0), three(frame.camera, 3)];
    const reach = (from: Vector3, way: Vector3, far: number): number | undefined => {
      const ray = new Raycaster(from, way, 0.02, far);
      const solid = this.#props.filter((thing) => thing.prop.on === undefined && !thing.gone);
      const seen = solid.flatMap((thing) => (this.#isSeen(thing, from, true) ? [thing.mesh] : []));
      return ray.intersectObjects(seen, false).at(0)?.distance;
    };
    const people = this.#people.map(({ place, crown, group }, index): Found => ({
      id: group.name,
      at: place.toArray(),
      tall: this.scene.scene.cast[index]?.height ?? 1.7,
      weight: filmed(lens, place, crown),
    }));
    const find = (id: string): Found | undefined => {
      const found = this.whereIs(id);
      if (!found) return undefined;
      return { id, at: found.place.toArray(), tall: found.size, weight: 1 };
    };
    const sought = only === undefined ? undefined : find(only);
    const plan = this.scene.scene.shots.find(({ id }) => id === this.shot);
    const shown = new Set(this.scene.shots.find(({ id }) => id === this.shot)?.sights.map(({ of }) => of));
    const deep = reach(eye, ahead, 12) ?? 5;
    const middle = {
      at: eye.clone().addScaledVector(ahead, deep).toArray(),
      tall: Math.max(0.6, deep * 0.3),
      weight: 1,
    };
    const all = sought ? [sought] : about(people, { eye: eye.toArray(), of: plan && find(plan.of), shown, middle });
    const most = Math.max(...all.map(({ weight }) => weight));
    // A face in the crowd far behind would make everybody small.
    const points: Point[] = all
      .filter(({ weight }) => weight > most * 0.25)
      .toSorted((one, other) => other.weight - one.weight)
      .slice(0, MANY);
    const weight = points.reduce((sum, point) => sum + point.weight, 0);
    this.#middle.set(0, 0, 0);
    for (const point of points) this.#middle.addScaledVector(new Vector3(...point.at), point.weight / weight);
    return {
      camera: eye.toArray(),
      ahead: ahead.toArray(),
      points,
      isBlocked: (from, to) => {
        const start = new Vector3(...from);
        const way = new Vector3(...to).sub(start);
        const far = way.length() - 0.35;
        return reach(start, way.normalize(), far) !== undefined;
      },
    };
  }

  /** People as they are, or as the solids of the guide film on a grey set. */
  wear(dress: Dress): void {
    this.#dress = dress;
    const all = [...this.#people, ...this.#props, this.#floor.material];
    for (const one of all) one.plain = dress === "guide";
  }

  /** Takes everything away but one person or thing, with all that belongs to it. */
  alone(id: string | undefined): void {
    this.#only = id === undefined ? undefined : this.#belonging(id);
    this.#floor.visible = id === undefined;
    this.#weather.shown = id === undefined;
    this.#graph.background = id === undefined ? null : undeveloped(STUDIO);
    this.#see();
  }

  #belonging(...ids: readonly string[]): ReadonlySet<string> {
    const all = new Set(ids);
    let size = 0;
    while (all.size > size) {
      ({ size } = all);
      for (const prop of this.scene.scene.props) if (prop.on !== undefined && all.has(prop.on)) all.add(prop.id);
    }
    return all;
  }

  /** Puts everything where it is in this frame. */
  pose(frame: Frame, shot: Take, chosen: string | undefined): void {
    this.#posed = true;
    this.#frame = frame;
    this.shot = shot.id;
    const without = this.scene.scene.shots.find((one) => one.id === shot.id)?.without ?? [];
    for (const [index, thing] of this.#props.entries()) {
      thing.pose(frame.props[index] ?? []);
      thing.away = without.includes(thing.prop.id);
      this.#standIns.find(({ id }) => id === thing.prop.id)?.pose(frame.props[index] ?? [], thing.prop.size[2]);
    }
    for (const [index, body] of this.#people.entries()) {
      const block = blockOf(frame.loose?.at(index));
      body.bare = this.#isBare(body.group.name, shot.id);
      body.pose(frame.people[index] ?? [], frame.skirts[index] ?? [], body.group.name === chosen, block);
    }
    this.#around.lit(this.#props.flatMap(({ lamp }) => (lamp ? [lamp] : [])));
    const stands = this.#props.map((thing, index) => ({ at: frame.props[index] ?? [], size: thing.prop.size }));
    this.#around.stand(
      this.#people.map(({ place }) => place),
      stands.map(({ at, size }) => ({ at, size: [at[12] ?? size[0], at[13] ?? size[1], at[14] ?? size[2]] })),
    );
    const { camera } = frame;
    const [eye, ahead] = [three(camera, 0), three(camera, 3)];
    shadowed(this.#props, eye, ahead.clone().multiplyScalar(FAR));
    this.#film.up.copy(three(camera, 6));
    this.#film.position.copy(eye);
    this.#film.lookAt(eye.clone().add(ahead));
    this.#film.fov = (Math.atan(18 / (camera[9] ?? 35) / this.#film.aspect) * 360) / Math.PI;
    this.#film.updateProjectionMatrix();
    this.#film.updateMatrixWorld(true);
    this.#rig.update();
  }

  /** What is out of focus in the guide film now, for a camera that looks at the stage. Call it after `ready`. */
  focus(camera: PerspectiveCamera, through: boolean): Focus | undefined {
    const frame = this.#frame;
    if (!frame || this.#dress !== "guide" || this.#only) return undefined;
    const { blurs: told = [], props } = this.scene.scene;
    const blurs = told.map(({ of = [] }, index) => ({
      of: this.#belonging(...of),
      share: frame.soft?.at(index) ?? 0,
    }));
    // Everything that falls now is one layer, because dozens of layers are too slow to look at.
    const softs = frame.soft?.slice(told.length) ?? [];
    const falling = props
      .filter(({ body }) => body)
      .flatMap(({ id }, index) => {
        const share = softs.at(index) ?? 0;
        return share > 0 ? [{ id, share }] : [];
      });
    if (falling.length > 0) {
      const of = this.#belonging(...falling.map(({ id }) => id));
      blurs.push({ of, share: Math.max(...falling.map(({ share }) => share)) });
    }
    const loose = this.#people.map(
      ({ group }, index) => [group.name, blockOf(frame.loose?.at(index))?.soft ?? 0] as const,
    );
    const wide = 2 * camera.aspect * Math.tan((camera.fov * Math.PI) / 360);
    const members = this.#members();
    const groups = veilsOf(blurs, new Map(loose)).flatMap(({ of, edge }) => {
      const found = farOf(members, of, camera);
      return found ? [{ of, near: found.near, reach: fades(edge, wide * found.far) }] : [];
    });
    // Whoever walks round the stage has to see it, so all of it is soft only for the film camera.
    const whole = through ? blurred(blurs.flatMap(({ of, share }) => (of.size === 0 ? [share] : []))) : 0;
    if (groups.length === 0 && whole === 0) return undefined;
    return apart(this.#coats(), groups, whole);
  }

  /** Whether the guide film shows somebody with arms and legs in this shot. */
  #isBare(id: string, shot: string): boolean {
    const { guide = [] } = this.scene.scene;
    return guide.some((one) => one.shape === "body" && one.shot === shot && one.of?.includes(id) === true);
  }

  #members(): Member[] {
    const people = this.#people.map(({ group, place }, index) => ({
      id: group.name,
      at: place,
      size: this.scene.scene.cast[index]?.height ?? 1.7,
    }));
    const props = this.#props.map(({ prop, mesh }) => ({
      id: prop.id,
      at: new Vector3().setFromMatrixPosition(mesh.matrix),
      size: Math.max(...prop.size),
    }));
    return [...people, ...props];
  }

  #coats(): Coat[] {
    return [
      ...this.#props.map(({ prop, mesh }) => ({ id: prop.id, paint: mesh.material, seen: mesh.material.colorWrite })),
      ...this.#people.flatMap(({ group, coats }) => coats.map((paint) => ({ id: group.name, paint, seen: true }))),
      ...this.#standIns.flatMap(({ id, coats }) => coats.map((paint) => ({ id, paint, seen: true }))),
      plainCoat(this.#floor.material, true),
      plainCoat(this.#weather.coat, false),
      ...[this.#rig.material].flat().map((paint) => plainCoat(paint, false)),
    ];
  }

  /** The middle of a person or a thing, and how large it is. */
  whereIs(id: string): { place: Vector3; size: number } | undefined {
    if (!this.#posed) return undefined;
    const body = this.#people.find(({ group }) => group.name === id);
    if (body) return { place: body.place.clone(), size: 1.6 };
    const thing = this.#props.find(({ prop }) => prop.id === id);
    if (!thing) return undefined;
    // The parts of a thing count: a case is as large as its box and its lid.
    const all = this.#belonging(id);
    const box = this.#props.filter(({ prop, gone }) => all.has(prop.id) && !gone);
    const room = new Box3();
    for (const { mesh } of box) {
      mesh.geometry.computeBoundingBox();
      if (mesh.geometry.boundingBox) room.union(mesh.geometry.boundingBox.clone().applyMatrix4(mesh.matrix));
    }
    if (room.isEmpty()) return { place: new Vector3().setFromMatrixPosition(thing.mesh.matrix), size: 0.3 };
    return { place: room.getCenter(new Vector3()), size: Math.max(0.05, ...room.getSize(new Vector3()).toArray()) };
  }

  /** Where the film camera is now, and which way it looks. */
  rig(): Rig | undefined {
    if (!this.#frame) return undefined;
    const { camera } = this.#frame;
    return { eye: three(camera, 0).toArray(), ahead: three(camera, 3).toArray() };
  }

  /** How far whatever the shot is about stands from its camera. */
  far(): number {
    const subject = this.subject();
    if (!subject) return 4;
    return this.#middle.distanceTo(new Vector3(...subject.camera));
  }

  /** Takes people, things or whole groups off the stage. */
  hide(ids: ReadonlySet<string>): void {
    const all = new Set<string>();
    for (const id of ids) for (const one of this.#belonging(id)) all.add(one);
    this.#hidden = all;
    this.#see();
  }

  #see(): void {
    for (const { group } of this.#people)
      group.visible = (this.#only?.has(group.name) ?? true) && !this.#hidden.has(group.name);
  }

  /** The camera of the film, which sees as far as there is anything. */
  lens(): PerspectiveCamera {
    const view = this.#film.clone();
    [view.near, view.far] = [0.05, 200];
    view.updateProjectionMatrix();
    return view;
  }

  /** Who is at this place of the canvas, from -1 to 1. */
  whoAt(across: number, up: number, camera: PerspectiveCamera): string | undefined {
    const ray = new Raycaster();
    ray.setFromCamera(new Vector2(across, up), camera);
    const [hit] = ray.intersectObjects(this.#people.flatMap(({ group }) => (group.visible ? [group] : [])));
    let at: Object3D | null = hit?.object ?? null;
    while (at && at.name === "") at = at.parent;
    return at?.name;
  }

  /** Makes it ready for a picture `wide` pixels wide, by the film camera or from another place that looks at `target`. */
  ready(camera: PerspectiveCamera, target: Vector3 | undefined, wide: number): Graph {
    const eye = camera.getWorldPosition(new Vector3());
    this.#rig.visible = target !== undefined && this.#only === undefined;
    for (const thing of this.#props) thing.show(this.#isSeen(thing, eye, target !== undefined));
    if (this.#only) for (const { prop, mesh } of this.#props) mesh.visible &&= this.#only.has(prop.id);
    for (const { prop, mesh } of this.#props) mesh.visible &&= !this.#hidden.has(prop.id);
    const isPlain = this.#dress === "guide";
    if (isPlain) for (const { prop, mesh } of this.#props) mesh.visible &&= !this.#covered.has(prop.id);
    for (const one of this.#standIns)
      one.visible = isPlain && (this.#only?.has(one.id) ?? true) && !this.#hidden.has(one.id);
    this.#weather.follow(camera, target ?? camera.getWorldDirection(new Vector3()).multiplyScalar(8).add(eye));
    this.#around.grain.value = (2 * camera.aspect * Math.tan((camera.fov * Math.PI) / 360)) / wide;
    return this.#graph;
  }

  #isSeen({ prop, mesh, away }: Thing, eye: Vector3, orbits: boolean): boolean {
    if (!orbits) return !away;
    const middle = new Vector3().setFromMatrixPosition(mesh.matrix);
    // A wall is in the way when it stands between the viewer and the middle of the stage.
    const thin = prop.size[0] < prop.size[1] ? 0 : 1;
    const face = new Vector3().setFromMatrixColumn(mesh.matrix, thin);
    const outside = face.dot(eye.clone().sub(middle)) * face.dot(this.#middle.clone().sub(middle)) < 0;
    return !((isWall(prop) && outside) || (isRoof(prop, middle.z) && eye.z > middle.z));
  }

  /** Where the space above each head is in the picture, from 0 to 1. */
  heads(camera: PerspectiveCamera): (readonly [number, number] | undefined)[] {
    if (!this.#posed) return [];
    return this.#people.map(({ crown, group }) => {
      if (!group.visible) return undefined;
      const { x, y, z } = crown
        .clone()
        .setZ(crown.z + 0.12)
        .project(camera);
      return z < 1 && Math.abs(x) < 1 && Math.abs(y) < 1 ? [(x + 1) / 2, (1 - y) / 2] : undefined;
    });
  }

  end(): void {
    this.#graph.traverse((one: Object3D | Mesh) => {
      if (!("material" in one)) return;
      one.geometry.dispose();
      for (const paint of [one.material].flat()) paint.dispose();
    });
  }
}
