import {
  AdditiveBlending,
  Color,
  CylinderGeometry,
  DirectionalLight,
  Group,
  Mesh,
  MeshBasicMaterial,
  PlaneGeometry,
  PointLight,
  ShaderMaterial,
} from "three";

export const RED = "#ff2f22";
export const BLUE = "#2f62ff";
/** The dark that the page and the stage share, so that no edge shows between them. */
export const DARK = "#0e0f11";

export interface Tube {
  readonly place: readonly [number, number];
  readonly tall: number;
  readonly colour: string;
  /** How far its light goes, as an intensity in candela. */
  readonly power: number;
}

/** A lit tube that stands on the floor, with the light that it gives and the glow of the air round it. The glow faces a camera that looks along y. */
export function tube({ place: [x, y], tall, colour, power }: Tube): Group {
  const group = new Group();
  group.position.set(x, y, 0);
  const hot = new Color(colour).lerp(new Color("#ffffff"), 0.42).multiplyScalar(2.2);
  const core = new Mesh(
    new CylinderGeometry(0.028, 0.028, tall, 16),
    new MeshBasicMaterial({ color: hot, fog: false }),
  );
  core.rotation.x = Math.PI / 2;
  core.position.z = tall / 2 + 0.05;
  const light = new PointLight(colour, power, 0, 1.7);
  light.position.set(0, -0.15, tall * 0.55);
  group.add(core, light, glow(tall, colour));
  return group;
}

function glow(tall: number, colour: string): Mesh {
  const wide = 1.7;
  const size = [wide, tall + wide] as const;
  const material = new ShaderMaterial({
    uniforms: { colour: { value: new Color(colour) }, size: { value: size }, tall: { value: tall / 2 } },
    transparent: true,
    depthWrite: false,
    // It adds light and covers nothing, so what stands behind the canvas stays visible.
    premultipliedAlpha: true,
    blending: AdditiveBlending,
    vertexShader:
      "varying vec2 at;void main(){at=uv-.5;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}",
    fragmentShader: `varying vec2 at;uniform vec3 colour;uniform vec2 size;uniform float tall;
void main(){vec2 p=at*size;p.y-=clamp(p.y,-tall,tall);float far=length(p);
float edge=smoothstep(.85,.2,far);gl_FragColor=vec4(colour*(.022/(far+.03)+.16*exp(-far*4.))*edge,0.);}`,
  });
  const mesh = new Mesh(new PlaneGeometry(...size), material);
  mesh.rotation.x = Math.PI / 2;
  mesh.position.z = tall / 2 + 0.05;
  mesh.renderOrder = 2;
  return mesh;
}

/** A soft white lamp from the front that throws the shadows. */
export function keyLight(from: readonly [number, number, number], power: number, half: number): DirectionalLight {
  const light = new DirectionalLight("#fff2e4", power);
  light.position.set(...from);
  light.castShadow = true;
  light.shadow.mapSize.set(2048, 2048);
  Object.assign(light.shadow.camera, { left: -half, right: half, top: half, bottom: -half, near: 0.5, far: 34 });
  light.shadow.radius = 7;
  light.shadow.bias = -0.0004;
  light.shadow.normalBias = 0.02;
  return light;
}
