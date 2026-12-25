import {
  BoxGeometry,
  Color,
  CylinderGeometry,
  Fog,
  HemisphereLight,
  type Material,
  Mesh,
  MeshPhysicalMaterial,
  MeshStandardMaterial,
  PlaneGeometry,
  PointLight,
  Scene,
} from "three";

import { BLUE, DARK, keyLight, RED, tube } from "./lights.ts";
import { Dressed } from "./dressed.ts";
import { StandIn } from "./stand-in.ts";
import { TRACKS } from "./walk.ts";
import { WetFloor } from "./wet-floor.ts";

export interface Stage {
  readonly scene: Scene;
  /** Red, and then Blue. */
  readonly people: readonly StandIn[];
  /** The same two with faces, arms and clothes. */
  readonly dressed: readonly Dressed[];
  readonly water: WetFloor;
  readonly floor: Mesh;
  /** Shows the scene as a person reads it, or as the video model gets it. */
  readonly dress: (isDetailed: boolean) => void;
}

/** What Red and Blue are made of, or anybody else in one colour. */
export const cloth = (colour: string, own = 0): Material =>
  new MeshPhysicalMaterial({
    color: colour,
    roughness: 0.42,
    clearcoat: 0.35,
    clearcoatRoughness: 0.4,
    emissive: colour,
    emissiveIntensity: own,
  });

export function floorOf(colour: string): Mesh {
  const floor = new Mesh(new PlaneGeometry(60, 60), new MeshStandardMaterial({ color: colour, roughness: 0.92 }));
  floor.receiveShadow = true;
  return floor;
}

/** A studio at night: the grey set of the walk, with a red and a blue tube behind it and water on the floor. */
export function buildStage(): Stage {
  const scene = new Scene();
  scene.background = new Color(DARK);
  scene.fog = new Fog(DARK, 5, 12.5);
  const grey = new MeshStandardMaterial({ color: "#8b8b8a", roughness: 0.85 });
  const wood = new MeshStandardMaterial({ color: "#8a5a35", roughness: 0.6 });
  const stone = new MeshStandardMaterial({ color: "#7a6a5c", roughness: 0.95 });
  const blocks: [Mesh, Material][] = [];
  const block = (
    at: readonly [number, number, number],
    size: readonly [number, number, number],
    real: Material,
    turn = 0,
  ): void => {
    const mesh = new Mesh(new BoxGeometry(...size), grey);
    blocks.push([mesh, real]);
    mesh.position.set(...at);
    mesh.rotation.z = turn;
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    scene.add(mesh);
  };
  const floor = floorOf("#3a3a3c");
  scene.add(floor);
  block([0, 9.5, 3], [30, 0.2, 6], grey);
  // The hearth, and the table with its legs.
  block([-2.3, 2.45, 0.35], [1.3, 0.7, 0.7], stone, 0.349);
  block([-0.55, 2.45, 0.72], [1.5, 0.75, 0.08], wood);
  block([-1.2, 2.45, 0.34], [0.08, 0.6, 0.68], wood);
  block([0.1, 2.45, 0.34], [0.08, 0.6, 0.68], wood);

  const lamp = new Mesh(
    new CylinderGeometry(0.07, 0.07, 0.32, 40),
    new MeshStandardMaterial({ color: "#fff1da", emissive: "#ffb860", emissiveIntensity: 1.5 }),
  );
  lamp.rotation.x = Math.PI / 2;
  lamp.position.set(-0.3, 2.45, 0.92);
  const flame = new PointLight("#ffab55", 2.2, 0, 2);
  flame.position.set(-0.3, 2.3, 1.15);

  scene.add(
    lamp,
    flame,
    tube({ place: [3.05, 4.4], tall: 2.2, colour: RED, power: 17 }),
    tube({ place: [3.5, 7.2], tall: 2.4, colour: RED, power: 7 }),
    tube({ place: [-2.75, 4.7], tall: 2.2, colour: BLUE, power: 20 }),
    tube({ place: [-2.5, 7.4], tall: 2.4, colour: BLUE, power: 9 }),
    new HemisphereLight("#aab4cc", "#1a1a1d", 0.32),
    keyLight([-2.4, -4.6, 4.6], 1.75, 6),
  );
  const people = TRACKS.map((track, index) => {
    const person = new StandIn(track, cloth(index === 0 ? "#ec3429" : "#2c60ee", 0.1));
    scene.add(person.group);
    return person;
  });
  const dressed = TRACKS.map((_, index) => {
    const person = new Dressed(index);
    scene.add(person.group);
    return person;
  });
  const dress = (isDetailed: boolean): void => {
    for (const { group } of people) {
      group.visible = !isDetailed;
    }
    for (const { group } of dressed) {
      group.visible = isDetailed;
    }
    for (const [mesh, real] of blocks) {
      mesh.material = isDetailed ? real : grey;
    }
  };
  const water = new WetFloor(0.95);
  scene.add(water.mesh);
  return { scene, people, dressed, water, floor, dress };
}
