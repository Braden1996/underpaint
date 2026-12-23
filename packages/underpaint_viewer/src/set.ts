import {
  ACESFilmicToneMapping,
  CameraHelper,
  Color,
  DoubleSide,
  Fog,
  Group,
  HemisphereLight,
  Mesh,
  MeshStandardMaterial,
  type Object3D,
  PCFShadowMap,
  PerspectiveCamera,
  PlaneGeometry,
  PointLight,
  Raycaster,
  Scene,
  SphereGeometry,
  Vector2,
  Vector3,
  WebGLRenderer,
} from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";

import { css, type Desk, type Frame, type Prop, type Shot } from "./desk.ts";
import { cloth, form, limb, usual } from "./forms.ts";

/** Behind and beyond the stage. */
const GROUND = "#0c0e0c";
const UP = new Vector3(0, 0, 1);
/** A block this large is part of the building. A wall between the viewer and the room is not drawn. */
const isWall = (prop: Prop): boolean => prop.size[2] > 1.4 && Math.max(prop.size[0], prop.size[1]) > 0.8;

/** Light keeps a little of its colour. A clay stage shows places, and a red room hides them. */
const clay = (colour: string): Color => new Color(colour).lerp(new Color("#ffffff"), 0.55);

/** A ceiling or a beam. It is not drawn for a viewer who looks down on it. */
const isRoof = (prop: Prop, base: number): boolean => base > 1.8 && Math.max(prop.size[0], prop.size[1]) > 0.8;

const three = (values: number[], at: number): Vector3 => new Vector3(values[at], values[at + 1], values[at + 2]);

interface Person {
  group: Group;
  bones: Mesh<ReturnType<typeof limb>, MeshStandardMaterial>[];
}

/** The stage in three dimensions. It draws what the scene says and works nothing out itself. */
export class Set3D {
  readonly #renderer: WebGLRenderer;
  readonly #scene = new Scene();
  readonly #eye = new PerspectiveCamera(40, 1, 0.05, 200);
  readonly #film: PerspectiveCamera;
  readonly #rig: CameraHelper;
  readonly #controls: OrbitControls;
  readonly #props: { prop: Prop; mesh: Mesh; light?: PointLight }[] = [];
  readonly #people: Person[] = [];
  readonly #middle = new Vector3();
  readonly #fog = new Fog(GROUND, 9, 26);
  #through = false;
  #wide = 1;
  #high = 1;

  readonly desk: Desk;
  /** After every picture, with the place of each head in it, from 0 to 1. */
  onDraw: (heads: (readonly [number, number] | undefined)[]) => void = () => undefined;

  constructor(canvas: HTMLCanvasElement, desk: Desk) {
    this.desk = desk;
    this.#renderer = new WebGLRenderer({ canvas, antialias: true, preserveDrawingBuffer: true });
    this.#renderer.toneMapping = ACESFilmicToneMapping;
    this.#renderer.shadowMap.enabled = true;
    this.#renderer.shadowMap.type = PCFShadowMap;
    this.#scene.background = new Color(GROUND);
    this.#film = new PerspectiveCamera(40, desk.scene.picture[0] / desk.scene.picture[1], 0.1, 0.62);
    this.#rig = new CameraHelper(this.#film);
    const [frame, rest] = [new Color("#e9b957"), new Color("#7a6431")];
    this.#rig.setColors(frame, rest, rest, rest, rest);
    this.#scene.add(new HemisphereLight("#c3cbd6", "#6b6258", 2), this.#rig);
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

  #ground(): void {
    const { ground } = this.desk.scene;
    const material = new MeshStandardMaterial({
      color: usual(ground?.material ?? "earth", ground?.colour),
      roughness: 0.95,
    });
    const floor = new Mesh(new PlaneGeometry(60, 60), material);
    floor.receiveShadow = true;
    this.#scene.add(floor);
  }

  #build(): void {
    const first = this.desk.shots[0]?.track;
    for (const prop of this.desk.scene.props) {
      const material = new MeshStandardMaterial({
        color: usual(prop.material, prop.colour),
        roughness: 0.9,
        side: DoubleSide,
      });
      const mesh = new Mesh(form(prop), material);
      mesh.matrixAutoUpdate = false;
      mesh.castShadow = !prop.glow;
      mesh.receiveShadow = !prop.glow;
      this.#scene.add(mesh);
      if (prop.glow) {
        material.emissive = new Color(prop.glow.colour);
        material.emissiveIntensity = 1.6;
        const light = new PointLight(clay(prop.glow.colour), 4 * prop.glow.reach ** 2, 0, 2);
        light.castShadow = true;
        light.shadow.bias = -0.004;
        light.shadow.normalBias = 0.03;
        this.#scene.add(light);
        this.#props.push({ prop, mesh, light });
      } else {
        this.#props.push({ prop, mesh });
      }
    }
    for (const [index, person] of this.desk.scene.cast.entries()) {
      const group = new Group();
      group.name = person.id;
      const bones = first?.frames[0]?.people[index] ?? [];
      const guide = this.desk.people[index]?.guide ?? [0.6, 0.6, 0.6];
      const made = (first?.parts[index] ?? []).map((part, bone) => {
        const at = bone * 8;
        const long = three(bones, at).distanceTo(three(bones, at + 4));
        const color = cloth(person, part, css(guide));
        const mesh = new Mesh(
          limb(long, bones[at + 3] ?? 0, bones[at + 7] ?? 0),
          new MeshStandardMaterial({ color, roughness: 0.85 }),
        );
        mesh.userData["long"] = long;
        mesh.castShadow = true;
        mesh.receiveShadow = true;
        group.add(mesh);
        if (part === "head" && person.wears?.head !== "bald") {
          const wide = Math.max(bones[at + 3] ?? 0, bones[at + 7] ?? 0) * 1.12;
          const hair = new Mesh(
            new SphereGeometry(wide, 20, 14, 0, Math.PI * 2, 0, Math.PI * 0.46),
            new MeshStandardMaterial({ color: person.wears?.hair ?? "#3a2a20" }),
          );
          hair.rotation.x = Math.PI / 2;
          hair.position.z = long;
          mesh.add(hair);
        }
        return mesh;
      });
      this.#scene.add(group);
      this.#people.push({ group, bones: made });
    }
  }

  /** A view of the whole stage, over the shoulder of the first camera. */
  #home(): void {
    const frame = this.desk.shots[0]?.track.frames[0];
    if (!frame) return;
    const places = frame.people.map((bones) => three(bones, 0));
    for (const place of places) this.#middle.addScaledVector(place, 1 / places.length);
    const away = three(frame.camera, 0).sub(this.#middle).setZ(0).normalize();
    this.#controls.target.copy(this.#middle).setZ(0.9);
    this.#eye.position.copy(this.#middle).addScaledVector(away, 5).setZ(3.3);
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
    this.#scene.fog = through ? null : this.#fog;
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
    for (const [index, { prop, mesh, light }] of this.#props.entries()) {
      const at = frame.props[index] ?? [];
      const middle = three(at, 0);
      mesh.matrix.makeBasis(three(at, 3), three(at, 6), three(at, 9)).setPosition(middle);
      mesh.userData["away"] = without.includes(prop.id);
      light?.position.copy(middle).setZ(middle.z + prop.size[2] * 0.7);
    }
    for (const [index, person] of this.#people.entries()) {
      const bones = frame.people[index] ?? [];
      for (const [bone, mesh] of person.bones.entries()) {
        const from = three(bones, bone * 8);
        const way = three(bones, bone * 8 + 4).sub(from);
        const long = way.length();
        mesh.position.copy(from);
        mesh.quaternion.setFromUnitVectors(UP, way.normalize());
        mesh.scale.z = long / Math.max(0.001, mesh.userData["long"] as number);
        mesh.material.emissive.set(person.group.name === chosen ? "#ffffff" : "#000000");
        mesh.material.emissiveIntensity = 0.04;
      }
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
    const body = this.#people.find((person) => person.group.name === name)?.bones[0];
    if (!body || this.#through) return;
    const away = this.#eye.position.clone().sub(this.#controls.target).setLength(3.4);
    this.#controls.target.copy(body.position).setZ(1.1);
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
    for (const { prop, mesh } of this.#props) {
      const middle = new Vector3().setFromMatrixPosition(mesh.matrix);
      // A wall is in the way when it stands between the viewer and the middle of the stage.
      const thin = prop.size[0] < prop.size[1] ? 0 : 1;
      const face = new Vector3().setFromMatrixColumn(mesh.matrix, thin);
      const outside = face.dot(eye.clone().sub(middle)) * face.dot(this.#middle.clone().sub(middle)) < 0;
      const away = this.#through
        ? mesh.userData["away"] === true
        : (isWall(prop) && outside) || (isRoof(prop, middle.z) && eye.z > middle.z);
      mesh.visible = !away;
    }
    this.#renderer.render(this.#scene, camera);
    this.onDraw(this.#people.map(({ bones }) => this.#onPicture(bones, camera)));
  }

  #onPicture(bones: Person["bones"], camera: PerspectiveCamera): readonly [number, number] | undefined {
    const top = bones.reduce((high, bone) => (bone.position.z > high.z ? bone.position : high), new Vector3(0, 0, -9));
    const { x, y, z } = top
      .clone()
      .setZ(top.z + 0.42)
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
