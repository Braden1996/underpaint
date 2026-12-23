import {
  CustomToneMapping,
  CameraHelper,
  Color,
  Mesh,
  MeshStandardMaterial,
  type Object3D,
  PCFShadowMap,
  PerspectiveCamera,
  PlaneGeometry,
  Raycaster,
  Scene,
  Vector2,
  Vector3,
  WebGLRenderer,
} from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";

import { developAsFilm, Weather } from "./air.ts";
import type { Desk, Frame, Prop, Shot } from "./desk.ts";
import { usual } from "./forms.ts";
import { Body } from "./people.ts";
import { type Thing, things } from "./things.ts";

const UP = new Vector3(0, 0, 1);
/** Whoever stands farther than this from the first camera is not in its scene yet, in metres. */
const NEAR = 14;
/** A block this large is part of the building. A wall between the viewer and the room is not drawn. */
const isWall = (prop: Prop): boolean => prop.size[2] > 1.4 && Math.max(prop.size[0], prop.size[1]) > 0.8;

/** A ceiling or a beam. It is not drawn for a viewer who looks down on it. */
const isRoof = (prop: Prop, base: number): boolean => base > 1.8 && Math.max(prop.size[0], prop.size[1]) > 0.8;

const three = (values: number[], at: number): Vector3 => new Vector3(values[at], values[at + 1], values[at + 2]);

/** The stage in three dimensions. It draws what the scene says, in the light of the film, and works nothing out itself. */
export class Set3D {
  readonly #renderer: WebGLRenderer;
  readonly #scene = new Scene();
  readonly #eye = new PerspectiveCamera(40, 1, 0.05, 200);
  readonly #film: PerspectiveCamera;
  readonly #rig: CameraHelper;
  readonly #controls: OrbitControls;
  readonly #props: Thing[];
  readonly #people: Body[];
  readonly #weather: Weather;
  readonly #middle = new Vector3();
  #through = false;
  #wide = 1;
  #high = 1;

  readonly desk: Desk;
  /** After every picture, with the place of each head in it, from 0 to 1. */
  onDraw: (heads: (readonly [number, number] | undefined)[]) => void = () => undefined;

  constructor(canvas: HTMLCanvasElement, desk: Desk) {
    developAsFilm();
    this.desk = desk;
    this.#props = things(desk.scene.props);
    this.#people = this.#cast();
    this.#renderer = new WebGLRenderer({ canvas, antialias: true, preserveDrawingBuffer: true });
    this.#renderer.toneMapping = CustomToneMapping;
    this.#renderer.toneMappingExposure = desk.air.exposure;
    this.#renderer.shadowMap.enabled = true;
    this.#renderer.shadowMap.type = PCFShadowMap;
    this.#weather = new Weather(this.#scene, desk.air);
    this.#film = new PerspectiveCamera(40, desk.scene.picture[0] / desk.scene.picture[1], 0.1, 0.62);
    this.#rig = new CameraHelper(this.#film);
    const [frame, rest] = [new Color("#e9b957"), new Color("#7a6431")];
    this.#rig.setColors(frame, rest, rest, rest, rest);
    this.#scene.add(this.#rig);
    this.#ground();
    this.#build();
    this.#eye.up.copy(UP);
    this.#controls = new OrbitControls(this.#eye, canvas);
    this.#controls.maxPolarAngle = Math.PI * 0.495;
    this.#home();
    this.#controls.addEventListener("change", () => {
      this.draw();
    });
  }

  #cast(): Body[] {
    const first = this.desk.shots[0]?.track;
    const frame = first?.frames[0];
    return this.desk.scene.cast.map((person, index) => {
      const { top } = this.desk.people[index] ?? { top: "#999999" };
      return new Body(person, first?.parts[index] ?? [], frame?.people[index] ?? [], frame?.skirts[index] ?? [], top);
    });
  }

  #ground(): void {
    const { ground } = this.desk.scene;
    const material = new MeshStandardMaterial({
      color: usual(ground?.material ?? "earth", ground?.colour),
      roughness: 0.95,
    });
    const floor = new Mesh(new PlaneGeometry(400, 400), material);
    floor.receiveShadow = true;
    this.#scene.add(floor);
  }

  #build(): void {
    for (const thing of this.#props) thing.addTo(this.#scene);
    for (const body of this.#people) body.addTo(this.#scene);
  }

  /** A view of the stage, over the shoulder of the first camera and round the people near it. */
  #home(): void {
    const frame = this.desk.shots[0]?.track.frames[0];
    if (!frame) return;
    const eye = three(frame.camera, 0);
    const near = frame.people.map((bones) => three(bones, 0)).filter((place) => place.distanceTo(eye) < NEAR);
    if (near.length === 0) near.push(eye.clone().addScaledVector(three(frame.camera, 3), 4));
    for (const place of near) this.#middle.addScaledVector(place, 1 / near.length);
    const spread = Math.max(...near.map((place) => place.distanceTo(this.#middle)));
    const away = eye.clone().sub(this.#middle).setZ(0).normalize();
    const far = Math.max(5, spread * 1.8);
    this.#controls.target.copy(this.#middle);
    this.#eye.position.copy(this.#middle).addScaledVector(away, far);
    this.#eye.position.z += far * 0.48;
    this.#controls.update();
  }

  /** Where the viewer stands and what they look at, to come back to after a change to the scene. */
  get stand(): readonly [Vector3, Vector3] {
    return [this.#eye.position.clone(), this.#controls.target.clone()];
  }

  set stand([eye, target]: readonly [Vector3, Vector3]) {
    this.#eye.position.copy(eye);
    this.#controls.target.copy(target);
    this.#controls.update();
  }

  /** Looks through the film camera, or from anywhere. */
  look(through: boolean): void {
    this.#through = through;
    this.#controls.enabled = !through;
    this.#rig.visible = !through;
    this.draw();
  }

  size(wide: number, high: number): void {
    [this.#wide, this.#high] = [Math.max(1, wide), Math.max(1, high)];
    this.#renderer.setPixelRatio(Math.min(2, devicePixelRatio));
    this.#renderer.setSize(this.#wide, this.#high, false);
    this.#eye.aspect = this.#wide / this.#high;
    this.#eye.updateProjectionMatrix();
    this.draw();
  }

  /** Puts everything where it is in this frame. */
  pose(frame: Frame, shot: Shot, chosen: string | undefined): void {
    const without = this.desk.scene.shots.find((one) => one.id === shot.id)?.without ?? [];
    for (const [index, thing] of this.#props.entries()) {
      thing.pose(frame.props[index] ?? []);
      thing.away = without.includes(thing.prop.id);
    }
    for (const [index, body] of this.#people.entries()) {
      body.pose(frame.people[index] ?? [], frame.skirts[index] ?? [], body.group.name === chosen);
    }
    const { camera } = frame;
    const [eye, ahead] = [three(camera, 0), three(camera, 3)];
    this.#film.matrixAutoUpdate = true;
    this.#film.up.copy(three(camera, 6));
    this.#film.position.copy(eye);
    this.#film.lookAt(eye.clone().add(ahead));
    this.#film.fov = (Math.atan(18 / (camera[9] ?? 35) / this.#film.aspect) * 360) / Math.PI;
    this.#film.updateProjectionMatrix();
    this.#film.updateMatrixWorld(true);
    this.#rig.update();
    this.draw();
  }

  /** Turns the view to somebody, and comes near. */
  goTo(name: string): void {
    const body = this.#people.find((person) => person.group.name === name);
    if (!body || this.#through) return;
    const away = this.#eye.position.clone().sub(this.#controls.target).setLength(3.4);
    this.#controls.target.copy(body.place).setZ(1.1);
    this.#eye.position.copy(this.#controls.target).add(away);
    this.#controls.update();
    this.draw();
  }

  /** Who is at this place of the canvas, from -1 to 1. */
  whoAt(across: number, up: number): string | undefined {
    const ray = new Raycaster();
    ray.setFromCamera(new Vector2(across, up), this.#camera());
    const [hit] = ray.intersectObjects(this.#people.map((person) => person.group));
    let at: Object3D | null = hit?.object ?? null;
    while (at && !at.name) at = at.parent;
    return at?.name;
  }

  #camera(): PerspectiveCamera {
    if (!this.#through) return this.#eye;
    const view = this.#film.clone();
    [view.near, view.far] = [0.05, 200];
    view.updateProjectionMatrix();
    return view;
  }

  draw(): void {
    const camera = this.#camera();
    const eye = camera.getWorldPosition(new Vector3());
    for (const thing of this.#props) {
      const { prop, mesh } = thing;
      const middle = new Vector3().setFromMatrixPosition(mesh.matrix);
      // A wall is in the way when it stands between the viewer and the middle of the stage.
      const thin = prop.size[0] < prop.size[1] ? 0 : 1;
      const face = new Vector3().setFromMatrixColumn(mesh.matrix, thin);
      const outside = face.dot(eye.clone().sub(middle)) * face.dot(this.#middle.clone().sub(middle)) < 0;
      const away = this.#through
        ? thing.away
        : (isWall(prop) && outside) || (isRoof(prop, middle.z) && eye.z > middle.z);
      thing.show(!away);
    }
    this.#weather.follow(
      camera,
      this.#through ? camera.getWorldDirection(new Vector3()).multiplyScalar(8).add(eye) : this.#controls.target,
    );
    this.#renderer.render(this.#scene, camera);
    this.onDraw(this.#people.map(({ crown }) => this.#onPicture(crown, camera)));
  }

  /** Where the space above a head is in the picture. */
  #onPicture(crown: Vector3, camera: PerspectiveCamera): readonly [number, number] | undefined {
    const { x, y, z } = crown
      .clone()
      .setZ(crown.z + 0.12)
      .project(camera);
    return z < 1 && Math.abs(x) < 1 && Math.abs(y) < 1 ? [(x + 1) / 2, (1 - y) / 2] : undefined;
  }

  end(): void {
    this.#controls.dispose();
    this.#scene.traverse((one) => {
      if (one instanceof Mesh) one.geometry.dispose();
    });
    this.#renderer.dispose();
  }
}
